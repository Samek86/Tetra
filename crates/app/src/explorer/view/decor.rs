//! How an item looks, the same whatever view draws it.
//!
//! [`Explorer::decoration`] works one [`Decoration`] out from the item, the display settings and
//! what the view looked up for the items on screen ([`Marks`], once a frame): the name as shown,
//! the icon, the shortcut arrow and the default app's badge, the cloud state, whether the item is
//! dimmed as hidden or faded as cut, and the tooltip of a name cut off. A view places these parts
//! and decides none of them, so a mark can't be in one view and missing in another.
//!
//! One is made for every item drawn, in every frame: it only puts together what is known, and
//! reads and asks nothing.

use std::path::Path;
use std::sync::Arc;

use arke_core::Entry;
use arke_core::entry::CloudStatus;
use gpui::{
    AnyElement, App, Context, Div, Pixels, RenderImage, SharedString, Stateful, Window, div,
    prelude::*, px, svg,
};
use unicode_segmentation::UnicodeSegmentation as _;

use super::super::Explorer;
use super::super::cloud::States;
use super::super::details::{link_arrow, with_link_badge};
use super::super::ops::CutMarks;
use super::super::vcs::{States as VcsStates, VcsKind, VcsStatus};
use super::cells::{
    entry_icon, file_icon, folder_with_pictures, known_folder_icon, known_glyph, lists_shares,
    own_visual, with_app_badge,
};
use crate::assets::Icon;
use crate::media::{ItemPicture, MediaKey};
use crate::shell::KnownFolder;
use crate::theme;

/// How much shows of an item cut and not pasted yet, and of a hidden picture, like Explorer's.
const FADED: f32 = 0.5;

/// What a view looked up for the items it draws, once a frame, in the order it draws them.
#[derive(Default)]
pub(in crate::explorer) struct Marks {
    /// The folder is a server, and its items are its shares.
    pub(in crate::explorer) shares: bool,
    /// Their thumbnails and own icons, once loaded.
    pub(in crate::explorer) images: Vec<Option<ItemPicture>>,
    /// The icons of the apps that open them ([`Explorer::badges_for`]); none where the icons are
    /// too small to carry one.
    pub(in crate::explorer) apps: Vec<Option<Arc<RenderImage>>>,
    /// What the symbolic links to files among them lead to ([`Explorer::link_targets`]).
    pub(in crate::explorer) targets: Vec<Option<Entry>>,
    /// Which of them are shortcuts showing their target's thumbnail instead of their icon
    /// (#1660): those get the shortcut arrow drawn over it, as a link does. A shortcut
    /// showing its own icon needs none: the icon already has one.
    pub(in crate::explorer) arrows: Vec<bool>,
    /// Which of them are known folders ([`Explorer::known_folders`]).
    pub(in crate::explorer) known: Vec<Option<KnownFolder>>,
    /// Which of them are cut and not pasted yet.
    pub(in crate::explorer) cut: Vec<bool>,
    /// Which names the view cuts off. Only measured where the columns have a width of their own
    /// (the column view and the List view): Details' Name column is the user's to widen, and a
    /// tile shows two lines of the name.
    pub(in crate::explorer) cut_off: Vec<bool>,
    pub(in crate::explorer) cloud: CloudMarks,
    /// Their Git/SVN states (`explorer/vcs.rs`); empty outside a working copy.
    pub(in crate::explorer) vcs: VcsStates,
    /// Which of them need a password to be taken out of their archive (empty outside of one).
    pub(in crate::explorer) locked: Vec<bool>,
}

/// Where the items' cloud states come from.
#[derive(Default)]
pub(in crate::explorer) enum CloudMarks {
    /// Nowhere: the column view's parent column, whose folder isn't scanned and whose names have
    /// no room for a badge.
    #[default]
    Unread,
    /// The folder shown: whether it is in a sync root, and what its scan found.
    Listed(bool, States),
    /// The same, for search hits. Only those right in the folder shown were scanned: one from
    /// another folder shows what its attributes alone tell, that it is online-only, and not a
    /// check it may not deserve.
    Found(bool, States),
}

