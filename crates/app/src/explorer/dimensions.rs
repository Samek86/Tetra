//! The Details columns that show a value read from each file: Dimensions (a picture's or video's
//! width and height, "4000 × 3000"), Length (a video's or audio file's length, "3:07") and
//! Bitrate ("320 kbps"), as File Explorer's columns show them. Off by default.
//!
//! The columns share one store and one reader because a video has a size, a length and a bitrate
//! in the same details: a file is read once however many of the columns are showing it. A
//! picture's size comes from its header, read on a background thread with the photo wall's reader
//! and cache ([`arke_core::photo_meta::load`]); a video's size, length and bitrate, and an audio
//! file's length and bitrate, from the system's media details the preview shows too
//! (`explorer/preview/load.rs`) and its cache. Nothing is decoded, and a file read once is not
//! read again until it changes. Only the rows on screen (and a few below them) are asked for, as
//! thumbnails are, and only while a column is shown; Details without them never reads a file.
//! Files that can't be read, or have no such value, show an empty cell. An online-only cloud
//! file is never asked (reading it would download it), nor is anything on a server or a phone.
//!
//! Sorting by one of the columns needs every file's value, so while the list is sorted by it the
//! whole folder is read (the rows on screen first), and the list is reordered once, when the
//! last file is known, so rows don't jump under the pointer as values come in. Until then the
//! folder is in name order. Pictures count by pixels (width times height); a file with no length
//! or bitrate comes last in that sort, whichever way it runs.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::SystemTime;

use arke_core::filetype::{FileKind, can_read_media_length, can_read_photo_header, file_kind};
use arke_core::{Entry, FromFile, Fs, Gen, SortColumn};
use gpui::{Context, SharedString};

use super::{AppEvent, Explorer, ViewMode, spawn_thread};
use crate::prefs::Col;
use crate::shell::Shell;

/// Rows below the ones on screen that are read too, so a slow scroll finds them filled in.
const READ_AHEAD_ROWS: usize = 12;
/// Rows read before the list has been measured (no height yet).
const FIRST_SCREEN_ROWS: usize = 60;
/// Files read between two answers to the window.
const BATCH: usize = 32;

/// What is read from one file; the default is "nothing" (an empty cell, last in a Length or
/// Bitrate sort).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Seen {
    /// Width and height of a picture or video (0 when it has none).
    size: (u32, u32),
    /// Length of a video or audio file in milliseconds (0 when it has none).
    millis: u64,
    /// Bits per second of a video or audio file (0 when it has none).
    bitrate: u32,
}

/// One file read: the item's name, the file as listed, and what was read.
pub(crate) type Found = (Arc<str>, Option<SystemTime>, u64, Seen);

/// Which columns want values: the files to read are those one of them has something to show for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Wants {
    dimensions: bool,
    length: bool,
    bitrate: bool,
}

impl Wants {
    const fn any(self) -> bool {
        self.dimensions || self.length || self.bitrate
    }

    /// Whether `entry` is a file one of the wanted columns has something to read from.
    fn reads(self, entry: &Entry) -> bool {
        // A song has no size, so Dimensions alone doesn't ask for it.
        (self.dimensions && (can_read_photo_header(entry) || is_readable_video(entry)))
            || ((self.length || self.bitrate) && can_read_media_length(entry))
    }
}

fn is_readable_video(entry: &Entry) -> bool {
    can_read_media_length(entry) && file_kind(entry) == FileKind::Video
}

/// A value as read, with the file as it was listed then.
#[derive(Clone, Copy, Debug)]
struct Known {
    seen: Seen,
    modified: Option<SystemTime>,
    bytes: u64,
}

impl Known {
    /// Still the file `entry` lists.
    fn fits(&self, entry: &Entry) -> bool {
        self.modified == entry.modified && self.bytes == entry.size
    }
}

