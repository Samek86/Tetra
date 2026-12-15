//! Column-row grid for one tab's panes.
//!
//! Slots are numbered down each column, then left to right, so `heights = [2, 2]` is
//!
//! ```text
//! 1 | 3
//! 2 | 4
//! ```
//!
//! A tab holds at most [`MAX_PANES`] panes, that many columns, and that many rows in one
//! column. `colr` and each column of `rowr` sum to 1. A split or a drop halves only the
//! boundary it touches; the other ratios stay.

/// Panes in one tab, columns in that tab, and rows in one column.
pub(crate) const MAX_PANES: usize = 4;

/// How far a badge press moves, in logical pixels, before it is a drag rather than a click.
pub(crate) const DRAG_SLACK: f32 = 4.;

/// Where a drop lands on a pane. The outer quarter of each edge is that edge; a corner
/// belongs to the closer edge, and a tie prefers left or right. The middle is a swap.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Zone {
    /// The middle: a swap, or no tab merge.
    Center,
    /// The left quarter.
    Left,
    /// The right quarter.
    Right,
    /// The top quarter.
    Top,
    /// The bottom quarter.
    Bottom,
}

/// One pane's rectangle in the same coordinates the drop was measured in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Cell {
    /// Left edge.
    pub(crate) x: f32,
    /// Top edge.
    pub(crate) y: f32,
    /// Width.
    pub(crate) w: f32,
    /// Height.
    pub(crate) h: f32,
}

/// The grid after a change, and which old slot fills each new one.
///
/// `slots[new] = Some(old)` keeps that pane. `None` is a pane this change adds.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Rearrange {
    /// The arrangement after the change.
    pub(crate) grid: Grid,
    /// `slots[new] = Some(old)` keeps that pane. `None` is the pane this change adds.
    pub(crate) slots: Vec<Option<usize>>,
    /// The slot that should have the keyboard.
    pub(crate) focus: usize,
}

/// A move that keeps every pane. `perm[new] = old`. `focus` is where the dragged pane landed.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct MoveDrop {
    /// The arrangement after the move.
    pub(crate) grid: Grid,
    /// `perm[new] = old`.
    pub(crate) perm: Vec<usize>,
    /// Where the dragged pane landed.
    pub(crate) focus: usize,
}

/// Ctrl-drag. The pane that was dragged stays where it is.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum CopyDrop {
    /// An edge that fits: one new pane.
    Split(Rearrange),
    /// The centre. A pane has no tabs of its own, so this drop does nothing.
    Refused,
    /// The edge would pass four panes, four columns, or four rows in a column.
    Blocked,
}

/// Rows per column, and the width and height ratios that paint them.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Grid {
    /// How many rows each column has, left to right.
    pub(crate) heights: Vec<usize>,
    /// Each column's share of the width. Sums to 1.
    pub(crate) colr: Vec<f32>,
    /// Each pane's share of its column's height. Each inner vec sums to 1.
    pub(crate) rowr: Vec<Vec<f32>>,
}

impl Grid {
    /// One pane, filling the tab.
    pub(crate) fn single() -> Self {
        Self {
            heights: vec![1],
            colr: vec![1.],
            rowr: vec![vec![1.]],
        }
    }

    /// How many panes this grid addresses.
    pub(crate) fn panes(&self) -> usize {
        self.heights.iter().sum()
    }

    /// Two columns of one row, the first taking `ratio` of the width.
    pub(crate) fn columns(ratio: f32) -> Self {
        let ratio = finite_share(ratio);
        Self {
            heights: vec![1, 1],
            colr: vec![ratio, 1. - ratio],
            rowr: vec![vec![1.], vec![1.]],
        }
    }

    fn column_of(&self, pane: usize) -> Option<(usize, usize)> {
        addressed(&self.heights, pane).then(|| slot(&self.heights, pane))
    }
}

/// `(column, row)` of slot `index`. Slots run down a column, then on to the next column.
/// An index past the end stays on the last cell, so a caller can clamp a focus with it.
pub(crate) fn slot(heights: &[usize], mut index: usize) -> (usize, usize) {
    for (column, &rows) in heights.iter().enumerate() {
        if index < rows {
            return (column, index);
        }
        index -= rows;
    }
    (
        heights.len().saturating_sub(1),
        heights.last().copied().unwrap_or(1).saturating_sub(1),
    )
}

/// A full-height column immediately to the right of `pane`'s column, taking half that
/// column's width. The other columns keep their ratios. `None` at the pane cap, at four
/// columns, or when `pane` is not on the grid.
pub(crate) fn split_right(grid: &Grid, pane: usize) -> Option<Rearrange> {
    let (column, _) = grid.column_of(pane)?;
    if grid.panes() >= MAX_PANES || grid.heights.len() >= MAX_PANES {
        return None;
    }
    let mut heights = grid.heights.clone();
    heights.insert(column + 1, 1);
    let mut colr = shares(&grid.colr, grid.heights.len());
    let half = colr[column] / 2.;
    colr[column] = half;
    colr.insert(column + 1, half);
    let mut rowr = rows_of(grid);
    rowr.insert(column + 1, vec![1.]);
    let slots = insert_after_column(&grid.heights, column);
    let focus = slots.iter().position(Option::is_none)?;
    Some(Rearrange {
        grid: Grid {
            heights,
            colr,
            rowr,
        },
        slots,
        focus,
    })
}

