//! The title-bar editor's body, Maguro-style: the row itself drawn as the title bar draws it
//! (icons in one line, separators as hairlines), one hint line, and the palette of buttons not
//! on the row as a grid of equal cards. There are no × or + controls: a button joins the row
//! by being dragged onto the band, moves by being dragged along it, and leaves by being
//! dragged off it. Every edit lands on the editor's draft (`toolbar_editor.rs`); the stored
//! layout changes only when Done is pressed.

use gpui::{
    ClickEvent, Context, CursorStyle, DragMoveEvent, IntoElement, ScrollHandle, SharedString,
    Window, div, prelude::*,
};
use rust_i18n::t;

use super::{TooltipBelowExt as _, Workspace};
use crate::a11y::A11yExt as _;
use crate::assets::Icon;
use crate::components::{Button, ButtonSize, ButtonVariant, icon_element};
use crate::key_reorder::{self, KeyMove};
use crate::theme::{self, UiFont as _};
use crate::title_menu_layout::{self, TitleCmd, TitleItem};

/// Which stop the keyboard is on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum TitleCursor {
    /// A button or separator on the band, by its index.
    Item(usize),
    /// A palette card.
    Palette(TitleCmd),
    /// The palette's separator card.
    Sep,
    /// "Use default".
    Reset,
    /// "Done".
    Done,
}

/// What is being dragged: a button already on the band, a palette command, or a separator.
#[derive(Clone, Copy, Debug)]
pub(crate) enum TitleDrag {
    Bar(usize),
    Palette(TitleCmd),
    Separator,
}

/// The band's height, as the title bar's row sits in it.
const BAND_H: f32 = 56.;
/// A band button: square, icon only, as on the title bar.
const ITEM_W: f32 = 36.;
/// A separator's slot on the band: the hairline with room to grab it.
const SEP_W: f32 = 20.;
/// Between band items.
const BAND_GAP: f32 = 4.;
/// Inside the band's ends.
const BAND_PAD: f32 = 12.;
/// A palette card.
const CARD_W: f32 = 88.;
const CARD_H: f32 = 66.;
/// Palette cards in a row at the panel's full width (800 less its padding): how far Up and
/// Down move the keyboard in the palette.
pub(super) const PALETTE_COLS: usize = 8;

/// The ghost that follows the pointer.
struct TitleGhost {
    icon: Icon,
}

impl gpui::Render for TitleGhost {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .items_center()
            .justify_center()
            .size(theme::scaled_px(ITEM_W))
            .rounded(theme::r_8())
            .bg(theme::overlay())
            .border_1()
            .border_color(theme::signal_line())
            .shadow(theme::elev_float())
            .child(icon_svg(self.icon))
    }
}

/// The editor's body: the band, the hint, the palette grid, then "Use default" and "Done".
/// `caret` is the insertion slot a drag over the band would land in, drawn as a signal bar
/// in the gap; `None` while nothing is dragged over it.
pub(super) fn section(
    items: &[TitleItem],
    palette: &[TitleCmd],
    cursor: Option<TitleCursor>,
    caret: Option<usize>,
    scroll: &ScrollHandle,
    ring: bool,
    cx: &Context<Workspace>,
) -> gpui::Stateful<gpui::Div> {
    let item_at = match cursor {
        Some(TitleCursor::Item(ix)) => Some(ix),
        _ => None,
    };
    let palette_at = match cursor {
        Some(TitleCursor::Palette(cmd)) => Some(cmd),
        _ => None,
    };
    div()
        .id("toolbar-section")
        .debug_selector(|| "toolbar-section".to_owned())
        .a11y(gpui::Role::Group, t!("toolbar.section"))
        .flex()
        .flex_col()
        .gap(theme::s_12())
        .w_full()
        .child(band(items, item_at, caret, scroll, ring, cx))
        .child(hint(cx))
        .child(palette_grid(
            palette,
            palette_at,
            matches!(cursor, Some(TitleCursor::Sep)),
            ring,
            cx,
        ))
        .child(actions(
            matches!(cursor, Some(TitleCursor::Reset)),
            matches!(cursor, Some(TitleCursor::Done)),
            ring,
            cx,
        ))
}

