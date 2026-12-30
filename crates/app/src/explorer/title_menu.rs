//! The title bar's command menu: the icon buttons for the active pane, in the order the user set.
//!
//! The buttons used to sit at the end of each pane's address row. They are the same for every
//! pane, so they live here and run on [`Workspace::active_view`] (this explorer is that pane:
//! the active one draws the title row). A button that cannot run stays, greyed. When the row is
//! too narrow for the search box and the window buttons, the buttons that do not fit go into a
//! » menu at the end. Separators collapse at either end and where two would meet, including
//! before ».
//!
//! F6 stops here after the pane row and before the search box (`workspace/sidebar_keys.rs`).
//! Left and Right move between the buttons; Space and Enter run the one the keyboard is on.
//! Shift+F10 while a button is focused opens the toolbar editor. The title bar's menu has
//! the same command.

use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    AnyElement, App, ClickEvent, Context, FocusHandle, KeyDownEvent, MouseButton, MouseDownEvent,
    Pixels, SharedString, Window, anchored, canvas, deferred, div, prelude::*, px,
};

use super::layout::SearchBox;
use super::ops::{DeletePermanently, NewFile, RedoFileOp, UndoFileOp};
use super::viewopts::view_icon;
use super::{
    CopyAsPath, CopyFiles, CutFiles, DeleteFiles, Explorer, ExplorerEvent, NewFolder, PasteFiles,
    RenameFile, ShowProperties, ToggleHidden,
};
use crate::a11y::A11yExt as _;
use crate::assets::Icon;
use crate::components::{IconButton, IconButtonSize, MenuRow};
use crate::theme::{self, UiFont as _};
use crate::title_menu_layout::{self, TitleCmd, TitleItem};
use crate::workspace::TooltipBelowExt as _;

/// Widths the row is built from, in logical pixels. `sep` is the gap on both sides of a
/// separator plus the separator itself.
#[derive(Clone, Copy)]
struct Metrics {
    side: f32,
    gap: f32,
    sep: f32,
    pad: f32,
}

fn metrics() -> Metrics {
    Metrics {
        side: f32::from(theme::h_ctl()),
        gap: f32::from(theme::s_4()),
        sep: f32::from(theme::s_8()) * 2. + 1.,
        pad: f32::from(theme::s_8()),
    }
}

/// The row as stored, or the built-in one when nothing is stored.
pub(super) fn current_items(cx: &App) -> Vec<TitleItem> {
    let stored = crate::settings::SettingsStore::try_global(cx)
        .map_or_else(Vec::new, |store| store.read(cx).settings.title_menu.clone());
    title_menu_layout::resolve(&stored)
}

/// Width of the first `n` items (separators collapsed), plus the » button when `overflow`.
fn menu_width(items: &[TitleItem], n: usize, overflow: bool, m: Metrics) -> f32 {
    let drawn = title_menu_layout::collapse(&items[..n.min(items.len())]);
    let mut width = m.pad;
    let mut after_button = false;
    for item in &drawn {
        match item {
            TitleItem::Separator => {
                width += m.sep;
                after_button = false;
            }
            TitleItem::Cmd(_) => {
                if after_button {
                    width += m.gap;
                }
                width += m.side;
                after_button = true;
            }
        }
    }
    if overflow {
        // The » button always has its own left margin, even when it is the only one drawn.
        width += m.gap;
        width += m.side;
    }
    width
}

/// How many leading items fit in `budget`, and whether the rest go into ».
fn fit_into(items: &[TitleItem], budget: f32, m: Metrics) -> (usize, bool) {
    let all = items.len();
    if menu_width(items, all, false, m) <= budget {
        return (all, false);
    }
    let mut n = all;
    loop {
        if n == 0 || menu_width(items, n, true, m) <= budget {
            return (n, true);
        }
        n -= 1;
    }
}

/// Width of a menu that shows the first `shown` items and, when `overflow`, the » button.
pub(super) fn menu_span(items: &[TitleItem], shown: usize, overflow: bool) -> Pixels {
    px(menu_width(items, shown, overflow, metrics()))
}

/// Items that fit in `budget` pixels, and whether the rest overflow. A row not measured yet
/// (`budget` of 0) shows every item.
pub(super) fn fit_menu(items: &[TitleItem], budget: Pixels) -> (usize, bool) {
    if budget <= px(0.) {
        return (items.len(), false);
    }
    fit_into(items, f32::from(budget), metrics())
}

/// Where the search box sits, and how much of the menu is drawn.
pub(super) struct TitlePlan {
    pub(super) shown: usize,
    pub(super) overflow: bool,
    /// The search box's width.
    pub(super) search: Pixels,
}

