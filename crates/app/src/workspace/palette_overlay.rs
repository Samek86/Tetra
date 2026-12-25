//! The Ctrl+T palette (Ctrl+Shift+P for commands) over the window: what it lists from this
//! window, and what a choice does.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use arke_core::NavKind;
use arke_core::path::shown_text;
use gpui::{App, Context, Entity, SharedString, Window, prelude::*};
use rust_i18n::t;

use super::{NewTab, OpenCommandPalette, OpenPalette, OpenTabSearch, Workspace, sidebar};
use crate::palette::{Candidate, Command, LocationPalette, PaletteEvent, Source, Target};

use crate::settings::{NewTabAction, SettingsStore};

/// The name of what the New tab buttons and Ctrl+T do: the "+" button's, which follows "When
/// you open a new tab" in Settings ([`new_tab_button_hint`]).
pub(crate) fn new_tab_label(cx: &App) -> String {
    new_tab_button_hint(cx).0.to_string()
}

/// What every "+" and "New tab" button and menu row says (tooltip and screen readers alike), and
/// the command whose key does what clicking it does, for the shortcut beside the name. They run
/// [`OpenPalette`], which follows "When you open a new tab", so both follow that setting: the
/// "New tab" command only opens on the current folder, and its key is shown only while that is
/// what a click does too (#2397).
pub(super) fn new_tab_button_hint(cx: &App) -> (SharedString, &'static str) {
    let action =
        SettingsStore::try_global(cx).map_or_default(|store| store.read(cx).settings.new_tab);
    let (name, command) = hint_ids(action, || crate::commands::key_now("new_tab", cx).is_some());
    (t!(name).into_owned().into(), command)
}

/// [`new_tab_button_hint`] as the text's id and the command's.
fn hint_ids(
    action: NewTabAction,
    new_tab_has_key: impl FnOnce() -> bool,
) -> (&'static str, &'static str) {
    match action {
        NewTabAction::GoToFolder => ("sidebar.new_tab_go_to", "go_to_folder"),
        NewTabAction::CurrentFolder if new_tab_has_key() => ("sidebar.new_tab", "new_tab"),
        _ => ("sidebar.new_tab", "go_to_folder"),
    }
}

#[cfg(test)]
mod hint_tests {
    use super::{NewTabAction, hint_ids};

    /// #2397: the key shown is one that does what the click does.
    #[test]
    fn the_key_beside_the_plus_does_what_it_does() {
        let of = |action, key| hint_ids(action, || key);
        let go_to = ("sidebar.new_tab_go_to", "go_to_folder");
        let new_tab = ("sidebar.new_tab", "go_to_folder");
        // "New tab" opens on the current folder: it is not what these clicks do.
        assert_eq!(of(NewTabAction::GoToFolder, true), go_to);
        assert_eq!(of(NewTabAction::Home, true), new_tab);
        assert_eq!(
            of(NewTabAction::CurrentFolder, true),
            ("sidebar.new_tab", "new_tab")
        );
        assert_eq!(of(NewTabAction::CurrentFolder, false), new_tab);
    }
}

impl Workspace {
    /// Ctrl+T and the New tab buttons: the "Go to folder" box, or straight to a new tab with Home
    /// or on the current folder, as set in settings (#90).
    pub(super) fn open_palette(
        &mut self,
        _: &OpenPalette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match SettingsStore::global(cx).read(cx).settings.new_tab {
            NewTabAction::GoToFolder => self.show_palette(false, window, cx),
            NewTabAction::Home => self.open_home_tab(window, cx),
            NewTabAction::CurrentFolder => self.new_tab(&NewTab, window, cx),
        }
    }

    /// Ctrl+Shift+P: the box for commands, or the open one switched to commands.
    pub(super) fn open_command_palette(
        &mut self,
        _: &OpenCommandPalette,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match &self.palette.open {
            Some((palette, _)) => palette.update(cx, LocationPalette::enter_commands),
            None => self.show_palette(true, window, cx),
        }
    }

