//! The dialogs the window opens over its tabs: Arke's own network sign-in and connect dialog, and
//! the password of an archive being extracted (#346) or looked into (#515), asked for one archive
//! after another when several want one (#407).

use std::path::PathBuf;
use std::sync::Arc;

use gpui::{AppContext as _, Context, Entity, Subscription, Window};

use super::Workspace;
use super::events::reopen_path_after_sign_in;
use crate::archive_password::{
    ArchivePasswordDialog, ArchivePasswordEvent, PasswordAsk, PasswordQuestion,
};
use crate::bookmarks;
use crate::explorer::Explorer;
use crate::favorite_dialog::{FavoriteChoice, FavoriteDialog, FavoriteDialogEvent};
use crate::motion::Leaving;
use crate::net_dialog::{NetDialog, NetDialogEvent, NetDialogKind};
use crate::settings::SettingsStore;

/// The window's dialogs: the network dialog and the archive password dialog while they are open,
/// and the archives waiting for theirs. Only this module opens and closes them; the window draws
/// them through [`Dialogs::net`] and [`Dialogs::archive_password`].
#[derive(Default)]
pub(super) struct Dialogs {
    /// Network login/connect dialog.
    net: Option<NetDialogSlot>,
    /// An archive's password, asked when extracting it (#346).
    archive_password: Option<ArchivePasswordSlot>,
    /// Further archives asking for their password while that dialog is open (several extracted
    /// at once, #407): asked one after another.
    password_waiting: Vec<Wanted>,
    /// A cancelled network dialog fading out (it draws itself leaving).
    net_closing: Option<Leaving<Entity<NetDialog>>>,
    /// A cancelled archive password dialog fading out.
    password_closing: Option<Leaving<Entity<ArchivePasswordDialog>>>,
    /// The favorite popup (Ctrl+D) while it is open, and what it favorites.
    favorite: Option<FavoriteSlot>,
    /// A cancelled favorite popup fading out.
    favorite_closing: Option<Leaving<Entity<FavoriteDialog>>>,
}

/// Open favorite popup, and the path and kind it favorites.
struct FavoriteSlot {
    dialog: Entity<FavoriteDialog>,
    path: PathBuf,
    is_dir: bool,
    _events: Subscription,
}

impl Dialogs {
    /// The network dialog to draw: the open one, or a cancelled one fading out.
    pub(super) fn net(&self) -> Option<Entity<NetDialog>> {
        self.net.as_ref().map_or_else(
            || self.net_closing.as_ref().map(|ghost| ghost.value.clone()),
            |slot| Some(slot.dialog.clone()),
        )
    }

    /// The archive password dialog to draw: the open one, or a cancelled one fading out.
    pub(super) fn archive_password(&self) -> Option<Entity<ArchivePasswordDialog>> {
        self.archive_password.as_ref().map_or_else(
            || {
                self.password_closing
                    .as_ref()
                    .map(|ghost| ghost.value.clone())
            },
            |slot| Some(slot.dialog.clone()),
        )
    }
}

impl Dialogs {
    /// The favorite popup to draw: the open one, or a cancelled one fading out.
    pub(super) fn favorite(&self) -> Option<Entity<FavoriteDialog>> {
        self.favorite.as_ref().map_or_else(
            || {
                self.favorite_closing
                    .as_ref()
                    .map(|ghost| ghost.value.clone())
            },
            |slot| Some(slot.dialog.clone()),
        )
    }
}

/// Open archive password dialog, and what wants the password.
struct ArchivePasswordSlot {
    dialog: Entity<ArchivePasswordDialog>,
    wanted: Wanted,
    _events: Subscription,
}

/// What wants an archive's password.
enum Wanted {
    /// A pane, to extract the archive with it.
    Extract(Entity<Explorer>, PasswordAsk),
    /// Something in the background, which waits for it.
    Answer(PasswordQuestion),
}

impl Wanted {
    /// The archive's name, and whether the last password was wrong.
    fn asks(&self) -> (String, bool) {
        match self {
            Self::Extract(_, ask) => {
                let name = ask.archive.file_name().map_or_else(
                    || ask.archive.display().to_string(),
                    |n| n.to_string_lossy().into_owned(),
                );
                (name, ask.wrong)
            }
            Self::Answer(question) => (question.name.clone(), question.wrong),
        }
    }
}

