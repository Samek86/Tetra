//! The file basket as a panel inside the Tetra window: along the bottom, full width
//! under every pane, the favorites, the vertical tabs and the status rows, or at the
//! right edge. The bottom panel shows items as icons (its height is small); the right
//! panel shows them as a list, like the separate basket window (`basket.rs`).
//!
//! Which place the basket opens in is remembered (`Settings::basket_place`): the panel
//! header and the basket window both offer Window / Bottom / Right, and the next open
//! goes to the place last chosen. Each panel's size is dragged on its edge and
//! remembered too.
//!
//! While the basket is closed and files are dragged, its button peeks at the window's
//! bottom centre, whole and readable. Only a pointer fully over the button opens the
//! basket (animated, from its edge); once open it stays open until the user closes
//! it, and files let go on it join it as on any basket surface.

use std::path::PathBuf;
use std::sync::Arc;

use arke_core::filetype::{FileKind, kind_for_extension};
use gpui::{
    AnyElement, Bounds, Context, DragMoveEvent, ExternalPaths, MouseButton, MouseDownEvent,
    MouseMoveEvent, Pixels, Point, Window, div, prelude::*, px, svg,
};

use super::Workspace;
use crate::a11y::A11yExt as _;
use crate::assets::Icon;
use crate::components::{Button, ButtonSize, ButtonVariant, IconButton, IconButtonSize};
use crate::explorer::drop_policy::Target as DropTarget;
use crate::explorer::{
    Added, DragPreview, DraggedFiles, DropPlace, ShelfDrag, TakesDrops as _, kind_icon, path_icon,
};
use crate::folder_views::folder_key;
use crate::settings::{BasketPlace, SettingsStore};
use crate::shelf::{ShelfItem, ShelfStore};
use crate::splitter::{DragEnd, Splitter};
use crate::theme;

const BOTTOM_DEFAULT: f32 = 180.;
/// The header, one row of icon tiles and the footer, no less: below this the tiles
/// would be clipped between them with no room to scroll.
const BOTTOM_MIN: f32 = 168.;
const BOTTOM_MAX: f32 = 480.;
const RIGHT_DEFAULT: f32 = 320.;
const RIGHT_MIN: f32 = 220.;
const RIGHT_MAX: f32 = 560.;

impl Workspace {
    /// Where the basket opens, as remembered.
    pub(crate) fn basket_place(cx: &gpui::App) -> BasketPlace {
        SettingsStore::try_global(cx).map_or(BasketPlace::Window, |store| {
            store.read(cx).settings.basket_place
        })
    }

    /// Opens the basket where it was last opened, or closes its panel if it is open
    /// there. The separate window is brought forward instead of closing: it is always
    /// on top, so a second open means "show me", not "go away".
    pub(crate) fn open_file_basket(&mut self, cx: &mut Context<Self>) {
        match Self::basket_place(cx) {
            BasketPlace::Window => self.show_file_basket(cx),
            BasketPlace::Bottom | BasketPlace::Right => {
                if self.basket.open {
                    self.basket.open = false;
                    cx.notify();
                } else {
                    self.show_file_basket(cx);
                }
            }
        }
    }

    /// Shows the basket in its remembered place, without toggling it away: adding
    /// files to it lands here, and the panel must not vanish under the user.
    pub(crate) fn show_file_basket(&mut self, cx: &mut Context<Self>) {
        let fs = Arc::clone(&self.services.fs);
        ShelfStore::global(cx).update(cx, |store, cx| store.recheck(fs, cx));
        self.basket.peek = false;
        match Self::basket_place(cx) {
            BasketPlace::Window => {
                self.basket.open = false;
                crate::basket::open(
                    cx.entity().downgrade(),
                    Arc::clone(&self.services.shell),
                    self.active_view().downgrade(),
                    cx,
                );
            }
            BasketPlace::Bottom | BasketPlace::Right => {
                crate::basket::close(cx);
                if !self.basket.open {
                    self.basket.open_cue.fire();
                }
                self.basket.open = true;
            }
        }
        cx.notify();
    }

    /// A file drag is running over this window (from a list, or from another
    /// program): while the basket is closed its button peeks at the bottom centre.
    /// A drag out of the basket itself, or of Recycle Bin items, does not raise it:
    /// those files are not on their way in.
    pub(super) fn note_file_drag_for_basket(
        &mut self,
        from_shelf: bool,
        recycled: bool,
        cx: &mut Context<Self>,
    ) {
        if self.basket.peek || self.basket.open || from_shelf || recycled {
            return;
        }
        if crate::basket::is_open(cx) {
            return;
        }
        self.basket.peek = true;
        cx.notify();
    }