/// The title row's menu and search box for a row `row` wide, with `chrome` taken on the right
/// (the gap before the window buttons, the operation button and the buttons). `rest` is the
/// search box's usual width, `content` what its text needs. A row not measured yet shows every
/// button and the usual search box.
pub(super) fn title_plan(
    items: &[TitleItem],
    row: Pixels,
    chrome: Pixels,
    state: SearchBox,
    rest: Pixels,
    content: Pixels,
    search_min: Pixels,
) -> TitlePlan {
    let m = metrics();
    let menu_all = px(menu_width(items, items.len(), false, m));
    let want = match state {
        SearchBox::Typing => content.max(rest),
        SearchBox::Idle { .. } => rest,
    };
    if row <= px(0.) {
        return TitlePlan {
            shown: items.len(),
            overflow: false,
            search: super::layout::search_width(px(0.), state, rest, content),
        };
    }
    let free = (row - chrome).max(px(0.));
    if menu_all + want <= free {
        return TitlePlan {
            shown: items.len(),
            overflow: false,
            search: want,
        };
    }
    // Shrink the search box toward its minimum before any button leaves the row.
    if menu_all + search_min <= free {
        return TitlePlan {
            shown: items.len(),
            overflow: false,
            search: want.min(free - menu_all),
        };
    }
    let search = search_min.min(free);
    let budget = (free - search).max(px(0.));
    let (shown, overflow) = fit_into(items, f32::from(budget), m);
    let menu = px(menu_width(items, shown, overflow, m));
    TitlePlan {
        shown,
        overflow,
        search: want.min((free - menu).max(px(0.))),
    }
}

/// The menu's keyboard, and what the last frame measured of the row under the title tabs and of
/// the operation button.
#[expect(
    clippy::struct_excessive_bools,
    reason = "each flag is a separate fact about which menu is open"
)]
pub(super) struct TitleMenuKeys {
    pub(super) focus: FocusHandle,
    /// The button the keyboard is on; `None` is the first.
    at: Option<usize>,
    /// Commands drawn last frame (separators are not stops).
    shown: Vec<TitleCmd>,
    /// What did not fit, separators included, in order.
    hidden: Vec<TitleItem>,
    overflow: bool,
    /// A folder is on screen. A page that covers the panes greys every button.
    folder: bool,
    menu_open: bool,
    menu_at: usize,
    /// The tab-color list is open.
    color_open: bool,
    /// Width of the menu's own row under the title tabs.
    pub(super) row_width: Rc<Cell<Pixels>>,
    /// Width of the operation button, when it is drawn.
    pub(super) op_width: Rc<Cell<Pixels>>,
}

impl TitleMenuKeys {
    pub(super) fn new(focus: FocusHandle) -> Self {
        Self {
            focus,
            at: None,
            shown: Vec::new(),
            hidden: Vec::new(),
            overflow: false,
            folder: true,
            menu_open: false,
            menu_at: 0,
            color_open: false,
            row_width: Rc::new(Cell::new(px(0.))),
            op_width: Rc::new(Cell::new(px(0.))),
        }
    }

    fn stops(&self) -> usize {
        self.shown.len() + usize::from(self.overflow)
    }

    fn index(&self) -> usize {
        let n = self.stops();
        if n == 0 {
            return 0;
        }
        self.at.unwrap_or(0).min(n - 1)
    }

    /// Left, Right, Home, End. `false` when the key is not one of those.
    fn step(&mut self, key: &str) -> bool {
        let n = self.stops();
        if n == 0 {
            return false;
        }
        let at = self.index();
        let next = match key {
            "left" => Some(at.saturating_sub(1)),
            "right" => Some((at + 1).min(n - 1)),
            "home" => Some(0),
            "end" => Some(n - 1),
            _ => None,
        };
        if let Some(next) = next {
            self.at = Some(next);
            self.color_open = false;
            if next != self.shown.len() {
                self.menu_open = false;
            }
        }
        next.is_some()
    }
}

/// A round swatch for a tab-color row. None is an empty ring.
fn tab_color_mark(color: Option<u32>) -> AnyElement {
    let id = match color {
        Some(color) => format!("tab-color-swatch-{:06x}", color & 0x00ff_ffff),
        None => "tab-color-swatch-none".to_owned(),
    };
    let mark = div()
        .debug_selector(move || id)
        .size(theme::s_12())
        .flex_none()
        .rounded(theme::R_FULL);
    match color {
        Some(color) => mark.bg(theme::tab_swatch(color)),
        None => mark.border_1().border_color(theme::line()),
    }
    .into_any_element()
}

