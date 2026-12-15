//! The icons of the favorites bar and the Manage favorites tab, told apart at a glance:
//! a group is a stack of cards, a folder link is the file list's own amber folder, and a
//! file link is the file list's icon for its type. A program, shortcut or icon file uses
//! its own Windows icon once that has been read. Fixed groups keep their own icons
//! (Quick access, This PC).

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use arke_core::filetype::kind_for_extension;
use gpui::{AnyElement, InteractiveElement, IntoElement, ParentElement, Styled, StyledImage, div};

use crate::assets::Icon;
use crate::bookmarks::Bookmark;
use crate::components::MenuRow;
use crate::explorer::kind_icon;
use crate::theme;

/// What a row shows in its mark column: a line icon, or a drawn element (the file list's
/// layered folder/file art).
pub(crate) enum Mark {
    Icon(Icon),
    Element(AnyElement),
}

/// The mark of a favorite: a group's stack, a file's type page, a folder's amber folder.
pub(crate) fn node_mark(node: &Bookmark) -> Mark {
    if node.is_group() {
        return Mark::Icon(Icon::Stack);
    }
    if node.is_file() {
        let ext = node
            .path_buf()
            .extension()
            .map_or_default(|ext| ext.to_string_lossy().to_lowercase());
        return Mark::Element(kind_icon(kind_for_extension(&ext), theme::icon()));
    }
    Mark::Element(kind_icon(
        arke_core::filetype::FileKind::Folder,
        theme::icon(),
    ))
}

/// Whether `path` is a program, shortcut or icon file: its picture is the file itself.
pub(crate) fn wants_own_icon(path: &Path) -> bool {
    let Some(ext) = path.extension().and_then(|ext| ext.to_str()) else {
        return false;
    };
    let ext = ext.to_ascii_lowercase();
    matches!(ext.as_str(), "exe" | "lnk" | "ico")
}

/// `node` as an element wrapped in the debug selector tests find it by:
/// `bookmark-icon-group`, `bookmark-icon-folder` or `bookmark-icon-file`.
/// `image` replaces the type icon of a program, shortcut or icon file.
pub(crate) fn node_icon(node: &Bookmark, image: Option<&Arc<gpui::RenderImage>>) -> AnyElement {
    let selector = if node.is_group() {
        "bookmark-icon-group"
    } else if node.is_file() {
        "bookmark-icon-file"
    } else {
        "bookmark-icon-folder"
    };
    let child = if node.is_file()
        && wants_own_icon(&node.path_buf())
        && let Some(image) = image
    {
        file_image(image)
    } else {
        match node_mark(node) {
            Mark::Icon(icon) => icon_element(icon),
            Mark::Element(element) => element,
        }
    };
    div()
        .debug_selector(|| selector.to_owned())
        .flex_none()
        .child(child)
        .into_any_element()
}

/// Ask the media cache for the own icons of `paths` and return the ones already read,
/// keyed by [`arke_core::path::key`].
pub(crate) fn load_own_icons(
    media: &gpui::Entity<crate::media::MediaStore>,
    owner: gpui::EntityId,
    paths: &[PathBuf],
    px: u32,
    cx: &mut gpui::App,
) -> HashMap<String, Arc<gpui::RenderImage>> {
    if paths.is_empty() {
        return HashMap::new();
    }
    let keys: Vec<(String, crate::media::MediaKey)> = media.update(cx, |store, _| {
        paths
            .iter()
            .filter_map(|path| {
                if !store.media_allowed(path) {
                    return None;
                }
                Some((
                    arke_core::path::key(path),
                    crate::media::MediaKey::own_file_icon(path.clone(), px),
                ))
            })
            .collect()
    });
    let wanted: Vec<_> = keys.iter().map(|(_, key)| key.clone()).collect();
    if !wanted.is_empty() {
        media.update(cx, |store, cx| store.want(owner, wanted, cx));
    }
    let store = media.read(cx);
    keys.into_iter()
        .filter_map(|(key, media_key)| store.get(&media_key).map(|image| (key, image)))
        .collect()
}

