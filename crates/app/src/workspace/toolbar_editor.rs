//! The title-bar menu editor, on its own. Customize toolbar… opens this panel: the current
//! button row, the palette of buttons that can be added, Use default, and Done. It does not
//! arrange the sidebar, the pane bar, or Back and Forward.

use gpui::{
    AnyElement, Context, FocusHandle, Keystroke, MouseButton, MouseDownEvent, Window, div,
    prelude::*,
};
use rust_i18n::t;

use super::Workspace;
use super::toolbar_edit::{self, TitleCursor};
use crate::a11y::A11yExt as _;
use crate::settings::SettingsStore;
use crate::theme::{self, UiFont as _};
use crate::title_menu_layout;

/// The editor while it is open.
pub(super) struct ToolbarEditor {
    focus: FocusHandle,
    /// Where the keyboard was before the panel opened, so closing it puts the keys back.
    previous: Option<FocusHandle>,
    cursor: Option<TitleCursor>,
    said: Option<String>,
}

impl Workspace {
    /// Title bar right-click, Settings, or the command palette: this panel.
    pub(super) fn open_title_menu_editor(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.toolbar_editor.is_some() {
            return;
        }
        let previous = window.focused(cx);
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        self.menu = None;
        self.toolbar_editor = Some(ToolbarEditor {
            focus,
            previous,
            cursor: None,
            said: None,
        });
        cx.notify();
    }

    /// The layout editor's live drag is gone. A title-bar drag commits on drop, so Escape
    /// during it has nothing to put back.
    #[expect(
        clippy::unused_self,
        reason = "drag_watch cancels every live reorder through the workspace"
    )]
    pub(super) fn cancel_layout_drag(&mut self, _cx: &mut Context<Self>) {}

    pub(super) fn close_toolbar_editor(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(editor) = self.toolbar_editor.take() else {
            return;
        };
        // Focus the place the keys came from before this handle is dropped, or the drop
        // leaves the window with nothing focused.
        if let Some(previous) = editor.previous {
            window.focus(&previous, cx);
        } else {
            self.focus_active(window, cx);
        }
        cx.notify();
    }

    /// Escape closes the panel. Other keys stay with whatever has the keyboard.
    pub(super) fn toolbar_editor_key(
        &mut self,
        key: &Keystroke,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if self.toolbar_editor.is_none() {
            return false;
        }
        if key.key == "escape" && !key.modifiers.modified() {
            self.close_toolbar_editor(window, cx);
            return true;
        }
        false
    }

    pub(crate) fn focus_title_at(&mut self, index: usize, cx: &mut Context<Self>) {
        self.point_toolbar(Some(TitleCursor::Item(index)), cx);
    }

    pub(crate) fn focus_palette_at(
        &mut self,
        cmd: crate::title_menu_layout::TitleCmd,
        cx: &mut Context<Self>,
    ) {
        self.point_toolbar(Some(TitleCursor::Palette(cmd)), cx);
    }

    pub(crate) fn focus_title_sep(&mut self, cx: &mut Context<Self>) {
        self.point_toolbar(Some(TitleCursor::Sep), cx);
    }

    pub(crate) fn focus_title_reset(&mut self, cx: &mut Context<Self>) {
        self.point_toolbar(Some(TitleCursor::Reset), cx);
    }

    pub(crate) fn focus_title_done(&mut self, cx: &mut Context<Self>) {
        self.point_toolbar(Some(TitleCursor::Done), cx);
    }

    /// Done keeps the row (it is already saved) and closes the panel.
    pub(crate) fn finish_layout_edit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.close_toolbar_editor(window, cx);
    }

    /// A title-bar change tells screen readers what happened.
    pub(crate) fn announce_layout(&mut self, said: Option<String>, cx: &mut Context<Self>) {
        if let Some(editor) = self.toolbar_editor.as_mut()
            && said.is_some()
        {
            editor.said = said;
        }
        cx.notify();
    }

    fn point_toolbar(&mut self, cursor: Option<TitleCursor>, cx: &mut Context<Self>) {
        if let Some(editor) = self.toolbar_editor.as_mut() {
            editor.cursor = cursor;
        }
        cx.notify();
    }

    pub(super) fn render_toolbar_editor(
        &self,
        window: &Window,
        cx: &Context<Self>,
    ) -> Option<AnyElement> {
        let editor = self.toolbar_editor.as_ref()?;
        let stored = SettingsStore::try_global(cx)
            .map_or_default(|store| store.read(cx).settings.title_menu.clone());
        let items = title_menu_layout::resolve(&stored);
        let palette = title_menu_layout::palette(&items);
        let cursor = editor.cursor;
        let ring = editor.focus.is_focused(window);
        let said = editor.said.clone();
        let max_h =
            (window.viewport_size().height - theme::scaled_px(96.)).max(theme::scaled_px(240.));
        Some(
            div()
                .id("toolbar-editor")
                .debug_selector(|| "toolbar-editor".to_owned())
                .track_focus(&editor.focus)
                .a11y(gpui::Role::Dialog, t!("toolbar.section"))
                .a11y_announce(move || said)
                .absolute()
                .inset_0()
                .occlude()
                .child(div().absolute().inset_0().bg(theme::scrim()).on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _: &MouseDownEvent, window, cx| {
                        this.close_toolbar_editor(window, cx);
                    }),
                ))
                .child(
                    div()
                        .absolute()
                        .top(theme::scaled_px(48.))
                        .left(theme::s_16())
                        .right(theme::s_16())
                        .flex()
                        .justify_center()
                        .child(
                            div()
                                .id("toolbar-scroll")
                                .debug_selector(|| "toolbar-scroll".to_owned())
                                .ui_font()
                                .w_full()
                                .max_w(theme::scaled_px(720.))
                                .max_h(max_h)
                                .overflow_y_scroll()
                                .p(theme::s_16())
                                .rounded(theme::r_12())
                                .bg(theme::surface())
                                .border_1()
                                .border_color(theme::line())
                                .shadow(theme::elev_float())
                                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                                .child(toolbar_edit::section(&items, &palette, cursor, ring, cx)),
                        ),
                )
                .into_any_element(),
        )
    }
}