impl Explorer {
    /// Whether the keyboard is in the title bar's menu.
    pub(crate) fn title_menu_held(&self, window: &Window) -> bool {
        self.title_menu.focus.is_focused(window)
    }

    /// F6: the keyboard goes to the menu, on its first button.
    pub(crate) fn focus_title_menu(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.title_menu.at = None;
        self.title_menu.menu_open = false;
        self.title_menu.color_open = false;
        window.focus(&self.title_menu.focus, cx);
        cx.notify();
    }

    /// The menu's own row, under the title tabs. `folder`: a folder is on screen, not a page.
    pub(crate) fn render_command_row(
        &mut self,
        folder: bool,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let width = self.title_menu.row_width.get();
        let items = current_items(cx);
        let (shown, overflow) = fit_menu(&items, width);
        let cell = Rc::clone(&self.title_menu.row_width);
        div()
            .id("title-menu-row")
            .debug_selector(|| "title-menu-row".to_owned())
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .w_full()
            .h(theme::h_bar())
            .child(measure_width(cell))
            .child(self.render_menu(folder, false, &items, shown, overflow, window, cx))
            .into_any_element()
    }

    /// The menu at the start of the title row. `folder` is true: this row is a folder's.
    pub(super) fn render_title_menu(
        &mut self,
        shown: usize,
        overflow: bool,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let items = current_items(cx);
        self.render_menu(true, true, &items, shown, overflow, window, cx)
    }

    /// `in_title_row`: the menu sits in the window's title row, whose drag area takes
    /// the place of the menu's left padding (`explorer/top_bar.rs`).
    fn render_menu(
        &mut self,
        folder: bool,
        in_title_row: bool,
        items: &[TitleItem],
        shown: usize,
        overflow: bool,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let n = shown.min(items.len());
        let visible = title_menu_layout::collapse(&items[..n]);
        let hidden = title_menu_layout::collapse(&items[n..]);
        self.title_menu.shown = visible
            .iter()
            .filter_map(|item| match item {
                TitleItem::Cmd(cmd) => Some(*cmd),
                TitleItem::Separator => None,
            })
            .collect();
        self.title_menu.hidden = hidden;
        self.title_menu.overflow = overflow && !self.title_menu.hidden.is_empty();
        self.title_menu.folder = folder;
        if !self.title_menu.overflow {
            self.title_menu.menu_open = false;
        }
        let held = self.title_menu.focus.is_focused(window);
        let ring = held && window.last_input_was_keyboard();
        let at = self.title_menu.index();
        let mut row = div()
            .id("title-menu")
            .debug_selector(|| "title-menu".to_owned())
            .a11y(gpui::Role::Toolbar, t!("a11y.title_menu"))
            .when(held, |d| {
                d.key_context("TitleMenu")
                    .track_focus(&self.title_menu.focus)
                    .on_key_down(cx.listener(Self::title_menu_key))
                    .on_click(cx.listener(Self::title_menu_press))
            })
            .flex()
            .flex_none()
            .items_center()
            .h_full()
            .when(!in_title_row, |d| d.pl(theme::s_8()));
        let mut buttons = div().flex().flex_none().items_center().gap(theme::s_4());
        let mut open_group = false;
        let mut drawn = 0usize;
        for item in visible {
            match item {
                TitleItem::Separator => {
                    if open_group {
                        row = row.child(buttons);
                        buttons = div().flex().flex_none().items_center().gap(theme::s_4());
                    }
                    row = row.child(separator());
                    open_group = false;
                }
                TitleItem::Cmd(cmd) => {
                    let current = held && drawn == at;
                    buttons = buttons.child(self.command_button(cmd, current, ring, window, cx));
                    drawn += 1;
                    open_group = true;
                }
            }
        }
        if open_group {
            row = row.child(buttons);
        }
        if self.title_menu.overflow {
            let current = held && drawn == at;
            row = row.child(self.overflow_button(current, ring, window, cx));
        }
        row.into_any_element()
    }

    /// The split pair, fixed right of the search box: not toolbar items, so the editor
    /// never offers them and a stored layout cannot move or remove them.
    pub(super) fn render_split_buttons(
        &mut self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        div()
            .id("split-buttons")
            .debug_selector(|| "split-buttons".to_owned())
            .flex()
            .flex_none()
            .items_center()
            .gap(theme::s_4())
            .ml(theme::s_8())
            .child(self.command_button(TitleCmd::SplitRight, false, false, window, cx))
            .child(self.command_button(TitleCmd::SplitBelow, false, false, window, cx))
            .into_any_element()
    }