/// A row directly under `pane`, taking half that row's height. Only that column grows.
pub(crate) fn split_below(grid: &Grid, pane: usize) -> Option<Rearrange> {
    let (column, row) = grid.column_of(pane)?;
    if grid.panes() >= MAX_PANES || grid.heights[column] >= MAX_PANES {
        return None;
    }
    let mut heights = grid.heights.clone();
    heights[column] += 1;
    let mut rowr = rows_of(grid);
    let half = rowr[column][row] / 2.;
    rowr[column][row] = half;
    rowr[column].insert(row + 1, half);
    let slots = insert_after_row(&grid.heights, column, row);
    let focus = slots.iter().position(Option::is_none)?;
    Some(Rearrange {
        grid: Grid {
            heights,
            colr: shares(&grid.colr, grid.heights.len()),
            rowr,
        },
        slots,
        focus,
    })
}

/// Removes `pane`. A column that held only that pane goes away and the remaining columns
/// keep their relative widths; otherwise the rows under it move up and share the column.
/// `None` for the last pane. `focus` is where the keyboard goes when `pane` was active.
pub(crate) fn close_pane(grid: &Grid, pane: usize) -> Option<Rearrange> {
    let (column, row) = grid.column_of(pane)?;
    if grid.panes() <= 1 {
        return None;
    }
    let mut heights = grid.heights.clone();
    let mut colr = shares(&grid.colr, grid.heights.len());
    let mut rowr = rows_of(grid);
    if heights[column] == 1 {
        heights.remove(column);
        colr.remove(column);
        rowr.remove(column);
        colr = shares(&colr, heights.len());
    } else {
        heights[column] -= 1;
        rowr[column].remove(row);
        rowr[column] = shares(&rowr[column], heights[column]);
    }
    let slots: Vec<Option<usize>> = (0..grid.panes())
        .filter(|&old| old != pane)
        .map(Some)
        .collect();
    let focus = close_focus(&grid.heights, pane)?;
    Some(Rearrange {
        grid: Grid {
            heights,
            colr,
            rowr,
        },
        slots,
        focus,
    })
}

/// The pane that should take focus when `pane` closes, as a slot of the grid *before* the
/// close: the one below, else the one above, else the next column, else the previous
/// column at the same row.
pub(crate) fn close_focus(heights: &[usize], pane: usize) -> Option<usize> {
    let neighbour = close_neighbour(heights, pane)?;
    let kept: Vec<usize> = (0..heights.iter().sum())
        .filter(|&old| old != pane)
        .collect();
    kept.iter().position(|&old| old == neighbour)
}

/// Where `active` lands when only the slots marked in `kept` survive, in their old order:
/// its own new index when it survives, else the next surviving slot's, else the last one's.
/// A session snapshot skips panes and tabs without a path, so clamping the old index would
/// point at a different pane or tab whenever a skipped one sat before the active one.
/// `0` when nothing survives.
pub(crate) fn remapped_active(kept: &[bool], active: usize) -> usize {
    let mut new_index = 0;
    for (old, &keep) in kept.iter().enumerate() {
        if !keep {
            continue;
        }
        if old >= active {
            return new_index;
        }
        new_index += 1;
    }
    new_index.saturating_sub(1)
}

/// The layout of only the panes marked in `kept`, the rest removed as [`close_pane`] removes
/// them, so the surviving columns and rows keep their relative shares instead of collapsing
/// to even columns. All kept is the grid as it is; a `kept` that does not address the grid's
/// panes falls back to even columns of the kept count, as a saved tab without a layout does.
pub(crate) fn kept_layout(grid: &Grid, kept: &[bool]) -> Grid {
    let count = kept.iter().filter(|&&keep| keep).count();
    if count == 0 {
        return Grid::single();
    }
    if kept.len() != grid.panes() {
        return from_saved(count, legacy_ratio(grid).unwrap_or(0.5), &[], &[], &[]);
    }
    if count == grid.panes() {
        return grid.clone();
    }
    let mut layout = grid.clone();
    // Highest first, so each removal leaves the lower slots where they were.
    for pane in (0..kept.len()).rev() {
        if !kept[pane]
            && let Some(change) = close_pane(&layout, pane)
        {
            layout = change.grid;
        }
    }
    layout
}

/// Quarter-bands of a pane `width` by `height`. `x` and `y` are relative to its top-left.
/// Outside the pane is no target.
pub(crate) fn pane_zone(width: f32, height: f32, x: f32, y: f32) -> Option<Zone> {
    if !(width > 0. && height > 0.) || x < 0. || y < 0. || x >= width || y >= height {
        return None;
    }
    let (ex, ey) = (width / 4., height / 4.);
    let left = x < ex;
    let right = ex > 0. && x >= width - ex;
    let top = y < ey;
    let bottom = ey > 0. && y >= height - ey;
    let horizontal = if left {
        Some(Zone::Left)
    } else if right {
        Some(Zone::Right)
    } else {
        None
    };
    let vertical = if top {
        Some(Zone::Top)
    } else if bottom {
        Some(Zone::Bottom)
    } else {
        None
    };
    Some(match (horizontal, vertical) {
        (Some(horizontal), Some(vertical)) => {
            let along_x = if left { x } else { width - x } / width;
            let along_y = if top { y } else { height - y } / height;
            if along_x <= along_y {
                horizontal
            } else {
                vertical
            }
        }
        (Some(horizontal), None) => horizontal,
        (None, Some(vertical)) => vertical,
        (None, None) => Zone::Center,
    })
}