    /// The peek button was fully hovered (or let go on): the basket opens and
    /// stays open until the user closes it. It opens where it was last opened;
    /// when that is the separate window, dragging to the bottom button is the
    /// user choosing the bottom panel, so that place is remembered instead.
    pub(super) fn open_basket_from_peek(&mut self, cx: &mut Context<Self>) {
        if self.basket.open {
            return;
        }
        self.basket.peek = false;
        match Self::basket_place(cx) {
            BasketPlace::Window => self.set_basket_place(BasketPlace::Bottom, cx),
            BasketPlace::Bottom | BasketPlace::Right => self.show_file_basket(cx),
        }
    }

    /// The basket button at the window's bottom centre while files are dragged
    /// and the basket is closed. The whole button is inside the window, label
    /// included; it slides up as the drag starts.
    pub(super) fn render_basket_peek(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if self.basket.open || !self.basket.peek {
            return None;
        }
        // The help-capture state (`debug_open.rs`) holds the button up with no
        // real drag behind it, as the split drop tint is held.
        #[cfg(debug_assertions)]
        let capture = std::env::var("ARKE_DEBUG_OPEN").is_ok_and(|v| v == "basket-peek");
        #[cfg(not(debug_assertions))]
        let capture = false;
        if !cx.has_active_drag() && !capture {
            return None;
        }
        let count = ShelfStore::global(cx)
            .read(cx)
            .shelf()
            .items()
            .iter()
            .filter(|item| !item.missing)
            .count();
        let button = div()
            .id("basket-peek")
            .debug_selector(|| "basket-peek".to_owned())
            .a11y_lazy(gpui::Role::Button, || t!("basket.open").into_owned())
            .occlude()
            .h(theme::scaled_px(40.))
            .px(theme::s_16())
            .flex()
            .items_center()
            .gap(theme::s_8())
            .rounded(theme::R_FULL)
            .bg(theme::overlay())
            .border_1()
            .border_color(theme::line())
            .shadow(theme::elev_float())
            .text_size(theme::fs_13())
            .text_color(theme::text())
            .cursor_pointer()
            .child(
                svg()
                    .path(Icon::Shelf.path())
                    .size(theme::icon())
                    .flex_none()
                    .text_color(theme::signal()),
            )
            .child(
                div()
                    .flex_none()
                    .whitespace_nowrap()
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .child(t!("basket.title").into_owned()),
            )
            .when(count > 0, |d| {
                d.child(
                    div()
                        .flex_none()
                        .text_size(theme::fs_12())
                        .text_color(theme::text_muted())
                        .child(t!("basket.count", count = count).into_owned()),
                )
            })
            .on_click(cx.listener(|this, _, _, cx| this.open_basket_from_peek(cx)))
            .on_drag_move(cx.listener(|this, e: &DragMoveEvent<DraggedFiles>, _, cx| {
                if fully_over(e.bounds, e.event.position) {
                    this.open_basket_from_peek(cx);
                }
            }))
            .on_drag_move(
                cx.listener(|this, e: &DragMoveEvent<ExternalPaths>, _, cx| {
                    if fully_over(e.bounds, e.event.position) {
                        this.open_basket_from_peek(cx);
                    }
                }),
            )
            .drop_target(Self::basket_peek_drop_place(cx.entity().downgrade()));
        let wrap = div()
            .absolute()
            .left_0()
            .right_0()
            .bottom(theme::s_16())
            .flex()
            .justify_center()
            .child(button);
        Some(if crate::motion::enabled() {
            gpui::AnimationExt::with_animation(
                wrap,
                "basket-peek-appear",
                crate::motion::enter(),
                |el, t| {
                    el.bottom(theme::s_16() - theme::scaled_px(72.) * (1. - t))
                        .opacity(t)
                },
            )
            .into_any_element()
        } else {
            wrap.into_any_element()
        })
    }

