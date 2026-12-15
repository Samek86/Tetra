//! The title-bar menu editor, on its own. Customize toolbar… opens this panel: the row as the
//! title bar draws it, the palette of buttons that can join it, Use default, and Done. Edits
//! land on a draft copy; Done writes it to the settings, and Escape or a press on the scrim
//! throws it away. It does not arrange the sidebar, the pane bar, or Back and Forward.

use gpui::{
    AnyElement, ClickEvent, Context, FocusHandle, Keystroke, MouseButton, MouseDownEvent,
    ScrollHandle, Window, div, prelude::*,
};
use rust_i18n::t;

use super::Workspace;
use super::toolbar_edit::{self, EditOutcome, TitleCursor, TitleDrag};
use crate::a11y::A11yExt as _;
use crate::components::{Button, Dialog, DialogButtons, DialogWidth};
use crate::key_reorder::KeyMove;
use crate::settings::SettingsStore;
use crate::theme::{self, UiFont as _};
use crate::title_menu_layout::{self, TitleItem};

/// Whether `ARKE_DEBUG_OPEN` asks for this panel at startup, so screenshots and manual
/// checks can reach it without GUI input. Debug builds only: the call site is compiled
/// out of release builds, so the variable does nothing there.
#[cfg(any(debug_assertions, test))]
pub(super) fn debug_open_requested(value: Option<&str>) -> bool {
    value == Some("toolbar-editor")
}

/// The editor while it is open.
pub(super) struct ToolbarEditor {
    focus: FocusHandle,
    /// Where the keyboard was before the panel opened, so closing it puts the keys back.
    previous: Option<FocusHandle>,
    /// The row being edited. The stored layout is untouched until Done.
    draft: Vec<TitleItem>,
    cursor: Option<TitleCursor>,
    /// The gap a drag over the band would land in, while one is over it.
    caret: Option<usize>,
    /// The band's sideways scroll, so a drop's gap accounts for it.
    band_scroll: ScrollHandle,
    /// The "Use default" confirmation while it asks, with the focus it keeps.
    reset_ask: Option<FocusHandle>,
    said: Option<String>,
}

impl Workspace {
    /// Title bar right-click, Settings, or the command palette: this panel.
    pub(super) fn open_title_menu_editor(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.toolbar_editor.is_some() {
            return;
        }
        // Opened from the title bar's menu, the keyboard is on the menu, which this closes:
        // closing the panel gives it back to where it was before the menu, not to the menu
        // that is no longer drawn.
        let previous = match (window.focused(cx), &self.menu_return) {
            (Some(now), Some((back, menu))) if now == *menu => Some(back.clone()),
            (now, _) => now,
        };
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        self.menu = None;
        let stored = SettingsStore::try_global(cx)
            .map_or_default(|store| store.read(cx).settings.title_menu.clone());
        self.toolbar_editor = Some(ToolbarEditor {
            focus,
            previous,
            draft: title_menu_layout::resolve(&stored),
            cursor: None,
            caret: None,
            band_scroll: ScrollHandle::new(),
            reset_ask: None,
            said: None,
        });
        cx.notify();
    }

    /// Escape during a drag cancels it: the caret goes, the draft stays as it was (a drop is
    /// what changes it).
    pub(super) fn cancel_layout_drag(&mut self, cx: &mut Context<Self>) {
        self.toolbar_caret(None, cx);
    }

    /// Closes the panel without applying the draft.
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

