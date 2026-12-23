//! Settings › Browsing › View and sort and Details view: the view and sort of folders that don't
//! remember their own, the folders' own views, and the details columns.

use std::borrow::Cow;

use gpui::{
    AnyElement, App, ClickEvent, Context, SharedString, WeakEntity, Window, div, prelude::*,
};
use rust_i18n::t;

use super::rows::{card, choice, readable, set, sub_row, switch, text_button, two_controls};
use super::{Page, SettingsPanel};
use crate::a11y::A11yExt as _;
use crate::assets::Icon;
use crate::explorer::{IconSize, ViewMode};
use crate::keynav::KeyStop as _;
use crate::prefs::Col;
use crate::settings::{FolderOrder, Settings, SettingsStore, SortBy};
use crate::theme;

/// What a folder can open in, as the default view offers it: the view, and for icons their size
/// (#477). Stored as the two settings `default_view` and `default_icon_size`, so a file written
/// before the sizes were offered reads the same.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::workspace) enum DefaultView {
    Details,
    /// The List view (#364).
    List,
    Icons(IconSize),
    Columns,
    /// The photo wall (#289), its pictures at the icon size's width.
    Photos,
}

impl DefaultView {
    /// What `s` holds: icons at a size that isn't one of the four named ones (a file edited by
    /// hand) matches no option.
    pub(in crate::workspace) const fn of(s: &Settings) -> Self {
        match s.default_view {
            ViewMode::Details => Self::Details,
            ViewMode::List => Self::List,
            ViewMode::Icons => Self::Icons(s.default_icon_size),
            ViewMode::Columns => Self::Columns,
            ViewMode::Photos => Self::Photos,
        }
    }

    /// Stores the pick. Details, List, Columns and Photos leave the icon size as it was, so it
    /// comes back when icons are picked again.
    pub(in crate::workspace) const fn store(self, s: &mut Settings) {
        match self {
            Self::Details => s.default_view = ViewMode::Details,
            Self::List => s.default_view = ViewMode::List,
            Self::Icons(size) => {
                s.default_view = ViewMode::Icons;
                s.default_icon_size = size;
            }
            Self::Columns => s.default_view = ViewMode::Columns,
            Self::Photos => s.default_view = ViewMode::Photos,
        }
    }
}