    /// Files let go on the peek button itself (before it has opened) join the
    /// basket, and the basket opens under them and stays open.
    fn basket_peek_drop_place(ws: gpui::WeakEntity<Self>) -> DropPlace {
        DropPlace::new(DropTarget::Shelf, Self::tab_target(&ws))
            .key("basket-peek")
            .on_add(move |added, _, cx| {
                if let Added::Shelf(items) = added {
                    let _ = ws.update(cx, |ws, cx| {
                        ws.add_to_shelf_from_drop(items, cx);
                        ws.open_basket_from_peek(cx);
                    });
                }
            })
    }

    /// The panel's size as drawn while it slides in from its edge: the full
    /// size eased in over `motion::BASE`, then the full size.
    fn basket_drawn_size(&self, full: Pixels, window: &Window) -> Pixels {
        match self.basket.open_cue.progress() {
            Some(t) => {
                window.request_animation_frame();
                full * crate::motion::ease_out_soft(t)
            }
            None => full,
        }
    }

    /// Moves the basket to `place`, remembers it, and shows it there.
    pub(crate) fn set_basket_place(&mut self, place: BasketPlace, cx: &mut Context<Self>) {
        SettingsStore::global(cx).update(cx, |store, cx| {
            store.update(|settings| settings.basket_place = place, cx);
        });
        self.show_file_basket(cx);
    }

    /// The right panel's width as drawn, or nothing while it is closed or remembered
    /// elsewhere. The bookmarks tree's edge, when that tree is on the right, sits left
    /// of this panel, not at the window's edge.
    pub(super) fn basket_right_panel_width(&self, cx: &gpui::App) -> gpui::Pixels {
        if self.basket.open && Self::basket_place(cx) == BasketPlace::Right {
            theme::scaled_px(self.basket_size(BasketPlace::Right, cx))
        } else {
            px(0.)
        }
    }

    fn basket_size(&self, place: BasketPlace, cx: &gpui::App) -> f32 {
        if let Some(live) = self.basket.live_size {
            return live;
        }
        let settings = SettingsStore::try_global(cx).map(|store| {
            let settings = &store.read(cx).settings;
            (settings.basket_bottom_height, settings.basket_right_width)
        });
        let (bottom, right) = settings.unwrap_or((0., 0.));
        match place {
            BasketPlace::Bottom => {
                if bottom > 0. {
                    bottom.clamp(BOTTOM_MIN, BOTTOM_MAX)
                } else {
                    BOTTOM_DEFAULT
                }
            }
            BasketPlace::Right => {
                if right > 0. {
                    right.clamp(RIGHT_MIN, RIGHT_MAX)
                } else {
                    RIGHT_DEFAULT
                }
            }
            BasketPlace::Window => 0.,
        }
    }

    fn finish_basket_drag(&mut self, place: BasketPlace, cx: &mut Context<Self>) {
        if !std::mem::take(&mut self.dividers.basket) {
            return;
        }
        if let Some(size) = self.basket.live_size.take() {
            SettingsStore::global(cx).update(cx, |store, cx| {
                store.update(
                    |settings| match place {
                        BasketPlace::Bottom => settings.basket_bottom_height = size,
                        BasketPlace::Right => settings.basket_right_width = size,
                        BasketPlace::Window => {}
                    },
                    cx,
                );
            });
        }
        cx.notify();
    }

    /// The basket along the window's bottom, full width. `None` while it is closed or
    /// remembered elsewhere.
    pub(super) fn render_basket_bottom(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        if !self.basket.open || Self::basket_place(cx) != BasketPlace::Bottom {
            return None;
        }
        let height = self.basket_drawn_size(
            theme::scaled_px(self.basket_size(BasketPlace::Bottom, cx)),
            window,
        );
        let edge = Splitter::new("basket-bottom-edge", gpui::CursorStyle::ResizeRow)
            .dragging(self.dividers.basket)
            .on_start(cx.listener(|this, _: &MouseDownEvent, _, cx| {
                this.dividers.basket = true;
                cx.notify();
            }))
            .on_double_click(cx.listener(|this, _: &MouseDownEvent, _, cx| {
                this.basket.live_size = None;
                SettingsStore::global(cx).update(cx, |store, cx| {
                    store.update(|settings| settings.basket_bottom_height = 0., cx);
                });
                cx.notify();
            }))
            .on_drag(cx.listener(|this, e: &MouseMoveEvent, window, cx| {
                let base = (f32::from(window.viewport_size().height) - f32::from(e.position.y))
                    * 100.
                    / theme::scale_pct() as f32;
                this.basket.live_size = Some(base.clamp(BOTTOM_MIN, BOTTOM_MAX));
                cx.notify();
            }))
            .on_end(cx.listener(|this, _: &DragEnd, _, cx| {
                this.finish_basket_drag(BasketPlace::Bottom, cx);
            }))
            .render(
                div().absolute().top(px(-4.)).left_0().right_0().h(px(8.)),
                div().w_full().h(px(2.)).my_auto(),
            )
            .into_any_element();
        Some(
            div()
                .relative()
                .flex_none()
                .w_full()
                .h(height)
                // Clipped while it slides in, so the header and footer travel
                // with the panel instead of spilling over the panes.
                .child(
                    div()
                        .absolute()
                        .inset_0()
                        .overflow_hidden()
                        .child(self.render_basket_panel(BasketPlace::Bottom, cx)),
                )
                .child(edge)
                .into_any_element(),
        )
    }

