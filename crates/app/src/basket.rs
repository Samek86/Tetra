//! The file basket: the paths collected with "Add to file basket", in their own window.
//!
//! The sidebar list is not where these are checked. This window is. Nothing is copied until
//! Copy here or Move here.

use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::Arc;

use arke_core::filetype::{FileKind, kind_for_extension};

use gpui::{
    App, Context, FocusHandle, Focusable, IntoElement, KeyBinding, Render, TitlebarOptions, Window,
    WindowBounds, WindowControlArea, WindowOptions, actions, div, prelude::*, size, svg,
};

use crate::a11y::A11yExt as _;
use crate::assets::Icon;
use crate::components::{Button, ButtonSize, ButtonVariant, IconButton, IconButtonSize};
use crate::explorer::{DragPreview, DraggedFiles, ShelfDrag, TakesDrops as _, caption_buttons};
use crate::folder_views::folder_key;
use crate::shelf::{ShelfItem, ShelfStore};
use crate::theme::{self, UiFont as _};

const CONTEXT: &str = "FileBasket";
const WIDTH: f32 = 520.;
const HEIGHT: f32 = 480.;

actions!(file_basket, [CloseBasket]);

pub(crate) fn bind_keys(cx: &mut App) {
    cx.bind_keys([KeyBinding::new("escape", CloseBasket, Some(CONTEXT))]);
}

struct OpenBasket(Option<gpui::WindowHandle<BasketWindow>>);

impl gpui::Global for OpenBasket {}

pub(crate) struct BasketWindow {
    focus: FocusHandle,
    store: gpui::Entity<ShelfStore>,
    selected: HashSet<String>,
    /// The workspace window drops and transfers run in; refreshed each time the basket opens.
    host: Option<gpui::WeakEntity<crate::workspace::Workspace>>,
    /// What a row drag needs from the host, handed over when the basket opens:
    /// reading the workspace while it is updating (which is when this window
    /// opens) panics, so the render below must not.
    shell: Option<Arc<dyn crate::shell::Shell>>,
    drag_source: Option<gpui::WeakEntity<crate::explorer::Explorer>>,
}

impl BasketWindow {
    fn new(
        host: Option<gpui::WeakEntity<crate::workspace::Workspace>>,
        shell: Option<Arc<dyn crate::shell::Shell>>,
        drag_source: Option<gpui::WeakEntity<crate::explorer::Explorer>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        crate::workspace::apply_theme(window, cx);
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        let store = ShelfStore::global(cx);
        cx.observe(&store, |_, _, cx| cx.notify()).detach();
        Self {
            focus,
            store,
            selected: HashSet::new(),
            host,
            shell,
            drag_source,
        }
    }

    #[expect(
        clippy::unused_self,
        reason = "Escape is delivered as a method on the open window"
    )]
    fn close(&mut self, _: &CloseBasket, window: &mut Window, _: &mut Context<Self>) {
        window.remove_window();
    }

    fn chosen(&self, cx: &App) -> Vec<PathBuf> {
        let items = self.store.read(cx).shelf().items();
        let picked: Vec<PathBuf> = items
            .iter()
            .filter(|item| !item.missing && self.selected.contains(&folder_key(&item.path)))
            .map(|item| item.path.clone())
            .collect();
        if picked.is_empty() && self.selected.is_empty() {
            items
                .iter()
                .filter(|item| !item.missing)
                .map(|item| item.path.clone())
                .collect()
        } else {
            picked
        }
    }
}

impl Focusable for BasketWindow {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for BasketWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        crate::a11y::sync(window);
        let items: Vec<ShelfItem> = self.store.read(cx).shelf().items().to_vec();
        let count = items.iter().filter(|item| !item.missing).count();
        let total = items.len();
        let has_pick = items
            .iter()
            .any(|item| !item.missing && self.selected.contains(&folder_key(&item.path)));
        // A row dragged out of this window hands off to Windows drag and drop as
        // it leaves, as a drag from the host window does (`drag_watch.rs`).
        let drag_out_watch = self
            .shell
            .clone()
            .and_then(|shell| crate::workspace::drag_out_watch(shell, true, cx));
        // Files dropped anywhere on the window join the basket, as on the sidebar's Shelf row.
        let root = div()
            .id("file-basket")
            .a11y_lazy(gpui::Role::Dialog, || t!("basket.title").into_owned())
            .key_context(CONTEXT)
            .track_focus(&self.focus)
            .on_action(cx.listener(Self::close))
            .size_full()
            .flex()
            .flex_col()
            .bg(theme::frame())
            .ui_font()
            .text_size(theme::fs_13())
            .text_color(theme::text())
            .child(title_bar(window))
            .child(place_row(cx))
            .child(hint())
            .child(list(items, &self.selected, self.drag_source.clone(), cx))
            .child(footer(count, total, has_pick, cx))
            .children(drag_out_watch)
            .children(crate::workspace::Workspace::render_drag_end_watch(cx));
        if let Some(ws) = &self.host {
            root.drop_target(crate::workspace::Workspace::shelf_drop_place(
                "file-basket",
                ws.clone(),
            ))
            .into_any_element()
        } else {
            root.into_any_element()
        }
    }
}

