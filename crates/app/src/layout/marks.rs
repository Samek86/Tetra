//! Places the layout editor used to outline. The editor is gone, so nothing is noted and
//! [`on`] stays false. Call sites still mark the controls; that adds nothing.

use std::cell::RefCell;

use gpui::{ParentElement, Pixels, Styled};

use super::Item;

/// Something the editor needed to know the place of.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Mark {
    /// An arrangeable item where the window draws it.
    Item(Item),
    /// The sidebar's top row: a place of the navigation group.
    SidebarTop,
    /// The sidebar's places, under the headings too.
    SidebarPlaces,
    /// The active pane's bar: a place of the navigation group.
    PaneBar,
    /// The other panes' bars, in a split tab.
    OtherPaneBar,
    /// The second other pane's bar.
    OtherPaneBar2,
    /// The third other pane's bar.
    OtherPaneBar3,
}

thread_local! {
    /// Kept so [`on`] is a runtime check. Nothing sets it now.
    static MARKS: RefCell<Option<()>> = const { RefCell::new(None) };
}

/// Whether a layout editor is open. It no longer opens, so this is false.
pub(crate) fn on() -> bool {
    MARKS.with_borrow(Option::is_some)
}

/// How tall the layout editor's own pane bar was. Nothing draws that bar now.
pub(crate) fn bar_room() -> Pixels {
    Pixels::ZERO
}

/// `el` unchanged. The editor that read these places is gone.
pub(crate) fn mark<E: ParentElement + Styled>(el: E, _mark: Mark) -> E {
    el
}
