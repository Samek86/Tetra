//! The small notice used when the shell balloon cannot be shown. It is not a tray icon.
//!
//! Derived from Samek86/grids (Maguro), MIT, © 2026 efww

use std::time::Duration;

use gpui::{
    App, Context, IntoElement, Render, TitlebarOptions, Window, WindowBounds, WindowOptions, div,
    point, prelude::*, px, size,
};
use rust_i18n::t;

use super::live::Toast;
use super::reveal;
use crate::components::{Button, ButtonSize, ButtonVariant};
use crate::theme::{self, UiFont as _};

const WIDTH: f32 = 360.;
const HEIGHT: f32 = 140.;

pub(crate) fn show(toast: Toast, cx: &mut App) {
    let Some(origin) = place(cx) else {
        return;
    };
    let opened = cx.open_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(gpui::Bounds {
                origin,
                size: size(px(WIDTH), px(HEIGHT)),
            })),
            titlebar: Some(TitlebarOptions {
                title: Some(toast.title.clone().into()),
                appears_transparent: true,
                ..Default::default()
            }),
            focus: false,
            window_background: gpui::WindowBackgroundAppearance::Opaque,
            ..Default::default()
        },
        move |window, cx| {
            crate::workspace::apply_theme(window, cx);
            cx.new(|cx| {
                cx.spawn_in(window, async move |_this, cx| {
                    cx.background_executor().timer(Duration::from_secs(6)).await;
                    let _ = cx.update(|window, _| window.remove_window());
                })
                .detach();
                Notice { toast }
            })
        },
    );
    if let Err(err) = opened {
        log::error!("folder watch: {err}");
    }
}

fn place(cx: &mut App) -> Option<gpui::Point<gpui::Pixels>> {
    let bounds = cx.primary_display()?.visible_bounds();
    Some(point(
        bounds.origin.x + bounds.size.width - px(WIDTH) - theme::s_16(),
        bounds.origin.y + bounds.size.height - px(HEIGHT) - theme::s_16(),
    ))
}

struct Notice {
    toast: Toast,
}

impl Render for Notice {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let path = self.toast.path.clone();
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap(theme::s_8())
            .p(theme::s_16())
            .bg(theme::frame())
            .ui_font()
            .text_size(theme::fs_13())
            .text_color(theme::text())
            .child(
                div()
                    .font_weight(theme::FW_STRONG)
                    .truncate()
                    .child(self.toast.title.clone()),
            )
            .child(
                div()
                    .text_size(theme::fs_12())
                    .truncate()
                    .child(self.toast.body.clone()),
            )
            .child(
                div()
                    .text_size(theme::fs_12())
                    .text_color(theme::text_muted())
                    .truncate()
                    .child(self.toast.detail.clone()),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(theme::s_8())
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_size(theme::fs_12())
                            .text_color(theme::text_muted())
                            .truncate()
                            .child(t!("watch.toast_hint").into_owned()),
                    )
                    .child(
                        Button::new("watch-toast-open", t!("menu.open").into_owned())
                            .size(ButtonSize::Small)
                            .variant(ButtonVariant::Primary)
                            .on_click(cx.listener(move |this, _, window, cx| {
                                let path = path.clone();
                                reveal(&path, cx);
                                this_close(window);
                                let _ = this;
                            })),
                    )
                    .child(
                        Button::new("watch-toast-close", t!("props.close").into_owned())
                            .size(ButtonSize::Small)
                            .on_click(|_, window, _| window.remove_window()),
                    ),
            )
    }
}

fn this_close(window: &mut Window) {
    window.remove_window();
}