/// Open network dialog, plus the tab and path to reopen after a successful login.
struct NetDialogSlot {
    dialog: Entity<NetDialog>,
    after: Option<(Entity<Explorer>, PathBuf)>,
    _events: Subscription,
}

impl Workspace {
    /// Opens Arke's network login/connect dialog.
    pub(crate) fn open_net_dialog(
        &mut self,
        kind: NetDialogKind,
        after: Option<(Entity<Explorer>, PathBuf)>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let shell = Arc::clone(&self.services.shell);
        let remotes = Arc::clone(&self.services.remotes);
        let dialog = cx.new(|cx| NetDialog::new(kind, shell, remotes, window, cx));
        let events = cx.subscribe_in(&dialog, window, Self::on_net_dialog);
        self.dialogs.net = Some(NetDialogSlot {
            dialog,
            after,
            _events: events,
        });
        cx.notify();
    }

    /// Asks for the password of the archive `view` is extracting; that pane then extracts with it.
    pub(super) fn ask_password(
        &mut self,
        view: &Entity<Explorer>,
        ask: &PasswordAsk,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.want_password(Wanted::Extract(view.clone(), ask.clone()), window, cx);
    }

    /// Asks for the password something in the background waits for. The dialog goes by itself when
    /// that stops waiting.
    pub(crate) fn answer_password(
        &mut self,
        question: PasswordQuestion,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.want_password(Wanted::Answer(question), window, cx);
    }

    fn want_password(&mut self, wanted: Wanted, window: &mut Window, cx: &mut Context<Self>) {
        if self.dialogs.archive_password.is_some() {
            self.dialogs.password_waiting.push(wanted);
            return;
        }
        let (name, wrong) = wanted.asks();
        let extracts = matches!(wanted, Wanted::Extract(..));
        let dialog = cx.new(|cx| {
            let dialog = ArchivePasswordDialog::new(name, wrong, window, cx);
            if extracts {
                dialog
            } else {
                dialog.for_opening()
            }
        });
        if let Wanted::Answer(question) = &wanted {
            let (waiting, asked) = (question.waiting.clone(), dialog.clone());
            cx.spawn_in(window, async move |this, cx| {
                // Nothing is ever sent: it ends when the other side is gone.
                let _ = waiting.recv_async().await;
                let _ = this.update_in(cx, |this, window, cx| {
                    let open = this.dialogs.archive_password.as_ref();
                    if open.is_some_and(|slot| slot.dialog == asked) {
                        this.end_password(None, window, cx);
                    }
                });
            })
            .detach();
        }
        let events = cx.subscribe_in(&dialog, window, Self::on_archive_password);
        self.dialogs.archive_password = Some(ArchivePasswordSlot {
            dialog,
            wanted,
            _events: events,
        });
        cx.notify();
    }

    fn on_archive_password(
        &mut self,
        _: &Entity<ArchivePasswordDialog>,
        event: &ArchivePasswordEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let password = match event {
            ArchivePasswordEvent::Submit(password) => Some(password.clone()),
            ArchivePasswordEvent::Closed => None,
        };
        self.end_password(password, window, cx);
    }

    /// The question on screen is over, with this password or without one: the next one is asked.
    fn end_password(
        &mut self,
        password: Option<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(slot) = self.dialogs.archive_password.take() else {
            return;
        };
        self.focus_active(window, cx);
        if password.is_none() {
            Leaving::start(
                self,
                slot.dialog,
                |this| &mut this.dialogs.password_closing,
                cx,
            );
        }
        match slot.wanted {
            Wanted::Extract(view, ask) => {
                if password.is_some() {
                    view.update(cx, |v, cx| {
                        v.extract_archive(ask.archive, ask.here, Some(ask.parent), password, cx);
                    });
                }
            }
            Wanted::Answer(question) => {
                let _ = question.reply.send(password);
            }
        }
        // Not for somebody who has stopped waiting meanwhile.
        self.dialogs.password_waiting.retain(|wanted| match wanted {
            Wanted::Extract(..) => true,
            Wanted::Answer(question) => !question.waiting.is_disconnected(),
        });
        if !self.dialogs.password_waiting.is_empty() {
            let next = self.dialogs.password_waiting.remove(0);
            self.want_password(next, window, cx);
        }
        cx.notify();
    }