    fn command_button(
        &mut self,
        cmd: TitleCmd,
        current: bool,
        ring: bool,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let enabled = self.command_enabled(cmd, cx);
        let selected = self.command_selected(cmd, cx);
        let (label, tip) = self.command_tip(cmd, cx);
        let danger = matches!(cmd, TitleCmd::Delete);
        // The split arrows are filled with the accent: they open Tetra's panes, so they are
        // the two buttons the bar wants found first.
        let accent = matches!(cmd, TitleCmd::SplitRight | TitleCmd::SplitBelow);
        let mut button = IconButton::new(cmd.button_id(), self.command_icon(cmd), label)
            .size(IconButtonSize::Large)
            .disabled(!enabled)
            .danger(danger)
            .accent(accent)
            .selected(selected);
        if enabled {
            button = button.on_click(cx.listener(move |this, event: &ClickEvent, window, cx| {
                this.activate(cmd, event.modifiers().shift, false, window, cx);
            }));
        }
        let open = matches!(cmd, TitleCmd::Sort | TitleCmd::View | TitleCmd::TabColor) && selected;
        let mut el = button
            .into_div()
            .tooltip_below(tip)
            .when(
                current,
                gpui::StatefulInteractiveElement::aria_active_descendant,
            )
            .when(current && ring, |d| d.shadow(theme::focus_ring()));
        if let Some(key) = command_key(cmd, cx) {
            el = el.aria_keyshortcuts(SharedString::from(key));
        }
        if matches!(cmd, TitleCmd::Sort | TitleCmd::View | TitleCmd::TabColor) {
            el = el.a11y_open_close(open, cx.entity().downgrade(), move |this, window, cx| {
                this.activate(cmd, false, true, window, cx);
            });
        }
        let el = el.into_any_element();
        match cmd {
            TitleCmd::Sort => self.attach_sort_flyout(el, window, cx),
            TitleCmd::View => self.attach_view_flyout(el, window, cx),
            TitleCmd::TabColor if self.title_menu.color_open => {
                self.attach_color_panel(el, window, cx)
            }
            _ => el,
        }
    }

