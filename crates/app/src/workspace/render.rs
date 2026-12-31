//! Drawing the window: the frame with the sidebar column, the page or the panes, the overlays over
//! them, and the tabs on top.

use gpui::{
    AnyElement, App, ClickEvent, Context, DragMoveEvent, ExternalPaths, MouseButton,
    MouseDownEvent, MouseUpEvent, Window, div, prelude::*, px,
};

use super::tooltips::{note_drop, note_menu_open};
use super::{
    AddFavorite, CompareFolders, DuplicateTab, GoHome, OpenFolderWatch, OpenPalette,
    OpenSetupGuide, OpenTerminal, OpenTerminalAdmin, SelectDifferences, ToggleSyncBrowsing,
    Workspace, drag_area, drag_area_quiet, sidebar, strip_drag_area, tabmove, tabstrip,
    update_page,
};
use crate::a11y::A11yExt as _;
use crate::settings::BookmarksBarPlace;
use crate::theme::{self, UiFont as _};
use crate::workspace::TooltipBelowExt as _;

impl Render for Workspace {
    #[expect(
        clippy::too_many_lines,
        reason = "the window's element tree reads top to bottom"
    )]
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        crate::redraw::drawing(cx.entity_id());
        self.seed_bookmarks(cx);
        crate::frame_probe::frame_started();
        crate::a11y::sync(window);
        // Only the first frame times the start.
        let start_clock = std::mem::take(&mut self.start_clock);
        self.last_viewport_width = window.viewport_size().width;
        self.sync_window_title(window, cx);
        self.publish_api_state(window, cx);
        self.drop_stale_menu();
        let place_menu = self.render_place_menu(cx);
        // Tooltips stay hidden under a menu and while the title-bar editor is open (its layer
        // takes the pointer, so a tooltip shown as it opened would never go).
        let menu_open = self.menu.is_some() || place_menu.is_some();
        note_menu_open(window, menu_open || self.toolbar_editor.is_some());
        let sidebar_menu = self.render_sidebar_menu(window, cx);
        // After the menu: one that just closed gives the keyboard back to the sidebar this frame,
        // which has to hold it now, or nothing does (#795).
        {
            let sidebar = self.sidebar.read(cx);
            sidebar.keys.focused.set(sidebar.focus.is_focused(window));
            sidebar
                .panel_keys
                .focused
                .set(sidebar.panel_focus.is_focused(window));
        }
        // The settings dropdown's list shown last frame draws again after this one: with the rows
        // the page draws now, or not at all once its dropdown (or the page) closed, and its window
        // goes.
        if let Some(popup) = self.dropdown_window.take() {
            App::defer(cx, move |cx| {
                let _ = popup.update(cx, |_, window, _| window.refresh());
            });
        }
        self.after_drag(window, cx);
        self.tab_drag.frame();
        self.sidebar.update(cx, |s, cx| {
            s.favorite_drag.frame();
            s.pin_target.update(window, cx);
        });
        self.tab_layout.borrow_mut().clear();
        self.sync_panes(cx);
        self.settings_follow_navigation(cx);
        self.manager_follow_navigation(cx);
        self.recycle_follow_navigation(cx);
        self.home_follow_navigation(cx);
        self.home_sync_favorite_images(window, cx);
        self.sync_history_pages(cx);
        self.whats_new_follow_navigation(cx);
        self.welcome_follow_navigation(cx);
        // Once the pages followed the navigation: what the tab shows now is settled.
        self.keys_follow_content(window, cx);
        self.run_kept_searches(cx);
        let questions = self.render_covered_questions(window, cx);
        Self::whats_new_on_startup(window, cx);
        Self::welcome_on_startup(window, cx);
        self.save_session_if_changed(window, cx);
        self.refresh_compare(cx);
        // The tabs on top: the sidebar's column is not drawn (a test can ask for it). Its
        // navigation group is at the start of the panes' bars (`Bar::nav_drawn`), and the title
        // row starts with the window lead.
        let horizontal = Self::horizontal_tabs(cx);
        let gone = horizontal && !theme::show_places_column();
        if theme::set_sidebar_gone(gone) {
            for pane in &self.tabs[self.active].panes {
                pane.view.update(cx, |_, cx| cx.notify());
            }
        }
        let rows_h = Self::top_rows_height(cx);
        // What the sidebar draws from the window, as of this frame: it redraws only if that
        // changed.
        let props = self.sidebar_props(cx);
        self.sidebar.update(cx, |s, cx| s.set_props(props, cx));
        self.schedule_folder_tree_follow(cx);
        let body = self.render_body(start_clock, window, cx);
        // The title-bar editor, while it is open, over the window (`toolbar_editor.rs`).
        let editor = self.render_toolbar_editor(window, cx);
        let root = div().id("workspace").key_context("Workspace");
        // Where no place under the pointer takes a drop, the drag card and the cursor of a drag
        // from another program say so.
        crate::explorer::report_nothing(root, crate::explorer::drop_policy::Target::Nothing)
            .relative()
            .size_full()
            .flex()
            .flex_col()
            // Under a translucent material the frame is drawn with a grain instead, which keeps
            // the material's gradient from showing as bands (`grain.rs`, #1164).
            .when(!theme::mica(), |d| d.bg(theme::frame()))
            .text_color(theme::text())
            .ui_font()
            .text_size(theme::fs_14())
            // First, so it hears every mouse event before the elements do.
            .child(self.held_buttons.watch())
            .child(self.touch_hold.watch())
            // Under everything else.
            .children(super::grain::frame_layer())
            .when(
                self.dividers.panes
                    || self.dividers.sidebar
                    || self.dividers.tab_column
                    || self.dividers.folder_tree
                    || self.dividers.bookmarks_bar,
                gpui::Styled::cursor_col_resize,
            )
            .when(self.dividers.pane_rows, gpui::Styled::cursor_row_resize)
            .on_action(cx.listener(Self::new_tab))
            .on_action(cx.listener(|this, _: &DuplicateTab, window, cx| {
                this.duplicate_tab(this.active, window, cx);
            }))
            .on_action(cx.listener(|this, _: &OpenTerminal, _, cx| {
                let view = this.active_view().clone();
                view.update(cx, |e, _| e.open_terminal(&[]));
            }))
            .on_action(cx.listener(|this, _: &OpenTerminalAdmin, _, cx| {
                let view = this.active_view().clone();
                view.update(cx, |e, _| e.open_terminal_admin(&[]));
            }))
            .on_action(cx.listener(Self::new_window))
            .on_action(cx.listener(Self::toggle_sidebar))
            .on_action(cx.listener(Self::toggle_bookmarks_bar))
            .on_action(cx.listener(Self::toggle_folder_tree))
            .on_action(cx.listener(Self::edit_layout))
            .on_action(cx.listener(Self::read_status_line))
            .on_action(cx.listener(Self::focus_next_region))
            .on_action(cx.listener(Self::focus_prev_region))
            .on_action(cx.listener(Self::focus_next_stop))
            .on_action(cx.listener(Self::focus_prev_stop))
            .on_mouse_up(
                gpui::MouseButton::Left,
                cx.listener(|this, _: &gpui::MouseUpEvent, _, _| {
                    // Released outside the title row (or outside the window and
                    // back): a stale press must not turn the next file drag
                    // into a window move.
                    this.title_drag_press = None;
                }),
            )
            .on_mouse_move(cx.listener(|this, e: &gpui::MouseMoveEvent, window, cx| {
                this.peek_pointer_moved(e, cx);
                // A press on a narrow title-row spacer leaves it with the first move;
                // the window still hears the move here and starts the drag.
                if let Some(start) = this.title_drag_press {
                    if e.pressed_button == Some(gpui::MouseButton::Left) {
                        let delta = e.position - start;
                        let threshold = cx.drag_threshold();
                        if delta.x.abs() > threshold.width || delta.y.abs() > threshold.height {
                            this.title_drag_press = None;
                            window.start_window_move();
                        }
                    } else {
                        this.title_drag_press = None;
                    }
                }
            }))
            .on_action(cx.listener(Self::open_palette))
            .on_action(cx.listener(Self::open_command_palette))
            .on_action(cx.listener(Self::open_tab_search))
            .on_action(cx.listener(|this, _: &super::OpenBasket, _, cx| {
                this.open_file_basket(cx);
            }))
            .on_action(cx.listener(Self::open_settings))
            .on_action(cx.listener(Self::open_bookmark_manager))
            .on_action(cx.listener(Self::close_active))
            .on_action(cx.listener(Self::reopen_closed_tab))
            .on_action(cx.listener(Self::next_tab))
            .on_action(cx.listener(Self::prev_tab))
            .on_action(cx.listener(|this, _: &ToggleSyncBrowsing, _, cx| {
                this.toggle_sync(this.active, cx);
            }))
            .on_action(cx.listener(|this, _: &CompareFolders, _, cx| {
                this.toggle_compare(this.active, cx);
            }))
            .on_action(cx.listener(|this, _: &AddFavorite, window, cx| {
                this.open_favorite_dialog(window, cx);
            }))
            .on_action(cx.listener(|_, _: &OpenFolderWatch, _, cx| {
                crate::watch::open(cx);
            }))
            .on_action(cx.listener(|this, _: &SelectDifferences, _, cx| {
                this.select_differences(this.active, cx);
            }))
            .on_action(cx.listener(Self::toggle_takeover))
            .on_action(|_: &super::Quit, _, cx| crate::tray::quit(cx))
            .on_action(cx.listener(|this, _: &OpenSetupGuide, window, cx| {
                this.open_welcome(false, None, window, cx);
            }))
            .on_action(cx.listener(|_, _: &super::OpenHelp, _, cx| {
                crate::help::open(cx);
            }))
            .on_key_down(cx.listener(Self::on_key_down))
            .on_action(cx.listener(|this, _: &crate::clipboard_hotkey::OpenClipboardPath, _, cx| {
                let services = this.services.clone();
                crate::clipboard_hotkey::open(cx, &services);
            }))
            .on_action(cx.listener(|_, _: &crate::dialog_jump::JumpToFolder, _, _| {
                crate::dialog_jump::jump_now();
            }))
            .on_action(cx.listener(|this, a: &crate::explorer::FocusComputerSearch, window, cx| {
                this.page_key(window, cx, |e, window, cx| e.focus_computer_search(a, window, cx));
            }))
            .on_action(cx.listener(|this, a: &crate::explorer::FocusSearch, window, cx| {
                this.page_key(window, cx, |e, window, cx| e.focus_search(a, window, cx));
            }))
            .on_action(cx.listener(|this, a: &crate::explorer::FocusFilter, window, cx| {
                // A page with a search box of its own (the Recycle Bin, Home) keeps the key
                // (#559); otherwise the page steps aside for the folder under it (#77).
                if this.focus_manager_search(window, cx) {
                    return;
                }
                if !this.focus_page_search(window, cx) {
                    this.page_key(window, cx, |e, window, cx| e.focus_filter(a, window, cx));
                }
            }))
            .on_action(cx.listener(|this, a: &crate::explorer::FocusPathBar, window, cx| {
                // Home has the path bar too (#479): the key edits it there, and Home stays.
                if let Some(home) = this.home_focus(cx) {
                    let view = this.active_view().clone();
                    view.update(cx, |e, cx| e.edit_path_on_home(home, window, cx));
                    return;
                }
                this.page_key(window, cx, |e, window, cx| e.focus_path_bar(a, window, cx));
            }))
            .on_action(cx.listener(|this, a: &crate::explorer::GoUp, window, cx| {
                // Nothing is above Home (#878); its Up button is disabled too.
                if this.home_open() {
                    return;
                }
                // Another page steps aside; from a drive's root Up would open Home over it.
                this.page_key(window, cx, |e, window, cx| {
                    if !e.at_drive_root() {
                        e.go_up(a, window, cx);
                    }
                });
            }))
            .on_action(cx.listener(|this, _: &GoHome, window, cx| {
                this.open_home(false, window, cx);
            }))
            // Back and forward on a page, as the mouse buttons there: the pane steps through its
            // history, pages included.
            .on_action(cx.listener(|this, a: &crate::explorer::GoBack, window, cx| {
                let view = this.active_view().clone();
                view.update(cx, |e, cx| e.go_back(a, window, cx));
            }))
            .on_action(cx.listener(|this, a: &crate::explorer::GoForward, window, cx| {
                let view = this.active_view().clone();
                view.update(cx, |e, cx| e.go_forward(a, window, cx));
            }))
            // From a page or the sidebar; a pane with the keyboard undoes by itself.
            .on_action(cx.listener(|this, a: &crate::explorer::UndoFileOp, window, cx| {
                let view = this.active_view().clone();
                view.update(cx, |e, cx| e.undo_file_op(a, window, cx));
            }))
            .on_action(cx.listener(|this, a: &crate::explorer::RedoFileOp, window, cx| {
                let view = this.active_view().clone();
                view.update(cx, |e, cx| e.redo_file_op(a, window, cx));
            }))
            .capture_action(cx.listener(|this, _: &crate::explorer::GoBack, window, cx| {
                if Self::across_tabs(cx) {
                    cx.stop_propagation();
                    this.step_timeline(true, window, cx);
                }
            }))
            .capture_action(cx.listener(|this, _: &crate::explorer::GoForward, window, cx| {
                if Self::across_tabs(cx) {
                    cx.stop_propagation();
                    this.step_timeline(false, window, cx);
                }
            }))
            // Mouse back/forward act on release, like File Explorer and browsers (#497).
            .capture_any_mouse_up(cx.listener(|this, event: &MouseUpEvent, window, cx| {
                if event.button == MouseButton::Left && cx.has_active_drag() {
                    note_drop(window);
                }
                let MouseButton::Navigate(direction) = event.button else {
                    return;
                };
                if crate::press_guard::is_cancel(event) {
                    return;
                }
                let back = direction == gpui::NavigationDirection::Back;
                if Self::across_tabs(cx) {
                    cx.stop_propagation();
                    this.step_timeline(back, window, cx);
                }
            }))
            // A two-finger touchpad swipe anywhere in the window goes back or forward (#70).
            .on_scroll(cx.listener(Self::on_swipe))
            // Mouse back/forward anywhere in the window (the sidebar, the tab list, Home and the
            // other pages) move the active tab; over a list the pane itself handles them (#8).
            .on_mouse_up(
                MouseButton::Navigate(gpui::NavigationDirection::Back),
                cx.listener(|this, _: &MouseUpEvent, window, cx| {
                    let view = this.active_view().clone();
                    view.update(cx, |e, cx| e.go_back(&crate::explorer::GoBack, window, cx));
                }),
            )
            .on_mouse_up(
                MouseButton::Navigate(gpui::NavigationDirection::Forward),
                cx.listener(|this, _: &MouseUpEvent, window, cx| {
                    let view = this.active_view().clone();
                    view.update(cx, |e, cx| {
                        e.go_forward(&crate::explorer::GoForward, window, cx);
                    });
                }),
            )
            // Pressing or releasing Ctrl/Shift/Alt during a drag updates the drop action shown on
            // the drag card at once (#1474).
            .on_modifiers_changed(|_, window, cx| {
                crate::explorer::keys_changed_mid_drag(window, cx);
            })
            // A file drag running over the window raises the closed basket's
            // peek button (`basket_panel.rs`); every drag move is heard here.
            .on_drag_move(cx.listener(
                |this, e: &DragMoveEvent<crate::explorer::DraggedFiles>, _, cx| {
                    let dragged = e.drag(cx);
                    this.note_file_drag_for_basket(
                        dragged.shelf.is_some(),
                        dragged.recycled.is_some(),
                        cx,
                    );
                },
            ))
            .on_drag_move(cx.listener(
                |this, _: &DragMoveEvent<ExternalPaths>, _, cx| {
                    this.note_file_drag_for_basket(false, false, cx);
                },
            ))
            .child(body)
            .child(Self::watch_pointer_exit(cx))
            .children(self.render_split_drop_zone(cx))
            .children(self.render_pane_press(cx))
            // Horizontal tabs: the pin zone floats under the start of the strip, where the pinned
            // tabs are, without moving the tabs.
            .when(horizontal, |d| {
                d.children(self.pin_drop_zone(cx).map(|zone| {
                    // An opaque card under the accent wash, since it covers the panes (and keeps
                    // the drop from reaching what is under it). The strip is under the title row
                    // (or in it), right of the sidebar.
                    div()
                        .occlude()
                        .absolute()
                        .top(rows_h + theme::s_4())
                        .left(theme::columns_width() + theme::s_8())
                        .w(theme::sidebar_full_width() - theme::s_16())
                        .rounded(theme::r_8())
                        .bg(theme::overlay())
                        .shadow(theme::elev_float())
                        .child(zone)
                }))
            })
            .children(self.render_drag_out_watch(cx))
            .children(Self::render_drag_end_watch(cx))
            // While files are dragged and the basket is closed, its button
            // peeks at the bottom centre (`basket_panel.rs`).
            .children(self.render_basket_peek(cx))
            .children(self.render_tab_drop_watch(cx))
            .children(editor)
            .children(sidebar_menu)
            .children(place_menu)
            .children(questions)
            .children(self.render_welcome_tip(cx))
            .children(update_page::update_notice(cx))
            .children(self.render_updated_notice(cx))
            .children(self.render_recycle_ask())
            .children(self.dialogs.net())
            .children(self.dialogs.archive_password())
            .children(self.dialogs.favorite())
            .children(self.palette.open.as_ref().map(|(palette, _)| {
                // Ctrl+T: clicking the backdrop closes it.
                let veil = div()
                    .id("palette-veil")
                    .absolute()
                    .inset_0()
                    .flex()
                    .flex_col()
                    .items_center()
                    .pt(crate::theme::scaled_px(96.))
                    // A light scrim over the whole window (sidebar and title bar too), like
                    // Quick Look; it occludes so the list underneath shows no hover.
                    .occlude()
                    .bg(theme::scrim())
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|this, _: &MouseDownEvent, window, cx| {
                            this.dismiss_palette(window, cx);
                        }),
                    )
                    // Ctrl+T panel slides down and fades in (with the veil).
                    .child(crate::motion::appear(
                        div().child(palette.clone()),
                        "palette-appear",
                        0.,
                        -crate::motion::SLIDE,
                    ));
                crate::motion::appear(veil, "palette-veil-appear", 0., 0.)
            }))
            // Dismissed: the veil and panel fade out together, inert.
            .children(
                self.palette.closing
                    .as_ref()
                    .filter(|_| self.palette.open.is_none())
                    .map(|ghost| {
                        gpui::AnimationExt::with_animation(
                            div()
                                .absolute()
                                .inset_0()
                                .flex()
                                .flex_col()
                                .items_center()
                                .pt(crate::theme::scaled_px(96.))
                                .bg(theme::scrim())
                                .child(crate::motion::inert(div().child(ghost.value.clone()))),
                            ghost.id("palette-leave"),
                            crate::motion::exit(),
                            |el, t| crate::motion::slide_out(el, t, 0., 0.),
                        )
                    }),
            )
            .children(self.render_bookmarks_overlay(window, cx))
            .children(crate::frame_probe::marker())
            // Over everything else: the edges that resize the window where the system doesn't.
            .children(crate::chrome::resize_frame(window))
            // What "Read status line" says (`status_read.rs`).
            .children(self.status_said.element())
            // Last, so it is what a screen reader finds at the window's bottom edge.
            .children(self.render_status_line(cx))
    }
}