    /// The basket at the window's right edge. `None` while it is closed or remembered
    /// elsewhere.
    pub(super) fn render_basket_right(
        &self,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        if !self.basket.open || Self::basket_place(cx) != BasketPlace::Right {
            return None;
        }
        let width = self.basket_drawn_size(
            theme::scaled_px(self.basket_size(BasketPlace::Right, cx)),
            window,
        );
        let edge = Splitter::new("basket-right-edge", gpui::CursorStyle::ResizeColumn)
            .dragging(self.dividers.basket)
            .on_start(cx.listener(|this, _: &MouseDownEvent, _, cx| {
                this.dividers.basket = true;
                cx.notify();
            }))
            .on_double_click(cx.listener(|this, _: &MouseDownEvent, _, cx| {
                this.basket.live_size = None;
                SettingsStore::global(cx).update(cx, |store, cx| {
                    store.update(|settings| settings.basket_right_width = 0., cx);
                });
                cx.notify();
            }))
            .on_drag(cx.listener(|this, e: &MouseMoveEvent, window, cx| {
                let base = (f32::from(window.viewport_size().width) - f32::from(e.position.x))
                    * 100.
                    / theme::scale_pct() as f32;
                this.basket.live_size = Some(base.clamp(RIGHT_MIN, RIGHT_MAX));
                cx.notify();
            }))
            .on_end(cx.listener(|this, _: &DragEnd, _, cx| {
                this.finish_basket_drag(BasketPlace::Right, cx);
            }))
            .render(
                div().absolute().top_0().bottom_0().left(px(-4.)).w(px(8.)),
                div().h_full().w(px(2.)).mx_auto(),
            )
            .into_any_element();
        Some(
            div()
                .relative()
                .flex_none()
                .h_full()
                .w(width)
                .child(
                    div()
                        .absolute()
                        .inset_0()
                        .overflow_hidden()
                        .child(self.render_basket_panel(BasketPlace::Right, cx)),
                )
                .child(edge)
                .into_any_element(),
        )
    }

    fn render_basket_panel(&self, place: BasketPlace, cx: &mut Context<Self>) -> AnyElement {
        let items: Vec<ShelfItem> = ShelfStore::global(cx).read(cx).shelf().items().to_vec();
        let count = items.iter().filter(|item| !item.missing).count();
        let body = match place {
            BasketPlace::Bottom => self.basket_tiles(items, cx),
            BasketPlace::Right => self.basket_rows(items, cx),
            BasketPlace::Window => div().into_any_element(),
        };
        div()
            .id(match place {
                BasketPlace::Bottom => "file-basket-bottom",
                _ => "file-basket-right",
            })
            .debug_selector(|| {
                match place {
                    BasketPlace::Bottom => "file-basket-bottom",
                    _ => "file-basket-right",
                }
                .to_owned()
            })
            .a11y_lazy(gpui::Role::Region, || t!("basket.title").into_owned())
            .size_full()
            .flex()
            .flex_col()
            .bg(theme::frame())
            .border_color(theme::line())
            .when(place == BasketPlace::Bottom, gpui::Styled::border_t_1)
            .when(place == BasketPlace::Right, gpui::Styled::border_l_1)
            .text_size(theme::fs_13())
            .text_color(theme::text())
            .child(Self::basket_header(place, count, cx))
            .child(body)
            .child(self.basket_footer(place, count, cx))
            .drop_target(Self::shelf_drop_place(
                match place {
                    BasketPlace::Bottom => "file-basket-bottom",
                    _ => "file-basket-right",
                },
                cx.entity().downgrade(),
            ))
            .into_any_element()
    }