impl CloudMarks {
    fn of(&self, entry: &Entry) -> Option<CloudStatus> {
        let (scanned, states) = match self {
            Self::Unread => return None,
            Self::Listed(in_cloud, states) => (*in_cloud, states),
            Self::Found(in_cloud, states) => (*in_cloud && !is_nested(entry), states),
        };
        entry.cloud_status(scanned, states.get(&entry.name).copied())
    }
}

/// Whether `entry` is named by its path: it is in a folder below the one listed or searched.
fn is_nested(entry: &Entry) -> bool {
    arke_core::tree::parent(&entry.name).is_some()
}

/// The icon an item is drawn with.
enum ItemIcon {
    /// A server's share.
    Share,
    /// A folder with the first pictures it holds (#324).
    Pictures(Arc<RenderImage>),
    /// One of the user's own folders (Desktop, Downloads...), with Arke's icon for it (#915).
    Known(KnownFolder),
    /// A thumbnail, the icon Windows has for its type, or the one the user gave the folder.
    Own(Arc<RenderImage>),
    /// The icon in the file itself, a program's or a shortcut's, drawn as big as a thumbnail
    /// (#2315).
    OwnIcon(Arc<RenderImage>),
    /// Arke's icon for the type of what a symbolic link leads to (#1854).
    Target(Entry),
    /// Arke's icon for its type.
    Type,
}

/// How one item looks (see the module docs).
#[expect(
    clippy::struct_excessive_bools,
    reason = "independent marks of one item, not a state machine"
)]
pub(in crate::explorer) struct Decoration {
    /// The item, for the marks noted in tests.
    #[cfg(test)]
    item: Arc<str>,
    name: SharedString,
    icon: ItemIcon,
    /// A symlink or junction, or a shortcut showing its target's thumbnail: gets Explorer's
    /// shortcut arrow.
    link: bool,
    app: Option<Arc<RenderImage>>,
    cloud: Option<CloudStatus>,
    vcs: Option<(VcsKind, VcsStatus)>,
    locked: bool,
    hidden: bool,
    cut: bool,
    tip: Option<SharedString>,
}

impl Explorer {
    /// What the items `items` of the folder shown (indexes into `entries`, named `names`) are
    /// decorated by; `images` are their pictures, and their icons are drawn `icon` wide.
    pub(super) fn marks(
        &mut self,
        entries: &[Entry],
        names: &[Arc<str>],
        items: impl Iterator<Item = usize> + Clone,
        images: Vec<Option<ItemPicture>>,
        arrows: Vec<bool>,
        icon: Pixels,
        cx: &mut Context<Self>,
    ) -> Marks {
        let apps = self.badges_for(entries, items.clone(), &images, icon, cx);
        let here = self.current_path();
        Marks {
            shares: lists_shares(here),
            images,
            apps,
            targets: self.link_targets(here, entries, items.clone(), cx),
            arrows,
            known: self.known_folders(here, entries, items, cx),
            cut: self.cut_flags(names, cx),
            cut_off: Vec::new(),
            cloud: CloudMarks::Listed(
                here.is_some_and(|p| self.in_cloud(p)),
                self.cloud.snapshot(),
            ),
            vcs: self.vcs.snapshot(),
            locked: self.locked_flags(names),
        }
    }

    /// How many state badges `entry` of the folder shown has after its name (the cloud or lock
    /// badge, and the version-control one), `in_cloud` when the folder is in a sync root.
    pub(super) fn states_of(&self, entry: &Entry, in_cloud: bool) -> usize {
        // In a sync root every item has a cloud state; outside one only a placeholder does
        // (`Entry::cloud_status`), and a locked archive item has the lock instead.
        let clouded = in_cloud || entry.is_cloud_placeholder() || self.is_locked(&entry.name);
        let vcs = self.vcs.snapshot();
        usize::from(clouded) + usize::from(!vcs.is_empty() && vcs.contains_key(&entry.name))
    }