/// The one hint line. Dropping a band button on it takes the button off the row, as dropping
/// it on the palette does: anywhere off the band removes.
fn hint(cx: &Context<Workspace>) -> gpui::Stateful<gpui::Div> {
    div()
        .id("toolbar-hint")
        .debug_selector(|| "toolbar-hint".to_owned())
        .text_size(theme::fs_12())
        .text_color(theme::text_muted())
        .ui_font()
        .on_drop(cx.listener(|this, drag: &TitleDrag, _, cx| {
            this.toolbar_drop_off(*drag, cx);
        }))
        .child(t!("toolbar.hint"))
}

/// The row as the title bar draws it: one line of icons that scrolls sideways instead of
/// wrapping, separators as hairlines, names on the tooltip below each button.
fn band(
    items: &[TitleItem],
    item_at: Option<usize>,
    caret: Option<usize>,
    scroll: &ScrollHandle,
    ring: bool,
    cx: &Context<Workspace>,
) -> gpui::Stateful<gpui::Div> {
    let widths: Vec<f32> = items.iter().copied().map(item_width).collect();
    let scale = theme::scale_pct() as f32 / 100.;
    let (gap, pad) = (BAND_GAP * scale, BAND_PAD * scale);
    let widths: Vec<f32> = widths.iter().map(|w| w * scale).collect();
    let handle = scroll.clone();
    let mut row = div()
        .id("toolbar-bar")
        .debug_selector(|| "toolbar-bar".to_owned())
        .a11y(gpui::Role::Toolbar, t!("toolbar.section"))
        .flex()
        .items_center()
        .gap(theme::scaled_px(BAND_GAP))
        .px(theme::scaled_px(BAND_PAD))
        .h(theme::scaled_px(BAND_H))
        .rounded(theme::r_8())
        .bg(theme::card())
        .border_1()
        .border_color(theme::line())
        .overflow_x_scroll()
        .track_scroll(scroll)
        .on_drag_move(
            cx.listener(move |this, event: &DragMoveEvent<TitleDrag>, _, cx| {
                // The slot under the pointer, or none once it leaves the band. The scroll
                // offset is negative as the row slides left, so the content x is the pointer's
                // x in the band less the offset.
                let slot = event.bounds.contains(&event.event.position).then(|| {
                    let x = f32::from(
                        event.event.position.x - event.bounds.origin.x - handle.offset().x,
                    );
                    insert_slot(&widths, gap, pad, x)
                });
                this.toolbar_caret(slot, cx);
            }),
        )
        .on_drop(cx.listener(|this, drag: &TitleDrag, _, cx| {
            this.toolbar_drop_on_band(*drag, cx);
        }));
    let count = items.len();
    let mut sep_n = 0usize;
    for (ix, item) in items.iter().copied().enumerate() {
        if caret == Some(ix) {
            row = row.child(caret_bar());
        }
        let here = item_at == Some(ix);
        match item {
            TitleItem::Separator => {
                row = row.child(sep_card(ix, sep_n, here, ring, count, cx));
                // nth is the separator's own count, so its id stays unique.
                sep_n += 1;
            }
            TitleItem::Cmd(cmd) => {
                row = row.child(bar_card(cmd, ix, here, ring, count, cx));
            }
        }
    }
    if caret == Some(count) {
        row = row.child(caret_bar());
    }
    row
}

/// The signal bar in the gap a drop would land in.
fn caret_bar() -> gpui::Stateful<gpui::Div> {
    div()
        .id("toolbar-caret")
        .debug_selector(|| "toolbar-caret".to_owned())
        .flex_none()
        .w(theme::scaled_px(2.))
        .h(theme::scaled_px(32.))
        .rounded(theme::r_4())
        .bg(theme::signal())
}

