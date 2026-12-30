//! The collapsed sidebar (#91, #122): a narrow column of icons, toggled with Ctrl+B or the button at
//! its top. Home, the quick access folders, the pinned folders, the Recycle Bin and the Shelf, the
//! drives (as their letters), the network places (with the start of their names), the vertical tabs
//! and Settings stay one click away, with their names on hover.
//!
//! Resting the pointer on the column opens the full sidebar over the content until the pointer
//! leaves it, like a browser's collapsed vertical tabs, when that is on (right click the column, or
//! Settings). For who opens it by accident on the way to a button, Settings can keep it to the
//! window's left edge, beside the buttons (#1154, `Settings::peek_at`). Clicking the Shelf opens it
//! the same way, since its items need the full width.
//!

use std::path::PathBuf;
use std::time::Duration;

use gpui::{
    AnyElement, App, ClickEvent, Context, DispatchPhase, ElementId, MouseButton, MouseDownEvent,
    MouseExitEvent, MouseMoveEvent, Window, canvas, deferred, div, prelude::*, px, svg,
};

use super::sidebar::{Sidebar, SidebarAction, display_name, place_icon};
use super::{ToggleSidebar, TooltipBelowExt as _, Workspace};
use crate::layout::marks::{self, Mark};

/// The full sidebar opened over the collapsed one: whether it is open, the hover changes that
/// open and close it after a rest, and the copy fading out once it closed. Only this module reads
/// or changes it; the rest of the window asks [`Peek::is_open`].
#[derive(Default)]
pub(super) struct Peek {
    /// The collapsed sidebar is open over the content (pointer resting on it, or the Shelf
    /// clicked in it).
    open: bool,
    /// Bumped by every hover change, so a pending open or close that is no longer wanted drops.
    hover: u64,
    /// A close is pending (the pointer left the open sidebar).
    closing: bool,
    /// Opened for a favorite's rename box from the keyboard (Home's menu): the pointer doesn't
    /// close it, the rename's end does (#795).
    held: bool,
    /// The open-over-the-content sidebar just closed and fades out (serial, for the animation id).
    ghost: Option<u64>,
    ghost_task: Option<gpui::Task<()>>,
}

impl Peek {
    /// The full sidebar is open over the collapsed one.
    pub(super) const fn is_open(&self) -> bool {
        self.open
    }

    /// A hover change: a pending open or close from before it drops. Returns the change's
    /// ticket, which a pending open or close checks with [`Self::is_current`].
    const fn bump(&mut self) -> u64 {
        self.hover += 1;
        self.hover
    }

    /// No hover change came after the one that gave `ticket`.
    const fn is_current(&self, ticket: u64) -> bool {
        self.hover == ticket
    }
}

use crate::a11y::A11yExt as _;
use crate::assets::Icon;
use crate::explorer::drop_policy::{Role, Target as DropTarget};
use crate::explorer::enter::into_zip;
use crate::explorer::{DropPlace, Explorer, TakesDrops as _, path_icon};
use crate::settings::{PeekAt, SettingsStore, SidebarSection};
use crate::shell::PlaceKind;
use crate::theme;

/// Side of a rail button.
const BUTTON: f32 = 36.;

/// Height of `n` buttons stacked with their gaps.
fn buttons_h(n: f32) -> gpui::Pixels {
    px(BUTTON) * n + theme::s_2() * (n - 1.).max(0.)
}
/// How long the pointer must rest, still, on the column before the full sidebar opens over the
/// content. Moving restarts it and a click cancels it: someone heading for a drive or a tab gets
/// there and clicks without the sidebar opening under the pointer. A quarter of a second: half a
/// second felt like waiting for it (#511, #520).
pub(super) const PEEK_OPEN: Duration = Duration::from_millis(250);
/// The strip along the window's left edge where resting opens the sidebar when only the edge
/// should (#1154, `PeekAt::Edge`), at 100%: narrower than the margin left of the column's buttons (8 px), so it never takes a pointer
/// heading for one of them. Maximized, the screen's edge stops the pointer in it.
const PEEK_EDGE: f32 = 6.;
/// How long the pointer can be outside the open sidebar before it closes (a slip past its edge
/// doesn't close it).
pub(super) const PEEK_CLOSE: Duration = Duration::from_millis(200);

/// One square button of the rail: an icon, its name on hover.
fn rail_button(
    id: impl Into<ElementId>,
    icon: AnyElement,
    label: &str,
    selected: bool,
) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .debug_selector({
            let label = label.to_owned();
            move || format!("rail {label}")
        })
        .a11y_button(label.to_owned())
        .aria_selected(selected)
        .relative()
        .w(px(BUTTON))
        // Taller for an icon with letters under it, in a larger interface or with larger text.
        .min_h(px(BUTTON))
        .py(theme::s_2())
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .rounded(theme::r_8())
        .cursor_pointer()
        .when(selected, |d| d.bg(theme::selection()))
        .when(!selected, |d| d.hover(|s| s.bg(theme::wash())))
        .child(icon)
        .tooltip(crate::workspace::tooltip(label.to_owned()))
}

fn icon(icon: Icon, selected: bool) -> AnyElement {
    svg()
        .path(icon.path())
        .size(theme::icon())
        .flex_none()
        .text_color(if selected {
            theme::text()
        } else {
            theme::text_muted()
        })
        .into_any_element()
}

/// A thin line between groups of buttons.
fn divider() -> AnyElement {
    div()
        .flex_none()
        .w(crate::theme::scaled_px(24.))
        .h(px(1.))
        .my(theme::s_4())
        .bg(theme::line())
        .into_any_element()
}

impl Workspace {
    /// Ctrl+B or the sidebar button: the setting is kept, so the next window starts the same way.
    pub(super) fn toggle_sidebar(
        &mut self,
        _: &ToggleSidebar,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let collapsing = !theme::sidebar_collapsed();
        self.collapse_sidebar(collapsing, true, window, cx);
    }

    /// Collapses the sidebar to its column of icons or expands it (`collapse`), keeping the
    /// setting. `slide`: expanding, the full sidebar slides out of the column, as for Ctrl+B; a
    /// drag of its edge (#772) has it follow the pointer instead.
    pub(super) fn collapse_sidebar(
        &mut self,
        collapse: bool,
        slide: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let peeking = self.sidebar.update(cx, |s, _| {
            s.peek.held = false;
            std::mem::take(&mut s.peek.open)
        });
        // The keyboard in the sidebar would go with it: it moves to the folder (#795).
        let had_keys = collapse && self.sidebar.read(cx).focus.contains_focused(window, cx);
        SettingsStore::global(cx).update(cx, |s, cx| {
            s.update(|st| st.sidebar_collapsed = collapse, cx);
        });
        if slide {
            self.slide_sidebar(collapse, peeking, cx);
        } else {
            // Now rather than when the settings are next applied: a drag's next move reads it.
            theme::set_sidebar_collapsed(collapse);
            cx.notify();
        }
        if had_keys {
            self.focus_active(window, cx);
        }
    }