    /// Ctrl+Shift+A: search open tabs and recently closed tabs, as in Chrome.
    pub(super) fn open_tab_search(
        &mut self,
        _: &OpenTabSearch,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // Replace whatever box is open with the tab search.
        self.palette.open = None;
        self.show_palette_mode(PaletteMode::Tabs, window, cx);
    }

    /// Runs a command from the palette: the box closes first, so it runs where focus returns to
    /// (the active pane).
    fn run_command(id: &str, window: &mut Window, cx: &mut App) {
        let Some(command) = crate::commands::find(id) else {
            return;
        };
        SettingsStore::global(cx).update(cx, |store, cx| {
            store.update(
                |s| {
                    // Off in Settings (#977): nothing new is kept.
                    if s.remember_commands {
                        crate::commands::remember(&mut s.recent_commands, id);
                    }
                },
                cx,
            );
        });
        let action = command.action();
        window.defer(cx, move |window, cx| window.dispatch_action(action, cx));
    }

    fn show_palette(&mut self, commands: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.show_palette_mode(
            if commands {
                PaletteMode::Commands
            } else {
                PaletteMode::Folders
            },
            window,
            cx,
        );
    }

    /// The `>` command rows: pair-only commands are left out when there is no pair.
    fn palette_command_rows(
        &self,
        settings: &crate::settings::Settings,
        cx: &mut Context<Self>,
    ) -> Vec<Command> {
        let pair = self.tabs.get(self.active).is_some_and(super::Tab::is_pair);
        crate::commands::palette_order(&settings.recent_commands)
            .into_iter()
            .filter(|command| {
                pair || !matches!(
                    command.id,
                    "toggle_sync_browsing" | "compare_folders" | "copy_to_peer" | "move_to_peer"
                )
            })
            .map(|c| Command {
                id: c.id,
                label: c.label(cx),
                shortcut: crate::commands::shown_key(c, &settings.shortcuts, cx),
            })
            .collect()
    }

    /// The palette's candidates: open tabs (and closed ones in tab search), then recent
    /// folders and places.
    fn palette_candidates(
        &self,
        mode: PaletteMode,
        current: &std::path::Path,
        cx: &mut Context<Self>,
    ) -> Vec<Candidate> {
        let mut candidates: Vec<Candidate> = Vec::new();
        let mut push =
            |label: String, icon: Option<crate::assets::Icon>, target: Target, source: Source| {
                if mode == PaletteMode::Tabs || !candidates.iter().any(|c| c.label == label) {
                    candidates.push(Candidate {
                        label,
                        icon,
                        target,
                        source,
                    });
                }
            };
        for (ix, tab) in self.tabs.iter().enumerate() {
            if ix == self.active && mode != PaletteMode::Tabs {
                continue;
            }
            // A page tab is named for the page. Its folder stays covered, so it is not a path
            // the box can open.
            if let Some((title, icon)) = self.page_title(tab.view().entity_id()) {
                push(
                    title,
                    Some(icon),
                    Target::Tab {
                        index: ix,
                        pane: tab.active_pane,
                    },
                    Source::Tab,
                );
                continue;
            }
            for (pane_ix, pane) in tab.panes.iter().enumerate() {
                if self.page_title(pane.view.entity_id()).is_some() {
                    continue;
                }
                if let Some(path) = pane.view.read(cx).display_path() {
                    push(
                        shown_text(path),
                        None,
                        Target::Tab {
                            index: ix,
                            pane: pane_ix,
                        },
                        Source::Tab,
                    );
                }
            }
        }
        if mode == PaletteMode::Tabs {
            for (index, label) in self.closed_tab_rows() {
                push(label, None, Target::ClosedTab { index }, Source::ClosedTab);
            }
        }
        // The current folder is already the first entry ("New tab here"); do not list it again.
        let recent = if mode == PaletteMode::Tabs {
            Vec::new()
        } else {
            SettingsStore::global(cx)
                .read(cx)
                .state
                .get()
                .recent
                .clone()
        };
        for path in recent.iter().filter(|p| **p != *current) {
            push(
                shown_text(path),
                None,
                Target::Path(path.clone()),
                Source::Recent,
            );
        }
        for place in self
            .active_view()
            .read(cx)
            .places
            .iter()
            .filter(|_| mode != PaletteMode::Tabs)
        {
            push(
                place.path.display().to_string(),
                Some(sidebar::place_icon(place.kind)),
                Target::Path(place.path.clone()),
                Source::Place,
            );
        }
        candidates
    }

