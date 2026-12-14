//! The title-bar section of the layout editor: the current button row, and the palette of
//! buttons that can be added. Locked buttons can move but not leave the row.

use gpui::{
    App, ClickEvent, Context, IntoElement, MouseButton, SharedString, Window, div, prelude::*, svg,
};
use rust_i18n::t;

use super::Workspace;
use crate::a11y::A11yExt as _;
use crate::assets::Icon;
use crate::components::{Button, ButtonSize, ButtonVariant};
use crate::key_reorder::{self, KeyMove};
use crate::settings::{Settings, SettingsStore};
use crate::theme::{self, UiFont as _};
use crate::title_menu_layout::{self, TitleCmd, TitleItem};

/// Which title-bar stop the keyboard is on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum TitleCursor {
    /// A button or separator on the row, by its index.
    Item(usize),
    /// A palette card.
    Palette(TitleCmd),
    /// The palette's separator.
    Sep,
    /// "Use default".
    Reset,
    /// "Done".
    Done,
}

/// What is being dragged: a button already on the row, a palette command, or a separator.
#[derive(Clone, Copy, Debug)]
pub(crate) enum TitleDrag {
    Bar(usize),
    Palette(TitleCmd),
    Separator,
}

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
            .size(theme::h_ctl())
            .rounded(theme::r_8())
            .bg(theme::overlay())
            .border_1()
            .border_color(theme::signal_line())
            .shadow(theme::elev_float())
            .child(icon_svg(self.icon))
    }
}

/// The section: the row on top, the palette under it, then "Use default" and "Done".
pub(super) fn section(
    title: &[TitleItem],
    palette: &[TitleCmd],
    cursor: Option<TitleCursor>,
    ring: bool,
    cx: &Context<Workspace>,
) -> gpui::Stateful<gpui::Div> {
    let count = title.len();
    let title_at = match cursor {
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
        .gap(theme::s_8())
        .w_full()
        .child(heading(t!("toolbar.section")))
        .child(t!("toolbar.hint"))
        .child(bar(title, title_at, ring, count, cx))
        .child(heading(t!("toolbar.palette")))
        .child(palette_row(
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

fn heading(text: impl Into<SharedString>) -> gpui::Div {
    div()
        .text_size(theme::fs_13())
        .text_color(theme::text())
        .ui_font()
        .child(text.into())
}

fn bar(
    title: &[TitleItem],
    title_at: Option<usize>,
    ring: bool,
    count: usize,
    cx: &Context<Workspace>,
) -> gpui::Stateful<gpui::Div> {
    let mut row = div()
        .id("toolbar-bar")
        .debug_selector(|| "toolbar-bar".to_owned())
        .a11y(gpui::Role::Toolbar, t!("toolbar.section"))
        .flex()
        .flex_wrap()
        .items_center()
        .gap(theme::s_8())
        .p(theme::s_8())
        .rounded(theme::r_8())
        .bg(theme::paper())
        .on_drop(cx.listener(|this, drag: &TitleDrag, _, cx| {
            let drag = *drag;
            // A drop on the row's empty end appends, after the last button.
            let at = title_menu_layout::resolve(&current(cx)).len();
            commit(this, cx, |s| drop_at(s, drag, at));
        }));
    let mut sep_n = 0usize;
    for (ix, item) in title.iter().copied().enumerate() {
        let here = title_at == Some(ix);
        match item {
            TitleItem::Separator => {
                row = row.child(sep_card(ix, sep_n, here, ring, cx));
                // nth is the separator's own count, so its remove control's id stays unique.
                sep_n += 1;
            }
            TitleItem::Cmd(cmd) => {
                row = row.child(bar_card(cmd, ix, here, ring, count, cx));
            }
        }
    }
    row
}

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
    let card = div()
        .id(cmd.editor_id())
        .debug_selector(move || cmd.editor_id().to_owned())
        .a11y(gpui::Role::Button, label)
        .relative()
        .flex()
        .flex_col()
        .items_center()
        .gap(theme::s_4())
        .p(theme::s_8())
        .rounded(theme::r_8())
        .bg(theme::surface())
        .border_1()
        .border_color(if here { theme::signal() } else { theme::line() })
        .when(here && ring, |d| d.shadow(theme::focus_ring()))
        .when(here, gpui::StatefulInteractiveElement::a11y_focus_override)
        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
            this.focus_title_at(index, cx);
        }))
        .tooltip(crate::workspace::tooltip(name.clone()))
        .on_drag(TitleDrag::Bar(index), move |_, _, _, cx| {
            cx.new(|_| TitleGhost { icon: cmd.icon() })
        })
        .on_drop(cx.listener(move |this, drag: &TitleDrag, _, cx| {
            let drag = *drag;
            this.focus_title_at(index, cx);
            commit(this, cx, |s| drop_at(s, drag, index));
        }))
        .child(icon_svg(cmd.icon()))
        .child(
            div()
                .text_size(theme::fs_11())
                .text_color(theme::text())
                .ui_font()
                .child(name),
        );
    card.child(remove_button(cmd, index, cx))
}