/// Swap on [`Zone::Center`]. An edge pulls `from` out and docks it on that side of `onto`.
/// `None` when the drop is the pane itself, would pass a cap, or would not change the grid.
pub(crate) fn move_drop(grid: &Grid, from: usize, onto: usize, zone: Zone) -> Option<MoveDrop> {
    if !sane(grid) || from >= grid.panes() || onto >= grid.panes() || from == onto {
        return None;
    }
    if zone == Zone::Center {
        let mut perm: Vec<usize> = (0..grid.panes()).collect();
        perm.swap(from, onto);
        return Some(MoveDrop {
            grid: grid.clone(),
            perm,
            focus: onto,
        });
    }
    let mut cols = columns_of(grid);
    let before = slot_ids(&cols);
    if !shift_edge(&mut cols, from, onto, zone) || slot_ids(&cols) == before {
        return None;
    }
    finish_move(cols, from)
}

/// Ctrl-drag onto `onto`. The dragged pane is not removed, so its own edge is an ordinary
/// split. The centre is refused. An edge past the cap is [`CopyDrop::Blocked`].
pub(crate) fn copy_drop(grid: &Grid, onto: usize, zone: Zone) -> CopyDrop {
    if !sane(grid) || onto >= grid.panes() {
        return CopyDrop::Refused;
    }
    if zone == Zone::Center {
        return CopyDrop::Refused;
    }
    let (column, row) = slot(&grid.heights, onto);
    let horizontal = matches!(zone, Zone::Left | Zone::Right);
    if grid.panes() >= MAX_PANES
        || (horizontal && grid.heights.len() >= MAX_PANES)
        || (!horizontal && grid.heights[column] >= MAX_PANES)
    {
        return CopyDrop::Blocked;
    }
    let slots = copy_slots(&grid.heights, onto, zone);
    let mut heights = grid.heights.clone();
    let mut colr = shares(&grid.colr, heights.len());
    let mut rowr = rows_of(grid);
    if horizontal {
        let half = colr[column] / 2.;
        colr[column] = half;
        let at = if zone == Zone::Right {
            column + 1
        } else {
            column
        };
        heights.insert(at, 1);
        colr.insert(at, half);
        rowr.insert(at, vec![1.]);
    } else {
        let half = rowr[column][row] / 2.;
        rowr[column][row] = half;
        let at = if zone == Zone::Bottom { row + 1 } else { row };
        rowr[column].insert(at, half);
        heights[column] += 1;
    }
    let focus = slots.iter().position(Option::is_none).unwrap_or(0);
    CopyDrop::Split(Rearrange {
        grid: Grid {
            heights,
            colr,
            rowr,
        },
        slots,
        focus,
    })
}

/// The first column's share when the layout is exactly two columns of one row, so a build
/// that only stores `ratio` can still open that tab. Anything else has no single ratio.
pub(crate) fn legacy_ratio(grid: &Grid) -> Option<f32> {
    (grid.heights == [1, 1]).then(|| shares(&grid.colr, 2)[0])
}

/// What a session writes. A single pane, and two columns of one row, write nothing but
/// `ratio` (an older file looks the same, and a file this version writes for that layout
/// does too). Every other layout writes `heights`, `colr` and `rowr`, and `ratio` stays
/// the first column's share or `0.5` when there is no single ratio.
pub(crate) fn saved_parts(grid: &Grid) -> (f32, Vec<usize>, Vec<f32>, Vec<Vec<f32>>) {
    let ratio = legacy_ratio(grid).unwrap_or(0.5);
    if grid.heights == [1] || grid.heights == [1, 1] {
        (ratio, Vec::new(), Vec::new(), Vec::new())
    } else {
        (
            ratio,
            grid.heights.clone(),
            grid.colr.clone(),
            grid.rowr.clone(),
        )
    }
}

/// A saved tab. Missing `heights` is an older file: one path is one pane, two paths are
/// columns split by `ratio`. A layout that does not match the path count falls back the
/// same way, capped at [`MAX_PANES`].
pub(crate) fn from_saved(
    panes: usize,
    ratio: f32,
    heights: &[usize],
    colr: &[f32],
    rowr: &[Vec<f32>],
) -> Grid {
    let panes = panes.clamp(1, MAX_PANES);
    let legacy = || {
        if panes <= 1 {
            Grid::single()
        } else if panes == 2 {
            Grid::columns(ratio)
        } else {
            Grid {
                heights: vec![1; panes],
                colr: even(panes),
                rowr: vec![vec![1.]; panes],
            }
        }
    };
    if heights.is_empty()
        || heights.iter().any(|&rows| !(1..=MAX_PANES).contains(&rows))
        || heights.len() > MAX_PANES
        || heights.iter().sum::<usize>() != panes
    {
        return legacy();
    }
    Grid {
        heights: heights.to_vec(),
        colr: shares(colr, heights.len()),
        rowr: heights
            .iter()
            .enumerate()
            .map(|(column, &rows)| shares(stored_rows(rowr, column), rows))
            .collect(),
    }
}

/// Makes the two columns that meet at `left` equal shares of the width they already have
/// together. The other columns stay.
pub(crate) fn equalize_columns(grid: &mut Grid, left: usize) {
    equalize_pair(&mut grid.colr, left);
}

/// Makes the two rows that meet under `upper` in `column` equal shares of the height they
/// already have together.
pub(crate) fn equalize_rows(grid: &mut Grid, column: usize, upper: usize) {
    if let Some(rows) = grid.rowr.get_mut(column) {
        equalize_pair(rows, upper);
    }
}