    /// What [`Self::states_of`] (and the compare label) an item comes from, besides the listing
    /// and whether the folder is in a sync root: another value once an item may have more of
    /// them, or fewer. The state maps are replaced whole when read again, so their identity is
    /// the stamp.
    pub(super) fn states_stamp(&self, in_cloud: bool) -> (usize, u64, usize, bool) {
        (
            Arc::as_ptr(&self.vcs.snapshot()) as usize,
            self.facts_revision(),
            self.compare
                .as_ref()
                .map_or(0, |compare| Arc::as_ptr(compare) as usize),
            in_cloud,
        )
    }

    /// What the search hits `hits`, named by their path below `root`, are decorated by.
    pub(super) fn hit_marks(
        &mut self,
        root: &Path,
        hits: &[Entry],
        cx: &mut Context<Self>,
    ) -> Marks {
        // "Search in this folder" looks in another folder than the one shown, and a search of the
        // whole PC has no root: no hit of theirs was scanned.
        let here = self.current_path() == Some(root);
        if here && self.in_cloud(root) {
            let listed: Vec<Entry> = hits.iter().filter(|e| !is_nested(e)).cloned().collect();
            self.cloud_rows_shown(&listed, 0..listed.len(), cx);
        }
        Marks {
            images: self.hit_icons(root, hits, cx),
            targets: self.link_targets(Some(root), hits, 0..hits.len(), cx),
            known: self.known_folders(Some(root), hits, 0..hits.len(), cx),
            cut: self.hits_cut(root, hits, cx),
            cloud: CloudMarks::Found(here && self.in_cloud(root), self.cloud.snapshot()),
            // The icons are too small for an app's badge, as in the other rows.
            ..Marks::default()
        }
    }

    /// The icons of their own that search hits show once loaded (a program's, the one the user
    /// gave a folder, Windows' for a type), as the rows of their folders do.
    fn hit_icons(
        &mut self,
        root: &Path,
        hits: &[Entry],
        cx: &mut Context<Self>,
    ) -> Vec<Option<ItemPicture>> {
        let icon_px =
            crate::media::icon_source_px(f32::from(theme::icon()), self.measured.ui_scale);
        // Hits of a search of the whole PC (no root) are on any drive, the others on one.
        let allowed = (!root.as_os_str().is_empty()).then(|| self.media_ok(root, cx));
        let keys: Vec<Option<MediaKey>> = hits
            .iter()
            .map(|hit| {
                let path = root.join(&*hit.name);
                // The index may be behind on which files are only in the cloud, and reading one
                // for its icon would download it: there only the folder shown is sure.
                let sure = !is_nested(hit) || !self.in_cloud(&path);
                let read = sure && allowed.unwrap_or_else(|| self.media_ok(&path, cx));
                let key = if read {
                    self.media
                        .update(cx, |media, cx| media.shown_key(path, hit, None, cx))
                } else {
                    MediaKey::unread(root, hit, false)
                };
                key.map(|key| key.with_icon_px(icon_px))
            })
            .collect();
        let wanted: Vec<MediaKey> = keys.iter().flatten().cloned().collect();
        let view = cx.entity_id();
        self.media.update(cx, |m, cx| m.want(view, wanted, cx));
        let media = self.media.read(cx);
        keys.iter()
            .map(|key| key.as_ref().and_then(|key| media.picture(key)))
            .collect()
    }