    /// Opens the full sidebar over the collapsed one for a favorite's rename box, which is drawn
    /// there: Rename in Home's menu works with the sidebar collapsed too (#795). It stays open
    /// until [`Self::end_rename_peek`].
    pub(super) fn rename_peek(&mut self, cx: &mut Context<Self>) {
        self.sidebar.update(cx, |s, _| {
            s.peek.bump();
            s.peek.open = true;
            s.peek.held = true;
        });
        cx.notify();
    }

    /// The rename ended: the full sidebar opened for it goes back into the column.
    pub(super) fn end_rename_peek(&mut self, cx: &mut Context<Self>) {
        let held = self
            .sidebar
            .update(cx, |s, _| std::mem::take(&mut s.peek.held));
        if held && self.sidebar.read(cx).peek.open {
            self.sidebar.update(cx, |s, _| {
                s.peek.bump();
                s.peek.open = false;
            });
            self.fade_out_peek(cx);
            cx.notify();
        }
    }

    /// The column takes its new width at once, so the panes beside it are laid out once, in their
    /// final size, and nothing waits on the motion. Collapsing, the full sidebar goes at once, as
    /// a command closes what it chose to: sliding its rows over the column of icons and the
    /// content as it faded left an afterimage of them there (#1046). Only the one open over the
    /// content fades away (`fade_out_peek`), as a dismissed surface does. Expanding, it slides
    /// out from the column (`motion::ease_out_soft` over `motion::BASE`, styled in place, so it
    /// takes clicks throughout); the sidebar that was already open over the content stays where
    /// it is. Instant with Windows animations off.
    fn slide_sidebar(&mut self, collapsing: bool, peeking: bool, cx: &mut Context<Self>) {
        if !collapsing && !peeking {
            self.sidebar.update(cx, |s, _| s.expand_cue.fire());
        }
        cx.notify();
    }

    /// How far the full sidebar travels sliding into or out of the column of icons: from its own
    /// right edge to the column's.
    pub(super) fn drawer_travel() -> f32 {
        f32::from(theme::sidebar_full_width() - theme::rail_w())
    }

    /// The button that collapses or expands the sidebar of window `ws`.
    pub(super) fn sidebar_toggle(
        ws: gpui::WeakEntity<Self>,
        cx: &gpui::App,
    ) -> gpui::Stateful<gpui::Div> {
        let label = if theme::sidebar_collapsed() {
            t!("sidebar.expand")
        } else {
            t!("sidebar.collapse")
        }
        .into_owned();
        div()
            .id("sidebar-toggle")
            .debug_selector(|| "sidebar-toggle".to_owned())
            .a11y_button(label.clone())
            .when_some(crate::commands::key_now("toggle_sidebar", cx), gpui::StatefulInteractiveElement::aria_keyshortcuts)
            .size(theme::h_ctl())
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .rounded(theme::r_8())
            .cursor_pointer()
            .hover(|s| s.bg(theme::wash_strong()))
            .child(icon(Icon::Sidebar, false))
            // Below the button like Back and Forward beside it, not at the mouse (#246).
            .tooltip_below(crate::commands::with_key(label, "toggle_sidebar", cx))
            // Where the layout editor finds it (`layout/marks.rs`).
            .map(|d| marks::mark(d, Mark::Item(crate::layout::Item::SidebarToggle)))
            // Hide it (#948), Ctrl+B staying; the navigation group's "Show hidden items" and the
            // layout editor bring it back.
            .on_mouse_down(MouseButton::Right, {
                let ws = ws.clone();
                move |e: &MouseDownEvent, _: &mut Window, cx: &mut App| {
                    let _ = ws.update(cx, |this, cx| {
                        let mut items =
                            super::arrange::item_rows(crate::layout::Item::SidebarToggle, &[]);
                        items.extend(super::arrange::area_rows(crate::layout::Area::Nav, cx));
                        items.push(super::arrange::edit_row());
                        this.open_sidebar_menu(e.position, items, cx);
                    });
                }
            })
            .on_click(move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                let _ = ws.update(cx, |this, cx| {
                    this.toggle_sidebar(&ToggleSidebar, window, cx);
                });
            })
    }

    /// Whether the sidebar's button was hidden (#948): it isn't drawn then, but while the layout
    /// editor is open, faded, so it can be shown again.
    pub(super) fn sidebar_toggle_hidden(cx: &App) -> bool {
        SettingsStore::try_global(cx).is_some_and(|s| {
            crate::layout::is_hidden(crate::layout::Item::SidebarToggle, &s.read(cx).settings)
        })
    }

    /// The pointer moved over the column, to `x` in the window, or left it (`None`): open the full
    /// sidebar over the content once it has rested there, still, for a moment, where the settings
    /// say it does. Moving again, clicking or leaving before then cancels it.
    fn rail_hovered(&mut self, x: Option<gpui::Pixels>, cx: &mut Context<Self>) {
        let ticket = self.sidebar.update(cx, |s, _| s.peek.bump());
        let opens = match SettingsStore::global(cx).read(cx).settings.peek_at() {
            PeekAt::Off => false,
            PeekAt::Column => x.is_some(),
            PeekAt::Edge => x.is_some_and(|x| {
                x - theme::bookmarks_bar_left_width() < theme::scaled_px(PEEK_EDGE)
            }),
        };
        if !opens || self.sidebar.read(cx).peek.open {
            return;
        }
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(PEEK_OPEN).await;
            let _ = this.update(cx, |this, cx| {
                if this.sidebar.read(cx).peek.is_current(ticket) && theme::sidebar_collapsed() {
                    this.sidebar.update(cx, |s, _| s.peek.open = true);
                    cx.notify();
                }
            });
        })
        .detach();
    }

    /// The pointer moved anywhere in the window: past the open sidebar's edge it closes after a
    /// moment; back over it, it stays.
    pub(super) fn peek_pointer_moved(&mut self, e: &MouseMoveEvent, cx: &mut Context<Self>) {
        let peek = &self.sidebar.read(cx).peek;
        if !peek.open || peek.held {
            return;
        }
        // A favorite being dragged out of it to be removed: it stays until the drag ends.
        let outside = e.position.x > theme::sidebar_full_width()
            && !self.sidebar.read(cx).favorite_drag.pin_dragging;
        if !outside {
            // Cancels a pending close.
            self.sidebar.update(cx, |s, _| s.peek.bump());
            return;
        }
        self.close_peek_soon(cx);
    }

    /// The pointer left the window (past the open sidebar's edge or not: a pointer that went out
    /// to the left never moves over the content): the open sidebar closes after the same moment
    /// (#841). The one held open for a rename stays until the rename ends.
    pub(super) fn peek_pointer_left(&mut self, cx: &mut Context<Self>) {
        let sidebar = self.sidebar.read(cx);
        if !sidebar.peek.open || sidebar.peek.held || sidebar.favorite_drag.pin_dragging {
            return;
        }
        self.close_peek_soon(cx);
    }

    /// Close the open sidebar after [`PEEK_CLOSE`], unless a hover change comes first.
    fn close_peek_soon(&mut self, cx: &mut Context<Self>) {
        if self.sidebar.read(cx).peek.closing {
            return;
        }
        self.sidebar.update(cx, |s, _| s.peek.closing = true);
        let ticket = self.sidebar.update(cx, |s, _| s.peek.bump());
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(PEEK_CLOSE).await;
            let _ = this.update(cx, |this, cx| {
                this.sidebar.update(cx, |s, _| s.peek.closing = false);
                if this.sidebar.read(cx).peek.is_current(ticket) {
                    this.sidebar.update(cx, |s, _| s.peek.open = false);
                    this.fade_out_peek(cx);
                    cx.notify();
                }
            });
        })
        .detach();
    }

    /// Window-wide listener for the pointer leaving the window (Windows sends no more moves
    /// then), for [`Self::peek_pointer_left`].
    pub(super) fn watch_pointer_exit(cx: &mut Context<Self>) -> AnyElement {
        let this = cx.weak_entity();
        canvas(
            |_, _, _| (),
            move |_, (), window, _| {
                window.on_mouse_event(move |_: &MouseExitEvent, phase, _, cx| {
                    if phase == DispatchPhase::Bubble {
                        let _ = this.update(cx, Self::peek_pointer_left);
                    }
                });
            },
        )
        .absolute()
        .size_full()
        .into_any_element()
    }

    /// The full sidebar went away (the pointer left the one open over the content, or Ctrl+B
    /// collapsed it): draw it sliding back into the column of icons as it fades, for
    /// `motion::EXIT`.
    fn fade_out_peek(&mut self, cx: &mut Context<Self>) {
        if !crate::motion::enabled() {
            return;
        }
        let serial = self.sidebar.read(cx).peek.ghost.unwrap_or(0) + 1;
        let task = cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(crate::motion::EXIT + Duration::from_millis(20))
                .await;
            let _ = this.update(cx, |this, cx| {
                if this.sidebar.read(cx).peek.ghost == Some(serial) {
                    this.sidebar.update(cx, |s, _| s.peek.ghost = None);
                    cx.notify();
                }
            });
        });
        self.sidebar.update(cx, |s, _| {
            s.peek.ghost = Some(serial);
            s.peek.ghost_task = Some(task);
        });
    }

    /// Right click on the column: turn opening on hover on or off.
    pub(super) fn set_sidebar_peek(on: bool, cx: &mut App) {
        SettingsStore::global(cx).update(cx, |s, cx| s.update(|st| st.sidebar_peek = on, cx));
    }
}