/// Sets how the pair at `left` shares its current sum. `share` is the left one's fraction
/// of that pair. Each side keeps at least `min_share` of the pair; when the pair cannot
/// hold both minimums the ratios stay.
pub(crate) fn set_pair_share(pair: &mut [f32], left: usize, share: f32, min_share: f32) {
    let Some(right) = pair.get(left + 1).copied() else {
        return;
    };
    if !(min_share.is_finite() && min_share >= 0. && min_share * 2. < 1.) {
        return;
    }
    let sum = pair[left] + right;
    if !(sum.is_finite() && sum > 0.) {
        return;
    }
    let share = finite_share(share).clamp(min_share, 1. - min_share);
    pair[left] = sum * share;
    pair[left + 1] = sum * (1. - share);
}

/// Where each pane is painted in a `width` by `height` area, in slot order. Gaps are the
/// caller's; this divides the area by the ratios alone.
pub(crate) fn cells(grid: &Grid, width: f32, height: f32) -> Vec<Cell> {
    let colr = shares(&grid.colr, grid.heights.len());
    let mut out = Vec::with_capacity(grid.panes());
    let mut x = 0.;
    for (column, &rows) in grid.heights.iter().enumerate() {
        let w = width * colr[column];
        let rowr = shares(stored_rows(&grid.rowr, column), rows);
        let mut y = 0.;
        for &share in &rowr {
            let h = height * share;
            out.push(Cell { x, y, w, h });
            y += h;
        }
        x += w;
    }
    out
}

/// The slot nearest `cur` that sits wholly to one side of it and overlaps it across that
/// axis. `dx` and `dy` are -1, 0, or 1, and one of them is 0.
pub(crate) fn neighbour(cells: &[Cell], cur: usize, dx: i32, dy: i32) -> Option<usize> {
    let cur_cell = cells.get(cur)?;
    let mid = |cell: &Cell| {
        if dx != 0 {
            cell.y + cell.h / 2.
        } else {
            cell.x + cell.w / 2.
        }
    };
    let cur_mid = mid(cur_cell);
    cells
        .iter()
        .enumerate()
        .filter(|(slot, _)| *slot != cur)
        .filter_map(|(slot, cell)| {
            let gap = match (dx, dy) {
                (-1, _) => cur_cell.x - (cell.x + cell.w),
                (1, _) => cell.x - (cur_cell.x + cur_cell.w),
                (_, -1) => cur_cell.y - (cell.y + cell.h),
                _ => cell.y - (cur_cell.y + cur_cell.h),
            };
            let overlap = if dx != 0 {
                cell.y < cur_cell.y + cur_cell.h && cur_cell.y < cell.y + cell.h
            } else {
                cell.x < cur_cell.x + cur_cell.w && cur_cell.x < cell.x + cell.w
            };
            (gap >= 0. && overlap).then_some((gap, (mid(cell) - cur_mid).abs(), slot))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)))
        .map(|(_, _, slot)| slot)
}

/// The rectangle to tint for a drop. Centre is the whole target. Top and bottom are the
/// half of that pane the new row takes. Left and right are half of the target column,
/// across the column's full height.
pub(crate) fn drop_preview(
    heights: &[usize],
    cells: &[Cell],
    onto: usize,
    zone: Zone,
) -> Option<Cell> {
    let target = *cells.get(onto)?;
    if zone == Zone::Center {
        return Some(target);
    }
    let (column, _) = slot(heights, onto);
    if zone == Zone::Top || zone == Zone::Bottom {
        let half = target.h / 2.;
        return Some(if zone == Zone::Top {
            Cell { h: half, ..target }
        } else {
            Cell {
                y: target.y + half,
                h: target.h - half,
                ..target
            }
        });
    }
    let mut span: Option<Cell> = None;
    let mut index = 0;
    for (c, &rows) in heights.iter().enumerate() {
        for _ in 0..rows {
            if c == column
                && let Some(cell) = cells.get(index)
            {
                span = Some(match span {
                    None => *cell,
                    Some(so_far) => {
                        let right = (so_far.x + so_far.w).max(cell.x + cell.w);
                        let bottom = (so_far.y + so_far.h).max(cell.y + cell.h);
                        Cell {
                            x: so_far.x.min(cell.x),
                            y: so_far.y.min(cell.y),
                            w: right - so_far.x.min(cell.x),
                            h: bottom - so_far.y.min(cell.y),
                        }
                    }
                });
            }
            index += 1;
        }
    }
    let span = span?;
    let half = span.w / 2.;
    Some(if zone == Zone::Left {
        Cell { w: half, ..span }
    } else {
        Cell {
            x: span.x + half,
            w: span.w - half,
            ..span
        }
    })
}

/// 2, 3 or 4 when a tab has that many panes. A tab of one pane has no count to draw.
pub(crate) fn pane_count(panes: usize) -> Option<u8> {
    u8::try_from(panes).ok().filter(|n| (2..=4).contains(n))
}

fn close_neighbour(heights: &[usize], pane: usize) -> Option<usize> {
    if !addressed(heights, pane) || heights.iter().sum::<usize>() <= 1 {
        return None;
    }
    let (column, row) = slot(heights, pane);
    let rows = heights[column];
    if row + 1 < rows {
        return Some(pane + 1);
    }
    if row > 0 {
        return Some(pane - 1);
    }
    if column + 1 < heights.len() {
        return Some(pane + 1);
    }
    if column == 0 {
        return None;
    }
    let previous = heights[column - 1];
    let start = heights[..column - 1].iter().sum::<usize>();
    Some(start + row.min(previous - 1))
}

fn addressed(heights: &[usize], pane: usize) -> bool {
    !heights.is_empty()
        && heights.iter().all(|&rows| rows > 0)
        && pane < heights.iter().sum::<usize>()
}

fn sane(grid: &Grid) -> bool {
    addressed(&grid.heights, 0) || grid.heights == [1]
}