    /// Asks for the password of `archive` as the active pane's extraction would.
    #[cfg(test)]
    pub(crate) fn ask_password_for_test(
        &mut self,
        archive: std::path::PathBuf,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let view = self.active_view().clone();
        let parent = archive
            .parent()
            .map_or_else(|| archive.clone(), std::path::Path::to_path_buf);
        let ask = PasswordAsk {
            archive,
            here: false,
            wrong: false,
            parent,
        };
        self.ask_password(&view, &ask, window, cx);
    }

    #[cfg(test)]
    pub(crate) fn archive_password_for_test(&self) -> Option<Entity<ArchivePasswordDialog>> {
        self.dialogs
            .archive_password
            .as_ref()
            .map(|slot| slot.dialog.clone())
    }

    fn on_net_dialog(
        &mut self,
        _: &Entity<NetDialog>,
        event: &NetDialogEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(slot) = self.dialogs.net.take() else {
            return;
        };
        self.focus_active(window, cx);
        match event {
            NetDialogEvent::Closed => {
                Leaving::start(
                    self,
                    slot.dialog.clone(),
                    |this| &mut this.dialogs.net_closing,
                    cx,
                );
            }
            NetDialogEvent::UseSystemDialog => self.system_drive_dialog(true, window, cx),
            NetDialogEvent::Connected { not_remembered } => {
                // Reload the sidebar drives and reopen the path in the tab that asked to log in.
                self.reload_all_places(cx);
                let view = slot
                    .after
                    .as_ref()
                    .map_or_else(|| self.active_view().clone(), |(view, _)| view.clone());
                if let Some((view, path)) = slot.after {
                    view.update(cx, |v, cx| {
                        v.navigate(path, arke_core::NavKind::New, cx);
                    });
                }
                // Connected all the same; the error line says what didn't work (after the
                // navigation, which clears it).
                if let Some(code) = *not_remembered {
                    let text = rust_i18n::t!("net.not_remembered", code = code).into_owned();
                    view.update(cx, |v, cx| {
                        v.error = Some(text);
                        cx.notify();
                    });
                }
            }
            NetDialogEvent::RemoteConnected { place, save } => {
                let url = place.url.clone();
                if *save {
                    let place = place.clone();
                    SettingsStore::global(cx).update(cx, |s, cx| {
                        s.update(|st| st.save_remote_place(place), cx);
                    });
                } else {
                    // Signed in again: keep the saved location's key file up to date.
                    SettingsStore::global(cx).update(cx, |s, cx| {
                        s.update(
                            |st| {
                                if let Some(saved) =
                                    st.remote_places.iter_mut().find(|p| p.url == place.url)
                                {
                                    saved.key_file.clone_from(&place.key_file);
                                }
                            },
                            cx,
                        );
                    });
                }
                // Reopen where sign-in was asked for (that folder, not just the server), or open
                // the new location in the active tab.
                let (view, path) = match slot.after {
                    Some((view, path)) => (view, reopen_path_after_sign_in(path, &place.url)),
                    None => (self.active_view().clone(), url),
                };
                view.update(cx, |v, cx| v.navigate(path, arke_core::NavKind::New, cx));
            }
        }
        cx.notify();
    }