    /// Which of the search hits are cut and not pasted yet: each is asked with its own folder,
    /// which the cut items are marked with. Nothing is, usually, and then none is asked.
    fn hits_cut(&self, root: &Path, hits: &[Entry], cx: &App) -> Vec<bool> {
        if !cx.has_global::<CutMarks>() {
            return Vec::new();
        }
        hits.iter()
            .map(|hit| {
                let name: Arc<str> = Arc::from(arke_core::tree::leaf(&hit.name));
                root.join(&*hit.name)
                    .parent()
                    .is_some_and(|dir| self.cut_flags_in(dir, &[name], cx) == [true])
            })
            .collect()
    }

    /// How `entry`, the `k`th item `marks` are of, looks.
    pub(in crate::explorer) fn decoration(
        &self,
        k: usize,
        entry: &Entry,
        marks: &Marks,
    ) -> Decoration {
        let image = marks.images.get(k).cloned().flatten();
        let icon = match (image, marks.known.get(k).copied().flatten()) {
            _ if marks.shares => ItemIcon::Share,
            // A plain folder only gets an image for its pictures: a custom icon makes it another
            // kind of folder, and a known folder shows its own icon.
            (Some(pictures), None) if MediaKey::shows_pictures(entry) => {
                ItemIcon::Pictures(pictures.image)
            }
            (Some(own), _) if own.own_icon => ItemIcon::OwnIcon(own.image),
            (Some(own), _) => ItemIcon::Own(own.image),
            (None, Some(kind)) if known_glyph(kind).is_some() => ItemIcon::Known(kind),
            (None, _) => marks
                .targets
                .get(k)
                .cloned()
                .flatten()
                .map_or(ItemIcon::Type, ItemIcon::Target),
        };
        let cut_off = marks.cut_off.get(k).copied().unwrap_or(false);
        Decoration {
            #[cfg(test)]
            item: Arc::clone(&entry.name),
            name: self.shown_name_of(entry),
            icon,
            link: entry.is_link() || marks.arrows.get(k).copied().unwrap_or(false),
            app: marks.apps.get(k).cloned().flatten(),
            cloud: marks.cloud.of(entry),
            vcs: marks.vcs.get(&entry.name).copied(),
            locked: marks.locked.get(k).copied().unwrap_or(false),
            hidden: entry.dimmed(),
            cut: marks.cut.get(k).copied().unwrap_or(false),
            tip: cut_off.then(|| whole_name(entry)),
        }
    }
}

/// The name a cut-off one's tooltip tells: the file's, extension included.
fn whole_name(entry: &Entry) -> SharedString {
    SharedString::from(&*entry.name)
}

impl Decoration {
    #[cfg(test)]
    fn drew(&self, mark: impl Into<String>) {
        drawn::mark(&self.item, mark);
    }

    /// With a tooltip if `cut_off` says the view cuts off the name shown, for a view that measures
    /// it here rather than in [`Marks::cut_off`].
    pub(in crate::explorer) fn tipped(
        mut self,
        entry: &Entry,
        cut_off: impl FnOnce(&str) -> bool,
    ) -> Self {
        if cut_off(&self.name) {
            self.tip = Some(whole_name(entry));
        }
        self
    }

    /// The name as shown: a folder's localized one (#370), without the extension while they are
    /// hidden, and never a shortcut's (#889).
    pub(in crate::explorer) fn name(&self) -> SharedString {
        #[cfg(test)]
        self.drew(format!("name: {}", self.name));
        self.name.clone()
    }

    /// The whole name, for the tooltip of one the view cuts off.
    pub(in crate::explorer) fn tip(&self) -> Option<SharedString> {
        #[cfg(test)]
        if self.tip.is_some() {
            self.drew("tooltip");
        }
        self.tip.clone()
    }

    /// `el`, the item's row or tile, in a hidden item's color if it is one, and translucent while
    /// it is cut.
    pub(in crate::explorer) fn dress<E: Styled>(&self, el: E) -> E {
        #[cfg(test)]
        {
            if self.hidden {
                self.drew("dimmed");
            }
            if self.cut {
                self.drew("cut");
            }
        }
        let el = el.text_color(if self.hidden {
            theme::text_subtle()
        } else {
            theme::text()
        });
        if self.cut { el.opacity(FADED) } else { el }
    }