struct Col {
    slots: Vec<usize>,
    rows: Vec<f32>,
    width: f32,
}

fn columns_of(grid: &Grid) -> Vec<Col> {
    let colr = shares(&grid.colr, grid.heights.len());
    let mut slot_i = 0;
    grid.heights
        .iter()
        .enumerate()
        .map(|(column, &rows)| {
            let ratios = shares(stored_rows(&grid.rowr, column), rows);
            let slots = (0..rows)
                .map(|_| {
                    let slot = slot_i;
                    slot_i += 1;
                    slot
                })
                .collect();
            Col {
                slots,
                rows: ratios,
                width: colr[column],
            }
        })
        .collect()
}

fn locate(cols: &[Col], slot_i: usize) -> Option<(usize, usize)> {
    cols.iter().enumerate().find_map(|(column, col)| {
        col.slots
            .iter()
            .position(|&slot| slot == slot_i)
            .map(|row| (column, row))
    })
}

fn slot_ids(cols: &[Col]) -> Vec<Vec<usize>> {
    cols.iter().map(|col| col.slots.clone()).collect()
}

fn renorm(values: &mut [f32]) {
    let fixed = shares(values, values.len());
    values.copy_from_slice(&fixed);
}

/// Pulls `from` out and docks it on `zone` of `onto`. False when that would pass a cap.
fn shift_edge(cols: &mut Vec<Col>, from: usize, onto: usize, zone: Zone) -> bool {
    let Some((source_col, source_row)) = locate(cols, from) else {
        return false;
    };
    let Some((mut target_col, mut target_row)) = locate(cols, onto) else {
        return false;
    };
    let row_ratio = cols[source_col].rows[source_row];
    let col_width = cols[source_col].width;
    cols[source_col].slots.remove(source_row);
    cols[source_col].rows.remove(source_row);
    let emptied = cols[source_col].slots.is_empty();
    if emptied {
        cols.remove(source_col);
        if source_col < target_col {
            target_col -= 1;
        }
    } else if source_col == target_col && source_row < target_row {
        target_row -= 1;
    }
    if cols.is_empty() || target_col >= cols.len() {
        return false;
    }
    match zone {
        // The dragged pane was a whole column. Move that column and keep its width.
        Zone::Left | Zone::Right if emptied => {
            if cols.len() >= MAX_PANES {
                return false;
            }
            let at = if zone == Zone::Right {
                target_col + 1
            } else {
                target_col
            };
            cols.insert(
                at,
                Col {
                    slots: vec![from],
                    rows: vec![1.],
                    width: col_width,
                },
            );
            true
        }
        // Taken from a taller column: the new column borrows half the target column.
        Zone::Left | Zone::Right => {
            renorm(&mut cols[source_col].rows);
            split_column(cols, target_col, zone == Zone::Right, from)
        }
        // Reorder inside one column. Each pane keeps the height it had.
        Zone::Top | Zone::Bottom if !emptied && source_col == target_col => {
            if cols[target_col].slots.len() >= MAX_PANES {
                return false;
            }
            let at = if zone == Zone::Bottom {
                target_row + 1
            } else {
                target_row
            };
            cols[target_col].slots.insert(at, from);
            cols[target_col].rows.insert(at, row_ratio);
            true
        }
        // A row in another column. The old column closes up; the target row is split in half.
        Zone::Top | Zone::Bottom => {
            if emptied {
                let mut widths: Vec<f32> = cols.iter().map(|col| col.width).collect();
                renorm(&mut widths);
                for (col, width) in cols.iter_mut().zip(widths) {
                    col.width = width;
                }
            } else {
                renorm(&mut cols[source_col].rows);
            }
            split_row(
                &mut cols[target_col],
                target_row,
                zone == Zone::Bottom,
                from,
            )
        }
        Zone::Center => false,
    }
}

fn split_column(cols: &mut Vec<Col>, target: usize, right: bool, slot_i: usize) -> bool {
    if cols.len() >= MAX_PANES || target >= cols.len() {
        return false;
    }
    let half = cols[target].width / 2.;
    cols[target].width = half;
    let at = if right { target + 1 } else { target };
    cols.insert(
        at,
        Col {
            slots: vec![slot_i],
            rows: vec![1.],
            width: half,
        },
    );
    true
}

fn split_row(col: &mut Col, target: usize, below: bool, slot_i: usize) -> bool {
    if col.slots.len() >= MAX_PANES || target >= col.slots.len() {
        return false;
    }
    let half = col.rows[target] / 2.;
    col.rows[target] = half;
    let at = if below { target + 1 } else { target };
    col.rows.insert(at, half);
    col.slots.insert(at, slot_i);
    true
}

fn finish_move(cols: Vec<Col>, from: usize) -> Option<MoveDrop> {
    let order: Vec<usize> = cols
        .iter()
        .flat_map(|col| col.slots.iter().copied())
        .collect();
    let n = order.len();
    if n == 0 || n > MAX_PANES {
        return None;
    }
    let mut seen = vec![false; n];
    for &old in &order {
        if old >= n || seen[old] {
            return None;
        }
        seen[old] = true;
    }
    let focus = order.iter().position(|&slot| slot == from)?;
    let heights: Vec<usize> = cols
        .iter()
        .map(|column| column.slots.len())
        .filter(|&rows| rows > 0)
        .collect();
    if heights.iter().sum::<usize>() != n || heights.len() > MAX_PANES {
        return None;
    }
    let widths = shares(
        &cols.iter().map(|column| column.width).collect::<Vec<_>>(),
        heights.len(),
    );
    let row_shares = cols
        .iter()
        .zip(&heights)
        .map(|(column, &rows)| shares(&column.rows, rows))
        .collect();
    Some(MoveDrop {
        grid: Grid {
            heights,
            colr: widths,
            rowr: row_shares,
        },
        perm: order,
        focus,
    })
}