    /// Done: the draft becomes the stored row, and the panel closes.
    pub(crate) fn finish_layout_edit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(editor) = self.toolbar_editor.as_ref() else {
            return;
        };
        let keys = title_menu_layout::store_keys(&editor.draft);
        SettingsStore::global(cx).update(cx, |store, cx| {
            store.update(|settings| settings.title_menu = keys, cx);
        });
        self.close_toolbar_editor(window, cx);
    }

    /// The editor's keys while it is open: Escape discards (or cancels the reset
    /// confirmation), Tab and the arrows walk the stops, Enter or Space presses the stop,
    /// Delete takes a band button off, and Alt+Shift+arrow moves one, as in the other
    /// reorderable lists. Everything else stays with whatever has the keyboard.
    pub(super) fn toolbar_editor_key(
        &mut self,
        key: &Keystroke,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(editor) = self.toolbar_editor.as_ref() else {
            return false;
        };
        if editor.reset_ask.is_some() {
            // The confirmation has the keys (Tab between its buttons, Enter on one);
            // Escape is taken here, before the panel's own, so it only cancels the ask.
            if key.key == "escape" && !key.modifiers.modified() {
                self.cancel_toolbar_reset(window, cx);
                return true;
            }
            return false;
        }
        let mods = key.modifiers;
        if key.key == "escape" && !mods.modified() {
            self.close_toolbar_editor(window, cx);
            return true;
        }
        if mods.alt && mods.shift && !mods.control && !mods.platform {
            let to = match key.key.as_str() {
                "left" | "up" => Some(KeyMove::Earlier),
                "right" | "down" => Some(KeyMove::Later),
                "home" => Some(KeyMove::First),
                "end" => Some(KeyMove::Last),
                _ => None,
            };
            if let Some(to) = to
                && let Some(TitleCursor::Item(index)) = editor.cursor
            {
                self.edit_draft(cx, |items| toolbar_edit::shift_item(items, index, to));
                return true;
            }
            return false;
        }
        // Plain keys only, and Shift+Tab.
        let plain = !mods.modified()
            || (key.key == "tab" && mods.shift && !mods.control && !mods.alt && !mods.platform);
        if !plain {
            return false;
        }
        match key.key.as_str() {
            "tab" => self.step_cursor(if mods.shift { -1 } else { 1 }, true, cx),
            "left" => self.step_cursor(-1, false, cx),
            "right" => self.step_cursor(1, false, cx),
            "up" => self.step_cursor_vertical(-1, cx),
            "down" => self.step_cursor_vertical(1, cx),
            "home" => self.point_toolbar(self.toolbar_stops().first().copied(), cx),
            "end" => self.point_toolbar(self.toolbar_stops().last().copied(), cx),
            "enter" | "space" => self.press_cursor(window, cx),
            "delete" => {
                if let Some(TitleCursor::Item(index)) = editor.cursor {
                    self.edit_draft(cx, |items| toolbar_edit::remove_item(items, index));
                }
            }
            _ => return false,
        }
        true
    }

    /// Every keyboard stop in order: the band, the palette and its separator, then the two
    /// buttons.
    fn toolbar_stops(&self) -> Vec<TitleCursor> {
        let Some(editor) = self.toolbar_editor.as_ref() else {
            return Vec::new();
        };
        let mut stops: Vec<TitleCursor> = (0..editor.draft.len()).map(TitleCursor::Item).collect();
        stops.extend(
            title_menu_layout::palette(&editor.draft)
                .into_iter()
                .map(TitleCursor::Palette),
        );
        stops.push(TitleCursor::Sep);
        stops.push(TitleCursor::Reset);
        stops.push(TitleCursor::Done);
        stops
    }

    /// Left, Right and Tab: one stop over, wrapping only for Tab.
    fn step_cursor(&mut self, by: isize, wrap: bool, cx: &mut Context<Self>) {
        let stops = self.toolbar_stops();
        if stops.is_empty() {
            return;
        }
        let cursor = self
            .toolbar_editor
            .as_ref()
            .and_then(|editor| editor.cursor);
        let at = cursor.and_then(|cursor| stops.iter().position(|stop| *stop == cursor));
        let next = match at {
            None => {
                if by < 0 {
                    stops.len() - 1
                } else {
                    0
                }
            }
            Some(at) if by < 0 => {
                if at == 0 && wrap {
                    stops.len() - 1
                } else {
                    at.saturating_sub(1)
                }
            }
            Some(at) => {
                if at + 1 >= stops.len() && wrap {
                    0
                } else {
                    (at + 1).min(stops.len() - 1)
                }
            }
        };
        self.point_toolbar(Some(stops[next]), cx);
    }

    /// Up and Down: a palette row over in the palette, and between the band, the palette and
    /// the buttons at the seams.
    fn step_cursor_vertical(&mut self, by: isize, cx: &mut Context<Self>) {
        let Some(editor) = self.toolbar_editor.as_ref() else {
            return;
        };
        let band = editor.draft.len();
        let palette = title_menu_layout::palette(&editor.draft).len() + 1; // and the separator
        let stops = self.toolbar_stops();
        let cursor = editor.cursor;
        let Some(at) = cursor.and_then(|cursor| stops.iter().position(|stop| *stop == cursor))
        else {
            self.step_cursor(by, false, cx);
            return;
        };
        let cols = toolbar_edit::PALETTE_COLS;
        let next = if at < band {
            // On the band: Down goes to the palette, Up stays.
            if by > 0 { band } else { at }
        } else if at < band + palette {
            // In the palette: a row over; past its top row is the band's last item, past
            // its bottom the buttons.
            let rel = at - band;
            if by > 0 {
                if rel + cols < palette {
                    band + rel + cols
                } else {
                    band + palette
                }
            } else if rel >= cols {
                band + rel - cols
            } else {
                band.saturating_sub(1)
            }
        } else if by < 0 {
            // On the buttons: Up goes back to the palette's last card.
            band + palette - 1
        } else {
            at
        };
        self.point_toolbar(Some(stops[next.min(stops.len() - 1)]), cx);
    }

    /// Enter or Space on the stop the keyboard is on.
    fn press_cursor(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(cursor) = self
            .toolbar_editor
            .as_ref()
            .and_then(|editor| editor.cursor)
        else {
            return;
        };
        match cursor {
            TitleCursor::Item(_) => {}
            TitleCursor::Palette(cmd) => {
                self.edit_draft(cx, |items| toolbar_edit::add_cmd(items, cmd));
            }
            TitleCursor::Sep => {
                self.edit_draft(cx, |items| Some(toolbar_edit::add_separator(items)));
            }
            TitleCursor::Reset => self.ask_toolbar_reset(window, cx),
            TitleCursor::Done => self.finish_layout_edit(window, cx),
        }
    }

    /// One edit of the draft: the keyboard lands where the edit says, and screen readers are
    /// told. The stored layout is not touched.
    fn edit_draft(
        &mut self,
        cx: &mut Context<Self>,
        edit: impl FnOnce(&mut Vec<TitleItem>) -> Option<EditOutcome>,
    ) {
        let Some(editor) = self.toolbar_editor.as_mut() else {
            return;
        };
        if let Some(outcome) = edit(&mut editor.draft) {
            editor.cursor = outcome.cursor;
            if outcome.said.is_some() {
                editor.said = outcome.said;
            }
        }
        editor.caret = None;
        cx.notify();
    }

    /// A drop on the band lands in the gap the caret showed. With no caret (the drag never
    /// moved over the band) a palette button appends and a band button stays.
    pub(crate) fn toolbar_drop_on_band(&mut self, drag: TitleDrag, cx: &mut Context<Self>) {
        let caret = self.toolbar_editor.as_ref().and_then(|editor| editor.caret);
        self.edit_draft(cx, |items| {
            let at = caret.unwrap_or(items.len());
            toolbar_edit::drop_at(items, drag, at)
        });
    }

    /// A drop off the band takes a band button off the row.
    pub(crate) fn toolbar_drop_off(&mut self, drag: TitleDrag, cx: &mut Context<Self>) {
        self.edit_draft(cx, |items| toolbar_edit::drop_off(items, drag));
    }

    /// The gap under a drag over the band, or none once it leaves. Only a change redraws.
    pub(crate) fn toolbar_caret(&mut self, caret: Option<usize>, cx: &mut Context<Self>) {
        if let Some(editor) = self.toolbar_editor.as_mut()
            && editor.caret != caret
        {
            editor.caret = caret;
            cx.notify();
        }
    }

    /// "Use default" asks first: the draft's arrangement is thrown away.
    pub(crate) fn ask_toolbar_reset(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(editor) = self.toolbar_editor.as_mut() else {
            return;
        };
        if editor.reset_ask.is_some() {
            return;
        }
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        editor.reset_ask = Some(focus);
        cx.notify();
    }

    /// The confirmation's Cancel, its veil, or Escape: the draft stays.
    pub(crate) fn cancel_toolbar_reset(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(editor) = self.toolbar_editor.as_mut() else {
            return;
        };
        if editor.reset_ask.take().is_some() {
            let focus = editor.focus.clone();
            window.focus(&focus, cx);
            cx.notify();
        }
    }

    /// The confirmation's "Use default": the draft becomes the built-in row. Done still
    /// applies it, Escape still throws it away.
    pub(crate) fn confirm_toolbar_reset(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(editor) = self.toolbar_editor.as_mut() else {
            return;
        };
        if editor.reset_ask.take().is_none() {
            return;
        }
        editor.draft = title_menu_layout::default_items();
        editor.cursor = None;
        editor.caret = None;
        editor.said = Some(t!("toolbar.reset").into_owned());
        let focus = editor.focus.clone();
        window.focus(&focus, cx);
        cx.notify();
    }

    pub(crate) fn focus_title_at(&mut self, index: usize, cx: &mut Context<Self>) {
        self.point_toolbar(Some(TitleCursor::Item(index)), cx);
    }

    pub(crate) fn focus_palette_at(
        &mut self,
        cmd: title_menu_layout::TitleCmd,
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
        let items = &editor.draft;
        let palette = title_menu_layout::palette(items);
        let cursor = editor.cursor;
        // A caret left by a drag that ended without a drop is not drawn.
        let caret = cx.has_active_drag().then_some(editor.caret).flatten();
        let ring = editor.focus.is_focused(window);
        let said = editor.said.clone();
        let max_h =
            (window.viewport_size().height - theme::scaled_px(96.)).max(theme::scaled_px(240.));
        let confirm = editor.reset_ask.as_ref().map(|focus| {
            Dialog::new("toolbar-reset-dialog", t!("toolbar.reset"))
                .width(DialogWidth::Message)
                .alert(true)
                .message(t!("toolbar.reset_message"))
                .focus_scope(focus)
                .on_dismiss(cx.listener(|this, _: &MouseDownEvent, window, cx| {
                    this.cancel_toolbar_reset(window, cx);
                }))
                .buttons(DialogButtons::new(
                    Button::new("toolbar-reset-cancel", t!("confirm.cancel")).on_click(
                        cx.listener(|this, _: &ClickEvent, window, cx| {
                            this.cancel_toolbar_reset(window, cx);
                        }),
                    ),
                    Button::new("toolbar-reset-confirm", t!("toolbar.reset")).on_click(
                        cx.listener(|this, _: &ClickEvent, window, cx| {
                            this.confirm_toolbar_reset(window, cx);
                        }),
                    ),
                ))
                .into_any_element()
        });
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
                                .max_w(theme::scaled_px(800.))
                                .max_h(max_h)
                                .overflow_y_scroll()
                                .p(theme::s_16())
                                .rounded(theme::r_12())
                                .bg(theme::surface())
                                .border_1()
                                .border_color(theme::line())
                                .shadow(theme::elev_float())
                                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                                .child(toolbar_edit::section(
                                    items,
                                    &palette,
                                    cursor,
                                    caret,
                                    &editor.band_scroll,
                                    ring,
                                    cx,
                                )),
                        ),
                )
                .children(confirm)
                .into_any_element(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::debug_open_requested;

    #[test]
    fn only_the_toolbar_editor_value_opens_the_panel() {
        assert!(debug_open_requested(Some("toolbar-editor")));
        assert!(!debug_open_requested(None));
        assert!(!debug_open_requested(Some("")));
        assert!(!debug_open_requested(Some("settings")));
    }
}