/// One band button: the icon alone, its full name on the tooltip below it.
fn bar_card(
    cmd: TitleCmd,
    index: usize,
    here: bool,
    ring: bool,
    count: usize,
    cx: &Context<Workspace>,
) -> gpui::Stateful<gpui::Div> {
    let name = cmd.label().into_owned();
    let position = key_reorder::position_text(index, count.max(1));
    let label: SharedString = t!("layout.moved", name = name.as_str(), position = position).into();
    div()
        .id(cmd.editor_id())
        .debug_selector(move || cmd.editor_id().to_owned())
        .a11y(gpui::Role::Button, label)
        .flex_none()
        .size(theme::scaled_px(ITEM_W))
        .flex()
        .items_center()
        .justify_center()
        .rounded(theme::r_8())
        .cursor(CursorStyle::OpenHand)
        .when(here, |d| d.bg(theme::signal_wash()))
        .when(here && ring, |d| d.shadow(theme::focus_ring()))
        .when(here, gpui::StatefulInteractiveElement::a11y_focus_override)
        .hover(|s| s.bg(theme::wash()))
        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
            this.focus_title_at(index, cx);
        }))
        .tooltip_below_over_editor(name)
        .on_drag(TitleDrag::Bar(index), move |_, _, _, cx| {
            cx.new(|_| TitleGhost { icon: cmd.icon() })
        })
        .child(icon_svg(cmd.icon()))
}

/// A separator on the band: a hairline in a slot wide enough to grab.
fn sep_card(
    index: usize,
    nth: usize,
    here: bool,
    ring: bool,
    count: usize,
    cx: &Context<Workspace>,
) -> gpui::Stateful<gpui::Div> {
    let id = sep_id(nth);
    let name = t!("toolbar.separator").into_owned();
    let position = key_reorder::position_text(index, count.max(1));
    let label: SharedString = t!("layout.moved", name = name.as_str(), position = position).into();
    div()
        .id(id)
        .debug_selector(move || id.to_owned())
        .a11y(gpui::Role::Button, label)
        .flex_none()
        .w(theme::scaled_px(SEP_W))
        .h(theme::scaled_px(ITEM_W))
        .flex()
        .items_center()
        .justify_center()
        .rounded(theme::r_8())
        .cursor(CursorStyle::OpenHand)
        .when(here, |d| d.bg(theme::signal_wash()))
        .when(here && ring, |d| d.shadow(theme::focus_ring()))
        .when(here, gpui::StatefulInteractiveElement::a11y_focus_override)
        .hover(|s| s.bg(theme::wash()))
        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
            this.focus_title_at(index, cx);
        }))
        .tooltip_below_over_editor(name)
        .on_drag(TitleDrag::Bar(index), |_, _, _, cx| {
            cx.new(|_| TitleGhost { icon: Icon::More })
        })
        .child(
            div()
                .w(theme::scaled_px(1.))
                .h(theme::scaled_px(22.))
                .bg(theme::line_strong()),
        )
}

/// The palette: every button not on the band, and always a separator, as equal cards.
/// Dropping a band button here takes it off the row.
fn palette_grid(
    palette: &[TitleCmd],
    palette_at: Option<TitleCmd>,
    sep_on: bool,
    ring: bool,
    cx: &Context<Workspace>,
) -> gpui::Stateful<gpui::Div> {
    let mut grid = div()
        .id("toolbar-palette")
        .debug_selector(|| "toolbar-palette".to_owned())
        .a11y(gpui::Role::Group, t!("toolbar.palette"))
        .flex()
        .flex_wrap()
        .gap(theme::s_8())
        .on_drop(cx.listener(|this, drag: &TitleDrag, _, cx| {
            this.toolbar_drop_off(*drag, cx);
        }));
    for cmd in palette.iter().copied() {
        grid = grid.child(palette_card(cmd, palette_at == Some(cmd), ring, cx));
    }
    grid.child(separator_card(sep_on, ring, cx))
}

