//! Checkpoints: the latest journal positions and the changes since the build, saved now and
//! then (and when quitting) so a restart resumes instead of rebuilding.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::time::Instant;

use super::{CHECKPOINT_MAGIC, CHECKPOINT_MAGIC_V2, CHECKPOINT_MAGIC_V3, CHECKPOINTS, Shared};
use crate::index::Overlay;
use crate::journal::Cursor;

/// What a parsed checkpoint carries: journal positions, overlay, root paths, gap marker.
type ParsedCheckpoint = (Vec<Option<Cursor>>, Overlay, Vec<String>, bool);

/// A little-endian `u32` from the front of `r`, which then starts after it.
fn take_u32(r: &mut &[u8]) -> Option<usize> {
    let (head, rest) = r.split_at_checked(4)?;
    *r = rest;
    Some(u32::from_le_bytes(head.try_into().ok()?) as usize)
}

impl Shared {
    /// The journal positions a checkpoint should carry, whether a gap needs recording, and
    /// whether the checkpoint on disk already has one; `None` when no checkpoint is due to
    /// be written at all. With a gap, the positions stay at the last checkpoint's
    /// (pre-gap) ones.
    fn checkpoint_cursors(&self, watched: bool) -> Option<(Vec<Option<Cursor>>, bool, bool)> {
        let gap = self.gap.lock().needed;
        let checkpoint_gap = self.checkpoint_gap.load(Ordering::Acquire);
        // Take positions before checking the queue: anything arriving later has a newer position
        // and is replayed on restart, never lost.
        let latest = self.latest.lock().clone();
        if !watched && !gap && !checkpoint_gap && latest.iter().all(Option::is_none) {
            return None;
        }
        // With a gap the checkpoint is a marker for a rebuild at startup, so it is written even
        // while a rebuild runs (quitting mid-rebuild must not lose it); otherwise a rebuild's
        // own checkpoint follows its index.
        if !gap && self.building.load(Ordering::Acquire) {
            return None;
        }
        let quiet = self.pending.lock().is_empty() && !self.draining.load(Ordering::Acquire);
        // Changes still waiting (or being stat'ed) may be before `latest`: save the positions
        // whose changes are all in the overlay instead; the rest are replayed after a restart.
        // What the watcher saw of the roots without the journal is in the next checkpoint.
        let cursors = if gap {
            // Never let the checkpoint pass the gap: keep the position from before it (the
            // last one written; none falls back to the build-time position on load).
            let mut cursors = self.checkpointed.lock().clone();
            if cursors.len() != self.opts.roots.len() {
                cursors = vec![None; self.opts.roots.len()];
            }
            cursors
        } else if quiet {
            latest
        } else {
            self.applied.lock().1.clone()
        };
        Some((cursors, gap, checkpoint_gap))
    }