/// Programs, shortcuts and icon files in `nodes`, including inside groups.
pub(crate) fn own_icon_paths(nodes: &[Bookmark]) -> Vec<PathBuf> {
    let mut out = Vec::new();
    collect_own(nodes, &mut out);
    out
}

fn collect_own(nodes: &[Bookmark], out: &mut Vec<PathBuf>) {
    for node in nodes {
        if node.is_file() && wants_own_icon(&node.path_buf()) {
            out.push(node.path_buf());
        }
        if !node.children.is_empty() {
            collect_own(&node.children, out);
        }
    }
}

fn file_image(image: &Arc<gpui::RenderImage>) -> AnyElement {
    gpui::img(Arc::clone(image))
        .size(theme::icon())
        .object_fit(gpui::ObjectFit::Contain)
        .into_any_element()
}

/// The mark of `node`, or its own Windows icon when `image` is ready.
pub(crate) fn node_mark_with(node: &Bookmark, image: Option<&Arc<gpui::RenderImage>>) -> Mark {
    if node.is_file()
        && wants_own_icon(&node.path_buf())
        && let Some(image) = image
    {
        return Mark::Element(file_image(image));
    }
    node_mark(node)
}

fn icon_element(icon: Icon) -> AnyElement {
    gpui::svg()
        .path(icon.path())
        .size(theme::icon())
        .flex_none()
        .text_color(theme::text_subtle())
        .into_any_element()
}

/// A menu row with `mark` in its mark column: `.icon_element` for the file list's art,
/// `.icon` for a line icon.
pub(crate) fn row_with_mark(row: MenuRow, mark: Mark) -> MenuRow {
    match mark {
        Mark::Icon(icon) => row.icon(icon),
        Mark::Element(element) => row.icon_element(element),
    }
}

/// The file list's folder mark.
pub(crate) fn folder_mark() -> Mark {
    Mark::Element(folder_mark_element())
}

/// The file list's folder art on its own.
pub(crate) fn folder_mark_element() -> AnyElement {
    kind_icon(arke_core::filetype::FileKind::Folder, theme::icon())
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;

    #[test]
    fn file_marks_follow_the_extension_like_the_recent_list() {
        for (path, kind) in [
            (r"C:\w\photo.JPG", arke_core::filetype::FileKind::Image),
            (r"C:\w\notes.txt", arke_core::filetype::FileKind::Text),
            (r"C:\w\README", arke_core::filetype::FileKind::Other),
        ] {
            let ext = Path::new(path)
                .extension()
                .map_or_default(|ext| ext.to_string_lossy().to_lowercase());
            assert_eq!(kind_for_extension(&ext), kind);
        }
    }

    #[test]
    fn groups_folders_and_files_have_their_own_marks() {
        let group = Bookmark::group("Work");
        let folder = Bookmark::leaf(r"C:\w\a", "", false);
        let file = Bookmark::leaf(r"C:\w\a.txt", "", true);
        assert!(matches!(node_mark(&group), Mark::Icon(Icon::Stack)));
        assert!(matches!(node_mark(&folder), Mark::Element(_)));
        assert!(matches!(node_mark(&file), Mark::Element(_)));
    }

    #[test]
    fn only_programs_and_shortcuts_use_their_own_icon() {
        assert!(wants_own_icon(Path::new(r"C:\app\tetra.EXE")));
        assert!(wants_own_icon(Path::new(r"C:\app\note.lnk")));
        assert!(wants_own_icon(Path::new(r"C:\app\icon.ico")));
        assert!(!wants_own_icon(Path::new(r"C:\app\notes.txt")));
        assert!(!wants_own_icon(Path::new(r"C:\app\folder")));
    }
}