/// The shared shape of a palette card: icon over its name on one truncated line, the whole
/// name on the tooltip below the card. A click only puts the keyboard on it; dragging (or Enter) adds it.
fn palette_shell(id: &'static str, here: bool, ring: bool) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .debug_selector(move || id.to_owned())
        .flex_none()
        .w(theme::scaled_px(CARD_W))
        .h(theme::scaled_px(CARD_H))
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(theme::s_4())
        .rounded(theme::r_8())
        .bg(theme::card())
        .border_1()
        .border_color(if here { theme::signal() } else { theme::line() })
        .cursor(CursorStyle::OpenHand)
        .when(here && ring, |d| d.shadow(theme::focus_ring()))
        .when(here, gpui::StatefulInteractiveElement::a11y_focus_override)
        .hover(|s| s.bg(theme::wash()).border_color(theme::signal_line()))
}

fn palette_name(name: &str) -> gpui::Div {
    div()
        .max_w(theme::scaled_px(CARD_W - 8.))
        .truncate()
        .text_size(theme::fs_12())
        .text_color(theme::text())
        .ui_font()
        .child(name.to_owned())
}

fn palette_card(
    cmd: TitleCmd,
    here: bool,
    ring: bool,
    cx: &Context<Workspace>,
) -> gpui::Stateful<gpui::Div> {
    let name = cmd.label().into_owned();
    palette_shell(cmd.palette_id(), here, ring)
        .a11y(gpui::Role::Button, t!("toolbar.add", name = name.as_str()))
        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
            this.focus_palette_at(cmd, cx);
        }))
        .tooltip_below_over_editor(name.clone())
        .on_drag(TitleDrag::Palette(cmd), move |_, _, _, cx| {
            cx.new(|_| TitleGhost { icon: cmd.icon() })
        })
        .child(icon_svg(cmd.icon()))
        .child(palette_name(&name))
}

fn separator_card(here: bool, ring: bool, cx: &Context<Workspace>) -> gpui::Stateful<gpui::Div> {
    let name = t!("toolbar.separator").into_owned();
    palette_shell("toolbar-add-separator", here, ring)
        .a11y(gpui::Role::Button, t!("toolbar.add", name = name.as_str()))
        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
            this.focus_title_sep(cx);
        }))
        .tooltip_below_over_editor(name.clone())
        .on_drag(TitleDrag::Separator, |_, _, _, cx| {
            cx.new(|_| TitleGhost { icon: Icon::More })
        })
        .child(
            div()
                .w(theme::scaled_px(1.))
                .h(theme::scaled_px(18.))
                .bg(theme::line_strong()),
        )
        .child(palette_name(&name))
}

/// "Use default" on the left, "Done" on the right.
fn actions(reset_on: bool, done_on: bool, ring: bool, cx: &Context<Workspace>) -> gpui::Div {
    let reset = Button::new("toolbar-reset", t!("toolbar.reset"))
        .size(ButtonSize::Regular)
        .variant(ButtonVariant::Subtle)
        .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
            this.focus_title_reset(cx);
            this.ask_toolbar_reset(window, cx);
        }))
        .into_div()
        .when(reset_on && ring, |d| d.shadow(theme::focus_ring()))
        .when(
            reset_on,
            gpui::StatefulInteractiveElement::a11y_focus_override,
        );
    let done = Button::new("toolbar-done", t!("layout.done"))
        .size(ButtonSize::Regular)
        .variant(ButtonVariant::Primary)
        .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
            this.focus_title_done(cx);
            this.finish_layout_edit(window, cx);
        }))
        .into_div()
        .when(done_on && ring, |d| d.shadow(theme::focus_ring()))
        .when(
            done_on,
            gpui::StatefulInteractiveElement::a11y_focus_override,
        );
    div()
        .flex()
        .items_center()
        .justify_between()
        .w_full()
        .child(reset)
        .child(done)
}