/// What the Dimensions, Length and Bitrate columns know of the current folder's files.
#[derive(Default)]
pub(super) struct Dimensions {
    dir: Option<PathBuf>,
    /// Tells this folder's reads from an earlier folder's.
    token: u64,
    /// Set to stop the reads running now.
    cancel: Arc<AtomicBool>,
    known: HashMap<Arc<str>, Known>,
    /// Asked for, not answered yet; whether a sort is waiting for it.
    pending: HashMap<Arc<str>, bool>,
    /// How many of `pending` a sort waits for.
    sort_pending: usize,
    /// Goes up whenever something was learned.
    revision: u64,
    /// The listing (generation, version) the whole folder was last looked through for a sort, and
    /// for which columns: every file in it they need is known or asked for, so it needn't be
    /// looked through again.
    scanned: Option<(Gen, u64)>,
    scanned_for: Wants,
    /// The listing whose every file a sort needs is known, which a sort by the columns waits for.
    settled: Option<(Gen, u64)>,
    /// Files asked for since the start (tests check that hidden columns ask for none).
    reads: usize,
}

impl Dimensions {
    /// Another folder: forget everything and stop reading.
    fn reset(&mut self, dir: PathBuf) {
        self.cancel.store(true, Ordering::Relaxed);
        self.cancel = Arc::default();
        self.dir = Some(dir);
        self.token += 1;
        self.known.clear();
        self.pending.clear();
        self.sort_pending = 0;
        self.scanned = None;
        self.settled = None;
        self.revision += 1;
    }

    /// Nothing wants the values now (columns hidden, sort changed): stop reading what was asked
    /// for. What is known stays.
    fn stop(&mut self) {
        if !self.pending.is_empty() {
            self.cancel.store(true, Ordering::Relaxed);
            self.pending.clear();
            self.sort_pending = 0;
        }
        self.scanned = None;
        self.settled = None;
    }

    /// The flag the next reads watch: fresh once the last one was used to stop them.
    fn live_cancel(&mut self) -> Arc<AtomicBool> {
        if self.cancel.load(Ordering::Relaxed) {
            self.cancel = Arc::default();
        }
        Arc::clone(&self.cancel)
    }

    /// What was read of `entry`, if it is still the file that was read.
    fn of(&self, entry: &Entry) -> Option<Seen> {
        self.known
            .get(&entry.name)
            .filter(|k| k.fits(entry))
            .map(|k| k.seen)
    }

    /// Every value known, by name, for a sort by the columns.
    pub(super) fn known_values(&self) -> HashMap<Arc<str>, FromFile> {
        self.known
            .iter()
            .map(|(name, k)| {
                (
                    Arc::clone(name),
                    FromFile {
                        pixels: u64::from(k.seen.size.0) * u64::from(k.seen.size.1),
                        millis: k.seen.millis,
                        bits: u64::from(k.seen.bitrate),
                    },
                )
            })
            .collect()
    }

    /// The values' version a sort by the columns can use for the listing (`generation`,
    /// `version`): `None` while some file is still to be read.
    pub(super) fn sort_revision(&self, generation: Gen, version: u64) -> Option<u64> {
        (self.settled == Some((generation, version))).then_some(self.revision)
    }

    /// The list was put in order by the values: the same files, in a new version of the listing,
    /// are still all known.
    pub(super) fn ordered(&mut self, generation: Gen, version: u64) {
        if self.settled.is_some() {
            self.settled = Some((generation, version));
            self.scanned = Some((generation, version));
        }
    }

    /// Asks for `entry` in `batch` if `wants` have something to read from it and it is not known
    /// or asked for; `for_sort`: a sort waits for it. What a file gives is all of its values, so a
    /// known file is known for every column.
    fn ask(&mut self, batch: &mut Vec<Entry>, entry: &Entry, wants: Wants, for_sort: bool) {
        if !wants.reads(entry) {
            return;
        }
        if let Some(waited) = self.pending.get_mut(&entry.name) {
            // Asked for the rows on screen, now a sort needs it too.
            if for_sort && !*waited {
                *waited = true;
                self.sort_pending += 1;
            }
        } else if self.of(entry).is_none() {
            self.pending.insert(Arc::clone(&entry.name), for_sort);
            self.sort_pending += usize::from(for_sort);
            batch.push(entry.clone());
        }
    }
}