fn copy_slots(heights: &[usize], onto: usize, zone: Zone) -> Vec<Option<usize>> {
    let (target_col, target_row) = slot(heights, onto);
    let mut slots = Vec::new();
    let mut old = 0;
    for (column, &rows) in heights.iter().enumerate() {
        if column == target_col && zone == Zone::Left {
            slots.push(None);
        }
        for row in 0..rows {
            if column == target_col && row == target_row && zone == Zone::Top {
                slots.push(None);
            }
            slots.push(Some(old));
            old += 1;
            if column == target_col && row == target_row && zone == Zone::Bottom {
                slots.push(None);
            }
        }
        if column == target_col && zone == Zone::Right {
            slots.push(None);
        }
    }
    slots
}

fn insert_after_column(heights: &[usize], after: usize) -> Vec<Option<usize>> {
    let mut slots = Vec::new();
    let mut old = 0;
    for (column, &rows) in heights.iter().enumerate() {
        for _ in 0..rows {
            slots.push(Some(old));
            old += 1;
        }
        if column == after {
            slots.push(None);
        }
    }
    slots
}

fn insert_after_row(heights: &[usize], column: usize, row: usize) -> Vec<Option<usize>> {
    let mut slots = Vec::new();
    let mut old = 0;
    for (c, &rows) in heights.iter().enumerate() {
        for r in 0..rows {
            slots.push(Some(old));
            old += 1;
            if c == column && r == row {
                slots.push(None);
            }
        }
    }
    slots
}

fn stored_rows(rows: &[Vec<f32>], column: usize) -> &[f32] {
    rows.get(column).map_or(&[], Vec::as_slice)
}

fn rows_of(grid: &Grid) -> Vec<Vec<f32>> {
    grid.heights
        .iter()
        .enumerate()
        .map(|(column, &rows)| shares(stored_rows(&grid.rowr, column), rows))
        .collect()
}

fn equalize_pair(pair: &mut [f32], left: usize) {
    let Some(right) = pair.get(left + 1).copied() else {
        return;
    };
    let sum = pair[left] + right;
    if sum.is_finite() && sum > 0. {
        pair[left] = sum / 2.;
        pair[left + 1] = sum / 2.;
    }
}

fn even(n: usize) -> Vec<f32> {
    let n = n.max(1);
    vec![1. / n as f32; n]
}

/// Positive finite ratios of length `n`, scaled to sum to 1. Anything else is an even split.
fn shares(values: &[f32], n: usize) -> Vec<f32> {
    let sum: f32 = values.iter().copied().sum();
    if values.len() != n
        || values
            .iter()
            .any(|value| !(*value > 0. && value.is_finite()))
        || !sum.is_finite()
    {
        return even(n);
    }
    values.iter().map(|value| value / sum).collect()
}