/// How far the window's status bar reaches past the window's left, right and bottom edges, into
/// the invisible resize border Windows counts as part of the window.
const STATUS_REACH: f32 = 24.;

impl Workspace {
    /// The window under its overlays: one title row across the whole window, then the columns
    /// under it — the bookmarks tree when it is on a side, the sidebar / vertical tab column,
    /// the folder tree, and what the active tab shows (a page, or the panes). Every column
    /// starts under the title row, so the first vertical tab lines up with the top of the
    /// body beside it.
    fn render_body(
        &self,
        start_clock: crate::explorer::StartClock,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        // Settings and Recycle Bin pages replace the panes; the sidebar stays. Each returns
        // its title segment apart from its body (`title_bar::ContentLayout`).
        let content = match self.render_settings_page(window, cx) {
            Some(page) => self.over_covered_pane(page, cx),
            None => match self.render_manager_page(window, cx) {
                Some(page) => self.over_covered_pane(page, cx),
                None => match self.render_recycle_page(window, cx) {
                    Some(page) => self.over_covered_pane(page, cx),
                    None => match self.render_home_page(window, cx) {
                        Some(page) => page,
                        None => {
                            if let Some(page) = self.render_whats_new_page(window, cx) {
                                self.over_covered_pane(page, cx)
                            } else if let Some(page) = self.render_welcome_page(window, cx) {
                                self.over_covered_pane(page, cx)
                            } else {
                                self.hand_start_clock(start_clock, cx);
                                self.render_panes(window, cx)
                            }
                        }
                    },
                },
            },
        };
        let gone = theme::sidebar_gone();
        let title = self.render_window_title_row(content.title, content.caption, gone, window, cx);
        // The left column under the title row: the sidebar, the vertical tab column, or the
        // column of icons it collapses to. The sidebar draws itself, as a view of its own.
        // With nothing to show it isn't drawn (`theme::sidebar_gone`): the window leaves the
        // gap before the paper it leaves after it.
        let left = if gone {
            div()
                .w(theme::left_column_width())
                .flex_none()
                .h_full()
                .into_any_element()
        } else {
            div()
                .id("sidebar-column")
                .debug_selector(|| "sidebar-column".to_owned())
                .w(theme::left_column_width())
                .flex_none()
                .h_full()
                .relative()
                .flex()
                .flex_col()
                .child(self.sidebar.clone())
                .into_any_element()
        };
        let folder_tree_open = theme::folder_tree_open();
        let folder_tree = folder_tree_open.then(|| {
            div()
                .w(theme::folder_tree_width())
                .flex_none()
                .h_full()
                .child(self.render_folder_tree(cx))
                .into_any_element()
        });
        // The bookmarks tree: left of the tab column / sidebar, or at the window's right
        // edge, under the title row either way. The horizontal bar is only for the Top
        // placement (`bookmarks_bar_shown`), in the content's body.
        let bookmarks_place = Self::bookmarks_bar_place(cx);
        let bookmarks_open = Self::bookmarks_tree_shown(cx);
        let mut bookmarks_tree = bookmarks_open.then(|| {
            div()
                .w(theme::bookmarks_bar_width())
                .flex_none()
                .h_full()
                .child(self.render_bookmarks_tree(window, cx))
                .into_any_element()
        });
        let mut columns = div().relative().flex().flex_1().min_h_0();
        if bookmarks_place == BookmarksBarPlace::Left {
            columns = columns.children(bookmarks_tree.take());
        }
        columns = columns
            .child(left)
            // Between the left column (tab column or sidebar) and the panes, under the title
            // row.
            .children(folder_tree)
            .child(content.body);
        if bookmarks_place == BookmarksBarPlace::Right {
            columns = columns.children(bookmarks_tree.take());
        }
        // The file basket's right panel is the window's outermost right column.
        columns = columns.children(self.render_basket_right(window, cx));
        // The resize edges are over the columns, so they start under the title row with them.
        let columns = columns
            .when(!gone, |d| d.children(self.render_sidebar_edge(cx)))
            .when(!gone, |d| d.children(self.render_tab_column_edge(cx)))
            .when(folder_tree_open, |d| {
                d.children(self.render_folder_tree_edge(cx))
            })
            .when(bookmarks_open, |d| {
                d.children(self.render_bookmarks_bar_edge(cx))
            })
            .into_any_element();
        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .child(title)
            .child(columns)
            // The file basket's bottom panel: full width under every column and pane,
            // the favorites, the vertical tabs and the status rows included.
            .children(self.render_basket_bottom(window, cx))
            .into_any_element()
    }