    /// `picture`, which fills the item's tile on the photo wall, faded for a hidden item: the name
    /// only shows under the pointer there, so its color says nothing. One that is cut too is faded
    /// with its whole tile already.
    pub(super) fn fade_hidden<E: Styled>(&self, picture: E) -> E {
        if !self.hidden || self.cut {
            return picture;
        }
        #[cfg(test)]
        self.drew("faded picture");
        picture.opacity(FADED)
    }

    /// A link's shortcut arrow over a picture that fills its tile, as big as on an icon `icon`
    /// wide.
    pub(super) fn arrow_on_picture(&self, icon: Pixels) -> Option<Div> {
        self.link.then(|| {
            #[cfg(test)]
            self.drew("link arrow");
            div()
                .absolute()
                .left(theme::s_6())
                .bottom(theme::s_6())
                .child(link_arrow(icon))
        })
    }

    /// Whether it shows the icon in the file itself ([`ItemIcon::OwnIcon`]).
    pub(super) const fn shows_own_icon(&self) -> bool {
        matches!(self.icon, ItemIcon::OwnIcon(_))
    }

    /// The file's own icon where it is big enough to fill a tile as a picture does: not one
    /// Windows has only small.
    pub(super) fn filling_icon(&self) -> Option<&Arc<RenderImage>> {
        match &self.icon {
            ItemIcon::OwnIcon(image) if !crate::media::is_small_art(image) => {
                // The wall draws it as a picture, not through `visual`.
                #[cfg(test)]
                self.drew("icon: own");
                Some(image)
            }
            _ => None,
        }
    }

    /// The item's own picture, if that is what it shows ([`ItemIcon::Own`]).
    pub(super) fn picture(&self) -> Option<&Arc<RenderImage>> {
        if let ItemIcon::Own(image) = &self.icon {
            Some(image)
        } else {
            None
        }
    }

    /// The item's icon, `icon` wide, or its thumbnail, `image` wide, on a display scaled by
    /// `scale`: with the shortcut arrow of a symlink or junction, and the icon of the app that
    /// opens it on one of Arke's own type icons (#280).
    pub(in crate::explorer) fn visual(
        &self,
        entry: &Entry,
        image: Pixels,
        icon: Pixels,
        scale: f32,
    ) -> AnyElement {
        #[cfg(test)]
        self.drew_icon(icon);
        // How wide it is drawn, for the arrow in its corner.
        let side = match &self.icon {
            ItemIcon::OwnIcon(_) => image,
            _ => icon,
        };
        let visual = match &self.icon {
            ItemIcon::Share => crate::assets::tinted(Icon::NetDrive, icon, theme::text_muted()),
            ItemIcon::Pictures(pictures) => folder_with_pictures(Arc::clone(pictures), icon),
            ItemIcon::Known(kind) => known_visual(entry, *kind, icon),
            ItemIcon::Own(own) => own_visual(Arc::clone(own), image, icon, scale),
            ItemIcon::OwnIcon(own) => file_icon(Arc::clone(own), image),
            ItemIcon::Target(target) => entry_icon(target, icon),
            ItemIcon::Type => entry_icon(entry, icon),
        };
        let visual = if self.link {
            with_link_badge(visual, side)
        } else {
            visual
        };
        with_app_badge(visual, self.app.clone(), icon)
    }

    #[cfg(test)]
    fn drew_icon(&self, icon: Pixels) {
        match &self.icon {
            ItemIcon::Share => self.drew("icon: share"),
            ItemIcon::Pictures(_) => self.drew("icon: pictures"),
            ItemIcon::Known(kind) => self.drew(format!("icon: {kind:?}")),
            ItemIcon::Own(_) | ItemIcon::OwnIcon(_) => self.drew("icon: own"),
            ItemIcon::Target(target) => self.drew(format!("icon: as {}", target.name)),
            ItemIcon::Type => self.drew("icon: type"),
        }
        if self.link {
            self.drew("link arrow");
        }
        if self.app.is_some() && super::cells::app_badge_side(icon).is_some() {
            self.drew("app badge");
        }
    }