    fn overflow_button(
        &mut self,
        current: bool,
        ring: bool,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let open = self.title_menu.menu_open;
        let color_here = self.title_menu.color_open
            && self
                .title_menu
                .hidden
                .contains(&TitleItem::Cmd(TitleCmd::TabColor));
        let button = IconButton::new("menu-overflow", Icon::More, t!("sel.more"))
            .size(IconButtonSize::Large)
            .selected(open || color_here)
            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                this.title_menu.menu_open = !this.title_menu.menu_open;
                this.title_menu.menu_at = 0;
                this.title_menu.color_open = false;
                cx.notify();
            }))
            .into_div()
            .ml(theme::s_4())
            .tooltip_below(t!("sel.more").into_owned())
            .a11y_open_close(open, cx.entity().downgrade(), |this, _, cx| {
                this.title_menu.menu_open = !this.title_menu.menu_open;
                this.title_menu.menu_at = 0;
                cx.notify();
            })
            .when(
                current,
                gpui::StatefulInteractiveElement::aria_active_descendant,
            )
            .when(current && ring, |d| d.shadow(theme::focus_ring()));
        let mut root = div().relative().flex_none().child(button);
        if open {
            root = root.child(self.overflow_panel(window, cx));
        } else if color_here {
            root = root.child(self.color_panel(window, cx));
        }
        root.into_any_element()
    }

    fn overflow_panel(&mut self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let hidden = self.title_menu.hidden.clone();
        let at = self.title_menu.menu_at.min(hidden.len().saturating_sub(1));
        let mut panel = div()
            .py(theme::s_4())
            .rounded(theme::r_8())
            .bg(theme::overlay())
            .shadow(theme::elev_menu())
            .ui_font()
            .text_size(theme::fs_14())
            .text_color(theme::text());
        for (ix, item) in hidden.into_iter().enumerate() {
            let TitleItem::Cmd(cmd) = item else {
                panel = panel.child(separator());
                continue;
            };
            let enabled = self.command_enabled(cmd, cx);
            let (label, _) = self.command_tip(cmd, cx);
            let mut row = MenuRow::new(overflow_id(cmd), label)
                .icon(self.command_icon(cmd))
                .disabled(!enabled)
                .highlighted(ix == at);
            if let Some(key) = command_key(cmd, cx) {
                row = row.shortcut(SharedString::from(key));
            }
            if enabled {
                row = row.on_click(cx.listener(move |this, event: &ClickEvent, window, cx| {
                    this.title_menu.menu_open = false;
                    this.activate(cmd, event.modifiers().shift, false, window, cx);
                }));
            }
            panel = panel.child(row);
        }
        flyout(
            panel,
            "title-menu-scrim",
            window.viewport_size(),
            cx,
            |this, cx| {
                this.title_menu.menu_open = false;
                cx.notify();
            },
        )
    }

    fn attach_color_panel(
        &mut self,
        button: AnyElement,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        div()
            .relative()
            .child(button)
            .child(self.color_panel(window, cx))
            .into_any_element()
    }

    #[expect(
        clippy::unused_self,
        reason = "the click handler borrows the explorer, not this"
    )]
    fn color_panel(&mut self, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        let colors: [(SharedString, Option<u32>); 9] = [
            (t!("sidebar.tab_color_none").into(), None),
            (
                t!("sidebar.tab_color_red").into(),
                Some(theme::TAB_TINTS[0]),
            ),
            (
                t!("sidebar.tab_color_orange").into(),
                Some(theme::TAB_TINTS[1]),
            ),
            (
                t!("sidebar.tab_color_yellow").into(),
                Some(theme::TAB_TINTS[2]),
            ),
            (
                t!("sidebar.tab_color_green").into(),
                Some(theme::TAB_TINTS[3]),
            ),
            (
                t!("sidebar.tab_color_teal").into(),
                Some(theme::TAB_TINTS[4]),
            ),
            (
                t!("sidebar.tab_color_blue").into(),
                Some(theme::TAB_TINTS[5]),
            ),
            (
                t!("sidebar.tab_color_purple").into(),
                Some(theme::TAB_TINTS[6]),
            ),
            (
                t!("sidebar.tab_color_pink").into(),
                Some(theme::TAB_TINTS[7]),
            ),
        ];
        let mut panel = div()
            .py(theme::s_4())
            .rounded(theme::r_8())
            .bg(theme::overlay())
            .shadow(theme::elev_menu())
            .ui_font()
            .text_size(theme::fs_14())
            .text_color(theme::text());
        for (ix, (label, color)) in colors.into_iter().enumerate() {
            let row = MenuRow::new(color_row_id(ix), label)
                .icon_element(tab_color_mark(color))
                .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                    this.title_menu.color_open = false;
                    cx.emit(ExplorerEvent::SetTabColor(color));
                    cx.notify();
                }));
            panel = panel.child(row);
        }
        flyout(
            panel,
            "title-menu-color-scrim",
            window.viewport_size(),
            cx,
            |this, cx| {
                this.title_menu.color_open = false;
                cx.notify();
            },
        )
    }

    /// Arrows, Home and End move; Escape closes » or goes back to the list. Shift+F10 opens »
    /// when the keyboard is on it, and the toolbar editor otherwise.
    fn title_menu_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let m = &event.keystroke.modifiers;
        let key = event.keystroke.key.as_str();
        if (key == "f10" && m.shift && !m.control && !m.alt) || key == "menu" {
            let on_overflow =
                self.title_menu.overflow && self.title_menu.index() == self.title_menu.shown.len();
            if on_overflow {
                self.title_menu.menu_open = true;
                self.title_menu.menu_at = 0;
            } else {
                cx.emit(ExplorerEvent::EditTitleMenu);
            }
            cx.stop_propagation();
            cx.notify();
            return;
        }
        if m.modified()
            && !(self.title_menu.menu_open && key == "escape")
            && !(self.title_menu.color_open && key == "escape")
        {
            return;
        }
        if self.title_menu.color_open && key == "escape" {
            self.title_menu.color_open = false;
            cx.stop_propagation();
            cx.notify();
            return;
        }
        if self.title_menu.menu_open && self.overflow_key(key, window, cx) {
            cx.stop_propagation();
            cx.notify();
            return;
        }
        match key {
            "escape" => {
                if self.title_menu.menu_open {
                    self.title_menu.menu_open = false;
                } else if !self.close_view_options(cx) && !self.close_sort_options(cx) {
                    window.focus(&self.list_focus, cx);
                }
            }
            key => {
                if !self.title_menu.step(key) {
                    return;
                }
            }
        }
        cx.stop_propagation();
        cx.notify();
    }

    /// Keys while » is open. `true` when this handled the key.
    fn overflow_key(&mut self, key: &str, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let n = self.title_menu.hidden.len();
        if n == 0 {
            self.title_menu.menu_open = false;
            return false;
        }
        let at = self.title_menu.menu_at.min(n - 1);
        match key {
            "escape" => self.title_menu.menu_open = false,
            "up" => self.step_overflow(-1),
            "down" => self.step_overflow(1),
            "home" => self.title_menu.menu_at = self.first_overflow_command(),
            "end" => self.title_menu.menu_at = self.last_overflow_command(),
            "enter" | "space" => {
                if let Some(TitleItem::Cmd(cmd)) = self.title_menu.hidden.get(at).copied() {
                    self.title_menu.menu_open = false;
                    self.activate(cmd, false, true, window, cx);
                }
            }
            _ => return false,
        }
        true
    }

    fn step_overflow(&mut self, dir: isize) {
        let n = self.title_menu.hidden.len();
        let mut at = self.title_menu.menu_at.min(n.saturating_sub(1));
        loop {
            if dir < 0 {
                if at == 0 {
                    break;
                }
                at -= 1;
            } else if at + 1 >= n {
                break;
            } else {
                at += 1;
            }
            if matches!(self.title_menu.hidden.get(at), Some(TitleItem::Cmd(_))) {
                self.title_menu.menu_at = at;
                break;
            }
        }
    }

    fn first_overflow_command(&self) -> usize {
        self.title_menu
            .hidden
            .iter()
            .position(|item| matches!(item, TitleItem::Cmd(_)))
            .unwrap_or(0)
    }

    fn last_overflow_command(&self) -> usize {
        self.title_menu
            .hidden
            .iter()
            .rposition(|item| matches!(item, TitleItem::Cmd(_)))
            .unwrap_or(0)
    }

    /// Space or Enter on the menu: run the button the keyboard is on.
    fn title_menu_press(
        &mut self,
        event: &ClickEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !matches!(event, ClickEvent::Keyboard(_)) {
            return;
        }
        let at = self.title_menu.index();
        if at == self.title_menu.shown.len() && self.title_menu.overflow {
            self.title_menu.menu_open = !self.title_menu.menu_open;
            self.title_menu.menu_at = 0;
            cx.notify();
            return;
        }
        if let Some(cmd) = self.title_menu.shown.get(at).copied() {
            self.activate(cmd, event.modifiers().shift, true, window, cx);
        }
    }

    fn activate(
        &mut self,
        cmd: TitleCmd,
        shift: bool,
        keyboard: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.command_enabled(cmd, cx) {
            return;
        }
        match cmd {
            TitleCmd::NewFolder => self.new_folder(&NewFolder, window, cx),
            TitleCmd::NewFile => self.new_file(&NewFile, window, cx),
            TitleCmd::Paste => self.paste_files(&PasteFiles, window, cx),
            TitleCmd::Cut => self.cut_files(&CutFiles, window, cx),
            TitleCmd::Copy => self.copy_files(&CopyFiles, window, cx),
            TitleCmd::Rename => self.rename_file(&RenameFile, window, cx),
            TitleCmd::Delete if shift => self.delete_permanently(&DeletePermanently, window, cx),
            TitleCmd::Delete => self.delete_files(&DeleteFiles, window, cx),
            TitleCmd::Sort if keyboard => {
                self.toggle_sort_options_by_key(window, cx);
            }
            TitleCmd::Sort => {
                self.toggle_sort_options(cx);
                self.flyout_return("sort-options", window, cx);
            }
            TitleCmd::View if keyboard => self.toggle_view_options_by_key(window, cx),
            TitleCmd::View => {
                self.toggle_view_options(cx);
                self.flyout_return("view-options", window, cx);
            }
            TitleCmd::Sync => cx.emit(ExplorerEvent::ToggleSync),
            TitleCmd::Compare => cx.emit(ExplorerEvent::ToggleCompare),
            TitleCmd::Preview => self.toggle_preview(cx),
            TitleCmd::SplitRight => cx.emit(ExplorerEvent::SplitRight),
            TitleCmd::SplitBelow => cx.emit(ExplorerEvent::SplitBelow),
            TitleCmd::CopyPath => self.copy_as_path(&CopyAsPath, window, cx),
            TitleCmd::Properties => self.show_properties(&ShowProperties, window, cx),
            TitleCmd::Basket => cx.emit(ExplorerEvent::OpenBasket),
            TitleCmd::FolderWatch => crate::watch::open(cx),
            TitleCmd::Terminal => self.open_terminal(&[]),
            TitleCmd::TerminalAdmin => self.open_terminal_admin(&[]),
            TitleCmd::ShowHidden => self.toggle_hidden(&ToggleHidden, window, cx),
            TitleCmd::Undo => self.undo_file_op(&UndoFileOp, window, cx),
            TitleCmd::Redo => self.redo_file_op(&RedoFileOp, window, cx),
            TitleCmd::DuplicateTab => cx.emit(ExplorerEvent::DuplicateTab),
            TitleCmd::FolderTree => Self::toggle_folder_tree(cx),
            TitleCmd::TabColor => {
                self.title_menu.color_open = !self.title_menu.color_open;
                self.title_menu.menu_open = false;
                cx.notify();
            }
        }
    }

    fn toggle_folder_tree(cx: &mut Context<Self>) {
        let on = crate::settings::SettingsStore::global(cx)
            .read(cx)
            .settings
            .show_folder_tree;
        crate::settings::SettingsStore::global(cx).update(cx, |s, cx| {
            s.update(|st| st.show_folder_tree = !on, cx);
        });
    }

    fn toggle_preview(&mut self, cx: &mut Context<Self>) {
        let on = self.display.preview_pane;
        crate::settings::SettingsStore::global(cx).update(cx, |s, cx| {
            s.update(|st| st.preview_pane = !on, cx);
        });
    }

    /// How many items the active pane acts on.
    fn picked_count(&self) -> usize {
        if self.search.mode {
            self.search_selected_count()
        } else {
            self.selection.len()
        }
    }

    fn command_enabled(&self, cmd: TitleCmd, cx: &App) -> bool {
        if !self.title_menu.folder {
            return false;
        }
        let (paste, new_folder) = self.folder_buttons();
        let picked = self.picked_count();
        match cmd {
            TitleCmd::NewFolder | TitleCmd::NewFile => new_folder,
            TitleCmd::Paste => paste,
            TitleCmd::Cut | TitleCmd::Copy | TitleCmd::Delete => picked >= 1,
            TitleCmd::Rename => picked == 1,
            TitleCmd::Sort => self.model.is_some() && !self.search.mode,
            TitleCmd::View | TitleCmd::Preview => self.model.is_some() || self.search.mode,
            TitleCmd::Sync | TitleCmd::Compare => self.pane.is_pair,
            TitleCmd::SplitRight | TitleCmd::SplitBelow => self.pane.can_split,
            TitleCmd::CopyPath
            | TitleCmd::Properties
            | TitleCmd::Terminal
            | TitleCmd::TerminalAdmin
            | TitleCmd::TabColor
            | TitleCmd::DuplicateTab
            | TitleCmd::Basket
            | TitleCmd::FolderWatch
            | TitleCmd::FolderTree => true,
            TitleCmd::ShowHidden => self.model.is_some(),
            TitleCmd::Undo => super::ops::UndoHistory::last(cx).is_some(),
            TitleCmd::Redo => super::ops::RedoStack::last(cx).is_some(),
        }
    }

    fn command_selected(&self, cmd: TitleCmd, cx: &App) -> bool {
        match cmd {
            TitleCmd::Sort => self.sort_options.is_open(),
            TitleCmd::View => self.view_options.is_open(),
            TitleCmd::Sync => self.pane.synced,
            TitleCmd::Compare => self.pane.comparing,
            TitleCmd::Preview => self.display.preview_pane,
            TitleCmd::ShowHidden => crate::settings::SettingsStore::try_global(cx)
                .is_some_and(|store| store.read(cx).settings.show_hidden),
            TitleCmd::TabColor => self.title_menu.color_open,
            TitleCmd::FolderTree => crate::settings::SettingsStore::try_global(cx)
                .is_some_and(|store| store.read(cx).settings.show_folder_tree),
            _ => false,
        }
    }

    fn command_icon(&self, cmd: TitleCmd) -> Icon {
        match cmd {
            TitleCmd::View => view_icon(self.view_mode),
            other => other.icon(),
        }
    }

    /// The button's name, and the tooltip (the name, then its shortcut).
    fn command_tip(&self, cmd: TitleCmd, cx: &App) -> (SharedString, String) {
        let label: SharedString = if matches!(cmd, TitleCmd::SplitRight | TitleCmd::SplitBelow)
            && !self.pane.can_split
            && self.title_menu.folder
        {
            t!("ctx.split_limit").into()
        } else {
            cmd.label().into_owned().into()
        };
        // Preview names the key of Quick Look as it is now; with none, only the pane.
        let tip = if cmd == TitleCmd::Preview {
            match crate::commands::key_now("quick_look", cx) {
                Some(shortcut) => t!("ctx.preview", shortcut = shortcut).into_owned(),
                None => label.to_string(),
            }
        } else {
            command_key(cmd, cx).map_or_else(|| label.to_string(), |key| format!("{label} ({key})"))
        };
        let tip =
            if matches!(cmd, TitleCmd::SplitRight | TitleCmd::SplitBelow) && !self.pane.can_split {
                label.to_string()
            } else {
                tip
            };
        (label, tip)
    }
}