    /// The window title row: one row across the whole window, in segments as wide as the
    /// columns under them (`title_bar.rs`). An empty drag area starts it, over the left-hand
    /// bookmarks tree when there is one; the Settings gear and window buttons end it, over
    /// the right-hand tree when there is one.
    fn render_window_title_row(
        &self,
        content_title: AnyElement,
        caption: Option<AnyElement>,
        gone: bool,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let left_tree = Self::bookmarks_tree_left(cx);
        let right_tree = Self::bookmarks_tree_right(cx);
        let sidebar_segment = if gone {
            drag_area("sidebar-gap", cx)
                .debug_selector(|| "sidebar-gap".to_owned())
                .w_full()
                .h_full()
                .into_any_element()
        } else {
            self.sidebar
                .update(cx, |sidebar, cx| sidebar.render_title_segment(cx))
        };
        // The gear and window buttons over the right-hand tree, with drag area before them.
        // The segment is at least as wide as they are, so a narrow tree doesn't push them
        // off the window edge; the content segment gives up the difference.
        let caption_segment = right_tree.then(|| {
            let caption = caption.unwrap_or_else(|| {
                Self::caption_element(self.title_ops(window, cx), self.settings_gear(cx), window)
            });
            let caption_min = theme::h_ctl()
                + theme::s_8()
                + theme::h_ctl() * 3.
                + theme::s_2() * 2.
                + theme::s_8();
            div()
                .id("bookmarks-title-right")
                .debug_selector(|| "bookmarks-title-right".to_owned())
                .w(theme::bookmarks_bar_width().max(caption_min))
                .flex_none()
                .h_full()
                .flex()
                .items_center()
                .child(
                    drag_area("caption-lead", cx)
                        .debug_selector(|| "caption-lead".to_owned())
                        .flex_1()
                        .min_w_0()
                        .h_full(),
                )
                .child(caption)
                .child(
                    drag_area("title-end", cx)
                        .debug_selector(|| "title-end".to_owned())
                        .w(theme::s_8())
                        .h_full(),
                )
                .into_any_element()
        });
        div()
            .id("title-row")
            .debug_selector(|| "title-row".to_owned())
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .w_full()
            .h(theme::h_bar())
            .when(left_tree, |row| row.child(Self::title_logo_segment(cx)))
            .child(
                div()
                    .w(theme::left_column_width())
                    .flex_none()
                    .h_full()
                    .child(sidebar_segment),
            )
            .when(theme::folder_tree_open(), |row| {
                row.child(
                    drag_area("folder-tree-title", cx)
                        .debug_selector(|| "folder-tree-title".to_owned())
                        .w(theme::folder_tree_width())
                        .flex_none()
                        .h_full(),
                )
            })
            .child(
                div()
                    .id("title-content")
                    .debug_selector(|| "title-content".to_owned())
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .child(content_title),
            )
            .children(caption_segment)
            .into_any_element()
    }

