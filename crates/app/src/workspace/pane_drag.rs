//! Dragging a pane by its number, and docking a single-pane tab onto another tab's edge.
//!
//! A press that stays inside [`super::grid::DRAG_SLACK`] focuses that pane. A longer drag
//! swaps on the centre of another pane, docks on an edge, and with Ctrl held copies onto an
//! edge. A tab of one pane dropped on an edge of another tab docks there and the original
//! tab goes away. The centre, a tab that already has several panes, and a fourth pane's
//! copy do nothing.

use gpui::{
    AnyElement, Context, MouseMoveEvent, MouseUpEvent, Pixels, Point, Window, canvas, div,
    prelude::*, px,
};

use rust_i18n::t;

use super::Workspace;
use super::grid::{self, Cell, CopyDrop, Zone};
use super::sidebar::SidebarAction;

/// A press on a pane number.
pub(super) struct PanePress {
    pub(super) tab: usize,
    pub(super) pane: usize,
    pub(super) origin: Point<Pixels>,
    pub(super) dragging: bool,
    pub(super) hover: Option<PaneHover>,
}

/// Where the dragged pane would land.
pub(super) struct PaneHover {
    pub(super) pane: usize,
    pub(super) zone: Zone,
    /// Ctrl is held: copy instead of move.
    pub(super) copy: bool,
    /// The copy would pass the cap, so the drop is refused.
    pub(super) blocked: bool,
}

/// A single-pane tab held over an edge of the active tab.
pub(crate) struct TabMerge {
    pub(crate) from: usize,
    pub(crate) pane: usize,
    pub(crate) zone: Zone,
}

impl Workspace {
    /// The badge's menu: open this folder to the right, below, or close this pane.
    pub(super) fn open_badge_menu(
        &mut self,
        tab: usize,
        pane: usize,
        position: Point<Pixels>,
        cx: &mut Context<Self>,
    ) {
        let items = vec![
            (
                t!("ctx.split_right").to_string().into(),
                SidebarAction::SplitRight { tab, pane },
            ),
            (
                t!("pane.open_below").to_string().into(),
                SidebarAction::SplitBelow { tab, pane },
            ),
            (
                t!("pane.close").to_string().into(),
                SidebarAction::ClosePane { tab, pane },
            ),
        ];
        self.open_sidebar_menu(position, items, cx);
    }

    pub(super) fn split_pane_from_menu(
        &mut self,
        tab: usize,
        pane: usize,
        below: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let path = self
            .tabs
            .get(tab)
            .and_then(|tab| tab.panes.get(pane))
            .and_then(|pane| {
                pane.view
                    .read(cx)
                    .display_path()
                    .map(std::path::Path::to_path_buf)
            })
            .unwrap_or_else(super::home);
        self.split_from(tab, pane, path, below, window, cx);
    }

    pub(super) fn begin_pane_press(
        &mut self,
        tab: usize,
        pane: usize,
        origin: Point<Pixels>,
        cx: &mut Context<Self>,
    ) {
        self.pane_press = Some(PanePress {
            tab,
            pane,
            origin,
            dragging: false,
            hover: None,
        });
        cx.notify();
    }

    fn pane_cells(&self) -> Vec<Cell> {
        self.pane_slots
            .borrow()
            .iter()
            .map(|bounds| {
                bounds.map_or(
                    Cell {
                        x: 0.,
                        y: 0.,
                        w: 0.,
                        h: 0.,
                    },
                    |bounds| Cell {
                        x: f32::from(bounds.origin.x),
                        y: f32::from(bounds.origin.y),
                        w: f32::from(bounds.size.width),
                        h: f32::from(bounds.size.height),
                    },
                )
            })
            .collect()
    }

    fn pane_at(&self, pos: Point<Pixels>) -> Option<usize> {
        self.pane_slots
            .borrow()
            .iter()
            .enumerate()
            .rev()
            .find_map(|(i, bounds)| bounds.filter(|bounds| bounds.contains(&pos)).map(|_| i))
    }

    fn hover_at(&self, tab: usize, pos: Point<Pixels>, copy: bool) -> Option<PaneHover> {
        let onto = self.pane_at(pos)?;
        let bounds = self.pane_slots.borrow().get(onto).copied().flatten()?;
        let zone = grid::pane_zone(
            f32::from(bounds.size.width),
            f32::from(bounds.size.height),
            f32::from(pos.x - bounds.origin.x),
            f32::from(pos.y - bounds.origin.y),
        )?;
        let grid = &self.tabs.get(tab)?.grid;
        let blocked = copy && matches!(grid::copy_drop(grid, onto, zone), CopyDrop::Blocked);
        Some(PaneHover {
            pane: onto,
            zone,
            copy,
            blocked,
        })
    }