fn icon_svg(icon: Icon) -> gpui::AnyElement {
    icon_element(icon, theme::icon(), theme::text())
}

/// A band item's width at 100%: buttons are square, a separator's slot is narrower.
fn item_width(item: TitleItem) -> f32 {
    match item {
        TitleItem::Cmd(_) => ITEM_W,
        TitleItem::Separator => SEP_W,
    }
}

/// The insertion slot for a pointer at content x `x` on the band: the gap before the first
/// item whose center is right of the pointer, or past the last item. `widths` are the items'
/// widths in order, `gap` sits between them, and `pad` before the first. Dropping is by gap,
/// never onto a card: left of a card's center inserts before it, right of it after it.
pub(super) fn insert_slot(widths: &[f32], gap: f32, pad: f32, x: f32) -> usize {
    let mut left = pad;
    for (ix, width) in widths.iter().enumerate() {
        if x < left + width / 2. {
            return ix;
        }
        left += width + gap;
    }
    widths.len()
}

fn item_name(item: TitleItem) -> String {
    match item {
        TitleItem::Cmd(cmd) => cmd.label().into_owned(),
        TitleItem::Separator => t!("toolbar.separator").into_owned(),
    }
}

/// What a draft edit did: where the keyboard lands, and what screen readers are told.
pub(super) struct EditOutcome {
    pub(super) cursor: Option<TitleCursor>,
    pub(super) said: Option<String>,
}

fn outcome(cursor: Option<TitleCursor>, said: String) -> EditOutcome {
    EditOutcome {
        cursor,
        said: Some(said),
    }
}

/// Drops `drag` in the gap at `at` on the band: a band button moves there, a palette button
/// or separator joins there. `None` when nothing changed (its own gap, already on the row).
pub(super) fn drop_at(
    items: &mut Vec<TitleItem>,
    drag: TitleDrag,
    at: usize,
) -> Option<EditOutcome> {
    match drag {
        TitleDrag::Bar(from) => {
            let name = items.get(from).copied().map(item_name)?;
            if !title_menu_layout::move_to(items, from, at) {
                return None;
            }
            let dest = if from < at { at - 1 } else { at };
            let position = key_reorder::position_text(dest, items.len());
            Some(outcome(
                Some(TitleCursor::Item(dest)),
                t!("layout.moved", name = name, position = position).into_owned(),
            ))
        }
        TitleDrag::Palette(cmd) => {
            let at = at.min(items.len());
            if !title_menu_layout::insert_cmd(items, cmd, at) {
                return None;
            }
            Some(outcome(
                Some(TitleCursor::Item(at)),
                t!("toolbar.added", name = cmd.label()).into_owned(),
            ))
        }
        TitleDrag::Separator => {
            let at = at.min(items.len());
            title_menu_layout::insert_sep(items, at);
            Some(outcome(
                Some(TitleCursor::Item(at)),
                t!("toolbar.added", name = t!("toolbar.separator")).into_owned(),
            ))
        }
    }
}

/// Drops `drag` off the band: a band button leaves the row. A palette drag dropped back on
/// the palette changes nothing.
pub(super) fn drop_off(items: &mut Vec<TitleItem>, drag: TitleDrag) -> Option<EditOutcome> {
    let TitleDrag::Bar(index) = drag else {
        return None;
    };
    remove_item(items, index)
}