    fn show_palette_mode(
        &mut self,
        mode: PaletteMode,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.palette.open.is_some() {
            return;
        }
        let current = self.current_dir(cx);
        let candidates = self.palette_candidates(mode, &current, cx);
        let shell = Arc::clone(&self.services.shell);
        let settings = SettingsStore::global(cx).read(cx).settings.clone();
        let command_rows = self.palette_command_rows(&settings, cx);
        let palette = cx.new(|cx| {
            let mut palette = LocationPalette::new(
                current,
                candidates,
                command_rows,
                shell,
                mode == PaletteMode::Tabs,
                window,
                cx,
            );
            if mode == PaletteMode::Commands {
                palette.enter_commands(cx);
            }
            palette
        });
        let subscription = cx.subscribe_in(&palette, window, Self::on_palette_event);
        self.palette.open = Some((palette, subscription));
        cx.notify();
    }

    /// Close the palette at once (a choice was made).
    fn close_palette(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.palette.open = None;
        self.focus_active(window, cx);
        cx.notify();
    }

    /// Dismissed (Escape, clicking outside): the palette fades out.
    pub(super) fn dismiss_palette(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some((palette, _)) = self.palette.open.take() {
            crate::motion::Leaving::start(self, palette, |this| &mut this.palette.closing, cx);
        }
        self.close_palette(window, cx);
    }

    /// Opens `path` in the side of tab `tab_ix` that isn't `from_pane`, splitting the tab first
    /// when it isn't (the palette's Shift+Enter, a folder's "Open in split pane").
    pub(super) fn open_in_split(
        &mut self,
        tab_ix: usize,
        from_pane: usize,
        path: PathBuf,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let count = self.tabs[tab_ix].panes.len();
        if count >= super::grid::MAX_PANES {
            let next = (from_pane + 1) % count;
            let view = self.tabs[tab_ix].panes[next].view.clone();
            view.update(cx, |e, cx| e.navigate(path, NavKind::New, cx));
            self.activate_pane(tab_ix, next, window, cx);
        } else {
            self.split_from(tab_ix, from_pane, path, false, window, cx);
        }
    }

    fn on_palette_event(
        &mut self,
        _: &Entity<LocationPalette>,
        event: &PaletteEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let PaletteEvent::Chosen {
            target,
            split,
            source,
        } = event
        else {
            self.dismiss_palette(window, cx);
            return;
        };
        self.close_palette(window, cx);
        let path = match target {
            Target::Tab { index, pane } if !split => {
                self.activate_pane(*index, *pane, window, cx);
                return;
            }
            Target::Tab { index, pane } => {
                let Some(path) = self.tabs.get(*index).and_then(|tab| {
                    tab.panes
                        .get(*pane)
                        .and_then(|pane| pane.view.read(cx).display_path().map(Path::to_path_buf))
                }) else {
                    return;
                };
                path
            }
            Target::ClosedTab { index } => {
                self.reopen_closed_at(*index, window, cx);
                return;
            }
            Target::Path(path) => path.clone(),
            Target::WebPage(url) => {
                super::update_page::open_url(url, cx);
                return;
            }
            Target::Command(id) => {
                Self::run_command(id, window, cx);
                return;
            }
        };

        if *split {
            let tab_ix = self.active;
            let from_pane = self.tabs[tab_ix].active_pane;
            self.open_in_split(tab_ix, from_pane, path, window, cx);
        } else {
            let at = self.tabs.len();
            if *source == Source::Current {
                // "New tab here" (the row of an empty box) asks for a second tab on this folder.
                // The same path typed goes through the one-tab-per-folder check like any other.
                self.open_tab(path, at, true, window, cx);
            } else {
                self.open_folder_tab(path, at, true, window, cx);
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum PaletteMode {
    Folders,
    Commands,
    Tabs,
}