/// The column of icons, the full sidebar opened over it, and the sidebar's segment of the
/// window title row: drawn by the sidebar, what they do to the window going through
/// [`Sidebar::on_window`]. The column itself starts under the title row.
impl Sidebar {
    /// This column's segment of the window title row (`Workspace::render_body`): the tabs
    /// heading over the vertical tab column, the toggle over the collapsed rail, or the brand
    /// row over the full sidebar. As wide as the column under it.
    pub(super) fn render_title_segment(&self, cx: &mut Context<Self>) -> AnyElement {
        if theme::tab_column_open() {
            return self.tabs_heading(cx);
        }
        if theme::sidebar_collapsed() {
            // Hidden (#948), the toggle isn't drawn; Ctrl+B, resting at the window's edge, or
            // dragging the rail's edge expands the sidebar.
            let toggle = (marks::on() || !Workspace::sidebar_toggle_hidden(cx))
                .then(|| Workspace::sidebar_toggle(self.workspace.clone(), cx));
            return div()
                .w(theme::rail_w())
                .h_full()
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .children(toggle)
                .into_any_element();
        }
        match self.render_brand_row(cx) {
            Some(row) => row.into_any_element(),
            None => super::drag_area_of("sidebar-title", self.workspace.clone())
                .w(theme::sidebar_full_width())
                .h_full()
                .flex_none()
                .into_any_element(),
        }
    }

    /// The navigation group's buttons put in the sidebar's title segment (#707), in their
    /// order, each with whether it is hidden: the hidden ones only while editing, drawn faded.
    /// Whatever is in the panes' bars leaves the row the drag area and the sidebar's button.
    /// The layout editor's own button is never among them: Tetra edits the toolbar in
    /// its own editor, reached from the menus.
    fn brand_row_items(editing: bool, cx: &App) -> Vec<(crate::layout::Item, bool)> {
        let mut here: Vec<(crate::layout::Item, bool)> = SettingsStore::try_global(cx).map_or_else(
            || {
                crate::layout::Region::Nav
                    .items()
                    .iter()
                    .map(|i| (*i, false))
                    .collect()
            },
            |s| {
                let s = &s.read(cx).settings;
                crate::layout::nav_order(crate::settings::NavPlace::SidebarTop, s)
                    .into_iter()
                    .map(|i| (i, crate::layout::is_hidden(i, s)))
                    .filter(|(_, hidden)| editing || !hidden)
                    .collect()
            },
        );
        here.retain(|(item, _)| *item != crate::layout::Item::EditLayout);
        let logo = !Workspace::bookmarks_tree_left(cx);
        if editing {
            here
        } else {
            Self::fitting(here, logo)
        }
    }