fn command_key(cmd: TitleCmd, cx: &App) -> Option<String> {
    let id = cmd.command_id()?;
    let settings = crate::settings::SettingsStore::try_global(cx)?;
    let settings = settings.read(cx);
    crate::commands::find(id)
        .and_then(|command| crate::commands::shown_key(command, &settings.settings.shortcuts, cx))
}

fn overflow_id(cmd: TitleCmd) -> SharedString {
    SharedString::from(format!("menu-more-{}", cmd.button_id()))
}

const COLOR_ROW_IDS: [&str; 9] = [
    "menu-tab-color-none",
    "menu-tab-color-red",
    "menu-tab-color-orange",
    "menu-tab-color-yellow",
    "menu-tab-color-green",
    "menu-tab-color-teal",
    "menu-tab-color-blue",
    "menu-tab-color-purple",
    "menu-tab-color-pink",
];

fn color_row_id(ix: usize) -> &'static str {
    COLOR_ROW_IDS[ix]
}

fn separator() -> impl IntoElement {
    div()
        .w(px(1.))
        .h(theme::s_16())
        .mx(theme::s_8())
        .flex_none()
        .bg(theme::line())
}

/// A menu under its button, closed by a click outside it.
fn flyout(
    panel: impl IntoElement,
    scrim_id: &'static str,
    viewport: gpui::Size<gpui::Pixels>,
    cx: &mut Context<Explorer>,
    close: impl Fn(&mut Explorer, &mut Context<Explorer>) + 'static,
) -> AnyElement {
    // The anchored layer has no size of its own, so the scrim takes the
    // viewport's, as the other menus' scrims do.
    let scrim = deferred(
        anchored().position(gpui::point(px(0.), px(0.))).child(
            div()
                .id(scrim_id)
                .w(viewport.width)
                .h(viewport.height)
                .occlude()
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _: &MouseDownEvent, _, cx| {
                        cx.stop_propagation();
                        close(this, cx);
                    }),
                ),
        ),
    )
    .with_priority(1);
    div()
        .child(scrim)
        .child(
            div()
                .absolute()
                .top(theme::h_ctl() + theme::s_8())
                .left_0()
                .child(
                    deferred(
                        anchored()
                            .anchor(gpui::Anchor::TopLeft)
                            .snap_to_window_with_margin(theme::s_8())
                            .child(panel),
                    )
                    .with_priority(2),
                ),
        )
        .into_any_element()
}