    #[expect(
        clippy::too_many_lines,
        reason = "the panel header top to bottom, in one chain"
    )]
    fn basket_header(place: BasketPlace, count: usize, cx: &mut Context<Self>) -> AnyElement {
        let place_button =
            |id: &'static str, label: String, target: BasketPlace, cx: &mut Context<Self>| {
                Button::new(id, label)
                    .size(ButtonSize::Small)
                    .variant(if target == place {
                        ButtonVariant::Primary
                    } else {
                        ButtonVariant::Subtle
                    })
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if target != place {
                            this.set_basket_place(target, cx);
                        }
                    }))
                    .into_any_element()
            };
        let title = div()
            .flex()
            .items_center()
            .gap(theme::s_8())
            .min_w_0()
            .child(
                svg()
                    .path(Icon::Shelf.path())
                    .size(theme::icon())
                    .flex_none()
                    .text_color(theme::text_muted()),
            )
            .child(
                div()
                    .truncate()
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .child(t!("basket.title").into_owned()),
            )
            .child(
                div()
                    .flex_none()
                    .text_size(theme::fs_12())
                    .text_color(theme::text_muted())
                    .child(t!("basket.count", count = count).into_owned()),
            )
            .into_any_element();
        let places = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(theme::s_8())
            .child(place_button(
                "basket-place-window",
                t!("basket.place_window").into_owned(),
                BasketPlace::Window,
                cx,
            ))
            .child(place_button(
                "basket-place-bottom",
                t!("basket.place_bottom").into_owned(),
                BasketPlace::Bottom,
                cx,
            ))
            .child(place_button(
                "basket-place-right",
                t!("basket.place_right").into_owned(),
                BasketPlace::Right,
                cx,
            ))
            .into_any_element();
        let close = IconButton::new("basket-panel-close", Icon::Close, t!("basket.close"))
            .size(IconButtonSize::Small)
            .quiet()
            .into_div()
            .on_click(cx.listener(|this, _, _, cx| {
                this.basket.open = false;
                cx.notify();
            }))
            .into_any_element();
        // Along the bottom there is room for one row. At the right edge the title and
        // the three place buttons do not fit side by side even at the default width
        // (in Japanese they need well over 320), so the buttons take a row of their
        // own under the title instead of running off the panel.
        match place {
            BasketPlace::Right => div()
                .flex_none()
                .px(theme::s_12())
                .py(theme::s_8())
                .flex()
                .flex_col()
                .gap(theme::s_8())
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(theme::s_8())
                        .child(title)
                        .child(div().flex_1())
                        .child(close),
                )
                .child(places)
                .into_any_element(),
            _ => div()
                .flex_none()
                .h(theme::s_20() + theme::s_16())
                .px(theme::s_12())
                .flex()
                .items_center()
                .gap(theme::s_8())
                .child(title)
                .child(div().flex_1())
                .child(places)
                .child(close)
                .into_any_element(),
        }
    }

    fn basket_footer(
        &self,
        place: BasketPlace,
        count: usize,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let items = ShelfStore::global(cx).read(cx).shelf().items().to_vec();
        let total = items.len();
        let has_pick = items
            .iter()
            .any(|item| !item.missing && self.basket.selected.contains(&folder_key(&item.path)));
        // Copy/Move act on the pick when there is one: a pick gone missing, or
        // no folder to land in, disables them instead of a silent no-op (or,
        // worse, widening to everything).
        let transferable = count > 0
            && (self.basket.selected.is_empty() || has_pick)
            && self.shelf_destination(cx).is_some();
        // At the right edge the four labels never fit one row in the longer
        // languages (German needs well over the default 320), and letting them
        // wrap raggedly left Clear alone on a second line and the longest
        // label clipped. There they sit in a deliberate two-by-two grid of
        // equal halves instead, each label ellipsized inside its half with
        // the whole label as its tooltip; Clear takes its short label, as in
        // the sidebar shelf. Along the bottom there is room for one row.
        let right = place == BasketPlace::Right;
        let reveal = Self::basket_action(
            "basket-panel-reveal",
            t!("basket.reveal").into_owned(),
            right,
            !has_pick,
            cx,
            |this, window, cx| {
                let path = ShelfStore::global(cx)
                    .read(cx)
                    .shelf()
                    .items()
                    .iter()
                    .find(|item| this.basket.selected.contains(&folder_key(&item.path)))
                    .map(|item| item.path.clone());
                if let Some(path) = path {
                    this.reveal_from_shelf(path, window, cx);
                }
            },
        );
        let copy = Self::basket_action(
            "basket-panel-copy",
            t!("shelf.copy_here").into_owned(),
            right,
            !transferable,
            cx,
            |this, _, cx| {
                let paths = this.basket_chosen(cx);
                this.basket_transfer(paths, false, cx);
            },
        );
        let move_ = Self::basket_action(
            "basket-panel-move",
            t!("shelf.move_here").into_owned(),
            right,
            !transferable,
            cx,
            |this, _, cx| {
                let paths = this.basket_chosen(cx);
                this.basket_transfer(paths, true, cx);
            },
        );
        let clear = Self::basket_action(
            "basket-panel-clear",
            if right {
                t!("shelf.clear_short").into_owned()
            } else {
                t!("shelf.clear").into_owned()
            },
            right,
            // Even when every item is missing, the basket can still be emptied.
            total == 0,
            cx,
            |this, _, cx| {
                this.basket.selected.clear();
                ShelfStore::global(cx).update(cx, ShelfStore::clear);
                cx.notify();
            },
        );
        let base = div()
            .flex_none()
            .px(theme::s_12())
            .py(theme::s_8())
            .border_t_1()
            .border_color(theme::line());
        if right {
            // The transfer pair first, then Reveal and Clear: two equal
            // halves a row, so no button is wider or narrower than another
            // and none can run off the panel at its narrowest.
            let row =
                |a: AnyElement, b: AnyElement| div().flex().gap(theme::s_8()).child(a).child(b);
            base.flex()
                .flex_col()
                .gap(theme::s_8())
                .child(row(copy, move_))
                .child(row(reveal, clear))
                .into_any_element()
        } else {
            base.flex()
                .flex_wrap()
                .items_center()
                .gap(theme::s_8())
                .child(reveal)
                .child(copy)
                .child(move_)
                .child(div().flex_1())
                .child(clear)
                .into_any_element()
        }
    }

    fn basket_action(
        id: &'static str,
        label: String,
        // Half of a footer row at the right edge: the button takes an equal
        // share and may shrink under its label (which then ellipsizes, with
        // the whole label as the tooltip) instead of keeping its full width
        // and clipping at the panel's edge.
        half: bool,
        disabled: bool,
        cx: &mut Context<Self>,
        run: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
    ) -> AnyElement {
        let tip = label.clone();
        Button::new(id, label)
            .size(ButtonSize::Small)
            .variant(ButtonVariant::Standard)
            .disabled(disabled)
            .key_stop()
            .when(half, |b| {
                b.flex_1().min_w_0().tooltip(crate::workspace::tooltip(tip))
            })
            .on_click(cx.listener(move |this, _, window, cx| run(this, window, cx)))
            .into_any_element()
    }

    /// The picked item, or every item still there when none is picked (as in the
    /// basket window). A pick that has since gone missing yields nothing, never
    /// everything: Move must not widen to the whole basket on its own.
    fn basket_chosen(&self, cx: &gpui::App) -> Vec<PathBuf> {
        let items =
            ShelfStore::global_ref(cx).map_or_default(|store| store.shelf().items().to_vec());
        let picked: Vec<PathBuf> = items
            .iter()
            .filter(|item| !item.missing && self.basket.selected.contains(&folder_key(&item.path)))
            .map(|item| item.path.clone())
            .collect();
        if picked.is_empty() && self.basket.selected.is_empty() {
            items
                .into_iter()
                .filter(|item| !item.missing)
                .map(|item| item.path)
                .collect()
        } else {
            picked
        }
    }

    fn basket_pick(&mut self, key: String, cx: &mut Context<Self>) {
        if self.basket.selected.contains(&key) && self.basket.selected.len() == 1 {
            self.basket.selected.clear();
        } else {
            self.basket.selected.clear();
            self.basket.selected.insert(key);
        }
        cx.notify();
    }

    fn basket_drag(&self, item: &ShelfItem, cx: &gpui::App) -> Option<DraggedFiles> {
        if item.missing {
            return None;
        }
        let _ = cx;
        Some(DraggedFiles::from_shelf(
            self.active_view().downgrade(),
            ShelfDrag {
                paths: Arc::new(vec![item.path.clone()]),
                kind: if item.is_dir {
                    FileKind::Folder
                } else {
                    item.path
                        .extension()
                        .and_then(|e| e.to_str())
                        .map_or(FileKind::Other, |e| {
                            kind_for_extension(&e.to_ascii_lowercase())
                        })
                },
            },
        ))
    }

    /// Bottom panel: icon tiles wrapping into as many rows as its height holds,
    /// scrolling down for the rest. (One sideways row would leave a taller panel
    /// empty under the tiles.)
    fn basket_tiles(&self, items: Vec<ShelfItem>, cx: &mut Context<Self>) -> AnyElement {
        if items.is_empty() {
            return div()
                .flex_1()
                .px(theme::s_16())
                .flex()
                .items_center()
                .text_color(theme::text_muted())
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .whitespace_normal()
                        .line_height(gpui::relative(1.4))
                        .child(t!("basket.empty").into_owned()),
                )
                .into_any_element();
        }
        // The tile rows sit between two spacers, so a panel taller than its
        // tiles (the default already is, a little) splits the spare room
        // above and below them instead of leaving it all under the tiles,
        // with the footer actions stranded at the bottom. The spacers
        // collapse to nothing once the tiles fill the panel, so scrolling
        // to the rest is unaffected.
        div()
            .id("basket-panel-tiles")
            .debug_selector(|| "basket-panel-tiles".to_owned())
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .px(theme::s_12())
            .py(theme::s_8())
            .flex()
            .flex_col()
            .child(div().flex_1())
            .child(
                div()
                    .flex_none()
                    .flex()
                    .flex_wrap()
                    .items_start()
                    .gap(theme::s_8())
                    .children(items.into_iter().map(|item| self.basket_tile(item, cx))),
            )
            .child(div().flex_1())
            .into_any_element()
    }

    fn basket_tile(&self, item: ShelfItem, cx: &mut Context<Self>) -> AnyElement {
        let key = folder_key(&item.path);
        let on = self.basket.selected.contains(&key);
        let name = item_name(&item);
        let missing = item.missing;
        let path = item.path.clone();
        let pick_key = key.clone();
        let tile = div()
            .id(format!("basket-tile-{key}"))
            .relative()
            .flex_none()
            .w(theme::scaled_px(88.))
            .px(theme::s_8())
            .py(theme::s_8())
            .flex()
            .flex_col()
            .items_center()
            .gap(theme::s_4())
            .rounded(theme::r_8())
            .bg(if on {
                theme::signal_wash()
            } else {
                theme::paper()
            })
            .cursor_pointer()
            .when(missing, |d| d.opacity(0.5))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, _, _, cx| this.basket_pick(pick_key.clone(), cx)),
            )
            .child(item_visual(&item, theme::scaled_px(36.)))
            .child(
                div()
                    .w_full()
                    .text_center()
                    .truncate()
                    .text_size(theme::fs_12())
                    .when(missing, gpui::Styled::line_through)
                    .child(name),
            )
            .child(
                div()
                    .absolute()
                    .top_0()
                    .right_0()
                    .child(Self::basket_remove(path, cx)),
            );
        match self.basket_drag(&item, cx) {
            Some(dragged) => tile
                .on_drag(dragged, |dragged, grab, _, cx| {
                    let preview = DragPreview::start(dragged, grab, cx);
                    cx.new(|_| preview)
                })
                .into_any_element(),
            None => tile.into_any_element(),
        }
    }

    /// Right panel: the list, as in the basket window.
    fn basket_rows(&self, items: Vec<ShelfItem>, cx: &mut Context<Self>) -> AnyElement {
        if items.is_empty() {
            return div()
                .flex_1()
                .px(theme::s_16())
                .flex()
                .items_center()
                .text_color(theme::text_muted())
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .whitespace_normal()
                        .line_height(gpui::relative(1.4))
                        .child(t!("basket.empty").into_owned()),
                )
                .into_any_element();
        }
        div()
            .id("basket-panel-rows")
            .debug_selector(|| "basket-panel-rows".to_owned())
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .px(theme::s_8())
            .py(theme::s_8())
            .flex()
            .flex_col()
            .gap(theme::s_4())
            .children(items.into_iter().map(|item| self.basket_row(item, cx)))
            .into_any_element()
    }

    fn basket_row(&self, item: ShelfItem, cx: &mut Context<Self>) -> AnyElement {
        let key = folder_key(&item.path);
        let on = self.basket.selected.contains(&key);
        let name = item_name(&item);
        let parent = item
            .path
            .parent()
            .map_or_default(|p| p.display().to_string());
        let missing = item.missing;
        let path = item.path.clone();
        let pick_key = key.clone();
        let row = div()
            .id(format!("basket-row-{key}"))
            .px(theme::s_8())
            .h(theme::s_20() + theme::s_24())
            .flex_none()
            .flex()
            .items_center()
            .gap(theme::s_8())
            .rounded(theme::r_8())
            .bg(if on {
                theme::signal_wash()
            } else {
                theme::paper()
            })
            .cursor_pointer()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, _, _, cx| this.basket_pick(pick_key.clone(), cx)),
            )
            .child(item_visual(&item, theme::icon()))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .justify_center()
                    .gap(theme::s_2())
                    .line_height(gpui::relative(1.2))
                    .child(
                        div()
                            .truncate()
                            .when(missing, gpui::Styled::line_through)
                            .child(name),
                    )
                    .child(
                        div()
                            .truncate()
                            .text_size(theme::fs_12())
                            .text_color(theme::text_subtle())
                            .child(if missing {
                                t!("basket.missing").into_owned()
                            } else {
                                parent
                            }),
                    ),
            )
            .child(Self::basket_remove(path, cx));
        match self.basket_drag(&item, cx) {
            Some(dragged) => row
                .on_drag(dragged, |dragged, grab, _, cx| {
                    let preview = DragPreview::start(dragged, grab, cx);
                    cx.new(|_| preview)
                })
                .into_any_element(),
            None => row.into_any_element(),
        }
    }

    fn basket_remove(path: PathBuf, cx: &mut Context<Self>) -> AnyElement {
        IconButton::new(
            format!("basket-panel-remove-{}", folder_key(&path)),
            Icon::Close,
            t!("basket.remove"),
        )
        .size(IconButtonSize::Small)
        .quiet()
        .into_div()
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, _, _, cx| {
                cx.stop_propagation();
                this.basket.selected.remove(&folder_key(&path));
                ShelfStore::global(cx).update(cx, |store, cx| store.remove(&path, cx));
                cx.notify();
            }),
        )
        .into_any_element()
    }
}