/// Opens the basket, or brings it forward. `host` is the workspace window drops and
/// transfers run in, handed over by the caller: resolving it here would update that
/// window while it is already updating (the gear menu action), which fails and
/// leaves the basket with no drop target.
pub(crate) fn open(
    host: gpui::WeakEntity<crate::workspace::Workspace>,
    shell: Arc<dyn crate::shell::Shell>,
    drag_source: gpui::WeakEntity<crate::explorer::Explorer>,
    cx: &mut App,
) {
    let host = Some(host);
    let shell = Some(shell);
    let drag_source = Some(drag_source);
    if let Some(open) = cx.try_global::<OpenBasket>().and_then(|slot| slot.0)
        && open
            .update(cx, |basket, window, _| {
                basket.host.clone_from(&host);
                basket.shell.clone_from(&shell);
                basket.drag_source.clone_from(&drag_source);
                window.activate_window();
            })
            .is_ok()
    {
        return;
    }
    // Centered on the monitor Tetra is on now, not at its top-left corner.
    let (bounds, display_id) = crate::window_place::centered_on_current_display(
        size(gpui::px(WIDTH), gpui::px(HEIGHT)),
        cx,
    );
    let opened = cx.open_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            display_id,
            titlebar: Some(TitlebarOptions {
                title: Some(t!("basket.title").into()),
                appears_transparent: true,
                ..Default::default()
            }),
            focus: true,
            window_min_size: Some(size(gpui::px(360.), gpui::px(280.))),
            window_background: if crate::theme::mica() {
                gpui::WindowBackgroundAppearance::MicaBackdrop
            } else {
                gpui::WindowBackgroundAppearance::Opaque
            },
            ..Default::default()
        },
        |window, cx| {
            if let Some(hwnd) = crate::shell::window_ref(window) {
                crate::platform::sys::label_app_window(hwnd);
                // Always on top: files are dragged into the basket from other windows.
                crate::platform::sys::make_topmost(hwnd);
            }
            cx.new(|cx| BasketWindow::new(host, shell, drag_source, window, cx))
        },
    );
    match opened {
        Ok(handle) => {
            if cx.try_global::<OpenBasket>().is_none() {
                cx.set_global(OpenBasket(Some(handle)));
            } else {
                cx.update_global::<OpenBasket, _>(|slot, _| slot.0 = Some(handle));
            }
        }
        Err(err) => log::error!("cannot open the file basket: {err:#}"),
    }
}

fn title_bar(window: &Window) -> gpui::AnyElement {
    div()
        .flex_none()
        .h(theme::s_16() + theme::s_16() + theme::s_8())
        .flex()
        .items_center()
        .child(
            div()
                .id("basket-titlebar")
                .window_control_area(WindowControlArea::Drag)
                .flex_1()
                .h_full()
                .px(theme::s_16())
                .flex()
                .items_center()
                .gap(theme::s_8())
                .child(
                    svg()
                        .path(Icon::Shelf.path())
                        .size(theme::icon())
                        .flex_none()
                        .text_color(theme::text_muted()),
                )
                .child(t!("basket.title").into_owned()),
        )
        .child(div().pr(theme::s_8()).child(caption_buttons(window)))
        .into_any_element()
}