/// Notes the width of the element it fills.
fn measure_width(cell: Rc<Cell<Pixels>>) -> AnyElement {
    canvas(
        move |bounds, window, _| {
            let width = bounds.size.width;
            if cell.replace(width) != width {
                window.refresh();
            }
        },
        |_, (), _, _| {},
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
    .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::{Metrics, fit_into, menu_width};
    use crate::title_menu_layout::{TitleItem, default_items};

    fn metrics() -> Metrics {
        Metrics {
            side: 32.,
            gap: 4.,
            sep: 17.,
            pad: 8.,
        }
    }

    #[test]
    fn the_full_row_is_the_groups_and_their_gaps() {
        // 8 + (2*32+4) + 17 + (7*32+6*4) + 17 + (4*32+3*4) = 498
        let items = default_items();
        assert!((menu_width(&items, items.len(), false, metrics()) - 498.).abs() < 0.01);
    }

    #[test]
    fn a_row_one_pixel_short_moves_the_tail_into_the_menu() {
        let items = default_items();
        let m = metrics();
        let all = menu_width(&items, items.len(), false, m);
        assert_eq!(fit_into(&items, all, m), (items.len(), false));
        let (n, overflow) = fit_into(&items, all - 1., m);
        assert!(overflow);
        assert!(n < items.len());
        assert!(menu_width(&items, n, true, m) <= all - 1.);
    }

    #[test]
    fn nothing_fits_but_the_overflow_button() {
        let items = default_items();
        let (n, overflow) = fit_into(&items, 0., metrics());
        assert_eq!((n, overflow), (0, true));
    }

    #[test]
    fn a_separator_at_the_cut_is_not_drawn_before_the_overflow() {
        let items = default_items();
        // The first separator sits after New folder and New file.
        let (n, overflow) = fit_into(&items, menu_width(&items, 4, true, metrics()), metrics());
        assert!(overflow);
        assert!(n <= 4);
        let _ = TitleItem::Separator;
    }
}