fn sep_card(
    index: usize,
    nth: usize,
    here: bool,
    ring: bool,
    cx: &Context<Workspace>,
) -> gpui::Stateful<gpui::Div> {
    let id = sep_id(nth);
    div()
        .id(id)
        .debug_selector(move || id.to_owned())
        .a11y(gpui::Role::Button, t!("toolbar.separator"))
        .flex()
        .flex_col()
        .items_center()
        .gap(theme::s_4())
        .p(theme::s_8())
        .rounded(theme::r_8())
        .bg(theme::surface())
        .border_1()
        .border_color(if here { theme::signal() } else { theme::line() })
        .when(here && ring, |d| d.shadow(theme::focus_ring()))
        .when(here, gpui::StatefulInteractiveElement::a11y_focus_override)
        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
            this.focus_title_at(index, cx);
        }))
        .on_drag(TitleDrag::Bar(index), |_, _, _, cx| {
            cx.new(|_| TitleGhost { icon: Icon::More })
        })
        .on_drop(cx.listener(move |this, drag: &TitleDrag, _, cx| {
            let drag = *drag;
            commit(this, cx, |s| drop_at(s, drag, index));
        }))
        .child(
            div()
                .w(theme::scaled_px(1.))
                .h(theme::s_16())
                .bg(theme::line()),
        )
        .child(remove_x(index, nth, cx))
}

fn remove_button(
    cmd: TitleCmd,
    index: usize,
    cx: &Context<Workspace>,
) -> gpui::Stateful<gpui::Div> {
    let name = cmd.label().into_owned();
    div()
        .id(cmd.remove_id())
        .debug_selector(move || cmd.remove_id().to_owned())
        .a11y(
            gpui::Role::Button,
            t!("toolbar.remove", name = name).into_owned(),
        )
        .absolute()
        .top(theme::s_4())
        .right(theme::s_4())
        .size(theme::s_16())
        .flex()
        .items_center()
        .justify_center()
        .rounded(theme::r_4())
        .text_color(theme::text_subtle())
        .hover(|s| s.bg(theme::signal_wash()).text_color(theme::text()))
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
            cx.stop_propagation();
            commit(this, cx, |s| remove_title(s, index));
        }))
        .child(
            svg()
                .path(Icon::Close.path())
                .size(theme::s_8())
                .text_color(theme::text_subtle()),
        )
}

fn remove_x(index: usize, nth: usize, cx: &Context<Workspace>) -> gpui::Stateful<gpui::Div> {
    let id = remove_sep_id(nth);
    div()
        .id(id)
        .debug_selector(move || id.to_owned())
        .a11y(
            gpui::Role::Button,
            t!("toolbar.remove", name = t!("toolbar.separator")),
        )
        .size(theme::s_16())
        .flex()
        .items_center()
        .justify_center()
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
            cx.stop_propagation();
            commit(this, cx, |s| remove_title(s, index));
        }))
        .child(
            svg()
                .path(Icon::Close.path())
                .size(theme::s_8())
                .text_color(theme::text_subtle()),
        )
}

fn palette_row(
    palette: &[TitleCmd],
    palette_at: Option<TitleCmd>,
    sep_on: bool,
    ring: bool,
    cx: &Context<Workspace>,
) -> gpui::Stateful<gpui::Div> {
    let mut row = div()
        .id("toolbar-palette")
        .debug_selector(|| "toolbar-palette".to_owned())
        .a11y(gpui::Role::Group, t!("toolbar.palette"))
        .flex()
        .flex_wrap()
        .items_center()
        .gap(theme::s_8())
        .on_drop(cx.listener(|this, drag: &TitleDrag, _, cx| {
            let drag = *drag;
            commit(this, cx, |s| drop_off(s, drag));
        }));
    for cmd in palette.iter().copied() {
        row = row.child(palette_card(cmd, palette_at == Some(cmd), ring, cx));
    }
    row.child(separator_card(sep_on, ring, cx))
}