/// Window / Bottom / Right: where the basket opens next time. Picking a panel moves
/// the basket into the Tetra window and closes this one.
fn place_row(cx: &mut Context<BasketWindow>) -> gpui::AnyElement {
    let button = |id: &'static str,
                  label: String,
                  place: crate::settings::BasketPlace,
                  cx: &mut Context<BasketWindow>| {
        Button::new(id, label)
            .size(ButtonSize::Small)
            .variant(if place == crate::settings::BasketPlace::Window {
                ButtonVariant::Primary
            } else {
                ButtonVariant::Subtle
            })
            .on_click(cx.listener(move |this, _, window, cx| {
                // Already remembered as the window and open in it: nothing to move
                // (and re-opening this window from its own click would stack a
                // second one).
                let remembered = crate::settings::SettingsStore::try_global(cx)
                    .map(|store| store.read(cx).settings.basket_place);
                if place == crate::settings::BasketPlace::Window
                    && remembered == Some(crate::settings::BasketPlace::Window)
                {
                    return;
                }
                // The workspace that opened this window, or the last Tetra window
                // when that one has closed since: the buttons must not go dead
                // just because their host did.
                let moved = this.host.as_ref().is_some_and(|host| {
                    host.update(cx, |workspace, cx| {
                        workspace.set_basket_place(place, cx);
                    })
                    .is_ok()
                }) || crate::app_windows::last_window(cx).is_some_and(|host| {
                    host.update(cx, |workspace, _, cx| {
                        workspace.set_basket_place(place, cx);
                    })
                    .is_ok()
                });
                if !moved {
                    // No Tetra window to move into: still remember the place, so
                    // the next open goes there, and close this window for a panel.
                    crate::settings::SettingsStore::global(cx).update(cx, |store, cx| {
                        store.update(|settings| settings.basket_place = place, cx);
                    });
                    if place != crate::settings::BasketPlace::Window {
                        window.remove_window();
                    }
                } else if place != crate::settings::BasketPlace::Window {
                    // The panel is showing now; this window goes away. Removing it
                    // here, not through `close`: that updates this same window
                    // while its click is still being handled, which fails.
                    window.remove_window();
                }
            }))
            .into_any_element()
    };
    div()
        .px(theme::s_16())
        .pb(theme::s_8())
        .flex()
        .items_center()
        .gap(theme::s_8())
        .child(button(
            "basket-place-window",
            t!("basket.place_window").into_owned(),
            crate::settings::BasketPlace::Window,
            cx,
        ))
        .child(button(
            "basket-place-bottom",
            t!("basket.place_bottom").into_owned(),
            crate::settings::BasketPlace::Bottom,
            cx,
        ))
        .child(button(
            "basket-place-right",
            t!("basket.place_right").into_owned(),
            crate::settings::BasketPlace::Right,
            cx,
        ))
        .into_any_element()
}

/// Whether the separate basket window is open now. Its slot keeps a stale handle
/// after the user closes it with the window buttons, so the handle is asked.
pub(crate) fn is_open(cx: &mut App) -> bool {
    cx.try_global::<OpenBasket>()
        .and_then(|slot| slot.0)
        .is_some_and(|open| open.update(cx, |_, _, _| {}).is_ok())
}

/// Closes the separate basket window, if it is open (the basket moved into a panel).
pub(crate) fn close(cx: &mut App) {
    if let Some(open) = cx.try_global::<OpenBasket>().and_then(|slot| slot.0) {
        let _ = open.update(cx, |_, window, _| window.remove_window());
        cx.update_global::<OpenBasket, _>(|slot, _| slot.0 = None);
    }
}

fn hint() -> gpui::AnyElement {
    div()
        .px(theme::s_16())
        .text_size(theme::fs_12())
        .text_color(theme::text_muted())
        .child(t!("basket.hint").into_owned())
        .into_any_element()
}

fn list(
    items: Vec<ShelfItem>,
    selected: &HashSet<String>,
    drag_source: Option<gpui::WeakEntity<crate::explorer::Explorer>>,
    cx: &mut Context<BasketWindow>,
) -> gpui::AnyElement {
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
        .id("basket-list")
        .flex_1()
        .min_h_0()
        .overflow_y_scroll()
        .px(theme::s_8())
        .py(theme::s_8())
        .flex()
        .flex_col()
        .gap(theme::s_4())
        .children(
            items
                .into_iter()
                .map(|item| row(item, selected, drag_source.clone(), cx)),
        )
        .into_any_element()
}

/// Dragging a row out works as in the panels: into a Tetra folder or another
/// program. The host window's active tab runs the drop.
fn row_drag(
    source: &gpui::WeakEntity<crate::explorer::Explorer>,
    item: &ShelfItem,
) -> DraggedFiles {
    DraggedFiles::from_shelf(
        source.clone(),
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
    )
}