/// Takes the item at `index` off the row (the keyboard's Delete, and a drop off the band).
/// The keyboard lands on what took its place, or the new last item.
pub(super) fn remove_item(items: &mut Vec<TitleItem>, index: usize) -> Option<EditOutcome> {
    let name = items.get(index).copied().map(item_name)?;
    if !title_menu_layout::remove_at(items, index) {
        return None;
    }
    let cursor = (!items.is_empty()).then(|| TitleCursor::Item(index.min(items.len() - 1)));
    Some(outcome(
        cursor,
        t!("toolbar.removed", name = name).into_owned(),
    ))
}

/// Adds `cmd` at the end of the row (the keyboard's Enter on its palette card).
pub(super) fn add_cmd(items: &mut Vec<TitleItem>, cmd: TitleCmd) -> Option<EditOutcome> {
    let end = items.len();
    drop_at(items, TitleDrag::Palette(cmd), end)
}

/// Adds a separator at the end of the row. The keyboard stays on the separator card, which
/// is always offered, so another can follow.
pub(super) fn add_separator(items: &mut Vec<TitleItem>) -> EditOutcome {
    let end = items.len();
    title_menu_layout::insert_sep(items, end);
    outcome(
        Some(TitleCursor::Sep),
        t!("toolbar.added", name = t!("toolbar.separator")).into_owned(),
    )
}

/// Moves the band item at `index` with the keyboard (Alt+Shift+arrow, as in the other
/// reorderable lists). The keyboard stays on it.
pub(super) fn shift_item(
    items: &mut Vec<TitleItem>,
    index: usize,
    to: KeyMove,
) -> Option<EditOutcome> {
    let at = title_menu_layout::shift(items, index, to)?;
    let name = item_name(items[at]);
    let position = key_reorder::position_text(at, items.len());
    Some(outcome(
        Some(TitleCursor::Item(at)),
        t!("layout.moved", name = name, position = position).into_owned(),
    ))
}

const SEP_IDS: [&str; 8] = [
    "toolbar-sep-0",
    "toolbar-sep-1",
    "toolbar-sep-2",
    "toolbar-sep-3",
    "toolbar-sep-4",
    "toolbar-sep-5",
    "toolbar-sep-6",
    "toolbar-sep-7",
];