fn palette_card(
    cmd: TitleCmd,
    here: bool,
    ring: bool,
    cx: &Context<Workspace>,
) -> gpui::Stateful<gpui::Div> {
    let name = cmd.label().into_owned();
    div()
        .id(cmd.palette_id())
        .debug_selector(move || cmd.palette_id().to_owned())
        .a11y(gpui::Role::Button, t!("toolbar.add", name = name.as_str()))
        .flex()
        .items_center()
        .gap(theme::s_8())
        .p(theme::s_8())
        .rounded(theme::r_8())
        .bg(theme::surface())
        .border_1()
        .border_color(if here { theme::signal() } else { theme::line() })
        .when(here && ring, |d| d.shadow(theme::focus_ring()))
        .when(here, gpui::StatefulInteractiveElement::a11y_focus_override)
        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
            this.focus_palette_at(cmd, cx);
            commit(this, cx, |s| add_title(s, cmd));
        }))
        .on_drag(TitleDrag::Palette(cmd), move |_, _, _, cx| {
            cx.new(|_| TitleGhost { icon: cmd.icon() })
        })
        .child(icon_svg(cmd.icon()))
        .child(plus())
        .child(
            div()
                .text_size(theme::fs_13())
                .text_color(theme::text())
                .ui_font()
                .child(name),
        )
}

fn separator_card(here: bool, ring: bool, cx: &Context<Workspace>) -> gpui::Stateful<gpui::Div> {
    div()
        .id("toolbar-add-separator")
        .debug_selector(|| "toolbar-add-separator".to_owned())
        .a11y(
            gpui::Role::Button,
            t!("toolbar.add", name = t!("toolbar.separator")),
        )
        .flex()
        .items_center()
        .gap(theme::s_8())
        .p(theme::s_8())
        .rounded(theme::r_8())
        .bg(theme::surface())
        .border_1()
        .border_color(if here { theme::signal() } else { theme::line() })
        .when(here && ring, |d| d.shadow(theme::focus_ring()))
        .when(here, gpui::StatefulInteractiveElement::a11y_focus_override)
        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
            this.focus_title_sep(cx);
            commit(this, cx, |s| Some(add_separator(s)));
        }))
        .on_drag(TitleDrag::Separator, |_, _, _, cx| {
            cx.new(|_| TitleGhost { icon: Icon::More })
        })
        .child(plus())
        .child(
            div()
                .text_size(theme::fs_13())
                .text_color(theme::text())
                .ui_font()
                .child(t!("toolbar.separator")),
        )
}

fn actions(reset_on: bool, done_on: bool, ring: bool, cx: &Context<Workspace>) -> gpui::Div {
    let reset = Button::new("toolbar-reset", t!("toolbar.reset"))
        .size(ButtonSize::Regular)
        .variant(ButtonVariant::Subtle)
        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
            this.focus_title_reset(cx);
            commit(this, cx, reset_title);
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
        .gap(theme::s_8())
        .child(reset)
        .child(done)
}

fn plus() -> gpui::Div {
    div()
        .size(theme::s_16())
        .flex()
        .items_center()
        .justify_center()
        .child(
            svg()
                .path(Icon::Plus.path())
                .size(theme::s_8())
                .text_color(theme::signal()),
        )
}

fn icon_svg(icon: Icon) -> gpui::Svg {
    svg()
        .path(icon.path())
        .size(theme::icon())
        .text_color(theme::text())
}

fn commit(
    this: &mut Workspace,
    cx: &mut Context<Workspace>,
    f: impl FnOnce(&mut Settings) -> Option<String>,
) {
    let mut said = None;
    SettingsStore::global(cx).update(cx, |store, cx| {
        store.update(|s| said = f(s), cx);
    });
    this.announce_layout(said, cx);
}

fn current(cx: &App) -> Vec<String> {
    SettingsStore::try_global(cx)
        .map_or_else(Vec::new, |store| store.read(cx).settings.title_menu.clone())
}

fn item_name(item: TitleItem) -> String {
    match item {
        TitleItem::Cmd(cmd) => cmd.label().into_owned(),
        TitleItem::Separator => t!("toolbar.separator").into_owned(),
    }
}

/// Moves the title-bar item at `index`. The new index stays under the keyboard.
#[expect(
    dead_code,
    reason = "drag and click move the row; keyboard shift stays on the model"
)]
pub(super) fn shift_title(s: &mut Settings, index: usize, to: KeyMove) -> Option<(usize, String)> {
    let mut items = title_menu_layout::resolve(&s.title_menu);
    let at = title_menu_layout::shift(&mut items, index, to)?;
    let name = item_name(items[at]);
    let position = key_reorder::position_text(at, items.len());
    s.title_menu = title_menu_layout::store_keys(&items);
    Some((
        at,
        t!("layout.moved", name = name, position = position).into_owned(),
    ))
}

/// Takes the item at `index` off the row. A locked button stays, and says why.
pub(super) fn remove_title(s: &mut Settings, index: usize) -> Option<String> {
    let mut items = title_menu_layout::resolve(&s.title_menu);
    let name = items.get(index).copied().map(item_name)?;
    if !title_menu_layout::remove_at(&mut items, index) {
        return Some(t!("toolbar.cant_remove").into_owned());
    }
    s.title_menu = title_menu_layout::store_keys(&items);
    Some(t!("toolbar.removed", name = name).into_owned())
}