fn row(
    item: ShelfItem,
    selected: &HashSet<String>,
    drag_source: Option<gpui::WeakEntity<crate::explorer::Explorer>>,
    cx: &mut Context<BasketWindow>,
) -> gpui::AnyElement {
    let key = folder_key(&item.path);
    let on = selected.contains(&key);
    let name = item.path.file_name().map_or_else(
        || item.path.display().to_string(),
        |n| n.to_string_lossy().into_owned(),
    );
    let parent = item
        .path
        .parent()
        .map_or_default(|p| p.display().to_string());
    let missing = item.missing;
    let path = item.path.clone();
    let select_key = key.clone();
    let dragged = if missing {
        None
    } else {
        drag_source.as_ref().map(|source| row_drag(source, &item))
    };
    let row = div()
        .id(format!("basket-{key}"))
        .px(theme::s_8())
        // Two text lines (13 + 12) with breathing room above and below; at 32 the lines
        // touched the row's top and bottom edges.
        .h(theme::s_20() + theme::s_24())
        .flex()
        .items_center()
        .gap(theme::s_8())
        .rounded(theme::r_8())
        .bg(if on { theme::signal_wash() } else { theme::paper() })
        .cursor_pointer()
        .on_mouse_down(
            gpui::MouseButton::Left,
            cx.listener(move |this, _, _, cx| {
                if this.selected.contains(&select_key) && this.selected.len() == 1 {
                    this.selected.clear();
                } else {
                    this.selected.clear();
                    this.selected.insert(select_key.clone());
                }
                cx.notify();
            }),
        )
        .child(
            svg()
                .path(
                    if item.is_dir {
                        Icon::Folder
                    } else {
                        Icon::FileExt
                    }
                    .path(),
                )
                .size(theme::icon())
                .flex_none()
                .text_color(if missing {
                    theme::text_subtle()
                } else {
                    theme::text_muted()
                }),
        )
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
                        .text_color(if missing {
                            theme::text_subtle()
                        } else {
                            theme::text()
                        })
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
        .child(remove_button(path, cx));
    match dragged {
        Some(dragged) => row
            .on_drag(dragged, |dragged, grab, _, cx| {
                let preview = DragPreview::start(dragged, grab, cx);
                cx.new(|_| preview)
            })
            .into_any_element(),
        None => row.into_any_element(),
    }
}

fn remove_button(path: PathBuf, cx: &mut Context<BasketWindow>) -> gpui::AnyElement {
    IconButton::new(
        format!("basket-remove-{}", folder_key(&path)),
        Icon::Close,
        t!("basket.remove"),
    )
    .size(IconButtonSize::Small)
    .quiet()
    .into_div()
    .on_mouse_down(
        gpui::MouseButton::Left,
        cx.listener(move |this, _, _, cx| {
            cx.stop_propagation();
            this.selected.remove(&folder_key(&path));
            this.store.update(cx, |store, cx| store.remove(&path, cx));
        }),
    )
    .into_any_element()
}

fn footer(
    count: usize,
    total: usize,
    has_pick: bool,
    cx: &mut Context<BasketWindow>,
) -> gpui::AnyElement {
    div()
        .flex_none()
        .px(theme::s_16())
        .py(theme::s_8())
        .flex()
        .flex_wrap()
        .items_center()
        .gap(theme::s_8())
        .border_t_1()
        .border_color(theme::line())
        .child(
            div()
                .flex_1()
                .text_size(theme::fs_12())
                .text_color(theme::text_muted())
                .child(t!("basket.count", count = count).into_owned()),
        )
        .child(action_button(
            "basket-reveal",
            t!("basket.reveal"),
            !has_pick,
            cx,
            |this, window, cx| {
                let path = this
                    .store
                    .read(cx)
                    .shelf()
                    .items()
                    .iter()
                    .find(|item| this.selected.contains(&folder_key(&item.path)))
                    .map(|item| item.path.clone());
                let Some(path) = path else {
                    return;
                };
                let Some(host) = crate::app_windows::last_window(cx) else {
                    return;
                };
                let _ = host.update(cx, |workspace, window, cx| {
                    workspace.reveal_from_shelf(path, window, cx);
                });
                let _ = window;
            },
        ))
        .child(action_button(
            "basket-copy",
            t!("shelf.copy_here"),
            count == 0,
            cx,
            |this, _, cx| {
                this.transfer(false, cx);
            },
        ))
        .child(action_button(
            "basket-move",
            t!("shelf.move_here"),
            count == 0,
            cx,
            |this, _, cx| {
                this.transfer(true, cx);
            },
        ))
        .child(action_button(
            "basket-clear",
            t!("shelf.clear"),
            // Even when every item is missing, the basket can still be emptied.
            total == 0,
            cx,
            |this, _, cx| {
                this.selected.clear();
                this.store.update(cx, ShelfStore::clear);
            },
        ))
        .into_any_element()
}

fn action_button(
    id: &'static str,
    text: std::borrow::Cow<'static, str>,
    disabled: bool,
    cx: &mut Context<BasketWindow>,
    run: impl Fn(&mut BasketWindow, &mut Window, &mut Context<BasketWindow>) + 'static,
) -> gpui::AnyElement {
    Button::new(id, text.into_owned())
        .size(ButtonSize::Small)
        .variant(ButtonVariant::Standard)
        .disabled(disabled)
        .key_stop()
        .on_click(cx.listener(move |this, _, window, cx| run(this, window, cx)))
        .into_any_element()
}

impl BasketWindow {
    fn transfer(&mut self, is_move: bool, cx: &mut Context<Self>) {
        let paths = self.chosen(cx);
        if paths.is_empty() {
            return;
        }
        let Some(host) = crate::app_windows::last_window(cx) else {
            return;
        };
        let _ = host.update(cx, |workspace, _, cx| {
            workspace.basket_transfer(paths, is_move, cx);
        });
    }
}