/// The views a folder can open in.
pub(super) fn default_view_options() -> [(DefaultView, Cow<'static, str>); 8] {
    [
        (DefaultView::Details, t!("settings.view_details")),
        (DefaultView::List, t!("view.list")),
        (
            DefaultView::Icons(IconSize::EXTRA_LARGE),
            t!("menu.view_icons_xl"),
        ),
        (
            DefaultView::Icons(IconSize::LARGE),
            t!("settings.view_icons"),
        ),
        (
            DefaultView::Icons(IconSize::MEDIUM),
            t!("menu.view_icons_medium"),
        ),
        (
            DefaultView::Icons(IconSize::SMALL),
            t!("menu.view_icons_small"),
        ),
        (DefaultView::Columns, t!("settings.view_columns")),
        (DefaultView::Photos, t!("settings.view_photos")),
    ]
}

pub(super) fn default_view(p: &Page<'_>, _: &mut Context<SettingsPanel>) -> AnyElement {
    card(
        Icon::ViewList,
        t!("settings.default_view"),
        None,
        choice(
            "default-view",
            &default_view_options(),
            DefaultView::of(p.s),
            |st, v| v.store(st),
            p.ui,
        ),
    )
}

/// The columns a folder can be sorted by.
pub(super) fn sort_by_options() -> [(SortBy, Cow<'static, str>); 6] {
    [
        (SortBy::Name, t!("col.name")),
        (SortBy::Modified, t!("col.modified")),
        (SortBy::Type, t!("col.type")),
        (SortBy::Size, t!("col.size")),
        (SortBy::Created, t!("col.created")),
        (SortBy::Tags, t!("col.tags")),
    ]
}

/// The sort, with its direction and where folders go on lines under it.
pub(super) fn sort_by(p: &Page<'_>, _: &mut Context<SettingsPanel>) -> AnyElement {
    let s = p.s;
    card(
        Icon::Sort,
        t!("settings.sort_by"),
        // With per-folder memory on, the default reaches folders, not tabs
        Some(if s.remember_folder_views {
            t!("settings.sort_by_desc_folders")
        } else {
            t!("settings.sort_by_desc")
        }),
        choice(
            "sort-by",
            &sort_by_options(),
            s.sort_by,
            |st, v| st.sort_by = v,
            p.ui,
        ),
    )
}

/// Up or down (`sort_descending`).
pub(super) fn direction_options() -> [(bool, Cow<'static, str>); 2] {
    [
        (false, t!("settings.ascending")),
        (true, t!("settings.descending")),
    ]
}

pub(super) fn sort_direction(p: &Page<'_>, _: &mut Context<SettingsPanel>) -> AnyElement {
    sub_row(
        t!("settings.sort_direction"),
        choice(
            "sort-direction",
            &direction_options(),
            p.s.sort_descending,
            |st, v| st.sort_descending = v,
            p.ui,
        ),
    )
}

/// The "Folders" dropdown's options (#499): before files (File Explorer), always first, mixed.
pub(super) fn folder_order_options() -> [(FolderOrder, Cow<'static, str>); 3] {
    [
        (FolderOrder::First, t!("settings.folders_first")),
        (
            FolderOrder::AlwaysFirst,
            t!("settings.folders_always_first"),
        ),
        (FolderOrder::Mixed, t!("settings.folders_mixed")),
    ]
}

pub(super) fn folder_order(p: &Page<'_>, _: &mut Context<SettingsPanel>) -> AnyElement {
    sub_row(
        t!("settings.folders"),
        choice(
            "folders",
            &folder_order_options(),
            p.s.folders,
            |st, v| st.folders = v,
            p.ui,
        ),
    )
}

/// "Remember view for each folder": the switch, and next to it a way to forget every folder.
/// The button only shows while something is remembered, so pressing it visibly does something.
pub(super) fn folder_views(p: &Page<'_>, cx: &mut Context<SettingsPanel>) -> AnyElement {
    let remembered = crate::folder_views::FolderViewStore::global(cx)
        .read(cx)
        .len();
    let reset = if remembered > 0 {
        text_button(
            "reset-folder-views",
            t!("settings.folder_views_reset"),
            |_: &ClickEvent, _, cx: &mut App| {
                let store = crate::folder_views::FolderViewStore::global(cx);
                store.update(cx, crate::folder_views::FolderViewStore::clear);
            },
        )
    } else {
        div()
            .text_size(theme::fs_12())
            .text_color(theme::text_subtle())
            .child(readable(t!("settings.folder_views_none").into_owned()))
            .into_any_element()
    };
    card(
        Icon::Folder,
        t!("settings.folder_views"),
        Some(t!("settings.folder_views_desc")),
        two_controls(
            reset,
            theme::s_12(),
            switch("folder-views", p.s.remember_folder_views, |st| {
                st.remember_folder_views = !st.remember_folder_views;
            }),
        ),
    )
}

pub(super) fn columns(p: &Page<'_>, cx: &mut Context<SettingsPanel>) -> AnyElement {
    div()
        .debug_selector(|| "columns-card".to_owned())
        .child(card(
            Icon::ViewColumns,
            t!("settings.columns"),
            Some(t!("settings.columns_desc")),
            column_toggles(p, cx),
        ))
        .into_any_element()
}

/// Short or full dates, each with the time now written that way.
pub(super) fn dates_options() -> [(bool, Cow<'static, str>); 2] {
    [
        (false, crate::prefs::dates_label(false)),
        (true, crate::prefs::dates_label(true)),
    ]
}

pub(super) fn dates(p: &Page<'_>, _: &mut Context<SettingsPanel>) -> AnyElement {
    card(
        Icon::Info,
        t!("settings.dates"),
        None,
        choice(
            "dates",
            &dates_options(),
            p.s.full_dates,
            |st, v| st.full_dates = v,
            p.ui,
        ),
    )
}

/// 1024 or 1000 bytes to a kilobyte.
pub(super) fn size_units_options() -> [(bool, Cow<'static, str>); 2] {
    [
        (false, t!("settings.size_units_binary")),
        (true, t!("settings.size_units_decimal")),
    ]
}

pub(super) fn size_units(p: &Page<'_>, _: &mut Context<SettingsPanel>) -> AnyElement {
    card(
        Icon::Dimensions,
        t!("settings.size_units"),
        None,
        choice(
            "size-units",
            &size_units_options(),
            p.s.decimal_sizes,
            |st, v| st.decimal_sizes = v,
            p.ui,
        ),
    )
}

pub(super) fn kb_sizes(p: &Page<'_>, _: &mut Context<SettingsPanel>) -> AnyElement {
    card(
        Icon::Dimensions,
        t!("settings.kb_sizes"),
        Some(t!("settings.kb_sizes_desc")),
        switch("kb-sizes", p.s.kb_sizes, |st| st.kb_sizes = !st.kb_sizes),
    )
}

pub(super) fn group_rows(p: &Page<'_>, _: &mut Context<SettingsPanel>) -> AnyElement {
    card(
        Icon::ViewList,
        t!("settings.group_rows"),
        Some(t!("settings.group_rows_desc")),
        switch("group-rows", p.s.group_rows, |st| {
            st.group_rows = !st.group_rows;
        }),
    )
}

pub(super) fn details_tree(p: &Page<'_>, _: &mut Context<SettingsPanel>) -> AnyElement {
    card(
        Icon::Subfolders,
        t!("settings.details_tree"),
        Some(t!("settings.details_tree_desc")),
        switch("details-tree", p.s.details_tree, |st| {
            st.details_tree = !st.details_tree;
        }),
    )
}

/// The key context of a column's label while it has the keyboard.
const COLUMN_CONTEXT: &str = "ColumnLabel";

/// A column's label moves with Alt or Shift+Alt and the arrows, Home or End (#2229), as the rows
/// of Settings › Context menu's order do; the labels sit side by side, so Left and Right move one
/// too.
pub(super) fn bind_keys(cx: &mut App) {
    use crate::key_reorder::Layout;
    crate::key_reorder::bind_alt_keys(cx, COLUMN_CONTEXT, Layout::Tiles);
    crate::key_reorder::bind_keys(cx, COLUMN_CONTEXT, Layout::Tiles);
}

/// The columns' labels while one is moved (#2229): the one dragged, where it would land, and what
/// screen readers were told of the last move by key.
#[derive(Default)]
pub(super) struct ColumnMoves {
    /// The column whose label is dragged.
    lifted: Option<Col>,
    /// The label the pointer is over, and whether on its far half: the dragged one lands after it.
    target: Option<(Col, bool)>,
    said: Option<String>,
    /// Counts the moves, so the same words told twice in a row are read twice.
    turn: usize,
}

/// A column's label being dragged.
#[derive(Clone, Copy)]
struct DraggedColumn(Col);

/// What follows the pointer: the label, lifted off the card.
struct LiftedColumn {
    label: SharedString,
    on: bool,
    /// Where in the label it was taken.
    grabbed: gpui::Point<gpui::Pixels>,
}

impl Render for LiftedColumn {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        use crate::theme::UiFont as _;
        let label = column_colors(column_shape(div()), self.on).child(self.label.clone());
        let lifted = div()
            .rounded(theme::R_FULL)
            .bg(theme::overlay())
            .shadow(theme::elev_float())
            .ui_font()
            .child(label);
        crate::reorder::follow_pointer(self.grabbed, theme::s_24(), lifted)
    }
}

/// A column's label: a pill with the column's name.
fn column_shape<E: Styled>(el: E) -> E {
    el.h(theme::s_24())
        .px(theme::s_12())
        .flex()
        .items_center()
        .rounded(theme::R_FULL)
        .border_1()
        .text_size(theme::fs_12())
}

/// Its colors: filled with the accent while the column is shown.
fn column_colors<E: Styled>(el: E, on: bool) -> E {
    if on {
        el.bg(theme::signal_wash())
            .border_color(theme::signal_line())
            .text_color(theme::text())
    } else {
        el.border_color(theme::line_strong())
            .text_color(theme::text_subtle())
    }
}

/// The details columns in the order the details header has them (one setting, `column_order`,
/// which a drag of a header writes too), each a label that shows or hides it when clicked. A label
/// is dragged to another place as the rows of Settings › Context menu's order are (#2229): its
/// place left empty, a copy under the pointer, the insertion mark where it lands; from the
/// keyboard, Alt or Shift+Alt with the arrows, Home or End moves it, its new place told. The
/// header's right-click menu flips the same settings, and the header follows a move at once.
fn column_toggles(p: &Page<'_>, cx: &mut Context<SettingsPanel>) -> AnyElement {
    let s = p.s;
    let moves = &p.panel.column_moves;
    let weak = cx.entity().downgrade();
    let dragging = cx.has_active_drag();
    let lifted = moves.lifted.filter(|_| dragging);
    let order = crate::prefs::parse_order(&s.column_order);
    let count = order.len();
    // Where the label lands, beside the one under the pointer; not where it would stay.
    let mark = lifted
        .zip(moves.target)
        .filter(|(col, (over, after))| landing(&order, *col, *over, *after).is_some())
        .map(|(_, target)| target);
    let labels = order.iter().enumerate().map(|(ix, &col)| {
        let on = col.enabled_in(s);
        let label = SharedString::from(col.label().into_owned());
        let away = lifted == Some(col);
        let el = column_shape(
            div()
                .id(("col-chip", col as usize))
                .debug_selector(move || format!("col-chip {}", col.key())),
        )
        .a11y_toggle(label.clone(), on)
        .aria_position_in_set(ix + 1)
        .aria_size_of_set(count)
        .key_stop()
        .key_context(COLUMN_CONTEXT)
        .relative();
        // Lifted, its place stays, empty, and still says where the label lands over it.
        let el = if away {
            el.border_color(theme::line())
        } else {
            column_colors(el, on).when(!on && !dragging, |d| d.hover(|s| s.bg(theme::wash())))
        };
        let el = crate::reorder::draggable(el, false)
            .child(div().when(away, Styled::invisible).child(label.clone()))
            .when_some(mark.filter(|(over, _)| *over == col), |d, (_, after)| {
                d.child(crate::reorder::insertion_mark(true, !after))
            })
            .on_click(move |_, _, cx| {
                set(cx, |st| {
                    if let Some(on) = col.setting(st) {
                        *on = !*on;
                    }
                });
            });
        let start = weak.clone();
        let over = weak.clone();
        let el = el
            .on_drag(DraggedColumn(col), move |dragged, grabbed, _, cx| {
                lift(&start, dragged.0, cx);
                let label = label.clone();
                cx.new(|_| LiftedColumn { label, on, grabbed })
            })
            .on_drag_move(move |e: &gpui::DragMoveEvent<DraggedColumn>, _, cx| {
                if e.bounds.contains(&e.event.position) {
                    let after = e.event.position.x > e.bounds.center().x;
                    aim(&over, Some((col, after)), cx);
                }
            });
        let apply_move = |to: crate::key_reorder::KeyMove| {
            let weak = weak.clone();
            move |cx: &mut App| move_by_key(&weak, col, to, cx)
        };
        let (earlier, later, first, last) = (
            apply_move(crate::key_reorder::KeyMove::Earlier),
            apply_move(crate::key_reorder::KeyMove::Later),
            apply_move(crate::key_reorder::KeyMove::First),
            apply_move(crate::key_reorder::KeyMove::Last),
        );
        el.on_action(move |_: &crate::key_reorder::MoveEarlier, _, cx| earlier(cx))
            .on_action(move |_: &crate::key_reorder::MoveLater, _, cx| later(cx))
            .on_action(move |_: &crate::key_reorder::MoveFirst, _, cx| first(cx))
            .on_action(move |_: &crate::key_reorder::MoveLast, _, cx| last(cx))
    });
    let labels: Vec<gpui::Stateful<gpui::Div>> = labels.collect();
    let said = moves.said.clone();
    let (left, dropped) = (weak.clone(), weak);
    div()
        .id("column-chips")
        .debug_selector(|| "column-chips".to_owned())
        .a11y(gpui::Role::Group, t!("settings.columns"))
        .a11y_announce_each(moves.turn, move || said)
        .flex()
        .flex_wrap()
        .justify_end()
        .gap(theme::s_6())
        .children(labels)
        // Off the labels it lands nowhere; back over one, that says where.
        .on_drag_move(move |e: &gpui::DragMoveEvent<DraggedColumn>, _, cx| {
            if !e.bounds.contains(&e.event.position) {
                aim(&left, None, cx);
            }
        })
        .on_drop(move |dragged: &DraggedColumn, _, cx| let_go(&dropped, dragged.0, cx))
        .into_any_element()
}

/// The place `col` takes, let go beside the label of `over` (after it, or before it), in `order`;
/// `None` where it already is.
fn landing(order: &[Col], col: Col, over: Col, after: bool) -> Option<usize> {
    let from = order.iter().position(|c| *c == col)?;
    let gap = order.iter().position(|c| *c == over)? + usize::from(after);
    let place = if gap > from { gap - 1 } else { gap };
    (place != from).then_some(place)
}

/// The order the columns are in now.
fn column_order(cx: &mut App) -> [Col; Col::MOVABLE.len()] {
    crate::prefs::parse_order(&SettingsStore::global(cx).read(cx).settings.column_order)
}

/// Saves `order`, which the details header follows at once.
fn save_order(order: [Col; Col::MOVABLE.len()], cx: &mut App) {
    set(cx, move |st| {
        st.column_order = crate::prefs::order_keys(&order);
    });
}

/// A drag of `col`'s label starts: its place is left empty, and it lands nowhere yet.
fn lift(weak: &WeakEntity<SettingsPanel>, col: Col, cx: &mut App) {
    let _ = weak.update(cx, |panel, cx| {
        panel.column_moves.lifted = Some(col);
        panel.column_moves.target = None;
        cx.notify();
    });
}

/// Notes the label the dragged one would land beside, and draws the mark there; `None` while it
/// is over none.
fn aim(weak: &WeakEntity<SettingsPanel>, target: Option<(Col, bool)>, cx: &mut App) {
    let _ = weak.update(cx, |panel, cx| {
        if panel.column_moves.target != target {
            panel.column_moves.target = target;
            cx.notify();
        }
    });
}

/// `col`'s label was let go over the labels: it goes where the mark was.
fn let_go(weak: &WeakEntity<SettingsPanel>, col: Col, cx: &mut App) {
    let target = weak
        .update(cx, |panel, cx| {
            panel.column_moves.lifted = None;
            cx.notify();
            panel.column_moves.target.take()
        })
        .ok()
        .flatten();
    let Some((over, after)) = target else {
        return;
    };
    let order = column_order(cx);
    if let Some(place) = landing(&order, col, over, after) {
        save_order(crate::prefs::placed(order, col, place), cx);
    }
}

/// Alt or Shift+Alt with an arrow, Home or End on `col`'s label: it moves one place (or to an
/// end), as a drag there does, and keeps the keyboard; screen readers are told its new place.
fn move_by_key(
    weak: &WeakEntity<SettingsPanel>,
    col: Col,
    to: crate::key_reorder::KeyMove,
    cx: &mut App,
) {
    let order = column_order(cx);
    let Some(at) = order.iter().position(|c| *c == col) else {
        return;
    };
    let Some(place) = crate::key_reorder::target(at, order.len(), to) else {
        return;
    };
    save_order(crate::prefs::placed(order, col, place), cx);
    let said = crate::key_reorder::position_text(place, order.len());
    let _ = weak.update(cx, |panel, cx| {
        let moves = &mut panel.column_moves;
        moves.said = Some(said);
        moves.turn = moves.turn.wrapping_add(1);
        cx.notify();
    });
}

#[cfg(test)]
mod folder_order_tests {
    use super::*;

    /// #499: the Folders dropdown has three choices, each with its own words and value.
    #[test]
    fn the_folders_dropdown_has_three_options() {
        let options = folder_order_options();
        let values: Vec<FolderOrder> = options.iter().map(|(v, _)| *v).collect();
        assert_eq!(
            values,
            [
                FolderOrder::First,
                FolderOrder::AlwaysFirst,
                FolderOrder::Mixed
            ]
        );
        let mut labels: Vec<String> = options.iter().map(|(_, l)| l.to_string()).collect();
        assert!(labels.iter().all(|l| !l.is_empty()));
        labels.sort();
        labels.dedup();
        assert_eq!(labels.len(), 3, "three different labels");
    }
}

#[cfg(test)]
mod default_view_tests {
    use super::*;

    /// #477: the default view offers Details, the four icon sizes and Columns, and stores a pick
    /// in the two settings the file always had room for.
    #[test]
    fn the_default_view_offers_every_icon_size_and_stores_in_two_settings() {
        let options = default_view_options();
        let values: Vec<DefaultView> = options.iter().map(|(v, _)| *v).collect();
        assert_eq!(
            values,
            [
                DefaultView::Details,
                DefaultView::List,
                DefaultView::Icons(IconSize::EXTRA_LARGE),
                DefaultView::Icons(IconSize::LARGE),
                DefaultView::Icons(IconSize::MEDIUM),
                DefaultView::Icons(IconSize::SMALL),
                DefaultView::Columns,
                DefaultView::Photos,
            ]
        );
        let mut labels: Vec<String> = options.iter().map(|(_, l)| l.to_string()).collect();
        assert!(labels.iter().all(|l| !l.is_empty()));
        labels.sort();
        labels.dedup();
        assert_eq!(labels.len(), 8, "eight different labels");
        // The List view (#364) leaves the icon size as it was.
        let mut s = Settings::default();
        DefaultView::Icons(IconSize::MEDIUM).store(&mut s);
        DefaultView::List.store(&mut s);
        assert_eq!(
            (s.default_view, s.default_icon_size),
            (ViewMode::List, IconSize::MEDIUM)
        );
        assert_eq!(DefaultView::of(&s), DefaultView::List);
        // The photo wall keeps the icon size too.
        let mut s = Settings::default();
        DefaultView::Icons(IconSize::SMALL).store(&mut s);
        DefaultView::Photos.store(&mut s);
        assert_eq!(
            (s.default_view, s.default_icon_size),
            (ViewMode::Photos, IconSize::SMALL)
        );
        assert_eq!(DefaultView::of(&s), DefaultView::Photos);

        let mut s = Settings::default();
        DefaultView::Icons(IconSize::MEDIUM).store(&mut s);
        assert_eq!(
            (s.default_view, s.default_icon_size),
            (ViewMode::Icons, IconSize::MEDIUM)
        );
        assert_eq!(DefaultView::of(&s), DefaultView::Icons(IconSize::MEDIUM));
        // Columns leaves the size, so it is there again when icons are picked.
        DefaultView::Columns.store(&mut s);
        assert_eq!(s.default_icon_size, IconSize::MEDIUM);
        assert_eq!(DefaultView::of(&s), DefaultView::Columns);
    }

    /// A settings file from before the sizes were offered holds the view only: icons open at the
    /// size they always had.
    #[test]
    fn a_file_without_a_size_keeps_large_icons() {
        let old = serde_json::json!({
            "default_view": serde_json::to_value(ViewMode::Icons).expect("a view serializes"),
        });
        let s: Settings = serde_json::from_value(old).expect("an older file reads");
        assert_eq!(DefaultView::of(&s), DefaultView::Icons(IconSize::LARGE));
    }
}