/// Adds `cmd` at the end of the row.
pub(super) fn add_title(s: &mut Settings, cmd: TitleCmd) -> Option<String> {
    let mut items = title_menu_layout::resolve(&s.title_menu);
    let end = items.len();
    if !title_menu_layout::insert_cmd(&mut items, cmd, end) {
        return None;
    }
    s.title_menu = title_menu_layout::store_keys(&items);
    Some(t!("toolbar.added", name = cmd.label()).into_owned())
}

pub(super) fn add_separator(s: &mut Settings) -> String {
    let mut items = title_menu_layout::resolve(&s.title_menu);
    let end = items.len();
    title_menu_layout::insert_sep(&mut items, end);
    s.title_menu = title_menu_layout::store_keys(&items);
    t!("toolbar.added", name = t!("toolbar.separator")).into_owned()
}

/// Puts the title bar menu back to the built-in row.
pub(super) fn reset_title(s: &mut Settings) -> Option<String> {
    if s.title_menu.is_empty() {
        return None;
    }
    s.title_menu.clear();
    Some(t!("toolbar.reset").into_owned())
}

fn drop_at(s: &mut Settings, drag: TitleDrag, at: usize) -> Option<String> {
    let mut items = title_menu_layout::resolve(&s.title_menu);
    let name = match drag {
        TitleDrag::Bar(from) => {
            // Name it before the move: a drop on the row's empty end has `at == len`,
            // which is a slot, not an item, so indexing after the move panics there.
            let name = items.get(from).copied().map(item_name)?;
            if !title_menu_layout::move_to(&mut items, from, at) {
                return None;
            }
            name
        }
        TitleDrag::Palette(cmd) => {
            if !title_menu_layout::insert_cmd(&mut items, cmd, at) {
                return None;
            }
            cmd.label().into_owned()
        }
        TitleDrag::Separator => {
            title_menu_layout::insert_sep(&mut items, at);
            t!("toolbar.separator").into_owned()
        }
    };
    s.title_menu = title_menu_layout::store_keys(&items);
    Some(t!("toolbar.added", name = name).into_owned())
}

fn drop_off(s: &mut Settings, drag: TitleDrag) -> Option<String> {
    let TitleDrag::Bar(index) = drag else {
        return None;
    };
    remove_title(s, index)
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

const REMOVE_SEP_IDS: [&str; 8] = [
    "toolbar-remove-sep-0",
    "toolbar-remove-sep-1",
    "toolbar-remove-sep-2",
    "toolbar-remove-sep-3",
    "toolbar-remove-sep-4",
    "toolbar-remove-sep-5",
    "toolbar-remove-sep-6",
    "toolbar-remove-sep-7",
];

fn remove_sep_id(index: usize) -> &'static str {
    REMOVE_SEP_IDS
        .get(index)
        .copied()
        .unwrap_or("toolbar-remove-sep-7")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(s: &Settings) -> Vec<TitleItem> {
        title_menu_layout::resolve(&s.title_menu)
    }

    /// Dropping a row button on the empty space after the last card appends it.
    /// `at == len` there, and reading the name back out of `items[at]` panicked.
    #[test]
    fn a_drop_on_the_empty_end_appends_without_panicking() {
        let mut s = Settings::default();
        let end = row(&s).len();
        assert!(drop_at(&mut s, TitleDrag::Bar(0), end).is_some());
        assert_eq!(
            row(&s).last().copied(),
            Some(TitleItem::Cmd(TitleCmd::NewFolder))
        );
    }

    #[test]
    fn drops_at_the_other_edges_stay_in_range() {
        // Onto the first card, onto itself, and past the end.
        let mut s = Settings::default();
        assert!(drop_at(&mut s, TitleDrag::Bar(2), 0).is_some());
        assert_eq!(
            row(&s).first().copied(),
            Some(TitleItem::Cmd(TitleCmd::Paste))
        );
        let before = s.title_menu.clone();
        assert!(drop_at(&mut s, TitleDrag::Bar(0), 0).is_none());
        assert_eq!(s.title_menu, before);
        let end = row(&s).len();
        assert!(drop_at(&mut s, TitleDrag::Bar(0), end + 5).is_none());
        assert_eq!(s.title_menu, before);
        // A palette button and a separator on the empty end append too.
        assert!(drop_at(&mut s, TitleDrag::Palette(TitleCmd::CopyPath), end).is_some());
        assert_eq!(
            row(&s).last().copied(),
            Some(TitleItem::Cmd(TitleCmd::CopyPath))
        );
        let end = row(&s).len();
        assert!(drop_at(&mut s, TitleDrag::Separator, end).is_some());
        assert_eq!(row(&s).last().copied(), Some(TitleItem::Separator));
    }
}