fn item_name(item: &ShelfItem) -> String {
    item.path.file_name().map_or_else(
        || item.path.display().to_string(),
        |name| name.to_string_lossy().into_owned(),
    )
}

/// Whether the pointer is fully over the peek button, not just grazing its
/// edge: inside its bounds by a small margin on every side. Only then does
/// the basket open, so dragging along the window's bottom edge past the
/// button does not spring it open.
fn fully_over(bounds: Bounds<Pixels>, pos: Point<Pixels>) -> bool {
    let inset = theme::scaled_px(6.);
    pos.x > bounds.left() + inset
        && pos.x < bounds.right() - inset
        && pos.y > bounds.top() + inset
        && pos.y < bounds.bottom() - inset
}

fn item_visual(item: &ShelfItem, size: gpui::Pixels) -> AnyElement {
    if item.is_dir {
        kind_icon(FileKind::Folder, size)
    } else {
        path_icon(&item.path, size)
    }
}

#[cfg(test)]
mod tests {
    use super::fully_over;
    use gpui::{Bounds, point, px, size};

    #[test]
    fn only_a_pointer_fully_over_the_peek_button_opens_it() {
        // The button as drawn: 168 wide, 40 tall, its bottom 16 above the edge.
        let button = Bounds::new(point(px(416.), px(644.)), size(px(168.), px(40.)));
        assert!(fully_over(button, button.center()), "the middle opens");
        assert!(
            fully_over(button, point(px(430.), px(660.))),
            "well inside opens"
        );
        for edge in [
            point(px(417.), px(664.)), // grazing the left edge
            point(px(583.), px(664.)), // grazing the right edge
            point(px(500.), px(645.)), // grazing the top edge
            point(px(500.), px(683.)), // grazing the bottom edge
            point(px(500.), px(700.)), // below it, at the window edge
            point(px(100.), px(664.)), // beside it
        ] {
            assert!(!fully_over(button, edge), "{edge:?} must not open");
        }
    }
}