    /// Ctrl+D: the favorite popup for the selection, or the folder shown.
    pub(crate) fn open_favorite_dialog(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some((path, is_dir)) = self.active_view().read(cx).favorite_target() else {
            return;
        };
        let mut tree = bookmarks::load(cx);
        // A derived known folder is already a favorite at the root, though it is
        // not stored yet: show it so, without storing anything until the popup
        // is confirmed.
        let places = std::sync::Arc::clone(&self.active_view().read(cx).places);
        let settings = &SettingsStore::global(cx).read(cx).settings;
        if !settings.in_tree(&path) && settings.is_pinned(&path, &places) {
            let name = settings.favorite_name(&path).unwrap_or_default();
            tree.push(bookmarks::Bookmark::leaf(
                &path.to_string_lossy(),
                &name,
                !is_dir,
            ));
        }
        let dialog = cx.new(|cx| FavoriteDialog::new(path.clone(), &tree, window, cx));
        let events = cx.subscribe_in(&dialog, window, Self::on_favorite_dialog);
        self.dialogs.favorite = Some(FavoriteSlot {
            dialog,
            path,
            is_dir,
            _events: events,
        });
        cx.notify();
    }

    fn on_favorite_dialog(
        &mut self,
        _: &Entity<FavoriteDialog>,
        event: &FavoriteDialogEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(slot) = self.dialogs.favorite.take() else {
            return;
        };
        self.focus_active(window, cx);
        match event {
            FavoriteDialogEvent::Submit(choice) => {
                let places = std::sync::Arc::clone(&self.active_view().read(cx).places);
                apply_favorite(&slot.path, slot.is_dir, choice, &places, cx);
            }
            FavoriteDialogEvent::Remove => {
                let places = std::sync::Arc::clone(&self.active_view().read(cx).places);
                SettingsStore::global(cx).update(cx, |store, cx| {
                    store.update(|settings| settings.unpin(&slot.path, &places), cx);
                });
            }
            FavoriteDialogEvent::Closed => {
                Leaving::start(
                    self,
                    slot.dialog,
                    |this| &mut this.dialogs.favorite_closing,
                    cx,
                );
            }
        }
        cx.notify();
    }

    #[cfg(test)]
    pub(crate) fn favorite_dialog_for_test(&self) -> Option<Entity<FavoriteDialog>> {
        self.dialogs
            .favorite
            .as_ref()
            .map(|slot| slot.dialog.clone())
    }

    #[cfg(test)]
    pub(crate) fn net_dialog_for_test(&self) -> Option<Entity<NetDialog>> {
        self.dialogs.net.as_ref().map(|slot| slot.dialog.clone())
    }
}

/// Puts `path` in the favorites as the popup settled: a new group first when one was named,
/// then the link added, renamed, or moved to the chosen group.
fn apply_favorite(
    path: &std::path::Path,
    is_dir: bool,
    choice: &FavoriteChoice,
    places: &[crate::shell::Place],
    cx: &mut gpui::App,
) {
    let path = path.to_string_lossy().into_owned();
    let choice = choice.clone();
    SettingsStore::global(cx).update(cx, |store, cx| {
        store.update(
            |settings| {
                // The derived known folders stay derived: storing them all here
                // would put Desktop, Downloads and the rest on the favorites bar
                // the moment any favorite is added. Only the folder the popup
                // settled on is stored, and only where it was put.
                let derived = !settings.in_tree(std::path::Path::new(&path))
                    && settings.is_pinned(std::path::Path::new(&path), places);
                if derived && choice.new_group.is_none() && choice.group.is_empty() {
                    // Already a favorite at the top level, derived: confirming
                    // changes nothing but its name, which a derived folder keeps
                    // in `favorite_names`.
                    let default = std::path::Path::new(&path)
                        .file_name()
                        .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
                    settings.rename_favorite(std::path::Path::new(&path), &choice.name, &default);
                    return;
                }
                let tree = settings.tree_mut();
                let mut group = choice.group.clone();
                if let Some(name) = &choice.new_group
                    && let Some(created) = bookmarks::insert_group(tree, &group, usize::MAX, name)
                {
                    group = created;
                }
                match bookmarks::find_id(tree, &path) {
                    Some(id) => {
                        if !choice.name.is_empty() {
                            bookmarks::rename_at(tree, &id, &choice.name);
                        }
                        let parent = id[..id.len().saturating_sub(1)].to_vec();
                        if parent != group {
                            bookmarks::move_into(tree, &id, &group);
                        }
                    }
                    None => {
                        bookmarks::add_in_group(tree, &group, &path, &choice.name, !is_dir);
                    }
                }
                settings.sync_legacy_mirror();
            },
            cx,
        );
    });
}