/// "4000 × 3000".
fn dimensions_text((width, height): (u32, u32)) -> SharedString {
    format!("{width} \u{d7} {height}").into()
}

impl Explorer {
    /// The Dimensions column's text for `entry`: its width and height once read; empty for
    /// anything else.
    pub(super) fn dimensions_text(&self, entry: &Entry) -> SharedString {
        self.dimensions
            .of(entry)
            .map(|seen| seen.size)
            .filter(|&(w, h)| w > 0 && h > 0)
            .map_or_else(|| SharedString::from(""), dimensions_text)
    }

    /// The Length column's text for `entry`: how long it plays once read; empty for anything
    /// else.
    pub(super) fn length_text(&self, entry: &Entry) -> SharedString {
        self.dimensions
            .of(entry)
            .map(|seen| seen.millis)
            .filter(|&ms| ms > 0)
            .map_or_else(
                || SharedString::from(""),
                |ms| arke_core::media_info::format_duration(ms).into(),
            )
    }

    /// The Bitrate column's text for `entry`, as the preview's details write it; empty for
    /// anything else.
    pub(super) fn bitrate_text(&self, entry: &Entry) -> SharedString {
        self.dimensions
            .of(entry)
            .map(|seen| seen.bitrate)
            .filter(|&rate| rate > 0)
            .map_or_else(
                || SharedString::from(""),
                |rate| arke_core::media_info::format_bitrate(rate).into(),
            )
    }

    /// Before each render: while Dimensions, Length or Bitrate is shown (Details) or the list is
    /// sorted by one of them, read the files on screen, or the whole folder for the sort, on a
    /// background thread.
    pub(super) fn sync_dimensions(&mut self, cx: &mut Context<Self>) {
        let details = self.view_mode == ViewMode::Details;
        let shown = Wants {
            dimensions: details && self.col_shown(Col::Dimensions),
            length: details && self.col_shown(Col::Length),
            bitrate: details && self.col_shown(Col::Bitrate),
        };
        let sorted = Wants {
            dimensions: self.sort.uses(SortColumn::Dimensions),
            length: self.sort.uses(SortColumn::Length),
            bitrate: self.sort.uses(SortColumn::Bitrate),
        };
        if self.search.mode || !(shown.any() || sorted.any()) {
            self.dimensions.stop();
            return;
        }
        let Some(model) = &self.model else { return };
        let (dir, listing) = (model.path.clone(), (model.generation, model.version));
        let all = Arc::clone(&model.entries);
        if self.dimensions.dir.as_deref() != Some(dir.as_path()) {
            self.dimensions.reset(dir.clone());
        }
        // Network and remote folders are left alone, as their thumbnails are: it would read every
        // file from the server.
        if !self.media_ok(&dir, cx) {
            self.dimensions.stop();
            return;
        }
        let mut batch: Vec<Entry> = Vec::new();
        // The rows on screen first (and a little below them).
        if shown.any()
            && let Some(view) = self.view()
        {
            let rows = self.rows_on_screen(&self.scroll);
            let rows = if rows.is_empty() {
                0..FIRST_SCREEN_ROWS
            } else {
                rows.start..rows.end + READ_AHEAD_ROWS
            };
            let items: Vec<usize> = rows.filter_map(|row| self.item_at_row(row)).collect();
            for entry in items.into_iter().filter_map(|ix| view.get(ix)) {
                self.dimensions.ask(&mut batch, entry, shown, false);
            }
        }
        let mut now_settled = None;
        if sorted.any() {
            if self.dimensions.scanned != Some(listing) || self.dimensions.scanned_for != sorted {
                for entry in all.iter() {
                    self.dimensions.ask(&mut batch, entry, sorted, true);
                }
                // Looked through: every file the sort needs is known or asked for now.
                self.dimensions.scanned = Some(listing);
                self.dimensions.scanned_for = sorted;
            }
            if self.dimensions.sort_pending == 0 {
                now_settled = Some(listing);
            }
        }
        let was_settled = self.dimensions.settled;
        self.dimensions.settled = now_settled;
        if !batch.is_empty() {
            self.dimensions.reads += batch.len();
            let cancel = self.dimensions.live_cancel();
            let token = self.dimensions.token;
            let fs = Arc::clone(&self.services.fs);
            let shell = Arc::clone(&self.services.shell);
            let tx = self.events_tx.clone();
            spawn_thread("media-reads", move || {
                read_all(
                    &batch,
                    &dir,
                    fs.as_ref(),
                    shell.as_ref(),
                    &cancel,
                    |found| tx.send(AppEvent::Dimensions { token, found }).is_ok(),
                );
            });
        }
        if was_settled != now_settled && sorted.any() {
            // Every value is known (or the listing changed): order the list by them.
            self.ensure_sorted(cx);
        }
    }