    /// The cloud state after the name, like Explorer: a cloud for online-only; inside sync roots a
    /// check for local files, a filled one for "Always keep on this device", arrows while syncing
    /// and a warning for files that aren't synced. In an archive, which is in no cloud, a lock for
    /// what needs the password. Hover names the state.
    pub(super) fn state_badge(&self, ix: usize) -> Option<Stateful<Div>> {
        use CloudStatus as S;
        let (icon, color, tip) = if self.locked {
            #[cfg(test)]
            self.drew("locked");
            (Icon::Lock, theme::text_subtle(), t!("archive.locked"))
        } else {
            let status = self.cloud?;
            #[cfg(test)]
            self.drew(format!("cloud: {status:?}"));
            match status {
                S::OnlineOnly => (Icon::Cloud, theme::text_subtle(), t!("cloud.online_only")),
                S::Local => (Icon::CloudLocal, theme::synced(), t!("cloud.local")),
                S::Pinned => (Icon::CloudPinned, theme::synced(), t!("cloud.pinned")),
                S::Syncing => (Icon::CloudSyncing, theme::syncing(), t!("cloud.syncing")),
                S::NotSynced => (Icon::CloudError, theme::danger(), t!("cloud.not_synced")),
            }
        };
        Some(
            div()
                .id(("state-badge", ix))
                .flex_none()
                .tooltip(crate::workspace::tooltip(tip.into_owned()))
                .child(
                    svg()
                        .path(icon.path())
                        .size(theme::icon())
                        .text_color(color),
                ),
        )
    }

    /// The Git/SVN state after the name: a green check when clean, an amber pencil when
    /// modified (red and "!" read as an error, so they stay with missing and conflict), a
    /// blue plus when added, a gray question mark when untracked. Hover names the system
    /// and the state. The glyph carries the meaning with the color, never the color alone.
    pub(super) fn vcs_badge(&self, ix: usize) -> Option<Stateful<Div>> {
        use VcsStatus as S;
        let (kind, status) = self.vcs?;
        #[cfg(test)]
        self.drew(format!("vcs: {kind:?} {status:?}"));
        let (glyph, color, tip): (AnyElement, _, _) = match status {
            S::Clean => ("✓".into_any_element(), theme::synced(), t!("vcs.clean")),
            S::Modified => (
                svg()
                    .path(Icon::Rename.path())
                    .size(theme::s_12())
                    .text_color(theme::on_vcs_modified())
                    .into_any_element(),
                theme::vcs_modified(),
                t!("vcs.modified"),
            ),
            S::Added => ("+".into_any_element(), theme::uac_blue(), t!("vcs.added")),
            S::Untracked => (
                "?".into_any_element(),
                theme::text_muted(),
                t!("vcs.untracked"),
            ),
            S::Missing => (
                "!".into_any_element(),
                theme::diff_changed(),
                t!("vcs.missing"),
            ),
            S::Conflict => ("×".into_any_element(), theme::danger(), t!("vcs.conflict")),
        };
        let system = match kind {
            VcsKind::Git => "Git",
            VcsKind::Svn => "SVN",
        };
        Some(
            div()
                .id(("vcs-badge", ix))
                .flex_none()
                .size(theme::s_16())
                .flex()
                .items_center()
                .justify_center()
                .rounded(theme::R_FULL)
                .bg(color)
                .text_color(theme::on_signal())
                .text_size(theme::fs_11())
                .font_weight(gpui::FontWeight::BOLD)
                .tooltip(crate::workspace::tooltip(format!("{system}: {tip}")))
                .child(glyph),
        )
    }