    /// Saves a checkpoint: the latest journal position per root plus changes recorded since the
    /// build. After a reboot the journal has usually overwritten the build-time position; with this
    /// we resume from the latest one instead of rebuilding. Roots without the journal are watched,
    /// and what the watcher saw can't be seen again after a restart: saved here too, it is found
    /// after one (until then a fresh saved index was loaded without it). Skipped while a rebuild
    /// runs, unless a gap must be recorded for the next start. While changes are waiting to be
    /// stat'ed it saves the positions up to which they are in the overlay (`Shared::applied`):
    /// waiting for an empty queue instead, which a busy system drive hardly ever has, left the
    /// checkpoint where it was, and every start replayed from the same old position (#1389).
    /// With a gap the positions stay at the last checkpoint's (pre-gap) ones, and the gap flag
    /// tells the next start to rebuild rather than trust the overlay. `now`: whenever anything
    /// changed since the last one, not when [`CHECKPOINTS`] says (quitting).
    pub(super) fn save_checkpoint(&self, now: bool) {
        let Some(cache) = &self.opts.cache else {
            return;
        };
        // One at a time: the periodic one and the one at quit write the same files.
        let _saving = self.saving.lock();
        let watched = !self.opts.passive && self.has_unjournaled();
        let roots = self.opts.roots.len();
        let Some((cursors, gap, checkpoint_gap)) = self.checkpoint_cursors(watched) else {
            return;
        };
        let moved = cursors != *self.checkpointed.lock();
        let gap_changed = gap != checkpoint_gap;
        let last = *self.last_checkpoint.lock();
        let changes = self
            .overlay
            .lock()
            .seq()
            .saturating_sub(last.map_or(0, |(_, seq)| seq));
        let due = if now {
            gap_changed || changes > 0 || moved
        } else {
            gap_changed || CHECKPOINTS.due(changes, moved, last.map(|(at, _)| at.elapsed()))
        };
        if !due {
            return;
        }
        // A rebuild that started since the check above: its index replaces this one, so a
        // checkpoint for this one would only be ignored. A gap is still recorded (above).
        if !gap && self.building.load(Ordering::Acquire) {
            return;
        }
        let Some(index) = self.index.read().clone() else {
            return;
        };
        let mut bytes = Vec::new();
        bytes.extend_from_slice(CHECKPOINT_MAGIC);
        bytes.extend_from_slice(&crate::index::unix_secs(index.built_at()).to_le_bytes());
        // Which index this belongs to, beyond its build second: two builds in the same second
        // must not take each other's checkpoint (its cursor would skip changes).
        bytes.extend_from_slice(&(index.len() as u64).to_le_bytes());
        bytes.extend_from_slice(&(index.name_bytes() as u64).to_le_bytes());
        // One per root, `None` for one without the journal (and for every one before it follows).
        bytes.extend_from_slice(&(roots as u32).to_le_bytes());
        for cursor in (0..roots).map(|i| cursors.get(i).copied().flatten()) {
            match cursor {
                Some(c) => {
                    bytes.push(1);
                    bytes.extend_from_slice(&c.journal.to_le_bytes());
                    bytes.extend_from_slice(&c.usn.to_le_bytes());
                }
                None => bytes.extend_from_slice(&[0; 17]),
            }
        }
        let seq = {
            let overlay = self.overlay.lock();
            if overlay.write_to(&mut bytes).is_err() {
                return;
            }
            overlay.seq()
        };
        // The skipped folders changed since the index counted them: the journal isn't replayed
        // from before this position again.
        {
            let skipped = self.skipped.lock();
            bytes.extend_from_slice(&(skipped.changed.len() as u32).to_le_bytes());
            for key in skipped.changed.keys() {
                bytes.extend_from_slice(&(key.len() as u32).to_le_bytes());
                bytes.extend_from_slice(key.as_bytes());
            }
        }
        // A gap means the changes above may be incomplete: startup must rebuild rather than
        // trust this checkpoint (its cursors are the pre-gap ones).
        bytes.push(u8::from(gap));
        // A checksum ends the file: a torn write that keeps the magic and the length (a zeroed
        // tail reads as an empty overlay under a fresh cursor) is refused, not resumed from.
        let crc = crc32fast::hash(&bytes);
        bytes.extend_from_slice(&crc.to_le_bytes());
        let path = checkpoint_path(cache);
        // Flushed to disk before the rename, unlike the index itself: a checkpoint is small,
        // and it is the only copy of the journal position it carries.
        let tmp = path.with_extension("checkpoint.tmp");
        let written = (|| -> std::io::Result<()> {
            let mut file = std::fs::File::create(&tmp)?;
            file.write_all(&bytes)?;
            file.sync_all()?;
            drop(file);
            std::fs::rename(&tmp, &path)
        })();
        match written {
            Ok(()) => {
                *self.checkpointed.lock() = cursors;
                self.checkpoint_gap.store(gap, Ordering::Release);
                *self.last_checkpoint.lock() = Some((Instant::now(), seq));
                self.checkpoint_writes.fetch_add(1, Ordering::Relaxed);
                self.checkpoint_bytes
                    .fetch_add(bytes.len() as u64, Ordering::Relaxed);
            }
            Err(err) => log::warn!("failed to save index checkpoint {}: {err}", path.display()),
        }
    }

