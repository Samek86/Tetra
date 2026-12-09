//! The title bar's command menu: one fixed row of icon buttons for the active pane.
//!
//! The buttons used to sit at the end of each pane's address row. They are the same for every
//! pane, so they live here and run on [`Workspace::active_view`] (this explorer is that pane:
//! the active one draws the title row). A button that cannot run stays, greyed. When the row is
//! too narrow for the search box and the window buttons, the buttons that do not fit go into a
//! » menu at the end.
//!
//! F6 stops here after the pane row and before the search box (`workspace/sidebar_keys.rs`).
//! Left and Right move between the buttons; Space and Enter run the one the keyboard is on.

use std::cell::Cell;
use std::rc::Rc;

use gpui::{
    AnyElement, App, ClickEvent, Context, FocusHandle, KeyDownEvent, Pixels, SharedString, Window,
    anchored, canvas, deferred, div, prelude::*, px,
};
use rust_i18n::t;

use super::layout::SearchBox;
use super::ops::DeletePermanently;
use super::viewopts::view_icon;
use super::{
    CopyFiles, CutFiles, DeleteFiles, Explorer, ExplorerEvent, NewFolder, PasteFiles, RenameFile,
};
use crate::a11y::A11yExt as _;
use crate::assets::Icon;
use crate::components::{IconButton, IconButtonSize, MenuRow};
use crate::theme::{self, UiFont as _};
use crate::workspace::TooltipBelowExt as _;

/// How many commands the fixed row holds.
pub(super) const COMMANDS: usize = 13;

/// One command on the row, in the order it is drawn.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Cmd {
    NewFolder,
    Paste,
    Cut,
    Copy,
    Rename,
    Delete,
    Sort,
    View,
    Sync,
    Compare,
    Preview,
    SplitRight,
    SplitBelow,
}

/// The row's groups. A separator is drawn between groups that are both at least partly shown.
const GROUPS: [&[Cmd]; 4] = [
    &[Cmd::NewFolder, Cmd::Paste],
    &[Cmd::Cut, Cmd::Copy, Cmd::Rename, Cmd::Delete],
    &[Cmd::Sort, Cmd::View, Cmd::Sync, Cmd::Compare, Cmd::Preview],
    &[Cmd::SplitRight, Cmd::SplitBelow],
];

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

/// Every command, in draw order.
fn flat() -> impl Iterator<Item = Cmd> {
    GROUPS.into_iter().flat_map(|group| group.iter().copied())
}

/// Width of the first `n` commands, plus the » button when `overflow`.
fn menu_width(n: usize, overflow: bool, m: Metrics) -> f32 {
    let mut width = m.pad;
    let mut left = n;
    let mut started = false;
    for group in GROUPS {
        if left == 0 {
            break;
        }
        let take = left.min(group.len());
        if started {
            width += m.sep;
        }
        started = true;
        width += take as f32 * m.side + (take - 1) as f32 * m.gap;
        left -= take;
    }
    if overflow {
        // The » button always has its own left margin, even when it is the only one drawn.
        width += m.gap;
        width += m.side;
    }
    width
}

/// How many commands fit in `budget`, and whether the rest go into ».
fn fit_into(budget: f32, m: Metrics) -> (usize, bool) {
    if menu_width(COMMANDS, false, m) <= budget {
        return (COMMANDS, false);
    }
    let mut n = COMMANDS;
    loop {
        if n == 0 || menu_width(n, true, m) <= budget {
            return (n, true);
        }
        n -= 1;
    }
}

/// Width of a menu that shows `shown` commands and, when `overflow`, the » button.
pub(super) fn menu_span(shown: usize, overflow: bool) -> Pixels {
    px(menu_width(shown, overflow, metrics()))
}

/// Commands that fit in `budget` pixels, and whether the rest overflow.
pub(super) fn fit_menu(budget: Pixels) -> (usize, bool) {
    if budget <= px(0.) {
        return (COMMANDS, false);
    }
    fit_into(f32::from(budget), metrics())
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
    row: Pixels,
    chrome: Pixels,
    state: SearchBox,
    rest: Pixels,
    content: Pixels,
    search_min: Pixels,
) -> TitlePlan {
    let m = metrics();
    let menu_all = px(menu_width(COMMANDS, false, m));
    let want = match state {
        SearchBox::Typing => content.max(rest),
        SearchBox::Idle { .. } => rest,
    };
    if row <= px(0.) {
        return TitlePlan {
            shown: COMMANDS,
            overflow: false,
            search: super::layout::search_width(px(0.), state, rest, content),
        };
    }
    let free = (row - chrome).max(px(0.));
    if menu_all + want <= free {
        return TitlePlan {
            shown: COMMANDS,
            overflow: false,
            search: want,
        };
    }
    // Shrink the search box toward its minimum before any button leaves the row.
    if menu_all + search_min <= free {
        return TitlePlan {
            shown: COMMANDS,
            overflow: false,
            search: want.min(free - menu_all),
        };
    }
    let search = search_min.min(free);
    let budget = (free - search).max(px(0.));
    let (shown, overflow) = fit_into(f32::from(budget), m);
    let menu = px(menu_width(shown, overflow, m));
    TitlePlan {
        shown,
        overflow,
        search: want.min((free - menu).max(px(0.))),
    }
}