    fn move_pane_press(&mut self, pos: Point<Pixels>, copy: bool, cx: &mut Context<Self>) {
        let Some(press) = self.pane_press.as_ref() else {
            return;
        };
        let (tab, origin) = (press.tab, press.origin);
        let mut dragging = press.dragging;
        let slack = crate::theme::scaled_px(grid::DRAG_SLACK);
        if (pos.x - origin.x).abs() > slack || (pos.y - origin.y).abs() > slack {
            dragging = true;
        }
        let hover = dragging.then(|| self.hover_at(tab, pos, copy)).flatten();
        if let Some(press) = self.pane_press.as_mut() {
            press.dragging = dragging;
            press.hover = hover;
        }
        cx.notify();
    }

    pub(super) fn end_pane_press(
        &mut self,
        copy: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(press) = self.pane_press.take() else {
            return;
        };
        if !press.dragging {
            self.activate_pane(press.tab, press.pane, window, cx);
            return;
        }
        let Some(hover) = press.hover else {
            return;
        };
        if hover.blocked {
            return;
        }
        let Some(tab) = self.tabs.get(press.tab) else {
            return;
        };
        let grid = tab.grid.clone();
        let path = tab.panes.get(press.pane).and_then(|pane| {
            pane.view
                .read(cx)
                .display_path()
                .map(std::path::Path::to_path_buf)
        });
        if hover.copy || copy {
            if let CopyDrop::Split(plan) = grid::copy_drop(&grid, hover.pane, hover.zone) {
                let Some(path) = path else {
                    return;
                };
                let fresh = self.make_pane(path, None, std::time::Instant::now(), window, cx);
                self.apply_rearrange(press.tab, plan, Some(fresh));
                self.drop_pair_tools(press.tab, cx);
                self.focus_active(window, cx);
                cx.notify();
            }
        } else if let Some(moved) = grid::move_drop(&grid, press.pane, hover.pane, hover.zone) {
            self.apply_perm(press.tab, moved);
            self.focus_active(window, cx);
            cx.notify();
        }
    }

    /// The layer that follows a pane-number press. It covers the window so the release is
    /// heard wherever the pointer is.
    pub(super) fn render_pane_press(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let press = self.pane_press.as_ref()?;
        let preview = press
            .dragging
            .then(|| self.drop_tint(press.tab, press.hover.as_ref()));
        Some(
            div()
                .absolute()
                .inset_0()
                .children(preview.flatten())
                .child(
                    div()
                        .id("pane-press")
                        .absolute()
                        .inset_0()
                        .on_mouse_move(cx.listener(|this, e: &MouseMoveEvent, _, cx| {
                            this.move_pane_press(e.position, e.modifiers.control, cx);
                        }))
                        .on_mouse_up(
                            gpui::MouseButton::Left,
                            cx.listener(|this, e: &MouseUpEvent, window, cx| {
                                this.end_pane_press(e.modifiers.control, window, cx);
                            }),
                        ),
                )
                .into_any_element(),
        )
    }

    fn drop_tint(&self, tab: usize, hover: Option<&PaneHover>) -> Option<AnyElement> {
        let hover = hover?;
        let heights = self.tabs.get(tab)?.grid.heights.clone();
        let rect = grid::drop_preview(&heights, &self.pane_cells(), hover.pane, hover.zone)?;
        Some(
            div()
                .absolute()
                .left(px(rect.x))
                .top(px(rect.y))
                .w(px(rect.w))
                .h(px(rect.h))
                .rounded(crate::theme::r_4())
                .bg(crate::theme::signal_wash())
                .border_1()
                .border_color(if hover.blocked {
                    crate::theme::line()
                } else {
                    crate::theme::signal_line()
                })
                .into_any_element(),
        )
    }