    /// [`Self::state_badge`] for a tile, where a picture may lie under it: on a small round
    /// surface of its own, as the play mark is, so it reads on any photo.
    pub(super) fn state_on_tile(&self, ix: usize) -> Option<Stateful<Div>> {
        Some(
            self.state_badge(ix)?
                .size(theme::s_20())
                .flex()
                .items_center()
                .justify_center()
                .rounded(theme::R_FULL)
                .bg(theme::overlay())
                .shadow(theme::elev_tooltip()),
        )
    }
}

/// A known folder's icon (#915); the plain folder's for one without an icon of its own.
fn known_visual(entry: &Entry, kind: KnownFolder, icon: Pixels) -> AnyElement {
    known_folder_icon(kind, icon).map_or_else(
        || entry_icon(entry, icon),
        |known| {
            let name = Arc::clone(&entry.name);
            known
                .debug_selector(move || format!("known-icon:{name}:{kind:?}"))
                .into_any_element()
        },
    )
}

/// A tile name that can break between letters. The line breaker only splits at a break point, so a
/// hyphenated name (`annie-spratt-….jpg`) used to leave the first line empty and ellipsize the
/// second. A zero-width space between graphemes gives it a place to break, the same way a preview
/// path does after a backslash. A joining script is returned unchanged: a break between its
/// letters would pull them apart.
pub(super) fn wrappable_tile_name(name: &str) -> SharedString {
    if name.chars().any(is_joining_script) {
        return SharedString::from(name);
    }
    let mut out = String::with_capacity(name.len().saturating_mul(2));
    let mut graphemes = name.graphemes(true).peekable();
    while let Some(grapheme) = graphemes.next() {
        out.push_str(grapheme);
        if graphemes.peek().is_some() {
            out.push('\u{200b}');
        }
    }
    SharedString::from(out)
}

/// Whether `shown`, drawn at the tile name's size, is wider than two lines of `room` (with a
/// little slack, so the ellipsis on the second line counts as cut off). Callers pass the
/// wrappable name they draw: its zero-width spaces measure nothing, and the shaped line is
/// then the one the label's layout reuses.
pub(super) fn tile_name_cut(window: &Window, shown: &str, room: Pixels) -> bool {
    super::super::details::text_width(window, shown, theme::fs_12(), gpui::FontWeight::NORMAL)
        > room * 2. - px(6.)
}

/// Letters that join their neighbours. A zero-width space between them breaks the joining.
fn is_joining_script(c: char) -> bool {
    matches!(
        c,
        '\u{0600}'..='\u{06FF}' // Arabic
            | '\u{0750}'..='\u{077F}' // Arabic Supplement
            | '\u{08A0}'..='\u{08FF}' // Arabic Extended-A
            | '\u{0870}'..='\u{089F}' // Arabic Extended-B
            | '\u{10EC0}'..='\u{10EFF}' // Arabic Extended-C
            | '\u{FB50}'..='\u{FDFF}' // Arabic Presentation Forms-A
            | '\u{FE70}'..='\u{FEFF}' // Arabic Presentation Forms-B
            | '\u{0700}'..='\u{074F}' // Syriac
            | '\u{0860}'..='\u{086F}' // Syriac Supplement
            | '\u{0780}'..='\u{07BF}' // Thaana
            | '\u{07C0}'..='\u{07FF}' // NKo
            | '\u{0840}'..='\u{085F}' // Mandaic
            | '\u{1800}'..='\u{18AF}' // Mongolian
            | '\u{11660}'..='\u{1167F}' // Mongolian Supplement
            | '\u{10AC0}'..='\u{10AFF}' // Manichaean
            | '\u{10B80}'..='\u{10BAF}' // Psalter Pahlavi
            | '\u{10D00}'..='\u{10D3F}' // Hanifi Rohingya
            | '\u{10F30}'..='\u{10F6F}' // Sogdian
            | '\u{10F70}'..='\u{10FAF}' // Old Uyghur
            | '\u{10FB0}'..='\u{10FDF}' // Chorasmian
            | '\u{1E900}'..='\u{1E95F}' // Adlam
    )
}