    /// Values a reader found.
    pub(super) fn dimensions_arrived(
        &mut self,
        token: u64,
        found: Vec<Found>,
        cx: &mut Context<Self>,
    ) {
        if self.dimensions.token != token {
            return;
        }
        for (name, modified, bytes, seen) in found {
            if self.dimensions.pending.remove(&name) == Some(true) {
                self.dimensions.sort_pending = self.dimensions.sort_pending.saturating_sub(1);
            }
            self.dimensions.known.insert(
                name,
                Known {
                    seen,
                    modified,
                    bytes,
                },
            );
        }
        self.dimensions.revision += 1;
        // The next frame fills the cells in, and settles a sort that was waiting for the last one.
        cx.notify();
    }

    /// Tests: files asked for since the folder was opened.
    #[cfg(test)]
    pub(crate) fn dimension_reads_for_test(&self) -> usize {
        self.dimensions.reads
    }
}

/// What the file at `path`, listed as `entry`, gives: a picture's size from its header, a video's
/// or audio file's details from the system. Background thread.
fn read_one(fs: &dyn Fs, shell: &dyn Shell, path: &Path, entry: &Entry) -> Seen {
    if can_read_photo_header(entry) {
        let cache = crate::media::thumb_cache();
        let meta = arke_core::photo_meta::load(cache, fs, path, entry.modified, entry.size);
        return Seen {
            size: (meta.width, meta.height),
            millis: 0,
            bitrate: 0,
        };
    }
    super::preview::media_details_of(shell, path, entry).map_or_default(|details| Seen {
        // A song with a cover picture can come with that picture's size.
        size: details
            .resolution()
            .filter(|_| is_readable_video(entry))
            .unwrap_or_default(),
        millis: details.duration_ms.unwrap_or_default(),
        bitrate: details.bitrate.unwrap_or_default(),
    })
}

/// Reads `items` of `dir` in order, until done or `cancel`; `send` gets each batch and says
/// whether anyone still listens. Background thread.
fn read_all(
    items: &[Entry],
    dir: &Path,
    fs: &dyn Fs,
    shell: &dyn Shell,
    cancel: &AtomicBool,
    mut send: impl FnMut(Vec<Found>) -> bool,
) {
    for chunk in items.chunks(BATCH) {
        let mut found: Vec<Found> = Vec::with_capacity(chunk.len());
        for entry in chunk {
            if cancel.load(Ordering::Relaxed) {
                return;
            }
            found.push((
                Arc::clone(&entry.name),
                entry.modified,
                entry.size,
                read_one(fs, shell, &dir.join(&*entry.name), entry),
            ));
        }
        if !send(found) {
            return;
        }
    }
}