    /// The full sidebar's title segment: the Tetra brand (unless it already starts the title
    /// row over the left-hand bookmarks tree), then back, forward and refresh for the active
    /// pane, window drag area and the sidebar's button.
    #[expect(
        clippy::too_many_lines,
        reason = "the title segment left to right, in one chain"
    )]
    pub(super) fn render_brand_row(&self, cx: &App) -> Option<gpui::Div> {
        use crate::explorer::{GoForward, Refresh, ghost_button, ghost_button_signal};
        let view = self.props.view.clone()?;
        let (can_back, can_forward, can_refresh) = view.read(cx).nav_state();
        // With animations off, a refresh that just landed tints the button instead (#612).
        let refreshed = view.read(cx).refresh_tinted();
        let nav = move |run: fn(&mut Explorer, &mut Window, &mut Context<Explorer>)| {
            let view = view.clone();
            move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                view.update(cx, |e, cx| run(e, window, cx));
            }
        };
        let props = &self.props;
        let (back_tip, forward_tip) = props.nav_tips.clone();
        let editing = marks::on();
        let logo = !Workspace::bookmarks_tree_left(cx);
        let here = Self::brand_row_items(editing, cx);
        // Where the layout editor finds the group's buttons and the row (`layout/marks.rs`).
        let mark = |item| marks::mark(div(), Mark::Item(item));
        let mut buttons: Vec<AnyElement> = Vec::new();
        for (item, hidden) in here {
            use crate::layout::Item;
            let el = match item {
                Item::Back => self.brand_back(can_back, back_tip.clone(), cx),
                Item::Forward => mark(Item::Forward)
                    .on_mouse_down(MouseButton::Right, self.history_menu(false))
                    .child(ghost_button(
                        "forward",
                        Icon::ArrowRight,
                        can_forward,
                        forward_tip.clone(),
                        nav(|e, w, cx| e.go_forward(&GoForward, w, cx)),
                    ))
                    .into_any_element(),
                Item::Refresh => mark(Item::Refresh)
                    .on_mouse_down(MouseButton::Right, self.nav_item_menu(Item::Refresh))
                    .child(ghost_button_signal(
                        "refresh",
                        Icon::Refresh,
                        refreshed,
                        can_refresh,
                        crate::commands::with_key(t!("nav.refresh"), "refresh", cx),
                        nav(|e, w, cx| e.refresh(&Refresh, w, cx)),
                    ))
                    .into_any_element(),
                _ => div().into_any_element(),
            };
            buttons.push(if hidden {
                div().opacity(0.35).child(el).into_any_element()
            } else {
                el
            });
        }
        // The sidebar's button, unless it was hidden (#948); faded while the layout editor is
        // open, as the hidden buttons beside it are.
        let toggle_hidden = Workspace::sidebar_toggle_hidden(cx);
        let toggle = (editing || !toggle_hidden).then(|| {
            Workspace::sidebar_toggle(self.workspace.clone(), cx)
                .when(toggle_hidden, |d| d.opacity(0.35))
                .into_any_element()
        });
        // Nothing left in the row but the brand (every button hidden or in the panes' bars,
        // and the sidebar button too): it isn't drawn, so no empty strip stays above the
        // sections (#937). The window is still moved by the panes' bars.
        if buttons.is_empty() && toggle.is_none() && !logo {
            return None;
        }
        // The row's padding and gaps are drag areas of their own, at the same widths:
        // every empty stretch of the title row moves the window and double-clicks to
        // maximize or restore, the brand and the room beside it included.
        let spacer = |id: &'static str, w: gpui::Pixels| {
            super::drag_area_quiet(id, self.workspace.clone())
                .flex_none()
                .w(w)
                .h_full()
                .into_any_element()
        };
        let mut row: Vec<AnyElement> = vec![spacer("brand-lead", theme::s_12())];
        if logo {
            row.push(
                super::drag_area_quiet("brand-mark", self.workspace.clone())
                    .debug_selector(|| "brand-mark".to_owned())
                    .h_full()
                    .flex()
                    .items_center()
                    .child(crate::brand::title_brand())
                    .into_any_element(),
            );
        }
        let had_buttons = !buttons.is_empty();
        for (ix, button) in buttons.into_iter().enumerate() {
            if logo || ix > 0 {
                row.push(spacer(
                    ["brand-gap-0", "brand-gap-1", "brand-gap-2", "brand-gap-3"][ix.min(3)],
                    theme::s_2(),
                ));
            }
            row.push(button);
        }
        if logo || had_buttons {
            row.push(spacer("brand-gap-end", theme::s_2()));
        }
        row.push(
            super::drag_area_quiet("brand", self.workspace.clone())
                .debug_selector(|| "brand".to_owned())
                .h_full()
                .flex_1()
                .min_w_0()
                .into_any_element(),
        );
        if let Some(toggle) = toggle {
            row.push(spacer("brand-gap-toggle", theme::s_2()));
            row.push(toggle);
            row.push(spacer("brand-end", theme::s_8()));
        }
        Some(
            marks::mark(div(), Mark::SidebarTop)
                .w(theme::sidebar_full_width())
                .h_full()
                .flex_none()
                .flex()
                .items_center()
                .children(row),
        )
    }

    /// The buttons of the sidebar's title segment a narrow sidebar has room for, beside the
    /// sidebar's own button, which they pushed out over the tabs (#985). The layout editor's
    /// goes first (it is in the menus too), then Refresh (F5), then Forward.
    fn fitting(
        mut here: Vec<(crate::layout::Item, bool)>,
        logo: bool,
    ) -> Vec<(crate::layout::Item, bool)> {
        use crate::layout::Item;
        // The brand: the 24 px mark, its gap and the name, plus the row gap after it.
        let brand = if logo {
            theme::scaled_px(24.) + theme::s_8() + theme::scaled_px(40.) + theme::s_2()
        } else {
            px(0.)
        };
        let toggle = theme::s_2() + theme::h_ctl() + theme::s_8();
        let room = theme::sidebar_full_width() - theme::s_12() - brand - toggle;
        let button = theme::h_ctl() + theme::s_2();
        for item in [Item::EditLayout, Item::Refresh, Item::Forward] {
            if button * here.len() as f32 <= room {
                break;
            }
            here.retain(|(i, _)| *i != item);
        }
        here
    }

    /// Back in the sidebar's top row: with Settings or a page with nothing before it open, it
    /// closes the page; otherwise it goes back in the active pane's history, its right click
    /// listing it.
    fn brand_back(&self, can_back: bool, tip: impl std::fmt::Display, cx: &App) -> AnyElement {
        use crate::explorer::{GoBack, ghost_button};
        let props = &self.props;
        let Some(view) = props.view.clone() else {
            return div().into_any_element();
        };
        if props.settings_open
            || props.whats_new_open
            || props.welcome_open
            || ((props.recycle_open || props.home_open) && !can_back)
        {
            // With Settings open, or a page with nothing before it, back closes
            // the page and shows the folder under it. Home and the Recycle Bin
            // with a history before them step through it like any other
            // location.
            ghost_button(
                "back",
                Icon::ArrowLeft,
                true,
                crate::commands::with_key(t!("nav.back"), "go_back", cx),
                self.on_window(|this, _: &ClickEvent, window, cx| {
                    // The welcome page alone: the tab it was opened from
                    // (What's new, Settings) comes back and stays.
                    if this.welcome_open() {
                        this.close_welcome(window, cx);
                        return;
                    }
                    this.close_settings(&super::settings_panel::CloseSettings, window, cx);
                    this.close_recycle(window, cx);
                    this.close_home(window, cx);
                    this.close_whats_new(window, cx);
                }),
            )
            .into_any_element()
        } else {
            // Hovering here during a drag goes back after a countdown, an escape hatch for a
            // wrong spring-open.
            marks::mark(div(), Mark::Item(crate::layout::Item::Back))
                .on_mouse_down(MouseButton::Right, self.history_menu(true))
                .child(crate::spring::back_target(
                    "sidebar",
                    crate::spring::Target::Workspace(self.workspace.clone()),
                    can_back,
                    ghost_button(
                        "back",
                        Icon::ArrowLeft,
                        can_back,
                        tip,
                        move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                            view.update(cx, |e, cx| e.go_back(&GoBack, window, cx));
                        },
                    ),
                    cx,
                ))
                .into_any_element()
        }
    }

    /// Right click on Refresh or the pen in the sidebar's top row: where else the navigation group
    /// can go, and hiding the button (R-6).
    fn nav_item_menu(
        &self,
        item: crate::layout::Item,
    ) -> impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static {
        self.on_window(move |this, e: &MouseDownEvent, _, cx| {
            let items = super::arrange::nav_item_menu(item, cx);
            if items.is_empty() {
                return;
            }
            this.open_sidebar_menu(e.position, items, cx);
        })
    }

    /// Right click on a back or forward button outside the panes: lists the active pane's
    /// folders.
    fn history_menu(
        &self,
        back: bool,
    ) -> impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static {
        self.on_window(move |this, e: &MouseDownEvent, _, cx| {
            let view = this.active_view().clone();
            this.open_history_menu(&view, back, e.position, cx);
        })
    }

    /// The collapsed sidebar.
    pub(super) fn render_rail(&self, cx: &mut Context<Self>) -> gpui::Stateful<gpui::Div> {
        let home_open = self.props.home_open;
        let peek = SettingsStore::global(cx).read(cx).settings.sidebar_peek;
        // The sections in the order arranged, as in the full sidebar (R-10): the tabs part them
        // into the buttons above the tabs and the ones below. Hidden sections (#323) leave the
        // rail as they leave the full sidebar.
        // Tabs are not a section of the rail. While the sidebar is collapsed the horizontal bar
        // shows them (`strip_own_row`), so the rail does not list them again.
        let runs = super::sidebar::SectionRuns::of(true, cx);
        let home_hidden = super::sidebar::section_hidden(SidebarSection::Home, cx);
        let places = self.rail_places(&runs.above, home_open, false, cx);
        let below = self.rail_places(&runs.below, home_open, true, cx);
        let menu = vec![(
            if peek {
                t!("sidebar.peek_off")
            } else {
                t!("sidebar.peek_on")
            }
            .into_owned()
            .into(),
            SidebarAction::SetSidebarPeek(!peek),
        )];
        div()
            .id("sidebar-rail")
            .debug_selector(|| "sidebar-rail".to_owned())
            .a11y(gpui::Role::Navigation, t!("a11y.sidebar"))
            .w(theme::rail_w())
            .h_full()
            .flex()
            .flex_col()
            .items_center()
            .gap(theme::s_2())
            // The last button's bottom lines up with the paper's.
            .pb(theme::paper_gap())
            // Leaving cancels a rest under way; coming in, the move says where the pointer is.
            .on_hover(self.on_window(|this, hovered: &bool, _, cx| {
                if !*hovered {
                    this.rail_hovered(None, cx);
                }
            }))
            // The rest starts over with every move; a press is a pick, not a rest.
            .on_mouse_move(self.on_window(|this, e: &gpui::MouseMoveEvent, _, cx| {
                this.rail_hovered(Some(e.position.x), cx);
            }))
            // Heard before the button under the pointer takes the press.
            .capture_any_mouse_down(cx.listener(|this, _: &MouseDownEvent, _, _| {
                this.peek.bump();
            }))
            .on_mouse_down(
                MouseButton::Right,
                self.on_window(move |this, e: &MouseDownEvent, _, cx| {
                    this.open_sidebar_menu(e.position, menu.clone(), cx);
                }),
            )
            // The toggle is in the title row over this rail (hidden, it isn't drawn there
            // either, #948). Back and forward, which the full sidebar has in its title
            // segment, start the rail at the body's top.
            .children(self.rail_nav(cx))
            .when(runs.sticky_home && !home_hidden, |d| {
                d.child(self.rail_home(home_open))
            })
            // Places and tabs each scroll on their own when the window is short, like the full
            // sidebar.
            .child(super::sidebar::scrolling(
                div()
                    .id("rail-places")
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(theme::s_2()),
                places,
                &self.rail_places_scroll,
                div().w_full().flex_initial().min_h(buttons_h(2.)),
            ))
            // The sections arranged below the tabs.
            .when(!below.is_empty(), |d| {
                d.child(divider()).child(super::sidebar::scrolling(
                    div()
                        .id("rail-places-below")
                        .flex()
                        .flex_col()
                        .items_center()
                        .gap(theme::s_2()),
                    below,
                    &self.rail_below_scroll,
                    div().w_full().flex_initial().min_h(buttons_h(2.)),
                ))
            })
            .child(div().flex_1().min_h(theme::s_8()))
    }

    /// The buttons of `sections`, in their order: Home where it was moved among them, the
    /// favorites (the tiles, then the list with the Recycle Bin and the Shelf), the drives for This
    /// PC and the places of Network (#2884). The tabs aren't among them. `ruled`: there is a line
    /// right above them already.
    fn rail_places(
        &self,
        sections: &[crate::layout::Item],
        home_open: bool,
        ruled: bool,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        use crate::layout::Item;
        let mut places: Vec<AnyElement> = Vec::new();
        // A section set apart from what is above it by a line.
        let part = |places: &mut Vec<AnyElement>, section: Vec<AnyElement>| {
            let first_under_line = ruled && places.is_empty();
            if !section.is_empty() && !first_under_line {
                places.push(divider());
            }
            places.extend(section);
        };
        for section in sections {
            match section {
                Item::Home if !super::sidebar::section_hidden(SidebarSection::Home, cx) => {
                    places.push(self.rail_home(home_open));
                }
                Item::Favorites => {
                    let tiles = self.rail_tiles(cx);
                    let pins = self.rail_pins(cx);
                    if !places.is_empty() && (!tiles.is_empty() || !pins.is_empty()) {
                        places.push(divider());
                    }
                    let had_tiles = !tiles.is_empty();
                    places.extend(tiles);
                    if had_tiles {
                        places.push(divider());
                    }
                    places.extend(pins);
                }
                // Sections of their own since 0.13 (#1026, #1028), each where it was put.
                Item::RecycleBin
                    if !super::sidebar::section_hidden(SidebarSection::RecycleBin, cx) =>
                {
                    places.push(self.rail_recycle());
                }
                Item::Shelf if !super::sidebar::section_hidden(SidebarSection::Shelf, cx) => {
                    places.push(self.rail_shelf(cx));
                }
                Item::ThisPc if !super::sidebar::section_hidden(SidebarSection::ThisPc, cx) => {
                    part(&mut places, self.rail_this_pc(cx));
                }
                Item::Network if !super::sidebar::section_hidden(SidebarSection::Network, cx) => {
                    part(&mut places, self.rail_network(cx));
                }
                _ => {}
            }
        }
        places
    }

    /// Home: open (Ctrl: in a new tab behind); while it is shown it stays, closing no tab (#581).
    fn rail_home(&self, home_open: bool) -> AnyElement {
        rail_button(
            "rail-home",
            icon(Icon::KfHome, home_open),
            &t!("home.title"),
            home_open,
        )
        .on_click(self.on_window(move |this, e: &ClickEvent, window, cx| {
            if !this.ctrl_clicked_page(super::pages::PageKind::Home, e.modifiers(), window, cx) {
                this.open_home(false, window, cx);
            }
        }))
        .on_mouse_down(
            MouseButton::Middle,
            self.on_window(|this, e: &MouseDownEvent, window, cx| {
                this.open_page_in_background(
                    super::pages::PageKind::Home,
                    e.modifiers.control,
                    window,
                    cx,
                );
            }),
        )
        .into_any_element()
    }

    /// The quick access folders, the current one lit. Those the full sidebar draws as tiles go
    /// with Favorites when it is hidden (#323, #463); hiding Home leaves them.
    fn rail_tiles(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let current = self.here(cx);
        let list_hidden = super::sidebar::section_hidden(SidebarSection::Favorites, cx);
        let favorites = if list_hidden {
            Vec::new()
        } else {
            self.favorites(cx)
        };
        // A folder's own icon (#274) here too, as on its tile (#808).
        let custom = self.favorite_icons(
            favorites.iter().map(|(path, ..)| path.as_path()),
            theme::icon(),
            cx,
        );
        favorites
            .into_iter()
            .zip(custom)
            .enumerate()
            .map(|(ix, ((path, label, kf_icon), custom))| {
                let here = current.as_deref() == Some(path.as_path());
                let glyph = match custom {
                    Some(image) => gpui::img(image)
                        .size(theme::icon())
                        .flex_none()
                        .object_fit(gpui::ObjectFit::Contain)
                        .into_any_element(),
                    None => crate::assets::tinted(
                        kf_icon,
                        theme::icon(),
                        if here {
                            theme::signal()
                        } else {
                            theme::text_muted()
                        },
                    )
                    .into_any_element(),
                };
                self.rail_folder(("rail-tile", ix), glyph, &label, path, (here, true), cx)
            })
            .collect()
    }

    /// A button that opens a folder here (middle click: in a new tab). Files dropped on it go
    /// into the folder, and a drag resting on it opens it, as the drop policy says.
    fn rail_folder(
        &self,
        id: impl Into<ElementId>,
        icon_el: AnyElement,
        label: &str,
        path: PathBuf,
        (here, favorite): (bool, bool),
        cx: &App,
    ) -> AnyElement {
        let place = DropPlace::folder(
            path.as_path(),
            Role::Rail,
            Workspace::tab_target(&self.workspace),
        )
        .key(format!("rail:{}", path.display()));
        let (open, background) = (path.clone(), path);
        rail_button(id, icon_el, label, here)
            .children(place.spring_bar(cx))
            .drop_target(place)
            .when(favorite, |d| {
                d.on_mouse_down(
                    MouseButton::Right,
                    self.favorite_menu_on_click(open.clone()),
                )
            })
            .on_click(self.on_window(move |this, e: &ClickEvent, window, cx| {
                this.open_clicked(open.clone(), e.modifiers(), window, cx);
            }))
            .on_mouse_down(
                MouseButton::Middle,
                self.on_window(move |this, e: &MouseDownEvent, window, cx| {
                    this.open_middle_clicked(background.clone(), e.modifiers, window, cx);
                }),
            )
            .into_any_element()
    }

    /// Right click on a favorite's button: its menu, the one the tile and the list row open, so a
    /// favorite can be taken off the list from the collapsed sidebar too.
    fn favorite_menu_on_click(
        &self,
        path: PathBuf,
    ) -> impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static {
        self.on_window(move |this, e: &MouseDownEvent, window, cx| {
            let items = this.folder_menu(&path, super::sidebar::MenuFor::Favorite, cx);
            this.open_folder_menu(e.position, items, false, window, cx);
        })
    }

    /// The pinned list: pinned folders and files. None with Favorites hidden (#323), as in the
    /// full sidebar. The Recycle Bin and the Shelf are sections of their own (#1026).
    #[expect(clippy::too_many_lines, reason = "the pinned list, drawn in one place")]
    fn rail_pins(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        // Named first, with the settings borrowed rather than the names copied on every frame:
        // drawing the buttons needs `cx` to itself.
        let pinned: Vec<(PathBuf, String, bool, Option<PlaceKind>)> = {
            let settings = &SettingsStore::global(cx).read(cx).settings;
            let places = self.places(cx);
            if settings.is_hidden(SidebarSection::Favorites) {
                Vec::new()
            } else {
                // A favorite's own name (#259) shows here too, and its place's icon: Downloads
                // keeps its own, as in the list (#1400).
                settings
                    .list_favorites(places)
                    .into_iter()
                    .map(|path| {
                        let label = settings
                            .favorite_name(&path)
                            .unwrap_or_else(|| display_name(&path));
                        let kind = places.iter().find(|p| p.path == path).map(|p| p.kind);
                        let file = settings.is_favorite_file(&path);
                        (path, label, file, kind)
                    })
                    .collect()
            }
        };
        // A folder's own icon (#274) here too, as in the list (#1162). Files have none.
        let mut custom = self
            .favorite_icons(
                pinned
                    .iter()
                    .filter(|(_, _, file, _)| !file)
                    .map(|(path, ..)| path.as_path()),
                theme::icon(),
                cx,
            )
            .into_iter();
        let current = self.here(cx);
        let mut out = Vec::new();
        for (ix, (path, label, file, kind)) in pinned.into_iter().enumerate() {
            if file {
                // A file (#348): its type's icon; a click opens it (`open_clicked`), and nothing
                // is dropped into it, but into a zip (#1490).
                let zip = into_zip(&path).map(|zip| {
                    let tab = Workspace::tab_target(&self.workspace);
                    DropPlace::folder(zip, Role::FavoriteZip, tab)
                        .key(format!("rail-zip:{}", path.display()))
                });
                out.push(
                    rail_button(
                        ("rail-pin", ix),
                        path_icon(&path, theme::icon()),
                        &label,
                        false,
                    )
                    .when_some(zip, crate::explorer::TakesDrops::drop_target)
                    .on_mouse_down(
                        MouseButton::Right,
                        self.favorite_menu_on_click(path.clone()),
                    )
                    .on_click(self.on_window(move |this, e: &ClickEvent, window, cx| {
                        this.open_clicked(path.clone(), e.modifiers(), window, cx);
                    }))
                    .into_any_element(),
                );
                continue;
            }
            let here = current.as_deref() == Some(path.as_path());
            let color = if here {
                theme::signal()
            } else {
                theme::text_muted()
            };
            let (glyph, tag) = match (custom.next().flatten(), kind) {
                (Some(image), _) => (
                    gpui::img(image)
                        .size(theme::icon())
                        .flex_none()
                        .object_fit(gpui::ObjectFit::Contain)
                        .into_any_element(),
                    None,
                ),
                (None, Some(PlaceKind::Drive { .. })) => (
                    crate::assets::drive_icon(Icon::Drive, theme::icon(), color, &path),
                    Some(Icon::Drive),
                ),
                (None, Some(kind)) => {
                    let icon = place_icon(kind);
                    (
                        crate::assets::tinted(icon, theme::icon(), color),
                        Some(icon),
                    )
                }
                (None, None) => {
                    let icon = crate::assets::folder_glyph(&path);
                    (
                        crate::assets::place_visual(&path, icon, theme::icon(), color),
                        Some(icon),
                    )
                }
            };
            // Named by what it shows (`None`: the folder's own picture), for the tests (#1400).
            let glyph = div()
                .flex_none()
                .debug_selector({
                    let label = label.clone();
                    move || format!("rail-pin-icon {label} {tag:?}")
                })
                .child(glyph)
                .into_any_element();
            out.push(self.rail_folder(("rail-pin", ix), glyph, &label, path, (here, true), cx));
        }
        out
    }

    /// The Recycle Bin: opens it (Ctrl or middle click: a new tab); files dropped on it are
    /// recycled (Shift: deleted permanently).
    fn rail_recycle(&self) -> AnyElement {
        let open = self.props.recycle_open;
        rail_button(
            "rail-recycle",
            icon(Icon::Trash, open),
            &t!("recycle.title"),
            open,
        )
        .drop_target(DropPlace::new(
            DropTarget::RecycleBin,
            Workspace::tab_target(&self.workspace),
        ))
        .on_click(self.on_window(|this, e: &ClickEvent, window, cx| {
            if !this.ctrl_clicked_page(super::pages::PageKind::Recycle, e.modifiers(), window, cx) {
                this.open_recycle(false, window, cx);
            }
        }))
        .on_mouse_down(
            MouseButton::Middle,
            self.on_window(|this, e: &MouseDownEvent, window, cx| {
                this.open_page_in_background(
                    super::pages::PageKind::Recycle,
                    e.modifiers.control,
                    window,
                    cx,
                );
            }),
        )
        .into_any_element()
    }

    /// The Shelf: files dropped on it join the shelf; a click opens the full sidebar with the
    /// shelf's items, which need its width.
    fn rail_shelf(&self, cx: &mut App) -> AnyElement {
        let held = crate::shelf::ShelfStore::global(cx).read(cx).shelf().len();
        rail_button(
            "rail-shelf",
            icon(Icon::Shelf, false),
            &t!("shelf.title"),
            false,
        )
        .when(held > 0, |d| {
            d.child(
                div()
                    .absolute()
                    .top(px(2.))
                    .right(px(1.))
                    .min_w(crate::theme::scaled_px(14.))
                    .h(crate::theme::scaled_px(14.))
                    .px(crate::theme::scaled_px(3.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(theme::R_FULL)
                    .bg(theme::wash_strong())
                    .text_size(theme::fs_11())
                    .text_color(theme::text_muted())
                    .child(arke_core::format::format_count(held)),
            )
        })
        // Files dropped on it join the shelf.
        .drop_target(Workspace::shelf_drop_place(
            "rail-shelf",
            self.workspace.clone(),
        ))
        .on_click(self.on_window(|this, _: &ClickEvent, _, cx| {
            this.open_file_basket(cx);
        }))
        .into_any_element()
    }

    /// The places under This PC: the drives as their letters, and the Linux distributions, phones
    /// and cloud folders as their icons. The mapped drives too while Network is hidden.
    fn rail_this_pc(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let mapped = super::sidebar::section_hidden(SidebarSection::Network, cx);
        // The places the full sidebar lists there (a Linux distribution, a phone, a cloud folder as
        // well as the drives, #2270), except the user folder, which the folders above have.
        let listed = self.rail_places_of(cx, |kind| {
            super::sidebar::in_this_pc(kind, mapped) && !matches!(kind, PlaceKind::Folder(_))
        });
        self.draw_rail_places("rail-drive", listed, false, cx)
    }

    /// The places under Network (#2884), all that the full sidebar lists there: the mapped drives as
    /// their letters, then the shares and the saved locations, which share an icon and so have the
    /// start of their names under it.
    fn rail_network(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let mut listed = self.rail_places_of(cx, super::sidebar::in_network_section);
        if let Some(view) = &self.props.view {
            let store = SettingsStore::global(cx).read(cx);
            let locations = crate::place_names::network_locations(store, &view.read(cx).places);
            listed.extend(
                locations
                    .into_iter()
                    .map(|(path, label)| (path, label, Icon::NetDrive)),
            );
        }
        self.draw_rail_places("rail-network", listed, true, cx)
    }

    /// The places of the kinds that `belongs` lists, in the order arranged, with their names and
    /// icons; not one taken off the sidebar on its own (#670).
    fn rail_places_of(
        &self,
        cx: &mut App,
        belongs: impl Fn(PlaceKind) -> bool,
    ) -> Vec<(PathBuf, String, Icon)> {
        let Some(view) = &self.props.view else {
            return Vec::new();
        };
        let settings = &SettingsStore::global(cx).read(cx).settings;
        view.read(cx)
            .places
            .iter()
            .filter(|p| belongs(p.kind) && !settings.is_place_hidden(&p.path))
            .map(|place| {
                let label = crate::place_names::place_label(&settings.place_names, place);
                (place.path.clone(), label, place_icon(place.kind))
            })
            .collect()
    }

    /// The buttons of `places`: a drive is its letter, what has none its icon, with the start of
    /// its name under it where they are `named`.
    fn draw_rail_places(
        &self,
        id: &'static str,
        places: Vec<(PathBuf, String, Icon)>,
        named: bool,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let current = self.here(cx);
        places
            .into_iter()
            .enumerate()
            .map(|(ix, (path, label, icon))| {
                let here = current.as_deref() == Some(path.as_path());
                // A mapped drive that isn't connected is dimmed, and its name says so (#1972).
                let state = crate::drive_looks::state_text(&path);
                let color = if here {
                    theme::text()
                } else if state.is_some() {
                    theme::text_disabled()
                } else {
                    theme::text_muted()
                };
                let short = named.then(|| crate::place_names::short_name(&label));
                let label = crate::a11y::item_label(&label, state.as_slice());
                // A drive is its letter; what has none (a network place, #2548) is its icon.
                let letter = crate::place_names::drive_letter(&path);
                let text = |text: String| {
                    div()
                        .text_size(theme::fs_12())
                        .line_height(gpui::relative(theme::LH_TIGHT))
                        .font_weight(gpui::FontWeight::MEDIUM)
                        .text_color(color)
                        .whitespace_nowrap()
                        .child(text)
                };
                let glyph = match letter {
                    Some(letter) => text(format!("{letter}:")).into_any_element(),
                    None => div()
                        .flex()
                        .flex_col()
                        .items_center()
                        .child(crate::assets::place_visual(
                            &path,
                            icon,
                            theme::icon(),
                            color,
                        ))
                        .children(short.clone().map(text))
                        .into_any_element(),
                };
                // Named by what it shows, for the tests.
                let glyph = div()
                    .flex_none()
                    .debug_selector({
                        let label = label.clone();
                        let short = short.filter(|_| letter.is_none()).unwrap_or_default();
                        move || {
                            format!("rail-drive-icon {label} {letter:?} {short}")
                                .trim_end()
                                .to_owned()
                        }
                    })
                    .child(glyph)
                    .into_any_element();
                self.rail_folder((id, ix), glyph, &label, path, (here, false), cx)
            })
            .collect()
    }

    /// Back and forward for the active tab, dimmed when there is nowhere to go.
    fn rail_nav(&self, cx: &App) -> Option<gpui::Div> {
        use crate::explorer::{GoBack, GoForward};
        // Each where it was put in the sidebar's top row (#707), not where it is in the panes'
        // bars, and not when it was hidden (#948).
        let (back_here, forward_here) = SettingsStore::try_global(cx).map_or((true, true), |s| {
            let s = &s.read(cx).settings;
            let at = |item| {
                crate::layout::nav_item_place(item, s) == crate::settings::NavPlace::SidebarTop
                    && !crate::layout::is_hidden(item, s)
            };
            (
                at(crate::layout::Item::Back),
                at(crate::layout::Item::Forward),
            )
        });
        if !back_here && !forward_here {
            return None;
        }
        let view = self.props.view.clone()?;
        let (can_back, can_forward, _) = view.read(cx).nav_state();
        let button = |id: &'static str, glyph: Icon, label: String, enabled: bool| {
            div()
                .id(id)
                .a11y_button(label.clone())
                .a11y_disabled(!enabled)
                .size(px(BUTTON))
                .flex()
                .items_center()
                .justify_center()
                .rounded(theme::r_8())
                .when(enabled, |d| {
                    d.cursor_pointer().hover(|s| s.bg(theme::wash()))
                })
                .child(
                    svg()
                        .path(glyph.path())
                        .size(theme::icon())
                        .text_color(if enabled {
                            theme::text_muted()
                        } else {
                            theme::text_disabled()
                        }),
                )
                .tooltip(crate::workspace::tooltip(label))
        };
        let forward_view = view.clone();
        let (back_tip, forward_tip) = self.props.nav_tips.clone();
        Some(
            div()
                .flex()
                .flex_col()
                .gap(theme::s_2())
                .when(back_here, |d| {
                    d.child(
                        button("rail-back", Icon::ArrowLeft, back_tip, can_back)
                            .on_click(move |_, window, cx| {
                                view.update(cx, |e, cx| e.go_back(&GoBack, window, cx));
                            })
                            .on_mouse_down(MouseButton::Right, self.history_menu(true)),
                    )
                })
                .when(forward_here, |d| {
                    d.child(
                        button("rail-forward", Icon::ArrowRight, forward_tip, can_forward)
                            .on_click(move |_, window, cx| {
                                forward_view
                                    .update(cx, |e, cx| e.go_forward(&GoForward, window, cx));
                            })
                            .on_mouse_down(MouseButton::Right, self.history_menu(false)),
                    )
                }),
        )
    }

    /// The full sidebar over the content while the collapsed one is open (painted after the panes,
    /// so it covers them). It slides out from behind the column and back into it when the pointer
    /// leaves (or the sidebar was just collapsed), fading like the other panels over the content.
    pub(super) fn render_peek(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if !theme::sidebar_collapsed() {
            return None;
        }
        // Over the rail and its title segment alike: the peek is the full sidebar, brand row
        // included, so it reaches up over the title row's segment for this column.
        let frame = || {
            div()
                .absolute()
                .top(-theme::h_bar())
                .bottom_0()
                .left_0()
                .w(theme::sidebar_full_width())
        };
        if self.peek.open {
            let body = self.peek_body(cx);
            return Some(
                deferred(
                    frame()
                        .id("sidebar-peek")
                        .debug_selector(|| "sidebar-peek".to_owned())
                        .occlude()
                        // The window's own listener doesn't see moves over this cover: coming back
                        // here must still cancel a pending close.
                        .on_mouse_move(self.on_window(|this, e: &MouseMoveEvent, _, cx| {
                            this.peek_pointer_moved(e, cx);
                        }))
                        .child(Self::peek_entering(body)),
                )
                .with_priority(1)
                .into_any_element(),
            );
        }
        let serial = self.peek.ghost?;
        let body = self.peek_body(cx);
        let travel = Workspace::drawer_travel();
        Some(
            deferred(
                frame()
                    .debug_selector(|| "sidebar-leaving".to_owned())
                    .child(gpui::AnimationExt::with_animation(
                        body,
                        ElementId::NamedInteger("sidebar-peek-out".into(), serial),
                        crate::motion::exit(),
                        move |el, t| crate::motion::slide_out(el, t, -travel, 0.),
                    ))
                    // Inert while it fades: a cover takes the pointer.
                    .child(
                        div()
                            .id("sidebar-peek-cover")
                            .absolute()
                            .top_0()
                            .left_0()
                            .size_full()
                            .occlude(),
                    ),
            )
            .with_priority(1)
            .into_any_element(),
        )
    }

    /// The open-over-the-content sidebar sliding out from behind the column of icons, its right
    /// edge starting at the column's ([`motion::drawer`](crate::motion::drawer)).
    fn peek_entering(body: gpui::Div) -> AnyElement {
        if !crate::motion::enabled() {
            return body.into_any_element();
        }
        let travel = Workspace::drawer_travel();
        gpui::AnimationExt::with_animation(
            body,
            "sidebar-peek-in",
            crate::motion::drawer(),
            move |el, t| crate::motion::slide_in(el, t, -travel, 0.),
        )
        .into_any_element()
    }

    fn peek_body(&self, cx: &mut Context<Self>) -> gpui::Div {
        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(theme::frame_solid())
            .border_r_1()
            .border_color(theme::line())
            .shadow(theme::elev_float())
            .children(self.render_brand_row(cx).map(|row| row.h(theme::h_bar())))
            .children(
                Self::home_sticky(cx)
                    .then(|| self.render_home_button(false, cx))
                    .flatten(),
            )
            .child(self.render_places_and_tabs(cx))
    }
}