/// The menu's keyboard, and what the last frame measured of the row under the title tabs and of
/// the operation button.
pub(super) struct TitleMenuKeys {
    pub(super) focus: FocusHandle,
    /// The button the keyboard is on; `None` is the first.
    at: Option<usize>,
    /// Commands drawn last frame, then the ones in » .
    shown: Vec<Cmd>,
    hidden: Vec<Cmd>,
    overflow: bool,
    /// A folder is on screen. A page that covers the panes greys every button.
    folder: bool,
    menu_open: bool,
    menu_at: usize,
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
            if next != self.shown.len() {
                self.menu_open = false;
            }
        }
        next.is_some()
    }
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
        let (shown, overflow) = fit_menu(width);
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
            .child(self.render_menu(folder, shown, overflow, window, cx))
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
        self.render_menu(true, shown, overflow, window, cx)
    }

    fn render_menu(
        &mut self,
        folder: bool,
        shown: usize,
        overflow: bool,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let commands: Vec<Cmd> = flat().collect();
        let n = shown.min(commands.len());
        self.title_menu.shown = commands[..n].to_vec();
        self.title_menu.hidden = commands[n..].to_vec();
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
            .pl(theme::s_8());
        let mut left = n;
        let mut started = false;
        let mut drawn = 0usize;
        for group in GROUPS {
            if left == 0 {
                break;
            }
            let take = left.min(group.len());
            if started {
                row = row.child(separator());
            }
            started = true;
            let mut buttons = div().flex().flex_none().items_center().gap(theme::s_4());
            for cmd in group.iter().take(take).copied() {
                let current = held && drawn == at;
                buttons = buttons.child(self.command_button(cmd, current, ring, window, cx));
                drawn += 1;
            }
            row = row.child(buttons);
            left -= take;
        }
        if self.title_menu.overflow {
            let current = held && drawn == at;
            row = row.child(self.overflow_button(current, ring, cx));
        }
        row.into_any_element()
    }

    fn command_button(
        &mut self,
        cmd: Cmd,
        current: bool,
        ring: bool,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let enabled = self.command_enabled(cmd);
        let selected = self.command_selected(cmd);
        let (label, tip) = self.command_tip(cmd, cx);
        let danger = matches!(cmd, Cmd::Delete);
        let mut button = IconButton::new(cmd.id(), cmd.icon(self), label)
            .size(IconButtonSize::Large)
            .disabled(!enabled)
            .danger(danger)
            .selected(selected);
        if enabled {
            button = button.on_click(cx.listener(move |this, event: &ClickEvent, window, cx| {
                this.activate(cmd, event.modifiers().shift, false, window, cx);
            }));
        }
        let open = matches!(cmd, Cmd::Sort | Cmd::View) && selected;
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
        if matches!(cmd, Cmd::Sort | Cmd::View) {
            el = el.a11y_open_close(open, cx.entity().downgrade(), move |this, window, cx| {
                if matches!(cmd, Cmd::Sort) {
                    this.toggle_sort_options_by_key(window, cx);
                } else {
                    this.toggle_view_options_by_key(window, cx);
                }
            });
        }
        let el = el.into_any_element();
        match cmd {
            Cmd::Sort => self.attach_sort_flyout(el, window, cx),
            Cmd::View => self.attach_view_flyout(el, window, cx),
            _ => el,
        }
    }

    fn overflow_button(&mut self, current: bool, ring: bool, cx: &mut Context<Self>) -> AnyElement {
        let open = self.title_menu.menu_open;
        let button = IconButton::new("menu-overflow", Icon::More, t!("sel.more"))
            .size(IconButtonSize::Large)
            .selected(open)
            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                this.title_menu.menu_open = !this.title_menu.menu_open;
                this.title_menu.menu_at = 0;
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
            root = root.child(self.overflow_panel(cx));
        }
        root.into_any_element()
    }

    fn overflow_panel(&mut self, cx: &mut Context<Self>) -> AnyElement {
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
        for (ix, cmd) in hidden.into_iter().enumerate() {
            let enabled = self.command_enabled(cmd);
            let (label, _) = self.command_tip(cmd, cx);
            let mut row = MenuRow::new(cmd.menu_id(), label)
                .icon(cmd.icon(self))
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
        let scrim = deferred(
            anchored().position(gpui::point(px(0.), px(0.))).child(
                div()
                    .id("title-menu-scrim")
                    .size_full()
                    .occlude()
                    .on_mouse_down(
                        gpui::MouseButton::Left,
                        cx.listener(|this, _: &gpui::MouseDownEvent, _, cx| {
                            cx.stop_propagation();
                            this.title_menu.menu_open = false;
                            cx.notify();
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

    /// Arrows, Home and End move; Escape closes » or goes back to the list. Shift+F10 opens »
    /// when something is in it.
    fn title_menu_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let m = &event.keystroke.modifiers;
        let key = event.keystroke.key.as_str();
        if (key == "f10" && m.shift && !m.control && !m.alt) || key == "menu" {
            if self.title_menu.overflow {
                self.title_menu.menu_open = true;
                self.title_menu.menu_at = 0;
                cx.notify();
            }
            cx.stop_propagation();
            return;
        }
        if m.modified() && !(self.title_menu.menu_open && key == "escape") {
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
            "up" => self.title_menu.menu_at = at.saturating_sub(1),
            "down" => self.title_menu.menu_at = (at + 1).min(n - 1),
            "home" => self.title_menu.menu_at = 0,
            "end" => self.title_menu.menu_at = n - 1,
            "enter" | "space" => {
                if let Some(cmd) = self.title_menu.hidden.get(at).copied() {
                    self.title_menu.menu_open = false;
                    self.activate(cmd, false, true, window, cx);
                }
            }
            _ => return false,
        }
        true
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
        cmd: Cmd,
        shift: bool,
        keyboard: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.command_enabled(cmd) {
            return;
        }
        match cmd {
            Cmd::NewFolder => self.new_folder(&NewFolder, window, cx),
            Cmd::Paste => self.paste_files(&PasteFiles, window, cx),
            Cmd::Cut => self.cut_files(&CutFiles, window, cx),
            Cmd::Copy => self.copy_files(&CopyFiles, window, cx),
            Cmd::Rename => self.rename_file(&RenameFile, window, cx),
            Cmd::Delete if shift => self.delete_permanently(&DeletePermanently, window, cx),
            Cmd::Delete => self.delete_files(&DeleteFiles, window, cx),
            Cmd::Sort if keyboard => self.toggle_sort_options_by_key(window, cx),
            Cmd::Sort => {
                self.toggle_sort_options(cx);
                self.flyout_return("sort-options", window, cx);
            }
            Cmd::View if keyboard => self.toggle_view_options_by_key(window, cx),
            Cmd::View => {
                self.toggle_view_options(cx);
                self.flyout_return("view-options", window, cx);
            }
            Cmd::Sync => cx.emit(ExplorerEvent::ToggleSync),
            Cmd::Compare => cx.emit(ExplorerEvent::ToggleCompare),
            Cmd::Preview => self.toggle_preview(cx),
            Cmd::SplitRight => cx.emit(ExplorerEvent::SplitRight),
            Cmd::SplitBelow => cx.emit(ExplorerEvent::SplitBelow),
        }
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

    fn command_enabled(&self, cmd: Cmd) -> bool {
        if !self.title_menu.folder {
            return false;
        }
        let (paste, new_folder) = self.folder_buttons();
        let picked = self.picked_count();
        match cmd {
            Cmd::NewFolder => new_folder,
            Cmd::Paste => paste,
            Cmd::Cut | Cmd::Copy | Cmd::Delete => picked >= 1,
            Cmd::Rename => picked == 1,
            Cmd::Sort => self.model.is_some() && !self.search.mode,
            Cmd::View | Cmd::Preview => self.model.is_some() || self.search.mode,
            Cmd::Sync => self.pane.is_pair && !self.locked,
            Cmd::Compare => self.pane.is_pair,
            Cmd::SplitRight | Cmd::SplitBelow => self.pane.can_split,
        }
    }

    fn command_selected(&self, cmd: Cmd) -> bool {
        match cmd {
            Cmd::Sort => self.sort_options.is_open(),
            Cmd::View => self.view_options.is_open(),
            Cmd::Sync => self.pane.synced,
            Cmd::Compare => self.pane.comparing,
            Cmd::Preview => self.display.preview_pane,
            _ => false,
        }
    }

    /// The button's name, and the tooltip (the name, then its shortcut).
    fn command_tip(&self, cmd: Cmd, cx: &App) -> (SharedString, String) {
        let label: SharedString = if matches!(cmd, Cmd::SplitRight | Cmd::SplitBelow)
            && !self.pane.can_split
            && self.title_menu.folder
        {
            t!("ctx.split_limit").into()
        } else {
            cmd.label().into_owned().into()
        };
        let tip = command_key(cmd, cx)
            .map_or_else(|| label.to_string(), |key| format!("{label} ({key})"));
        let tip = if matches!(cmd, Cmd::SplitRight | Cmd::SplitBelow) && !self.pane.can_split {
            label.to_string()
        } else {
            tip
        };
        (label, tip)
    }
}

fn command_key(cmd: Cmd, cx: &App) -> Option<String> {
    let id = cmd.command_id()?;
    let settings = crate::settings::SettingsStore::try_global(cx)?;
    let settings = settings.read(cx);
    crate::commands::find(id)
        .and_then(|command| crate::commands::shown_key(command, &settings.settings.shortcuts, cx))
}

impl Cmd {
    const fn id(self) -> &'static str {
        match self {
            Self::NewFolder => "menu-new-folder",
            Self::Paste => "menu-paste",
            Self::Cut => "menu-cut",
            Self::Copy => "menu-copy",
            Self::Rename => "menu-rename",
            Self::Delete => "menu-delete",
            Self::Sort => "sort-options",
            Self::View => "view-options",
            Self::Sync => "toggle-sync",
            Self::Compare => "toggle-compare",
            Self::Preview => "toggle-preview",
            Self::SplitRight => "toggle-split",
            Self::SplitBelow => "split-below",
        }
    }

    /// Id of the same command in the » menu, so it does not repeat a button's id.
    fn menu_id(self) -> SharedString {
        SharedString::from(format!("menu-more-{}", self.id()))
    }

    fn label(self) -> std::borrow::Cow<'static, str> {
        match self {
            Self::NewFolder => t!("ctx.new_folder"),
            Self::Paste => t!("ctx.paste"),
            Self::Cut => t!("sel.cut"),
            Self::Copy => t!("sel.copy"),
            Self::Rename => t!("sel.rename"),
            Self::Delete => t!("sel.delete"),
            Self::Sort => t!("view.sort"),
            Self::View => t!("view.options"),
            Self::Sync => t!("compare.sync_tip"),
            Self::Compare => t!("compare.compare_tip"),
            Self::Preview => t!("ctx.preview"),
            Self::SplitRight => t!("ctx.split_right"),
            Self::SplitBelow => t!("pane.open_below"),
        }
    }

    const fn command_id(self) -> Option<&'static str> {
        match self {
            Self::NewFolder => Some("new_folder"),
            Self::Paste => Some("paste"),
            Self::Cut => Some("cut"),
            Self::Copy => Some("copy"),
            Self::Rename => Some("rename"),
            Self::Delete => Some("delete"),
            Self::Sync => Some("toggle_sync_browsing"),
            Self::Compare => Some("compare_folders"),
            Self::Sort | Self::View | Self::Preview | Self::SplitRight | Self::SplitBelow => None,
        }
    }

    fn icon(self, explorer: &Explorer) -> Icon {
        match self {
            Self::NewFolder => Icon::FolderPlus,
            Self::Paste => Icon::Paste,
            Self::Cut => Icon::Cut,
            Self::Copy => Icon::Copy,
            Self::Rename => Icon::Rename,
            Self::Delete => Icon::Trash,
            Self::Sort => Icon::Sort,
            Self::View => view_icon(explorer.view_mode),
            Self::Sync => Icon::Link,
            Self::Compare => Icon::Compare,
            Self::Preview => Icon::Preview,
            Self::SplitRight => Icon::ArrowRight,
            Self::SplitBelow => Icon::ArrowDown,
        }
    }
}

fn separator() -> impl IntoElement {
    div()
        .w(px(1.))
        .h(theme::s_16())
        .mx(theme::s_8())
        .flex_none()
        .bg(theme::line())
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
    use super::{COMMANDS, Metrics, fit_into, menu_width};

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
        // 8 + (32+4+32) + 17 + (4*32+3*4) + 17 + (5*32+4*4) + 17 + (32+4+32)
        assert!((menu_width(COMMANDS, false, metrics()) - 511.).abs() < 0.01);
    }

    #[test]
    fn a_row_one_pixel_short_moves_the_tail_into_the_menu() {
        let m = metrics();
        let all = menu_width(COMMANDS, false, m);
        assert_eq!(fit_into(all, m), (COMMANDS, false));
        let (n, overflow) = fit_into(all - 1., m);
        assert!(overflow);
        assert!(n < COMMANDS);
        assert!(menu_width(n, true, m) <= all - 1.);
    }

    #[test]
    fn nothing_fits_but_the_overflow_button() {
        let (n, overflow) = fit_into(0., metrics());
        assert_eq!((n, overflow), (0, true));
    }
}
