//! The icons of the favorites bar and the Manage favorites tab, told apart at a glance:
//! a group is a stack of cards, a folder link is the file list's own amber folder, and a
//! file link is the file list's icon for its type. Fixed groups keep their own icons
//! (Quick access, This PC).

use arke_core::filetype::kind_for_extension;
use gpui::{AnyElement, IntoElement, ParentElement, Styled, div};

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

/// `node` as an element wrapped in the debug selector tests find it by:
/// `bookmark-icon-group`, `bookmark-icon-folder` or `bookmark-icon-file`.
pub(crate) fn node_icon(node: &Bookmark) -> AnyElement {
    let (selector, mark) = if node.is_group() {
        ("bookmark-icon-group", node_mark(node))
    } else if node.is_file() {
        ("bookmark-icon-file", node_mark(node))
    } else {
        ("bookmark-icon-folder", node_mark(node))
    };
    div()
        .debug_selector(|| selector.to_owned())
        .flex_none()
        .child(match mark {
            Mark::Icon(icon) => icon_element(icon),
            Mark::Element(element) => element,
        })
        .into_any_element()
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
        assert!(file_mark(&file.path_buf()).is_element());
    }

    impl Mark {
        fn is_element(&self) -> bool {
            matches!(self, Self::Element(_))
        }
    }
}