    /// The title row's segment over the left-hand favorites tree: the Tetra brand in one
    /// quiet drag area with the empty room beside it. Dragging it moves the window, and a
    /// right click opens nothing.
    fn title_logo_segment(cx: &mut Context<Self>) -> AnyElement {
        div()
            .id("bookmarks-title-left")
            .debug_selector(|| "bookmarks-title-left".to_owned())
            .w(theme::bookmarks_bar_width())
            .flex_none()
            .h_full()
            .flex()
            .items_center()
            .child(
                drag_area_quiet("title-logo", cx.entity().downgrade())
                    .debug_selector(|| "title-logo".to_owned())
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .flex()
                    .items_center()
                    .pl(theme::s_12())
                    .child(crate::brand::title_brand()),
            )
            .into_any_element()
    }

    /// The window's status bar for screen readers (#795): the active pane's status row, as one
    /// status bar along the window's bottom edge. NVDA's "read status bar" (NVDA+End) takes the
    /// element at the window's bottom-left corner and looks for a status bar among it and its
    /// parents; the panes' own rows start right of the sidebar, so it never found one. It reaches
    /// past the edges (the corner NVDA uses may be the window's outer one) and is 2 px tall
    /// inside, takes no pointer and draws nothing. Only while a screen reader is attached, and
    /// none while a page (Home, Settings, the Recycle Bin) is shown.
    fn render_status_line(&self, cx: &App) -> Option<AnyElement> {
        if !crate::a11y::active() || self.page_focus(cx).is_some() {
            return None;
        }
        let text = self.active_view().read(cx).status_line(cx)?;
        Some(
            div()
                .id("window-status")
                .debug_selector(|| "window-status".to_owned())
                .a11y(gpui::Role::Status, text)
                .absolute()
                .left(px(-STATUS_REACH))
                .right(px(-STATUS_REACH))
                .bottom(px(-STATUS_REACH))
                .h(px(STATUS_REACH + 2.))
                .into_any_element(),
        )
    }
}