    /// Loads the checkpoint (after the saved index): if it belongs to the same index, puts its
    /// changes back in the overlay and records the latest positions for `choose_sources`.
    #[expect(
        clippy::too_many_lines,
        reason = "one load, checked in order; splitting it would scatter the validation"
    )]
    pub(super) fn load_checkpoint(&self) {
        // Bounded read: a checkpoint is a few MB of recorded changes; a far larger file is
        // damage (or another file entirely) and is ignored without loading it whole.
        const MAX_CHECKPOINT: u64 = 256 * 1024 * 1024;
        let Some(cache) = &self.opts.cache else {
            return;
        };
        let mut bytes = Vec::new();
        let read = std::fs::File::open(checkpoint_path(cache))
            .and_then(|file| file.take(MAX_CHECKPOINT + 1).read_to_end(&mut bytes));
        if read.is_err() || bytes.len() as u64 > MAX_CHECKPOINT {
            return;
        }
        let Some(index) = self.index.read().clone() else {
            return;
        };
        let parsed = (|| -> Option<ParsedCheckpoint> {
            let magic = bytes.get(..8)?;
            let (version, mut r) = if magic == &CHECKPOINT_MAGIC[..] {
                // The checksum footer is verified before anything in the file is trusted.
                let (body, footer) = bytes.split_last_chunk::<4>()?;
                if crc32fast::hash(body) != u32::from_le_bytes(*footer) {
                    return None;
                }
                (4, body.get(8..)?)
            } else if magic == &CHECKPOINT_MAGIC_V3[..] {
                (3, &bytes[8..])
            } else if magic == &CHECKPOINT_MAGIC_V2[..] {
                (2, &bytes[8..])
            } else {
                return None;
            };
            let mut take = |n: usize| -> Option<&[u8]> {
                let (head, rest) = r.split_at_checked(n)?;
                r = rest;
                Some(head)
            };
            let built = u64::from_le_bytes(take(8)?.try_into().ok()?);
            if built != crate::index::unix_secs(index.built_at()) {
                return None;
            }
            if version >= 4 {
                let len = u64::from_le_bytes(take(8)?.try_into().ok()?);
                let names = u64::from_le_bytes(take(8)?.try_into().ok()?);
                if len != index.len() as u64 || names != index.name_bytes() as u64 {
                    return None;
                }
            }
            let count = u32::from_le_bytes(take(4)?.try_into().ok()?) as usize;
            if count != self.opts.roots.len() {
                return None;
            }
            let mut cursors = Vec::with_capacity(count);
            for _ in 0..count {
                let c = take(17)?;
                cursors.push((c[0] == 1).then(|| Cursor {
                    journal: u64::from_le_bytes(c[1..9].try_into().unwrap_or_default()),
                    usn: i64::from_le_bytes(c[9..17].try_into().unwrap_or_default()),
                }));
            }
            let overlay = Overlay::read_from(&mut r).ok()?;
            let changed = take_u32(&mut r)?;
            let mut skipped = Vec::new();
            for _ in 0..changed {
                let len = take_u32(&mut r)?;
                let (key, rest) = r.split_at_checked(len)?;
                skipped.push(String::from_utf8(key.to_vec()).ok()?);
                r = rest;
            }
            // Not `take`: the closure borrows `r`, which the overlay read above needs.
            // Nothing may follow the gap flag (or, in version 2, the skipped folders): bytes
            // past the end are a torn or foreign file, not a longer checkpoint.
            let exact = if version >= 3 {
                r.len() == 1
            } else {
                r.is_empty()
            };
            if !exact {
                return None;
            }
            let gap = version >= 3 && r.first().is_some_and(|b| *b != 0);
            Some((cursors, overlay, skipped, gap))
        })();
        match parsed {
            Some((cursors, overlay, skipped, gap)) => {
                // How many roots have a position tells a report whether the journal was followed
                // when it was written (none: the roots were watched).
                log::info!(
                    "resuming index from checkpoint ({} changes, journal positions for {} of {} \
                     roots{})",
                    overlay.len(),
                    cursors.iter().flatten().count(),
                    cursors.len(),
                    if gap { ", rebuild needed" } else { "" }
                );
                *self.overlay.lock() = overlay;
                let mut changes = self.skipped.lock();
                for key in skipped {
                    changes.seq += 1;
                    let seq = changes.seq;
                    changes.changed.insert(key, seq);
                }
                drop(changes);
                self.checkpointed.lock().clone_from(&cursors);
                self.checkpoint_gap.store(gap, Ordering::Release);
                if gap {
                    // The saved index may be missing changes: a rebuild must replace it
                    // before journal positions move on.
                    let mut state = self.gap.lock();
                    state.needed = true;
                    state.epoch = state.epoch.wrapping_add(1);
                }
                *self.resumed_from.lock() = cursors;
            }
            None => log::info!("global search: checkpoint doesn't match index, ignored"),
        }
    }
}

/// Journal checkpoint file name (`index.bin` -> `index.checkpoint`). Shared by both saved
/// files; it records which index it belongs to.
fn checkpoint_path(cache: &Path) -> PathBuf {
    cache.with_extension("checkpoint")
}