fn sep_id(nth: usize) -> &'static str {
    SEP_IDS.get(nth).copied().unwrap_or("toolbar-sep-7")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row() -> Vec<TitleItem> {
        title_menu_layout::default_items()
    }

    #[test]
    fn the_slot_is_the_gap_beside_the_pointer() {
        // Three 36-wide buttons, 4 apart, 12 of padding: centers at 30, 70, 110.
        let widths = [36., 36., 36.];
        assert_eq!(insert_slot(&widths, 4., 12., 0.), 0, "before the first");
        assert_eq!(insert_slot(&widths, 4., 12., 29.), 0, "left of center");
        assert_eq!(insert_slot(&widths, 4., 12., 31.), 1, "right of center");
        assert_eq!(insert_slot(&widths, 4., 12., 50.), 1, "in the gap");
        assert_eq!(insert_slot(&widths, 4., 12., 69.), 1);
        assert_eq!(insert_slot(&widths, 4., 12., 71.), 2);
        assert_eq!(insert_slot(&widths, 4., 12., 500.), 3, "past the end");
        assert_eq!(insert_slot(&[], 4., 12., 0.), 0, "an empty band");
    }

    #[test]
    fn a_separator_slot_is_narrower_than_a_button() {
        // Button, separator, button: centers at 30, 62, 94.
        let widths = [ITEM_W, SEP_W, ITEM_W];
        assert_eq!(insert_slot(&widths, BAND_GAP, BAND_PAD, 61.), 1);
        assert_eq!(insert_slot(&widths, BAND_GAP, BAND_PAD, 63.), 2);
        assert_eq!(insert_slot(&widths, BAND_GAP, BAND_PAD, 93.), 2);
        assert_eq!(insert_slot(&widths, BAND_GAP, BAND_PAD, 95.), 3);
    }

    /// Dropping a band button in the gap after the last one appends it.
    #[test]
    fn a_drop_in_the_last_gap_appends() {
        let mut items = row();
        let end = items.len();
        let done = drop_at(&mut items, TitleDrag::Bar(0), end).expect("it moves");
        assert_eq!(done.cursor, Some(TitleCursor::Item(end - 1)));
        assert_eq!(
            items.last().copied(),
            Some(TitleItem::Cmd(TitleCmd::NewFolder))
        );
    }

    #[test]
    fn drops_at_the_other_edges_stay_in_range() {
        let mut items = row();
        // In the first gap: Paste (index 2) goes to the front.
        assert!(drop_at(&mut items, TitleDrag::Bar(2), 0).is_some());
        assert_eq!(
            items.first().copied(),
            Some(TitleItem::Cmd(TitleCmd::Paste))
        );
        // Its own gaps (before and after itself) change nothing.
        let before = items.clone();
        assert!(drop_at(&mut items, TitleDrag::Bar(0), 0).is_none());
        assert!(drop_at(&mut items, TitleDrag::Bar(0), 1).is_none());
        assert_eq!(items, before);
        // Past the end is refused for a move, clamped for an insert.
        let end = items.len();
        assert!(drop_at(&mut items, TitleDrag::Bar(0), end + 5).is_none());
        assert_eq!(items, before);
        assert!(drop_at(&mut items, TitleDrag::Palette(TitleCmd::CopyPath), end + 5).is_some());
        assert_eq!(
            items.last().copied(),
            Some(TitleItem::Cmd(TitleCmd::CopyPath))
        );
        // Already on the row: not added again.
        assert!(drop_at(&mut items, TitleDrag::Palette(TitleCmd::CopyPath), 0).is_none());
        let end = items.len();
        assert!(drop_at(&mut items, TitleDrag::Separator, end).is_some());
        assert_eq!(items.last().copied(), Some(TitleItem::Separator));
    }

    #[test]
    fn dropping_off_the_band_removes_only_band_buttons() {
        let mut items = row();
        let sort = items
            .iter()
            .position(|item| *item == TitleItem::Cmd(TitleCmd::Sort))
            .unwrap();
        let done = drop_off(&mut items, TitleDrag::Bar(sort)).expect("it leaves");
        assert!(!items.contains(&TitleItem::Cmd(TitleCmd::Sort)));
        assert_eq!(done.cursor, Some(TitleCursor::Item(sort)));
        let before = items.clone();
        assert!(drop_off(&mut items, TitleDrag::Palette(TitleCmd::Sort)).is_none());
        assert!(drop_off(&mut items, TitleDrag::Separator).is_none());
        assert_eq!(items, before);
    }

    #[test]
    fn the_keyboard_adds_removes_and_moves() {
        let mut items = row();
        let done = add_cmd(&mut items, TitleCmd::CopyPath).expect("added at the end");
        assert_eq!(
            done.cursor,
            Some(TitleCursor::Item(items.len() - 1)),
            "the keyboard lands on the new button"
        );
        assert!(
            add_cmd(&mut items, TitleCmd::CopyPath).is_none(),
            "already on"
        );
        let done = add_separator(&mut items);
        assert_eq!(done.cursor, Some(TitleCursor::Sep), "and stays offered");
        let done = remove_item(&mut items, 0).expect("the first leaves");
        assert_eq!(done.cursor, Some(TitleCursor::Item(0)));
        let done = shift_item(&mut items, 0, KeyMove::Later).expect("it moves right");
        assert_eq!(done.cursor, Some(TitleCursor::Item(1)));
        assert!(shift_item(&mut items, 0, KeyMove::Earlier).is_none());
        // Removing the last item leaves the keyboard nowhere on the band.
        let mut only = vec![TitleItem::Cmd(TitleCmd::Paste)];
        let done = remove_item(&mut only, 0).expect("it leaves");
        assert_eq!(done.cursor, None);
        assert!(only.is_empty());
    }
}