/// Tests: the marks the views drew of each item, noted where each is drawn, so a view that leaves
/// one out is told from one that draws it (the window has no text or opacity to read back).
#[cfg(test)]
pub(crate) mod drawn {
    use std::cell::RefCell;
    use std::collections::{BTreeMap, BTreeSet};

    /// The marks drawn, by the item's file name.
    pub(crate) type Drawn = BTreeMap<String, BTreeSet<String>>;

    thread_local! {
        static DRAWN: RefCell<Drawn> = RefCell::default();
    }

    /// `mark` was drawn of the item named `name` (a nested row's path stands for its file).
    pub(in crate::explorer) fn mark(name: &str, mark: impl Into<String>) {
        let item = arke_core::tree::leaf(name).to_owned();
        DRAWN.with_borrow_mut(|drawn| drawn.entry(item).or_default().insert(mark.into()));
    }

    /// What was drawn since it was last taken.
    pub(crate) fn take() -> Drawn {
        DRAWN.take()
    }
}

#[cfg(test)]
mod tile_name_tests {
    use super::wrappable_tile_name;
    use unicode_segmentation::UnicodeSegmentation as _;

    /// What [`wrappable_tile_name`] should build: a zero-width space between graphemes, none after
    /// the last.
    fn broken(name: &str) -> String {
        name.graphemes(true).collect::<Vec<_>>().join("\u{200b}")
    }

    #[test]
    fn wrappable_tile_name_breaks_a_hyphenated_name_between_graphemes() {
        let name = "annie-spratt-yl3weKNBRTc-unsplash.jpg";
        let wrapped = wrappable_tile_name(name).to_string();
        assert_eq!(wrapped, broken(name));
        assert!(wrapped.contains("-\u{200b}"));
        assert!(!wrapped.ends_with('\u{200b}'));
        assert_eq!(
            wrapped.chars().filter(|c| *c == '\u{200b}').count(),
            name.chars().count() - 1
        );
    }

    #[test]
    fn wrappable_tile_name_leaves_a_joining_script_unchanged() {
        let names = [
            "تقرير-الصور.jpg",
            "report-تقرير.pdf",
            "\u{0710}syriac-name",
            "\u{0780}thaana-name",
            "\u{07C0}nko-name",
            "\u{1820}mongolian-name",
        ];
        for name in names {
            let wrapped = wrappable_tile_name(name).to_string();
            assert_eq!(wrapped, name, "{name}");
            assert!(!wrapped.contains('\u{200b}'));
        }
    }

    #[test]
    fn wrappable_tile_name_does_not_split_grapheme_clusters() {
        // A letter plus its accent, a family emoji (one grapheme of several scalars joined by
        // ZWJ), and a thumbs-up with a skin tone.
        let name = "na\u{0308}me-\u{1F468}\u{200D}\u{1F469}\u{200D}\u{1F467}\u{200D}\u{1F466}-\u{1F44D}\u{1F3FB}.jpg";
        let wrapped = wrappable_tile_name(name).to_string();
        assert_eq!(wrapped, broken(name));
        assert!(wrapped.contains("a\u{0308}"));
        assert!(!wrapped.contains("a\u{200b}\u{0308}"));
        assert!(wrapped.contains("\u{1F468}\u{200D}\u{1F469}\u{200D}\u{1F467}\u{200D}\u{1F466}"));
        assert!(!wrapped.contains("\u{200d}\u{200b}") && !wrapped.contains("\u{200b}\u{200d}"));
        assert!(wrapped.contains("\u{1F44D}\u{1F3FB}"));
        assert!(!wrapped.contains("\u{1F44D}\u{200b}"));
        assert_eq!(wrappable_tile_name("a").to_string(), "a");
        assert_eq!(wrappable_tile_name("").to_string(), "");
    }
}