fn finite_share(value: f32) -> f32 {
    if value.is_finite() {
        value.clamp(0., 1.)
    } else {
        0.5
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn near(left: f32, right: f32) -> bool {
        (left - right).abs() < 1e-5
    }

    fn near_slice(left: &[f32], right: &[f32]) -> bool {
        left.len() == right.len() && left.iter().zip(right).all(|(a, b)| near(*a, *b))
    }

    fn grid(heights: &[usize], colr: &[f32], rowr: &[&[f32]]) -> Grid {
        Grid {
            heights: heights.to_vec(),
            colr: colr.to_vec(),
            rowr: rowr.iter().map(|rows| rows.to_vec()).collect(),
        }
    }

    fn sums_to_one(grid: &Grid) {
        assert!(near(grid.colr.iter().sum(), 1.), "{:?}", grid.colr);
        for rows in &grid.rowr {
            assert!(near(rows.iter().sum(), 1.), "{rows:?}");
        }
        assert_eq!(grid.rowr.len(), grid.heights.len());
        for (rows, &n) in grid.rowr.iter().zip(&grid.heights) {
            assert_eq!(rows.len(), n);
        }
    }

    #[test]
    fn slots_run_down_each_column() {
        // [2, 2] is 1 over 2 on the left, 3 over 4 on the right. Numbers here are 1-based.
        assert_eq!(slot(&[2, 2], 0), (0, 0));
        assert_eq!(slot(&[2, 2], 1), (0, 1));
        assert_eq!(slot(&[2, 2], 2), (1, 0));
        assert_eq!(slot(&[2, 2], 3), (1, 1));
        assert_eq!(slot(&[1, 1, 1, 1], 3), (3, 0));
        assert_eq!(slot(&[3], 2), (0, 2));
    }

    #[test]
    fn split_right_of_the_first_pane_inserts_a_column_and_focuses_it() {
        // heights [2, 1], split the first pane (number 1): [2, 1, 1], new pane is number 3.
        let start = grid(&[2, 1], &[0.6, 0.4], &[&[0.25, 0.75], &[1.]]);
        let change = split_right(&start, 0).expect("room for a column");
        assert_eq!(change.grid.heights, vec![2, 1, 1]);
        assert_eq!(change.focus, 2);
        assert_eq!(change.focus + 1, 3);
        assert_eq!(change.slots, vec![Some(0), Some(1), None, Some(2)]);
        assert!(near_slice(&change.grid.colr, &[0.3, 0.3, 0.4]));
        assert!(near_slice(&change.grid.rowr[0], &[0.25, 0.75]));
        assert!(near_slice(&change.grid.rowr[2], &[1.]));
        sums_to_one(&change.grid);
        // The other column's row ratio was not equalized away.
        assert!(near_slice(&start.rowr[0], &change.grid.rowr[0]));
    }

    #[test]
    fn split_below_inserts_a_row_under_that_pane_only() {
        let start = grid(&[2, 1], &[0.5, 0.5], &[&[0.4, 0.6], &[1.]]);
        let change = split_below(&start, 0).expect("room for a row");
        assert_eq!(change.grid.heights, vec![3, 1]);
        assert_eq!(change.focus, 1);
        assert_eq!(change.slots, vec![Some(0), None, Some(1), Some(2)]);
        assert!(near_slice(&change.grid.colr, &[0.5, 0.5]));
        assert!(near_slice(&change.grid.rowr[0], &[0.2, 0.2, 0.6]));
        assert!(near_slice(&change.grid.rowr[1], &[1.]));
        sums_to_one(&change.grid);
    }

    #[test]
    fn closing_a_column_removes_it_and_focuses_the_neighbour() {
        let start = grid(&[1, 2], &[0.3, 0.7], &[&[1.], &[0.4, 0.6]]);
        let change = close_pane(&start, 0).expect("not the last pane");
        assert_eq!(change.grid.heights, vec![2]);
        assert_eq!(change.slots, vec![Some(1), Some(2)]);
        // The closed pane was a column of one, so focus goes to the next column.
        assert_eq!(change.focus, 0);
        assert_eq!(close_focus(&[1, 2], 0), Some(0));
        assert!(near_slice(&change.grid.colr, &[1.]));
        assert!(near_slice(&change.grid.rowr[0], &[0.4, 0.6]));
        sums_to_one(&change.grid);
    }

    #[test]
    fn closing_inside_a_column_focuses_the_pane_below() {
        let start = Grid::from_saved_even(&[3]);
        assert_eq!(close_focus(&[3], 0), Some(0));
        let change = close_pane(&start, 0).unwrap();
        assert_eq!(change.grid.heights, vec![2]);
        assert_eq!(change.focus, 0);
        // The bottom pane: focus moves up.
        assert_eq!(close_focus(&[3], 2), Some(1));
    }

    #[test]
    fn the_last_pane_cannot_close() {
        assert!(close_pane(&Grid::single(), 0).is_none());
        assert!(close_focus(&[1], 0).is_none());
    }

    #[test]
    fn four_panes_refuse_another_copy_or_split() {
        let full = grid(&[2, 2], &[0.5, 0.5], &[&[0.5, 0.5], &[0.5, 0.5]]);
        assert!(split_right(&full, 0).is_none());
        assert!(split_below(&full, 0).is_none());
        assert!(matches!(
            copy_drop(&full, 3, Zone::Right),
            CopyDrop::Blocked
        ));
        assert!(matches!(
            copy_drop(&full, 0, Zone::Bottom),
            CopyDrop::Blocked
        ));
        assert!(matches!(
            copy_drop(&full, 1, Zone::Center),
            CopyDrop::Refused
        ));
    }

    #[test]
    fn zones_are_quarters_and_a_corner_picks_the_closer_edge() {
        assert_eq!(pane_zone(100., 100., 50., 50.), Some(Zone::Center));
        assert_eq!(pane_zone(100., 100., 10., 50.), Some(Zone::Left));
        assert_eq!(pane_zone(100., 100., 80., 50.), Some(Zone::Right));
        assert_eq!(pane_zone(100., 100., 50., 10.), Some(Zone::Top));
        assert_eq!(pane_zone(100., 100., 50., 90.), Some(Zone::Bottom));
        assert_eq!(pane_zone(100., 100., 10., 20.), Some(Zone::Left));
        assert_eq!(pane_zone(100., 100., 20., 10.), Some(Zone::Top));
        // A tie prefers left/right.
        assert_eq!(pane_zone(100., 100., 10., 10.), Some(Zone::Left));
        assert!(pane_zone(100., 100., -1., 10.).is_none());
        assert!(pane_zone(100., 100., 100., 10.).is_none());
        assert_eq!(pane_zone(400., 200., 50., 100.), Some(Zone::Left));
        assert_eq!(pane_zone(400., 200., 200., 20.), Some(Zone::Top));
        assert_eq!(pane_zone(400., 200., 200., 100.), Some(Zone::Center));
    }

    #[test]
    fn a_center_swap_keeps_the_ratios() {
        let start = grid(&[2, 2], &[0.25, 0.75], &[&[0.4, 0.6], &[0.3, 0.7]]);
        let dropped = move_drop(&start, 0, 3, Zone::Center).unwrap();
        assert_eq!(dropped.grid.heights, start.heights);
        assert_eq!(dropped.grid.colr, start.colr);
        assert_eq!(dropped.grid.rowr, start.rowr);
        assert_eq!(dropped.perm, vec![3, 1, 2, 0]);
        assert_eq!(dropped.focus, 3);
    }

    #[test]
    fn an_edge_move_removes_a_column_that_empties() {
        let start = grid(&[2, 1], &[0.5, 0.5], &[&[0.4, 0.6], &[1.]]);
        // The lone right pane docks under the top-left pane. Its column goes away.
        let dropped = move_drop(&start, 2, 0, Zone::Bottom).unwrap();
        assert_eq!(dropped.grid.heights, vec![3]);
        assert_eq!(dropped.perm.iter().filter(|slot| **slot == 2).count(), 1);
        assert!(dropped.grid.heights.len() < start.heights.len());
        assert_eq!(dropped.perm[dropped.focus], 2);
        sums_to_one(&dropped.grid);
        assert!(move_drop(&start, 1, 1, Zone::Left).is_none());
    }

    #[test]
    fn a_ratio_only_session_reads_as_two_columns() {
        let two = from_saved(2, 0.35, &[], &[], &[]);
        assert_eq!(two.heights, vec![1, 1]);
        assert!(near_slice(&two.colr, &[0.35, 0.65]));
        assert_eq!(
            legacy_ratio(&two).map(|ratio| (ratio * 1000.).round()),
            Some(350.)
        );
        let (ratio, heights, colr, rowr) = saved_parts(&two);
        assert_eq!((ratio * 1000.).round(), 350.);
        assert!(heights.is_empty() && colr.is_empty() && rowr.is_empty());
        assert_eq!(from_saved(1, 0.2, &[], &[], &[]).heights, vec![1]);
    }

    #[test]
    fn a_four_pane_layout_round_trips() {
        let saved = grid(&[2, 2], &[0.4, 0.6], &[&[0.3, 0.7], &[0.8, 0.2]]);
        let back = from_saved(4, 0.5, &saved.heights, &saved.colr, &saved.rowr);
        assert_eq!(back.heights, saved.heights);
        assert!(near_slice(&back.colr, &saved.colr));
        assert!(near_slice(&back.rowr[0], &saved.rowr[0]));
        assert!(near_slice(&back.rowr[1], &saved.rowr[1]));
        assert_eq!(back.panes(), 4);
        // A layout that does not match the path count is not trusted.
        assert_eq!(from_saved(2, 0.5, &[2, 2], &[], &[]).heights, vec![1, 1]);
    }

    #[test]
    fn equalize_touches_only_the_two_neighbours() {
        let mut layout = grid(&[1, 1, 1], &[0.2, 0.5, 0.3], &[&[1.], &[1.], &[1.]]);
        equalize_columns(&mut layout, 0);
        assert!(near_slice(&layout.colr, &[0.35, 0.35, 0.3]));
        let mut stacked = grid(&[3], &[1.], &[&[0.2, 0.5, 0.3]]);
        equalize_rows(&mut stacked, 0, 1);
        assert!(near_slice(&stacked.rowr[0], &[0.2, 0.4, 0.4]));
    }

    #[test]
    fn dragging_a_pair_keeps_the_minimum_and_the_other_ratios() {
        let mut widths = vec![0.2, 0.5, 0.3];
        set_pair_share(&mut widths, 1, 0.25, 0.1);
        assert!(near_slice(&widths, &[0.2, 0.2, 0.6]));
        // Both minimums do not fit in the pair: leave it.
        let mut tight = vec![0.5, 0.5];
        set_pair_share(&mut tight, 0, 0.1, 0.6);
        assert!(near_slice(&tight, &[0.5, 0.5]));
    }

    #[test]
    fn pane_counts_start_at_two_panes() {
        assert_eq!(pane_count(1), None);
        assert_eq!(pane_count(2), Some(2));
        assert_eq!(pane_count(3), Some(3));
        assert_eq!(pane_count(4), Some(4));
        assert_eq!(pane_count(5), None);
    }

    /// A snapshot that skips a pathless pane or tab before the active one must move the
    /// active index with it, not clamp it onto the next one.
    #[test]
    fn remapped_active_follows_the_surviving_slots() {
        // [pathless, A, B] with A active restores A, now first.
        assert_eq!(remapped_active(&[false, true, true], 1), 0);
        assert_eq!(remapped_active(&[false, true, true], 2), 1);
        // The active one itself is skipped: the next survivor, else the last.
        assert_eq!(remapped_active(&[true, false, true], 1), 1);
        assert_eq!(remapped_active(&[true, true, false], 2), 1);
        assert_eq!(remapped_active(&[false, false, true], 0), 0);
        // Nothing skipped is the identity; nothing kept is 0.
        assert_eq!(remapped_active(&[true, true, true], 2), 2);
        assert_eq!(remapped_active(&[false, false], 1), 0);
        assert_eq!(remapped_active(&[], 0), 0);
    }

    /// Removing the pathless panes of a 2x2 keeps the surviving arrangement and shares
    /// instead of rebuilding even columns.
    #[test]
    fn kept_layout_removes_slots_and_keeps_the_shares() {
        // 1 | 3, 2 | 4; pane 2 (index 1) has no path.
        let start = grid(&[2, 2], &[0.6, 0.4], &[&[0.25, 0.75], &[0.3, 0.7]]);
        let layout = kept_layout(&start, &[true, false, true, true]);
        assert_eq!(layout.heights, vec![1, 2]);
        assert!(near_slice(&layout.colr, &[0.6, 0.4]), "{:?}", layout.colr);
        assert!(near_slice(&layout.rowr[1], &[0.3, 0.7]));
        sums_to_one(&layout);
        // A whole column without paths goes, and the rest keep their relative widths.
        let layout = kept_layout(&start, &[false, false, true, true]);
        assert_eq!(layout.heights, vec![2]);
        assert!(near_slice(&layout.rowr[0], &[0.3, 0.7]));
        // All kept is the grid itself; a mismatched `kept` falls back to even columns.
        assert_eq!(kept_layout(&start, &[true; 4]), start);
        assert_eq!(kept_layout(&start, &[true, true]).heights, vec![1, 1]);
        assert_eq!(kept_layout(&start, &[false; 4]), Grid::single());
    }

    impl Grid {
        fn from_saved_even(heights: &[usize]) -> Self {
            from_saved(heights.iter().sum(), 0.5, heights, &[], &[])
        }
    }
}