impl Workspace {
    /// Horizontal tabs: tabs on the top row like a browser, caption buttons on the far right.
    /// Tabs on top: the strip under the title row (of the panes, or of the page shown instead).
    /// None with the tabs in the title bar, where the window's title row has them
    /// (`title_bar.rs`).
    pub(super) fn tab_strip_under_bar(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        Self::strip_own_row(cx).then(|| self.render_tab_strip(false, window, cx))
    }

    /// While tabs closed with the mouse keep their widths (#488): watches the window's pointer
    /// and lets them go once it is off the strip. The tabs over the strip take its hover, so the
    /// strip's own hover can't tell.
    fn strip_leave_watch(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        self.strip.hold.get()?;
        let ws = cx.entity().downgrade();
        Some(
            gpui::canvas(
                |_, _, _| {},
                move |bounds, (), window, _| {
                    window.on_mouse_event(move |e: &gpui::MouseMoveEvent, phase, _, cx| {
                        if phase == gpui::DispatchPhase::Capture && !bounds.contains(&e.position) {
                            let _ = ws.update(cx, Self::strip_left);
                        }
                    });
                },
            )
            .absolute()
            .size_full()
            .into_any_element(),
        )
    }

    /// The tabs on top: the tab-search button at the very front, then the tabs, in a row of
    /// their own under the title row, with "+", the drag area, the Workspaces button and the
    /// tab layout button; or (`in_title`) the button and the tabs, for the title row that has
    /// the rest (`title_bar.rs`), where they shrink further before the "All tabs" list takes
    /// over from the scroll buttons.
    #[expect(
        clippy::too_many_lines,
        reason = "the strip's parts left to right, as on screen"
    )]
    pub(super) fn render_tab_strip(
        &self,
        in_title: bool,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        // The active tab's highlight travels to the new one when it changes (#605).
        let active = self.tabs.get(self.active).map(|t| t.id);
        self.sidebar.read(cx).tabs_glide.target(active.as_ref());
        let tabs: Vec<AnyElement> = (0..self.tabs.len())
            .map(|ix| {
                // Every tab is as wide as its title and buttons need, between the strip's
                // minimum and maximum; a crowded strip shrinks them to the minimum and
                // then scrolls (in the title bar, further, to their icon).
                div()
                    .w(self.tab_width(ix, window, cx))
                    .min_w(crate::theme::scaled_px(if in_title {
                        tabstrip::TITLE_TAB_MIN_W
                    } else {
                        tabstrip::TAB_MIN_W
                    }))
                    .flex_shrink(1.)
                    .child({
                        let strip_close = self.strip_close_shown(ix);
                        self.sidebar
                            .update(cx, |s, cx| s.render_tab(ix, strip_close, true, cx))
                    })
                    .into_any_element()
            })
            .collect();
        // The active tab is scrolled into view each time it changes (opened, switched to with keys).
        let scroll = &self.strip.scroll;
        // Again when the strip changes width (the window was made narrower, say).
        let reveal = (self.active, scroll.bounds().size.width);
        if self.strip.revealed.get() != Some(reveal) {
            // Once the tabs were laid out (the first frame after opening has no places yet).
            if scroll.bounds_for_item(self.active).is_some() {
                self.strip.revealed.set(Some(reveal));
                scroll.scroll_to_item(self.active);
            } else if reveal.1 <= px(0.) {
                // Not laid out yet: once more next frame (never in a loop).
                cx.notify();
            }
        }
        // Tabs cut off: scroll buttons at both ends of the tabs say so and step to them (#541).
        // In the title bar the "All tabs" list after them does instead (`title_bar.rs`).
        let edges = tabstrip::StripEdges::of(scroll);
        let strip_w = in_title
            .then(|| self.title_strip_width(window, cx))
            .flatten();
        let strip = div()
            .id("tab-strip")
            .debug_selector(|| "tab-strip".to_owned())
            .relative()
            .child(self.tab_area_recorder(tabmove::AreaPart::Strip))
            .a11y(gpui::Role::TabList, t!("sidebar.tabs").into_owned())
            // Dropping a tab between tabs or on the empty space to the right moves it to the end.
            .on_drop(cx.listener(Self::drop_tab_at_end))
            // Tabs closed with the mouse keep their widths until the pointer leaves (#488).
            .children(self.strip_leave_watch(cx))
            .flex()
            .items_center()
            .gap(theme::s_4());
        let strip = if in_title {
            // Its tabs' own widths, or what the title row leaves them when that is less, giving
            // way down to nothing; the row's empty drag area is what is left over. The width is
            // the basis, so a row that turns out narrower than counted still shrinks it.
            strip.h_full().min_w_0().when_some(strip_w, gpui::Styled::w)
        } else {
            strip
                .h(theme::h_bar())
                .pl(theme::s_8())
                .pr(theme::s_8())
                .flex_none()
        };
        strip
            // The tab-search button at the very front of the tabs, as in the vertical
            // column's heading.
            .child(sidebar::tab_search_button(cx.entity().downgrade()))
            .when(edges.overflow && !in_title, |d| {
                d.child(Self::strip_scroll_button(false, edges.back, cx))
            })
            // Under the tabs: where the active tab's highlight travels.
            .child(self.sidebar.read(cx).tabs_glide.layer(scroll.clone()))
            // A drag resting at either end scrolls the tabs that way.
            .children(crate::explorer::edge_scroller(
                scroll.clone(),
                crate::explorer::ScrollAxis::Horizontal,
                cx,
            ))
            // Maximized, the screen's top edge is the pointer's stop: the tabs reach it, where the
            // title row's drag area would take the click and start moving the window (#1095).
            // Under the tabs' own scroll area, or it would keep the wheel from them.
            .when(in_title && window.is_maximized(), |d| {
                d.child(
                    div()
                        .id("tab-strip-edge")
                        .debug_selector(|| "tab-strip-edge".to_owned())
                        .absolute()
                        .top_0()
                        .left_0()
                        .right_0()
                        .h(tabstrip::top_edge_reach())
                        .cursor_pointer()
                        // Under the pointer the drag area behind it isn't asked: not a caption.
                        .occlude()
                        .on_click(cx.listener(|this, e: &ClickEvent, window, cx| {
                            this.click_tab_column(e.position().x, window, cx);
                        })),
                )
            })
            // Too many tabs to fit: they scroll sideways (the wheel scrolls them too) instead of
            // the last ones being cut off. As tall as the row, so the wheel also works just above
            // and below them.
            .child(
                div()
                    .id("tab-strip-tabs")
                    .debug_selector(|| "tab-strip-tabs".to_owned())
                    .h_full()
                    .flex()
                    .items_center()
                    .gap(theme::s_4())
                    .min_w_0()
                    // In the title bar, with the strip's width set: what the strip has left.
                    .when(strip_w.is_some(), gpui::Styled::flex_1)
                    .overflow_x_scroll()
                    .track_scroll(scroll)
                    .children(tabs),
            )
            .when(edges.overflow && !in_title, |d| {
                d.child(Self::strip_scroll_button(true, edges.forward, cx))
                    // Every tab, to pick one without scrolling to it: as in the title bar.
                    .child(Self::all_tabs_list(tabstrip::TitleFold::KEPT, cx))
            })
            // After the tabs, so it reads their layout of this frame.
            .when(in_title, |d| d.child(self.strip_watch(edges)))
            .when(!in_title, |d| d.children(self.strip_row_end(edges, cx)))
            .into_any_element()
    }

    /// What the strip's own row has after the tabs: "+", the drag area, the saved workspace's
    /// name with the Workspaces button, and the tab layout button.
    fn strip_row_end(
        &self,
        edges: tabstrip::StripEdges,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let (name, command) = super::palette_overlay::new_tab_button_hint(cx);
        let tip = crate::commands::with_key(&name, command, cx);
        let mut end = vec![
            div()
                .id("strip-new-tab")
                .debug_selector(|| "strip-new-tab".to_owned())
                .a11y_button(name)
                .when_some(
                    crate::commands::key_now(command, cx),
                    gpui::StatefulInteractiveElement::aria_keyshortcuts,
                )
                .tooltip_below(tip)
                .size(theme::h_ctl())
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .rounded(theme::r_8())
                .cursor_pointer()
                .hover(|s| s.bg(theme::wash_strong()))
                .child(
                    gpui::svg()
                        .path(crate::assets::Icon::Plus.path())
                        .size(theme::icon())
                        .text_color(theme::text_muted()),
                )
                .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
                    this.open_palette(&OpenPalette, window, cx);
                }))
                .into_any_element(),
            strip_drag_area(cx)
                .debug_selector(|| "strip-drag".to_owned())
                .flex_1()
                .min_w(theme::s_32())
                .h_full()
                .into_any_element(),
        ];
        end.push(sidebar::tab_layout_button(true).into_any_element());
        // After the tabs, so it reads their layout of this frame.
        end.push(self.strip_watch(edges));
        end
    }
}