    /// Notes where pane `slot` is drawn, so a drag can find it.
    pub(super) fn note_pane(&self, slot: usize) -> AnyElement {
        let slots = std::rc::Rc::clone(&self.pane_slots);
        canvas(
            move |bounds, _, _| {
                let mut slots = slots.borrow_mut();
                if slots.len() <= slot {
                    slots.resize(slot + 1, None);
                }
                slots[slot] = Some(bounds);
            },
            |_, (), _, _| {},
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full()
        .into_any_element()
    }

    /// A tab dragged over the active tab. An edge of a pane docks the dragged tab there when
    /// it has one pane and the target has room. The centre does not.
    pub(super) fn move_tab_merge(
        &mut self,
        from: usize,
        pos: Point<Pixels>,
        cx: &mut Context<Self>,
    ) {
        let allowed = self.tabs.get(from).is_some_and(|tab| tab.panes.len() == 1)
            && self
                .tabs
                .get(self.active)
                .is_some_and(|tab| tab.panes.len() < grid::MAX_PANES)
            && from != self.active;
        let hover = allowed
            .then(|| self.hover_at(self.active, pos, false))
            .flatten()
            .filter(|hover| hover.zone != Zone::Center);
        self.tab_merge = hover.map(|hover| TabMerge {
            from,
            pane: hover.pane,
            zone: hover.zone,
        });
        cx.notify();
    }

    /// Docks the dragged tab on the edge it was held over.
    pub(crate) fn drop_tab_merge(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(merge) = self.tab_merge.take() else {
            return;
        };
        let from = self.tab_drag.tab.take().unwrap_or(merge.from);
        if from == self.active
            || self.tabs.get(from).is_none_or(|tab| tab.panes.len() != 1)
            || self
                .tabs
                .get(self.active)
                .is_none_or(|tab| tab.panes.len() >= grid::MAX_PANES)
        {
            return;
        }
        let Some(plan) = self.tabs.get(self.active).and_then(|target| {
            match grid::copy_drop(&target.grid, merge.pane, merge.zone) {
                CopyDrop::Split(plan) => Some(plan),
                CopyDrop::Refused | CopyDrop::Blocked => None,
            }
        }) else {
            return;
        };
        let moved = self.tabs.remove(from);
        let mut into = if from < self.active {
            self.active - 1
        } else {
            self.active
        };
        // A locked tab dragged into a split keeps its lock, name and color (#1300): the
        // merged tab takes them and returns to the locked group, where `from` was.
        let carries_pin = moved.pinned && !self.tabs[into].pinned;
        if carries_pin {
            self.tabs[into].pinned = true;
            self.tabs[into].name.clone_from(&moved.name);
            if self.tabs[into].color.is_none() {
                self.tabs[into].color = moved.color;
            }
        }
        // Closing the split gives the dragged tab back (#1300).
        if let Some(pane) = moved.panes.first() {
            self.tabs[into].merged.push(super::panes::Merged {
                id: moved.id,
                side: pane.view.entity_id(),
                pinned: moved.pinned,
                name: moved.name.clone(),
                color: moved.color,
                carried: carries_pin,
            });
        }
        let pane = moved.panes.into_iter().next();
        self.tabs[into].synced = false;
        self.apply_rearrange(into, plan, pane);
        self.drop_pair_tools(into, cx);
        if carries_pin {
            let pinned = self.tabs.iter().filter(|t| t.pinned).count();
            let to = from.min(pinned - 1);
            let merged = self.tabs.remove(into);
            self.tabs.insert(to, merged);
            into = to;
        }
        self.active = into;
        self.focus_active(window, cx);
        cx.notify();
    }

    /// The tint for a tab held over a pane edge. It is drawn inside the split drop zone
    /// (`render_split_drop_zone`), whose origin is right of the columns and below the top
    /// rows, while `rect` is in window coordinates (where the panes were drawn): the zone's
    /// origin comes off, or the tint lands that far right and down from the pane it names.
    pub(super) fn tab_merge_tint(&self, cx: &Context<Self>) -> Option<AnyElement> {
        let merge = self.tab_merge.as_ref()?;
        let heights = self.tabs.get(self.active)?.grid.heights.clone();
        let cells = self.pane_cells();
        let mut rect = grid::drop_preview(&heights, &cells, merge.pane, merge.zone)?;
        // Exactly the paper the tab goes to (#3097): with one pane, the split it would open
        // shares the width with the preview beside it, not over it.
        if self.tabs[self.active].panes.len() == 1
            && matches!(merge.zone, Zone::Left | Zone::Right)
            && let Some(cell) = cells.get(merge.pane)
            && let Some(dropped) = self.tabs.get(merge.from).and_then(|tab| tab.panes.first())
        {
            let active = &self.tabs[self.active].panes[0].view;
            let reserve = self
                .preview_beside([active, &dropped.view], 1, cx)
                .map_or(0., |shared| f32::from(shared.reserve()));
            let available = (cell.w - reserve).max(0.);
            let half = available / 2.;
            rect = if merge.zone == Zone::Left {
                Cell {
                    w: half,
                    ..*cell
                }
            } else {
                Cell {
                    x: cell.x + half,
                    w: available - half,
                    ..*cell
                }
            };
        }
        Some(
            div()
                .id("split-drop-tint")
                .debug_selector(|| "split-drop-tint".to_owned())
                .absolute()
                .left(px(rect.x) - crate::theme::columns_width())
                .top(px(rect.y) - Self::top_rows_height(cx))
                .w(px(rect.w))
                .h(px(rect.h))
                .rounded(crate::theme::r_4())
                .bg(crate::theme::signal_wash())
                .border_1()
                .border_color(crate::theme::signal_line())
                .into_any_element(),
        )
    }
}
