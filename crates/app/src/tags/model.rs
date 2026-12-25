//! Path rules, the tag catalog, and the in-memory index.
//!
//! Derived from Samek86/grids (Maguro), MIT, © 2026 efww.
//!
//! Which paths can be tagged, how a rename moves a tag, and when a missing file becomes lost
//! follow Maguro's marks. Tetra stores several tags per file, and does not share the file
//! across processes.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use rust_i18n::t;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::theme;

/// New assignments stop here. Nothing already stored is dropped to make room.
pub(crate) const CAP: usize = 20_000;
const LOST_KEEP_DAYS: i64 = 180;
const DAY_SECS: i64 = 86_400;
const NAME_MAX: usize = 64;

pub(crate) const STATE_OK: &str = "ok";
pub(crate) const STATE_LOST: &str = "lost";
pub(crate) const STATE_RECYCLED: &str = "recycled";

const ARCHIVE_EXT: &[&str] = &[
    "zip", "7z", "rar", "cab", "iso", "tar", "gz", "tgz", "bz2", "xz",
];

/// Preset names, in the same order as [`theme::TAB_TINTS`].
pub(crate) const COLOR_NAMES: [&str; 8] = [
    "red", "orange", "yellow", "green", "teal", "blue", "purple", "pink",
];

/// What a row paints: one tag's name and preset color.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Chip {
    pub(crate) id: u32,
    pub(crate) name: Arc<str>,
    pub(crate) color: u32,
}

/// One folder's chips, keyed by the lowercased file name.
type NameChips = HashMap<String, Arc<[Chip]>>;

/// Chips for the rows on screen. Built once per change, then only looked up.
#[derive(Clone, Debug, Default)]
pub(crate) struct Snap {
    by_folder: HashMap<String, Arc<NameChips>>,
    by_path: HashMap<String, Arc<[Chip]>>,
}

impl Snap {
    pub(crate) fn in_folder(&self, folder: &str) -> Arc<NameChips> {
        self.by_folder
            .get(folder)
            .cloned()
            .unwrap_or_else(|| Arc::new(HashMap::new()))
    }

    pub(crate) fn of_path(&self, path: &str) -> Option<Arc<[Chip]>> {
        let key = path_key(path)?;
        self.by_path.get(&key).cloned()
    }
}

/// A file id read off disk. Empty `vol` and `fid` means the read failed.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Identity {
    pub(crate) vol: Option<String>,
    pub(crate) fid: Option<String>,
    pub(crate) size: Option<u64>,
    pub(crate) mtime: Option<u64>,
    pub(crate) dir: bool,
}

/// Where a stored file id is now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum IdHit {
    Found(String),
    Gone,
    Unreachable,
}

/// One tag in the menu: checked when every selected file has it, mixed when only some do.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct TagChoice {
    pub(crate) id: u32,
    pub(crate) name: String,
    pub(crate) color: u32,
    pub(crate) checked: bool,
    pub(crate) mixed: bool,
}

/// A tagged row a folder listing may have to repair.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct RepairRow {
    pub(crate) path: String,
    pub(crate) name: String,
    pub(crate) fid: Option<String>,
}

/// What a listing repair asks the disk.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum RepairStep {
    Lookup { path: String, fid: String },
    Note { path: String },
}

#[derive(Clone, Debug)]
struct Tag {
    id: u32,
    name: String,
    color: String,
    order: u32,
    other: Map<String, Value>,
}

#[derive(Clone, Debug)]
struct Item {
    path: String,
    key: String,
    dir: bool,
    tags: Vec<u32>,
    vol: Option<String>,
    fid: Option<String>,
    size: Option<u64>,
    mtime: Option<u64>,
    added: String,
    state: String,
    lost_since: Option<String>,
    other: Map<String, Value>,
}

enum Lost {
    Keep,
    Clear,
    Set(String),
}

/// The whole catalog.
#[derive(Clone, Debug, Default)]
pub(crate) struct Catalog {
    tags: Vec<Tag>,
    items: Vec<Item>,
    next_id: u32,
    other: Map<String, Value>,
    by_key: HashMap<String, usize>,
}

impl Catalog {
    /// The tags a new catalog starts with, in the Windows UI language.
    pub(crate) fn starter(locale: &str) -> Self {
        let mut cat = Self::default();
        cat.seed_starters(locale);
        cat
    }

    /// Put the starter tags in once. A catalog saved before they existed (or with every
    /// tag deleted before the marker was written) has no marker and no tags, so it is
    /// seeded here; after that the marker keeps deleted starters from coming back.
    /// Returns whether anything changed and wants saving.
    pub(crate) fn seed_starters_if_needed(&mut self, locale: &str) -> bool {
        if self.other.get("starter_seeded").is_some() {
            return false;
        }
        if self.tags.is_empty() {
            self.seed_starters(locale);
        } else {
            self.other
                .insert("starter_seeded".into(), Value::Bool(true));
        }
        true
    }

    fn seed_starters(&mut self, locale: &str) {
        for (name, color) in starter_names(locale) {
            let _ = self.create_tag(&name, color);
        }
        self.other
            .insert("starter_seeded".into(), Value::Bool(true));
    }

    /// Items that carry any tag named in `wants` (several names are ORed; a name with no
    /// such tag simply matches nothing), by their stored display path.
    pub(crate) fn matching_items(&self, wants: &[String]) -> Vec<(String, bool)> {
        let ids: Vec<u32> = wants
            .iter()
            .filter_map(|name| {
                self.tags
                    .iter()
                    .find(|tag| tag.name.eq_ignore_ascii_case(name))
                    .map(|tag| tag.id)
            })
            .collect();
        if ids.is_empty() {
            return Vec::new();
        }
        self.items
            .iter()
            .filter(|item| item.state == STATE_OK && ids.iter().any(|id| item.tags.contains(id)))
            .map(|item| (item.path.clone(), item.dir))
            .collect()
    }

    /// Lays what was changed before the file finished loading over what was loaded: early
    /// tags join by name, and an item touched early keeps its early tags. Nothing loaded is
    /// thrown away for an early change, as it was when the load was simply dropped.
    pub(crate) fn absorb_early(&mut self, early: Catalog) {
        let mut remap: HashMap<u32, u32> = HashMap::new();
        for tag in &early.tags {
            let id = match self
                .tags
                .iter()
                .find(|t| t.name.eq_ignore_ascii_case(&tag.name))
            {
                Some(existing) => existing.id,
                None => {
                    let id = self.next_id.max(1);
                    self.next_id = id.saturating_add(1).max(1);
                    self.tags.push(Tag {
                        id,
                        name: tag.name.clone(),
                        color: tag.color.clone(),
                        order: tag.order,
                        other: tag.other.clone(),
                    });
                    id
                }
            };
            remap.insert(tag.id, id);
        }
        for mut item in early.items {
            item.tags = item
                .tags
                .iter()
                .filter_map(|id| remap.get(id).copied())
                .collect();
            match self.by_key.get(&item.key).copied() {
                Some(ix) if item.tags.is_empty() => {
                    self.items.remove(ix);
                    self.reindex();
                }
                Some(ix) => self.items[ix].tags = item.tags,
                None if !item.tags.is_empty() => {
                    self.by_key.insert(item.key.clone(), self.items.len());
                    self.items.push(item);
                }
                None => {}
            }
        }
        for (key, value) in early.other {
            self.other.insert(key, value);
        }
        self.next_id = self.next_id.max(early.next_id);
        self.reindex();
    }

    pub(crate) fn load(text: &str) -> Option<Self> {
        let doc: Doc = serde_json::from_str(text).ok()?;
        let mut cat = Self {
            next_id: doc.next_tag_id.max(1),
            other: doc.other,
            ..Self::default()
        };
        for rec in doc.tags {
            if rec.name.trim().is_empty() || cat.tags.iter().any(|t| t.id == rec.id) {
                continue;
            }
            cat.next_id = cat.next_id.max(rec.id.saturating_add(1));
            cat.tags.push(Tag {
                id: rec.id,
                name: rec.name,
                color: rec.color,
                order: rec.order,
                other: rec.other,
            });
        }
        let now = unix_now();
        for rec in doc.items {
            let Some(key) = path_key(&rec.path) else {
                continue;
            };
            if rec.state == STATE_LOST
                && rec
                    .lost_since
                    .as_deref()
                    .is_some_and(|s| lost_expired(s, now))
            {
                continue;
            }
            cat.items.push(Item {
                path: rec.path,
                key,
                dir: rec.dir,
                tags: rec.tags,
                vol: clean_id(rec.vol),
                fid: clean_id(rec.fid),
                size: rec.size,
                mtime: rec.mtime,
                added: rec.added,
                state: if rec.state.is_empty() {
                    STATE_OK.to_owned()
                } else {
                    rec.state
                },
                lost_since: rec.lost_since,
                other: rec.other,
            });
        }
        cat.reindex();
        Some(cat)
    }

    pub(crate) fn to_bytes(&self) -> Vec<u8> {
        let doc = Doc {
            version: 1,
            next_tag_id: self.next_id.max(1),
            tags: self
                .tags
                .iter()
                .map(|t| TagRec {
                    id: t.id,
                    name: t.name.clone(),
                    color: t.color.clone(),
                    order: t.order,
                    other: t.other.clone(),
                })
                .collect(),
            items: self
                .items
                .iter()
                .map(|it| ItemRec {
                    path: it.path.clone(),
                    dir: it.dir,
                    tags: it.tags.clone(),
                    vol: it.vol.clone(),
                    fid: it.fid.clone(),
                    size: it.size,
                    mtime: it.mtime,
                    added: it.added.clone(),
                    state: it.state.clone(),
                    lost_since: it.lost_since.clone(),
                    other: it.other.clone(),
                })
                .collect(),
            other: self.other.clone(),
        };
        serde_json::to_vec_pretty(&doc).unwrap_or_else(|_| br#"{"version":1}"#.to_vec())
    }

    /// Chips for files that are still where they were tagged.
    pub(crate) fn snapshot(&self) -> Snap {
        let mut by_path: HashMap<String, Arc<[Chip]>> = HashMap::new();
        let mut folders: HashMap<String, HashMap<String, Arc<[Chip]>>> = HashMap::new();
        for item in &self.items {
            if item.state != STATE_OK || item.tags.is_empty() {
                continue;
            }
            let chips = self.chips_of(&item.tags);
            if chips.is_empty() {
                continue;
            }
            let chips: Arc<[Chip]> = chips.into();
            if let Some((parent, name)) = parent_name(&item.key) {
                folders
                    .entry(parent)
                    .or_default()
                    .insert(name, Arc::clone(&chips));
            }
            by_path.insert(item.key.clone(), chips);
        }
        Snap {
            by_folder: folders.into_iter().map(|(k, v)| (k, Arc::new(v))).collect(),
            by_path,
        }
    }

    fn chips_of(&self, ids: &[u32]) -> Vec<Chip> {
        let mut tags: Vec<&Tag> = ids
            .iter()
            .filter_map(|id| self.tags.iter().find(|t| t.id == *id))
            .collect();
        tags.sort_by_key(|t| (t.order, t.id));
        tags.into_iter()
            .map(|t| Chip {
                id: t.id,
                name: Arc::from(t.name.as_str()),
                color: tint_of(&t.color),
            })
            .collect()
    }

    pub(crate) fn menu(&self, paths: &[&str]) -> (Vec<TagChoice>, bool) {
        let keys: Vec<String> = paths.iter().copied().filter_map(eligible_key).collect();
        let mut any = false;
        let mut tags: Vec<&Tag> = self.tags.iter().collect();
        tags.sort_by_key(|t| (t.order, t.id));
        let choices = tags
            .into_iter()
            .map(|t| {
                let n = keys.iter().filter(|k| self.has_ok(k, t.id)).count();
                if n > 0 {
                    any = true;
                }
                let all = !keys.is_empty() && n == keys.len();
                TagChoice {
                    id: t.id,
                    name: t.name.clone(),
                    color: tint_of(&t.color),
                    checked: all,
                    mixed: n > 0 && !all,
                }
            })
            .collect();
        (choices, any)
    }

    fn has_ok(&self, key: &str, id: u32) -> bool {
        self.by_key.get(key).is_some_and(|&ix| {
            let item = &self.items[ix];
            item.state == STATE_OK && item.tags.contains(&id)
        })
    }

    /// Create `name`, or return the id of the tag that already has it.
    pub(crate) fn create_tag(&mut self, name: &str, color: &str) -> Option<u32> {
        let name = name.trim();
        if name.is_empty() {
            return None;
        }
        let name: String = name.chars().take(NAME_MAX).collect();
        if let Some(tag) = self
            .tags
            .iter()
            .find(|t| t.name.eq_ignore_ascii_case(&name))
        {
            return Some(tag.id);
        }
        let id = self.next_id.max(1);
        self.next_id = id.saturating_add(1).max(1);
        let order = self
            .tags
            .iter()
            .map(|t| t.order)
            .max()
            .unwrap_or(0)
            .saturating_add(1);
        let color = if COLOR_NAMES.contains(&color) {
            color.to_owned()
        } else {
            "blue".to_owned()
        };
        self.tags.push(Tag {
            id,
            name,
            color,
            order,
            other: Map::new(),
        });
        Some(id)
    }

    /// Every eligible path has the tag: take it off all of them. Otherwise put it on the ones
    /// that lack it.
    pub(crate) fn toggle(&mut self, paths: &[&str], id: u32) -> bool {
        if !self.tags.iter().any(|t| t.id == id) {
            return false;
        }
        let rows: Vec<(String, String)> = paths
            .iter()
            .copied()
            .filter_map(|p| Some((eligible_key(p)?, display_path(p))))
            .collect();
        if rows.is_empty() {
            return false;
        }
        let all = rows.iter().all(|(k, _)| self.has_ok(k, id));
        let mut changed = false;
        if all {
            for (key, _) in &rows {
                changed |= self.remove_tag(key, id);
            }
        } else {
            for (key, display) in &rows {
                changed |= self.add_tag(key, display, id);
            }
        }
        changed
    }

    /// Put `id` on every eligible path that does not have it yet. Never removes it.
    pub(crate) fn assign(&mut self, paths: &[&str], id: u32) -> bool {
        if !self.tags.iter().any(|t| t.id == id) {
            return false;
        }
        let rows: Vec<(String, String)> = paths
            .iter()
            .copied()
            .filter_map(|p| Some((eligible_key(p)?, display_path(p))))
            .collect();
        let mut changed = false;
        for (key, display) in &rows {
            changed |= self.add_tag(key, display, id);
        }
        changed
    }

    /// Remove the tag itself and take it off every file. The files keep their other tags.
    pub(crate) fn delete_tag(&mut self, id: u32) -> bool {
        let before = self.tags.len();
        self.tags.retain(|tag| tag.id != id);
        if self.tags.len() == before {
            return false;
        }
        let mut index = 0;
        while index < self.items.len() {
            self.items[index].tags.retain(|tag| *tag != id);
            if self.items[index].tags.is_empty() {
                self.items.remove(index);
            } else {
                index += 1;
            }
        }
        self.reindex();
        true
    }

    /// Every tag, in menu order, as chips (the search panel's tag picker).
    pub(crate) fn all_tags(&self) -> Vec<Chip> {
        let mut tags: Vec<&Tag> = self.tags.iter().collect();
        tags.sort_by_key(|t| (t.order, t.id));
        tags.into_iter()
            .map(|t| Chip {
                id: t.id,
                name: Arc::from(t.name.as_str()),
                color: tint_of(&t.color),
            })
            .collect()
    }

    /// Back to the five starter tags, named in `locale` with their starter colors and order.
    /// A tag that is one of the starters keeps its id, so the files carrying it keep it: the
    /// starter is matched by name in any UI language, so a catalog seeded under another
    /// language still keeps its links (and is renamed to `locale`). Every other tag is
    /// deleted and taken off its files; a file left with no tag drops out of the catalog.
    /// Returns whether anything changed.
    pub(crate) fn reset_to_starters(&mut self, locale: &str) -> bool {
        let starters = starter_names(locale);
        // Each starter's name in every UI language, so seeded names match after a language
        // change. A name shared by two starters in some language would match the first.
        let aliases: Vec<Vec<String>> = (0..starters.len())
            .map(|slot| {
                STARTER_LOCALES
                    .iter()
                    .map(|other| starter_names(other)[slot].0.clone())
                    .collect()
            })
            .collect();
        let mut kept: Vec<Tag> = Vec::with_capacity(starters.len());
        // Old id -> the starter id it becomes; ids not here are deleted from every file.
        let mut remap: HashMap<u32, u32> = HashMap::new();
        for (slot, (name, color)) in starters.iter().enumerate() {
            let existing = self
                .tags
                .iter()
                .filter(|tag| {
                    aliases[slot]
                        .iter()
                        .any(|alias| tag.name.eq_ignore_ascii_case(alias))
                })
                .map(|tag| tag.id)
                .collect::<Vec<_>>();
            let id = if let Some(&id) = existing.first() {
                id
            } else {
                let id = self.next_id.max(1);
                self.next_id = id.saturating_add(1).max(1);
                id
            };
            for old in existing {
                remap.insert(old, id);
            }
            kept.push(Tag {
                id,
                name: name.clone(),
                color: (*color).to_owned(),
                order: u32::try_from(slot + 1).unwrap_or(u32::MAX),
                other: Map::new(),
            });
        }
        let same_tags = self.tags.len() == kept.len()
            && self.tags.iter().zip(&kept).all(|(old, new)| {
                old.id == new.id
                    && old.name == new.name
                    && old.color == new.color
                    && old.order == new.order
            });
        let items_change = self.items.iter().any(|item| {
            item.tags
                .iter()
                .any(|id| remap.get(id).is_none_or(|new| new != id))
        });
        if same_tags && !items_change {
            return false;
        }
        self.tags = kept;
        let mut index = 0;
        while index < self.items.len() {
            let mut tags: Vec<u32> = Vec::new();
            for old in &self.items[index].tags {
                if let Some(&new) = remap.get(old)
                    && !tags.contains(&new)
                {
                    tags.push(new);
                }
            }
            if tags.is_empty() {
                self.items.remove(index);
            } else {
                self.items[index].tags = tags;
                index += 1;
            }
        }
        self.other
            .insert("starter_seeded".into(), Value::Bool(true));
        self.reindex();
        true
    }

    /// Take every tag off the eligible paths.
    pub(crate) fn clear(&mut self, paths: &[&str]) -> bool {
        let keys: Vec<String> = paths.iter().copied().filter_map(eligible_key).collect();
        let mut changed = false;
        for key in &keys {
            let Some(&ix) = self.by_key.get(key) else {
                continue;
            };
            if self.items[ix].tags.is_empty() {
                continue;
            }
            self.items.remove(ix);
            self.reindex();
            changed = true;
        }
        changed
    }

    fn add_tag(&mut self, key: &str, display: &str, id: u32) -> bool {
        if let Some(&ix) = self.by_key.get(key) {
            let item = &mut self.items[ix];
            let mut changed = false;
            if item.state != STATE_OK {
                STATE_OK.clone_into(&mut item.state);
                item.lost_since = None;
                item.vol = None;
                item.fid = None;
                changed = true;
            }
            if !item.tags.contains(&id) {
                item.tags.push(id);
                changed = true;
            }
            return changed;
        }
        if self.items.len() >= CAP {
            return false;
        }
        let index = self.items.len();
        self.items.push(Item {
            path: display.to_owned(),
            key: key.to_owned(),
            dir: false,
            tags: vec![id],
            vol: None,
            fid: None,
            size: None,
            mtime: None,
            added: stamp(unix_now()),
            state: STATE_OK.to_owned(),
            lost_since: None,
            other: Map::new(),
        });
        self.by_key.insert(key.to_owned(), index);
        true
    }

    fn remove_tag(&mut self, key: &str, id: u32) -> bool {
        let Some(&ix) = self.by_key.get(key) else {
            return false;
        };
        let item = &mut self.items[ix];
        let before = item.tags.len();
        item.tags.retain(|t| *t != id);
        if item.tags.len() == before {
            return false;
        }
        if item.tags.is_empty() {
            self.items.remove(ix);
            self.reindex();
        }
        true
    }

    /// Move `from` and every tagged path under it onto `to`. Nothing changes when a destination
    /// is already a different tagged file.
    pub(crate) fn retarget_tree(&mut self, from: &str, to: &str) -> bool {
        let Some(from_key) = path_key(from) else {
            return false;
        };
        if path_key(to).is_none() {
            return false;
        }
        let prefix = child_prefix(&from_key);
        let planned: Vec<(usize, String)> = self
            .items
            .iter()
            .enumerate()
            .filter_map(|(i, e)| {
                let dest = if e.key == from_key {
                    Some(display_path(to))
                } else if e.key.starts_with(&prefix) {
                    rewrite_prefix(&e.path, from, to)
                } else {
                    None
                };
                dest.map(|d| (i, d))
            })
            .collect();
        if planned.is_empty() {
            return false;
        }
        let moving: HashSet<String> = planned
            .iter()
            .map(|(i, _)| self.items[*i].key.clone())
            .collect();
        let mut dest_keys = HashSet::new();
        for (_, dest) in &planned {
            let Some(dest_key) = path_key(dest) else {
                return false;
            };
            if !dest_keys.insert(dest_key.clone()) {
                return false;
            }
            if self
                .by_key
                .get(&dest_key)
                .is_some_and(|&ix| !moving.contains(&self.items[ix].key))
            {
                return false;
            }
        }
        for (ix, dest) in &planned {
            let Some(key) = path_key(dest) else {
                continue;
            };
            self.items[*ix].path.clone_from(dest);
            self.items[*ix].key = key;
        }
        self.reindex();
        true
    }

    pub(crate) fn set_tree_state(&mut self, path: &str, state: &str, stamp: Option<&str>) -> bool {
        let rows = self.affected(path);
        if rows.is_empty() {
            return false;
        }
        let mut changed = false;
        for ix in rows {
            let lost = if state == STATE_LOST {
                let keep = self.items[ix].state == STATE_LOST;
                match (keep, stamp) {
                    (true, _) => Lost::Set(
                        self.items[ix]
                            .lost_since
                            .clone()
                            .unwrap_or_else(|| stamp.unwrap_or("").to_owned()),
                    ),
                    (false, Some(s)) => Lost::Set(s.to_owned()),
                    (false, None) => Lost::Keep,
                }
            } else {
                Lost::Clear
            };
            changed |= self.set_one(ix, state, lost);
        }
        changed
    }

    fn set_one(&mut self, ix: usize, state: &str, lost: Lost) -> bool {
        let next_lost = match lost {
            Lost::Keep => self.items[ix].lost_since.clone(),
            Lost::Clear => None,
            Lost::Set(s) => Some(s),
        };
        if self.items[ix].state == state && self.items[ix].lost_since == next_lost {
            return false;
        }
        state.clone_into(&mut self.items[ix].state);
        self.items[ix].lost_since = next_lost;
        true
    }

    pub(crate) fn forget_tree(&mut self, path: &str) -> bool {
        let Some(key) = path_key(path) else {
            return false;
        };
        let prefix = child_prefix(&key);
        let before = self.items.len();
        self.items
            .retain(|e| e.key != key && !e.key.starts_with(&prefix));
        let changed = self.items.len() != before;
        if changed {
            self.reindex();
        }
        changed
    }

    /// A file is back at `path`. A recycled or lost row there becomes ok again.
    pub(crate) fn arrive_ok(&mut self, path: &str) -> bool {
        let Some(key) = path_key(path) else {
            return false;
        };
        let Some(&ix) = self.by_key.get(&key) else {
            return false;
        };
        if self.items[ix].state == STATE_OK && self.items[ix].lost_since.is_none() {
            return false;
        }
        self.set_one(ix, STATE_OK, Lost::Clear)
    }

    pub(crate) fn patch_identity(&mut self, path: &str, id: &Identity) -> bool {
        let Some(key) = path_key(path) else {
            return false;
        };
        let Some(&ix) = self.by_key.get(&key) else {
            return false;
        };
        let vol = clean_id(id.vol.clone());
        let fid = clean_id(id.fid.clone());
        if fid.is_none() {
            return false;
        }
        let taken = match (&vol, &fid) {
            (Some(v), Some(f)) => self.items.iter().enumerate().any(|(other, it)| {
                other != ix
                    && it.vol.as_deref() == Some(v.as_str())
                    && it.fid.as_deref() == Some(f.as_str())
            }),
            _ => false,
        };
        let item = &self.items[ix];
        let (vol, fid) = if taken {
            (item.vol.clone(), item.fid.clone())
        } else {
            (vol, fid)
        };
        if item.vol == vol
            && item.fid == fid
            && item.size == id.size
            && item.mtime == id.mtime
            && item.dir == id.dir
        {
            return false;
        }
        let item = &mut self.items[ix];
        item.vol = vol;
        item.fid = fid;
        item.size = id.size;
        item.mtime = id.mtime;
        item.dir = id.dir;
        true
    }

    /// The path is still the tagged path, but the file id may be a different file.
    pub(crate) fn note_identity(&mut self, path: &str, seen: &Identity, stamp: &str) -> bool {
        let Some(key) = path_key(path) else {
            return false;
        };
        let Some(&ix) = self.by_key.get(&key) else {
            return false;
        };
        let had = self.items[ix].fid.clone();
        let state = self.items[ix].state.clone();
        match (had, seen.fid.clone()) {
            // The same id, or the first one we've seen for this path.
            (had, Some(got))
                if had
                    .as_ref()
                    .is_none_or(|stored| stored.eq_ignore_ascii_case(&got)) =>
            {
                let mut changed = false;
                if state != STATE_OK {
                    changed |= self.set_one(ix, STATE_OK, Lost::Clear);
                }
                changed |= self.patch_identity(path, seen);
                changed
            }
            (Some(_), Some(_)) if state == STATE_OK => {
                self.set_one(ix, STATE_LOST, Lost::Set(stamp.to_owned()))
            }
            _ => false,
        }
    }

    /// A file-id probe. A UNC path is never marked lost: a disconnect is not a delete.
    pub(crate) fn apply_id_hit(&mut self, path: &str, hit: &IdHit, stamp: &str) -> bool {
        if is_unc(path) && !matches!(hit, IdHit::Found(_)) {
            return false;
        }
        match hit {
            IdHit::Unreachable => false,
            IdHit::Gone => self.set_tree_state(path, STATE_LOST, Some(stamp)),
            IdHit::Found(new_path) => {
                if paths_equal(new_path, path) {
                    if in_recycle_bin(new_path) {
                        return self.set_tree_state(path, STATE_RECYCLED, None);
                    }
                    return false;
                }
                let recycle = in_recycle_bin(new_path);
                if !self.retarget_tree(path, new_path) {
                    return false;
                }
                let state = if recycle { STATE_RECYCLED } else { STATE_OK };
                self.set_tree_state(new_path, state, None);
                true
            }
        }
    }

    pub(crate) fn rows_in_folder(&self, folder: &str) -> Vec<RepairRow> {
        let Some(key) = path_key(folder) else {
            return Vec::new();
        };
        self.items
            .iter()
            .filter_map(|it| {
                let (parent, name) = parent_name(&it.key)?;
                (parent == key).then(|| RepairRow {
                    path: it.path.clone(),
                    name,
                    fid: it.fid.clone(),
                })
            })
            .collect()
    }

    /// Paths just tagged that still have no file id, so a background read can fill it in.
    pub(crate) fn missing_ids(&self, paths: &[&str]) -> Vec<String> {
        paths
            .iter()
            .filter_map(|p| {
                let key = path_key(p)?;
                let ix = *self.by_key.get(&key)?;
                let item = &self.items[ix];
                (item.state == STATE_OK && item.fid.is_none()).then(|| item.path.clone())
            })
            .collect()
    }

    fn affected(&self, path: &str) -> Vec<usize> {
        let Some(key) = path_key(path) else {
            return Vec::new();
        };
        let prefix = child_prefix(&key);
        self.items
            .iter()
            .enumerate()
            .filter(|(_, e)| e.key == key || e.key.starts_with(&prefix))
            .map(|(i, _)| i)
            .collect()
    }

    fn reindex(&mut self) {
        self.by_key.clear();
        for (i, item) in self.items.iter().enumerate() {
            self.by_key.insert(item.key.clone(), i);
        }
    }

    #[cfg(test)]
    fn state_of(&self, path: &str) -> Option<&str> {
        let key = path_key(path)?;
        self.by_key
            .get(&key)
            .map(|&ix| self.items[ix].state.as_str())
    }

    #[cfg(test)]
    fn path_of(&self, path: &str) -> Option<&str> {
        let key = path_key(path)?;
        self.by_key
            .get(&key)
            .map(|&ix| self.items[ix].path.as_str())
    }
}

/// Names are the folder's children, already case-folded. At most 64 tagged rows are probed.
pub(crate) fn repair_plan(
    folder: &str,
    present_lower: &[String],
    rows: &[RepairRow],
) -> Vec<RepairStep> {
    if folder.is_empty() || is_unc(folder) {
        return Vec::new();
    }
    let mut steps = Vec::new();
    for row in rows.iter().take(64) {
        if present_lower.iter().any(|n| n == &row.name) {
            // Present names are re-read, including ones that have no id yet.
            steps.push(RepairStep::Note {
                path: row.path.clone(),
            });
        } else if let Some(fid) = &row.fid {
            steps.push(RepairStep::Lookup {
                path: row.path.clone(),
                fid: fid.clone(),
            });
        }
    }
    steps
}

pub(crate) fn tint_of(name: &str) -> u32 {
    match name {
        "red" => theme::TAB_TINTS[0],
        "orange" => theme::TAB_TINTS[1],
        "yellow" => theme::TAB_TINTS[2],
        "green" => theme::TAB_TINTS[3],
        "teal" => theme::TAB_TINTS[4],
        "purple" => theme::TAB_TINTS[6],
        "pink" => theme::TAB_TINTS[7],
        // Blue, and any name that isn't one of the eight presets.
        _ => theme::TAB_TINTS[5],
    }
}

/// The UI languages the starter names are written in (`reset_to_starters` matches them all).
const STARTER_LOCALES: [&str; 10] = [
    "en", "ja", "ko", "zh-TW", "zh-CN", "de", "es", "pt-BR", "ru", "fr",
];

fn starter_names(locale: &str) -> [(String, &'static str); 5] {
    [
        (
            t!("tags.starter_important", locale = locale).into_owned(),
            "red",
        ),
        (
            t!("tags.starter_work", locale = locale).into_owned(),
            "blue",
        ),
        (
            t!("tags.starter_personal", locale = locale).into_owned(),
            "green",
        ),
        (
            t!("tags.starter_done", locale = locale).into_owned(),
            "teal",
        ),
        (
            t!("tags.starter_archive", locale = locale).into_owned(),
            "purple",
        ),
    ]
}

/// Same shape as a folder-views key: case-folded, slash-normalized, `\\?\` stripped.
pub(crate) fn path_key(path: &str) -> Option<String> {
    let mut s = path.trim().replace('/', "\\");
    if s.is_empty() || s.contains("://") || s.contains("::{") {
        return None;
    }
    if let Some(rest) = strip_prefix_ci(&s, "\\\\?\\UNC\\") {
        s = format!("\\\\{rest}");
    } else if let Some(rest) = strip_prefix_ci(&s, "\\\\?\\") {
        s = rest.to_string();
    }
    let unc = s.starts_with("\\\\");
    let body = if unc {
        s.get(2..).unwrap_or("")
    } else {
        s.as_str()
    };
    let parts: Vec<&str> = body
        .split('\\')
        .filter(|p| !p.is_empty() && *p != ".")
        .collect();
    if parts.is_empty() {
        return None;
    }
    let mut out = if unc {
        format!("\\\\{}", parts.join("\\"))
    } else {
        parts.join("\\")
    };
    out.make_ascii_lowercase();
    if out.len() == 2 && out.as_bytes()[1] == b':' {
        out.push('\\');
    }
    if !(out.len() == 3 && out.as_bytes()[1] == b':' && out.as_bytes()[2] == b'\\') {
        out = out.trim_end_matches('\\').to_string();
    }
    let fs = {
        let b = out.as_bytes();
        (b.len() >= 3 && b[0].is_ascii_alphabetic() && b[1] == b':' && b[2] == b'\\')
            || (out.starts_with("\\\\") && out.len() > 2)
    };
    fs.then_some(out)
}

fn display_path(path: &str) -> String {
    let mut s = path.trim().replace('/', "\\");
    if let Some(rest) = strip_prefix_ci(&s, "\\\\?\\UNC\\") {
        s = format!("\\\\{rest}");
    } else if let Some(rest) = strip_prefix_ci(&s, "\\\\?\\") {
        s = rest.to_string();
    }
    s
}

fn strip_prefix_ci<'a>(s: &'a str, prefix: &str) -> Option<&'a str> {
    let head = s.get(..prefix.len())?;
    head.eq_ignore_ascii_case(prefix)
        .then(|| &s[prefix.len()..])
}

fn parent_name(key: &str) -> Option<(String, String)> {
    let i = key.rfind('\\')?;
    let name = key.get(i + 1..).unwrap_or("");
    if name.is_empty() {
        return None;
    }
    let parent = if !key.starts_with("\\\\") && i == 2 && key.as_bytes().get(1) == Some(&b':') {
        key[..=i].to_string()
    } else {
        key[..i].to_string()
    };
    Some((parent, name.to_string()))
}

fn eligible_key(path: &str) -> Option<String> {
    eligible(path).then(|| path_key(path)).flatten()
}

/// Real files and folders only. Drive roots, libraries, archive members and remote paths are not.
pub(crate) fn eligible(path: &str) -> bool {
    let path = path.trim();
    if path.is_empty() || path_key(path).is_none() {
        return false;
    }
    !drive_root(path) && !library_file(path) && !archive_ancestor(path)
}

pub(crate) fn drive_root(path: &str) -> bool {
    let t = path.trim().trim_end_matches(['\\', '/']);
    let b = t.as_bytes();
    b.len() == 2 && b[0].is_ascii_alphabetic() && b[1] == b':'
}

fn library_file(path: &str) -> bool {
    path.trim()
        .trim_end_matches(['\\', '/'])
        .to_ascii_lowercase()
        .ends_with(".library-ms")
}

fn archive_named(path: &str) -> bool {
    let name = path
        .trim()
        .trim_end_matches(['\\', '/'])
        .rsplit(['\\', '/'])
        .next()
        .unwrap_or("");
    let lower = name.to_ascii_lowercase();
    ARCHIVE_EXT.iter().any(|ext| {
        let dot = format!(".{ext}");
        lower.len() > dot.len() && lower.ends_with(&dot)
    })
}

fn archive_ancestor(path: &str) -> bool {
    let mut cur = path.trim();
    while let Some(parent) = parent_path(cur) {
        if archive_named(parent) {
            return true;
        }
        cur = parent;
    }
    false
}

fn parent_path(path: &str) -> Option<&str> {
    let path = path.trim().trim_end_matches(['\\', '/']);
    let b = path.as_bytes();
    if b.len() <= 3 && b.get(1) == Some(&b':') {
        return None;
    }
    let i = path.rfind(['\\', '/'])?;
    if i == 2 && b.get(1) == Some(&b':') {
        return path.get(..=2);
    }
    if i == 0 {
        return None;
    }
    path.get(..i)
}

pub(crate) fn is_unc(path: &str) -> bool {
    let s = path.trim().replace('/', "\\");
    let lower = s.to_ascii_lowercase();
    lower.starts_with("\\\\?\\unc\\") || (s.starts_with("\\\\") && !s.starts_with("\\\\?\\"))
}

pub(crate) fn in_recycle_bin(path: &str) -> bool {
    let s = path.trim().replace('/', "\\").to_ascii_lowercase();
    s.contains("\\$recycle.bin\\") || s.ends_with("\\$recycle.bin")
}

/// Drive root to open when looking a file id up (`C:\`). Empty for a UNC path.
pub(crate) fn volume_root(folder: &str) -> String {
    let Some(key) = path_key(folder) else {
        return String::new();
    };
    let b = key.as_bytes();
    if b.len() >= 2 && b[0].is_ascii_alphabetic() && b[1] == b':' {
        return format!("{}:\\", (b[0] as char).to_ascii_uppercase());
    }
    String::new()
}

fn paths_equal(a: &str, b: &str) -> bool {
    path_key(a).as_deref() == path_key(b).as_deref()
}

/// Replace `from` with `to` on `path` and on every path under it.
pub(crate) fn rewrite_prefix(path: &str, from: &str, to: &str) -> Option<String> {
    let path_s = path.trim().replace('/', "\\");
    let from_s = if drive_root(from) {
        format!("{}\\", display_path(from).trim_end_matches('\\'))
    } else {
        display_path(from).trim_end_matches('\\').to_string()
    };
    let to_s = if drive_root(to) {
        format!("{}\\", display_path(to).trim_end_matches('\\'))
    } else {
        display_path(to).trim_end_matches('\\').to_string()
    };
    let path_l = path_s.to_ascii_lowercase();
    let from_l = from_s.to_ascii_lowercase();
    if path_l == from_l.trim_end_matches('\\') || path_l == from_l {
        return Some(to_s);
    }
    let boundary = if from_l.ends_with('\\') {
        from_l
    } else {
        format!("{from_l}\\")
    };
    if !path_l.starts_with(&boundary) || boundary.len() > path_s.len() {
        return None;
    }
    let rest = &path_s[boundary.len()..];
    let head = to_s.trim_end_matches('\\');
    Some(format!("{head}\\{rest}"))
}

fn child_prefix(key: &str) -> String {
    if key.ends_with('\\') {
        key.to_owned()
    } else {
        format!("{key}\\")
    }
}

fn clean_id(value: Option<String>) -> Option<String> {
    let text = value?.trim().to_string();
    if text.is_empty() {
        None
    } else {
        Some(text.to_ascii_uppercase())
    }
}

fn unix_now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs().cast_signed())
}

pub(crate) fn stamp_now() -> String {
    stamp(unix_now())
}

fn lost_expired(lost_since: &str, now_unix: i64) -> bool {
    let Some(then) = unix_of_stamp(lost_since) else {
        return false;
    };
    now_unix.saturating_sub(then) >= LOST_KEEP_DAYS * DAY_SECS
}

fn stamp(unix: i64) -> String {
    let (y, m, d, h, mi, s) = clock_parts(unix);
    format!("{y:04}-{m:02}-{d:02}T{h:02}:{mi:02}:{s:02}Z")
}

fn unix_of_stamp(text: &str) -> Option<i64> {
    let s = text.trim();
    let b = s.as_bytes();
    if b.len() < 20
        || b.get(4) != Some(&b'-')
        || b.get(7) != Some(&b'-')
        || b.get(10) != Some(&b'T')
    {
        return None;
    }
    if b.get(13) != Some(&b':') || b.get(16) != Some(&b':') || !s.ends_with('Z') {
        return None;
    }
    let y: i32 = s.get(0..4)?.parse().ok()?;
    let m: u32 = s.get(5..7)?.parse().ok()?;
    let d: u32 = s.get(8..10)?.parse().ok()?;
    let h: u32 = s.get(11..13)?.parse().ok()?;
    let mi: u32 = s.get(14..16)?.parse().ok()?;
    let sec: u32 = s.get(17..19)?.parse().ok()?;
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) || h > 23 || mi > 59 || sec > 60 {
        return None;
    }
    Some(
        days_from_civil(y, m, d) * DAY_SECS
            + i64::from(h) * 3600
            + i64::from(mi) * 60
            + i64::from(sec),
    )
}

fn clock_parts(unix: i64) -> (i32, u32, u32, u32, u32, u32) {
    let days = unix.div_euclid(DAY_SECS);
    let secs = unix.rem_euclid(DAY_SECS);
    let (y, m, d) = civil_from_days(days);
    let h = (secs / 3600) as u32;
    let mi = ((secs % 3600) / 60) as u32;
    let s = (secs % 60) as u32;
    (y, m, d, h, mi, s)
}

fn days_from_civil(mut y: i32, m: u32, d: u32) -> i64 {
    y -= i32::from(m <= 2);
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = (y - era * 400) as u64;
    let mp = if m > 2 { m - 3 } else { m + 9 };
    let doy = (153 * u64::from(mp) + 2) / 5 + u64::from(d) - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    i64::from(era) * 146097 + doe.cast_signed() - 719468
}

fn civil_from_days(days: i64) -> (i32, u32, u32) {
    let z = days + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = (z - era * 146097).cast_unsigned();
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe.cast_signed() + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    (y as i32, m as u32, d)
}

#[derive(Serialize, Deserialize)]
struct Doc {
    #[serde(default = "one")]
    version: u32,
    #[serde(default = "one")]
    next_tag_id: u32,
    #[serde(default)]
    tags: Vec<TagRec>,
    #[serde(default)]
    items: Vec<ItemRec>,
    #[serde(flatten)]
    other: Map<String, Value>,
}

fn one() -> u32 {
    1
}

#[derive(Serialize, Deserialize)]
struct TagRec {
    id: u32,
    name: String,
    #[serde(default = "blue")]
    color: String,
    #[serde(default)]
    order: u32,
    #[serde(flatten)]
    other: Map<String, Value>,
}

fn blue() -> String {
    "blue".to_owned()
}

#[derive(Serialize, Deserialize)]
struct ItemRec {
    path: String,
    #[serde(default)]
    dir: bool,
    #[serde(default)]
    tags: Vec<u32>,
    #[serde(default)]
    vol: Option<String>,
    #[serde(default)]
    fid: Option<String>,
    #[serde(default)]
    size: Option<u64>,
    #[serde(default)]
    mtime: Option<u64>,
    #[serde(default)]
    added: String,
    #[serde(default)]
    state: String,
    #[serde(default)]
    lost_since: Option<String>,
    #[serde(flatten)]
    other: Map<String, Value>,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tag(cat: &mut Catalog, path: &str) -> u32 {
        let id = cat.create_tag("Work", "blue").unwrap();
        assert!(cat.toggle(&[path], id));
        id
    }

    /// Changes made before the file arrived are laid over it, not saved instead of it.
    #[test]
    fn early_changes_do_not_throw_the_loaded_catalog_away() {
        let mut loaded = Catalog::default();
        let work = tag(&mut loaded, r"C:\old.txt");
        let mut early = Catalog::default();
        let fresh = early.create_tag("Fresh", "red").unwrap();
        assert!(early.toggle(&[r"C:\new.txt"], fresh));
        // The same tag by name, touched early: its early assignment wins for that item.
        let early_work = early.create_tag("Work", "blue").unwrap();
        assert!(early.toggle(&[r"C:\old.txt"], fresh));
        assert!(early.toggle(&[r"C:\old.txt"], early_work));
        assert!(early.toggle(&[r"C:\old.txt"], early_work));
        loaded.absorb_early(early);
        let snap = loaded.snapshot();
        let names = |path: &str| {
            snap.of_path(path)
                .map(|chips| chips.iter().map(|c| c.name.to_string()).collect::<Vec<_>>())
                .unwrap_or_default()
        };
        assert_eq!(names(r"C:\old.txt"), ["Fresh"]);
        assert_eq!(names(r"C:\new.txt"), ["Fresh"]);
        assert_eq!(loaded.tags.len(), 2);
        let _ = work;
    }

    #[test]
    fn a_new_catalog_starts_with_five_tags_in_the_ui_language() {
        let names = |locale| {
            Catalog::starter(locale)
                .tags
                .into_iter()
                .map(|tag| (tag.name, tag.color))
                .collect::<Vec<_>>()
        };
        assert_eq!(
            names("ko"),
            [
                ("중요".into(), "red".into()),
                ("업무".into(), "blue".into()),
                ("개인".into(), "green".into()),
                ("완료".into(), "teal".into()),
                ("보관".into(), "purple".into()),
            ]
        );
        assert_eq!(
            names("en"),
            [
                ("Important".into(), "red".into()),
                ("Work".into(), "blue".into()),
                ("Personal".into(), "green".into()),
                ("Done".into(), "teal".into()),
                ("Archive".into(), "purple".into()),
            ]
        );
        assert_eq!(names("zh-TW")[2].0, "個人");
        assert_eq!(names("zh-CN")[2].0, "个人");
        assert_eq!(names("ja")[1].0, "仕事");

        // A catalog saved before starter tags existed is seeded once; deleting every
        // starter afterwards does not bring them back.
        let mut old = Catalog::load(r#"{"version":1,"next_tag_id":1,"tags":[],"items":[]}"#)
            .expect("an empty legacy catalog loads");
        assert!(old.seed_starters_if_needed("ko"));
        assert_eq!(old.tags.len(), 5);
        let ids: Vec<u32> = old.tags.iter().map(|tag| tag.id).collect();
        for id in ids {
            assert!(old.delete_tag(id));
        }
        assert!(!old.seed_starters_if_needed("ko"));
        assert!(old.tags.is_empty());
        let bytes = old.to_bytes();
        let mut reloaded = Catalog::load(std::str::from_utf8(&bytes).unwrap()).unwrap();
        assert!(!reloaded.seed_starters_if_needed("ko"));
        assert!(reloaded.tags.is_empty());
    }

    #[test]
    fn matching_items_keeps_paths_that_have_any_named_tag() {
        let mut cat = Catalog::default();
        let work = cat.create_tag("Work", "blue").unwrap();
        let home = cat.create_tag("Home", "green").unwrap();
        assert!(cat.toggle(&[r"C:\a\one.txt"], work));
        assert!(cat.toggle(&[r"C:\a\both.txt"], work));
        assert!(cat.toggle(&[r"C:\a\both.txt"], home));
        assert!(cat.toggle(&[r"C:\a\home-only.txt"], home));
        let one = cat.matching_items(&["work".into()]);
        assert_eq!(one.len(), 2);
        // Several names are ORed: a file with either tag is kept, not only both.
        let either = cat.matching_items(&["Work".into(), "home".into()]);
        assert_eq!(either.len(), 3);
        // An unknown name matches nothing but does not empty the rest.
        assert_eq!(
            cat.matching_items(&["Work".into(), "missing".into()]).len(),
            2
        );
        assert!(cat.matching_items(&["missing".into()]).is_empty());
    }

    #[test]
    fn path_key_folds_case_and_strips_the_prefix() {
        assert_eq!(path_key(r"C:\Work\A.TXT"), Some(r"c:\work\a.txt".into()));
        assert_eq!(path_key("c:/work/a.txt"), Some(r"c:\work\a.txt".into()));
        assert_eq!(
            path_key(r"\\?\C:\Work\A.txt"),
            Some(r"c:\work\a.txt".into())
        );
        assert_eq!(path_key(r"C:\"), Some(r"c:\".into()));
        assert_eq!(path_key(r"::{20d04fe0-3aea-1069-a2d8-08002b30309d}"), None);
        assert_eq!(path_key("sftp://host/a"), None);
    }

    #[test]
    fn eligible_rejects_roots_archives_and_libraries() {
        assert!(eligible(r"C:\work\a.txt"));
        assert!(eligible(r"C:\a.zip"));
        assert!(!eligible(r"C:\"));
        assert!(!eligible(r"C:\a.zip\inside.txt"));
        assert!(!eligible(r"C:\x.library-ms"));
        assert!(eligible(r"\\server\share\a.txt"));
    }

    #[test]
    fn deleting_a_tag_drops_it_and_keeps_the_other_tags() {
        let mut cat = Catalog::default();
        let work = cat.create_tag("Work", "blue").unwrap();
        let home = cat.create_tag("Home", "green").unwrap();
        assert!(cat.toggle(&[r"C:\w\a.txt"], work));
        assert!(cat.toggle(&[r"C:\w\a.txt"], home));
        assert!(cat.toggle(&[r"C:\w\b.txt"], work));
        assert!(cat.delete_tag(work));
        assert!(!cat.delete_tag(work));
        let (choices, any) = cat.menu(&[r"C:\w\a.txt"]);
        assert!(any);
        assert_eq!(choices.len(), 1);
        assert_eq!(choices[0].name, "Home");
        assert!(cat.snapshot().of_path(r"C:\w\b.txt").is_none());
        let left = cat.snapshot().of_path(r"C:\w\a.txt").unwrap();
        assert_eq!(left.len(), 1);
        assert_eq!(&*left[0].name, "Home");
    }

    #[test]
    fn resetting_to_starters_keeps_starter_links_and_drops_the_rest() {
        let mut cat = Catalog::starter("ko");
        let work = cat.tags[1].id;
        let custom = cat.create_tag("프로젝트", "pink").unwrap();
        // A starter whose color was changed goes back to its starter color.
        cat.tags[1].color = "pink".into();
        assert!(cat.toggle(&[r"C:\w\both.txt"], work));
        assert!(cat.toggle(&[r"C:\w\both.txt"], custom));
        assert!(cat.toggle(&[r"C:\w\custom-only.txt"], custom));
        // Two starters deleted: they come back, with fresh ids.
        let done = cat.tags[3].id;
        let archive = cat.tags[4].id;
        assert!(cat.delete_tag(done));
        assert!(cat.delete_tag(archive));

        assert!(cat.reset_to_starters("ko"));
        let names: Vec<(&str, &str)> = cat
            .tags
            .iter()
            .map(|tag| (tag.name.as_str(), tag.color.as_str()))
            .collect();
        assert_eq!(
            names,
            [
                ("중요", "red"),
                ("업무", "blue"),
                ("개인", "green"),
                ("완료", "teal"),
                ("보관", "purple"),
            ]
        );
        assert_eq!(cat.tags[1].id, work, "the kept starter keeps its id");
        let left = cat.snapshot().of_path(r"C:\w\both.txt").unwrap();
        assert_eq!(left.len(), 1);
        assert_eq!(&*left[0].name, "업무");
        assert!(
            cat.snapshot().of_path(r"C:\w\custom-only.txt").is_none(),
            "a file whose only tag was deleted drops out"
        );
        assert!(cat.matching_items(&["프로젝트".into()]).is_empty());
        // Already the starters: nothing changes.
        assert!(!cat.reset_to_starters("ko"));
    }

    #[test]
    fn resetting_in_another_language_renames_starters_and_keeps_links() {
        // Seeded in Japanese, reset while the UI is Korean: the same five starters, renamed,
        // and the file keeps its tag instead of losing it to a name mismatch.
        let mut cat = Catalog::starter("ja");
        let work = cat.tags[1].id;
        assert!(cat.toggle(&[r"C:\w\a.txt"], work));
        assert!(cat.reset_to_starters("ko"));
        assert_eq!(cat.tags[1].name, "업무");
        assert_eq!(cat.tags[1].id, work);
        let left = cat.snapshot().of_path(r"C:\w\a.txt").unwrap();
        assert_eq!(&*left[0].name, "업무");
    }

    #[test]
    fn toggle_adds_until_every_file_has_the_tag_then_removes_it() {
        let mut cat = Catalog::default();
        let id = cat.create_tag("Work", "teal").unwrap();
        assert!(cat.toggle(&[r"C:\w\a.txt", r"C:\w\b.txt"], id));
        let (choices, any) = cat.menu(&[r"C:\w\a.txt", r"C:\w\b.txt"]);
        assert!(any);
        assert!(choices[0].checked);
        assert!(cat.toggle(&[r"C:\w\a.txt"], id));
        let (choices, _) = cat.menu(&[r"C:\w\a.txt", r"C:\w\b.txt"]);
        assert!(choices[0].mixed);
        assert!(cat.toggle(&[r"C:\w\a.txt", r"C:\w\b.txt"], id));
        let (choices, any) = cat.menu(&[r"C:\w\a.txt", r"C:\w\b.txt"]);
        assert!(choices[0].checked && any);
        assert!(cat.toggle(&[r"C:\w\a.txt", r"C:\w\b.txt"], id));
        assert!(cat.snapshot().of_path(r"C:\w\a.txt").is_none());
    }

    #[test]
    fn a_copy_is_not_tagged_and_a_rename_follows() {
        let mut cat = Catalog::default();
        tag(&mut cat, r"C:\work\a.txt");
        tag(&mut cat, r"C:\work\sub\c.txt");
        assert!(cat.retarget_tree(r"C:\work", r"D:\z"));
        assert!(cat.path_of(r"D:\z\a.txt").is_some());
        assert!(cat.path_of(r"D:\z\sub\c.txt").is_some());
        assert!(cat.path_of(r"C:\work\a.txt").is_none());
        assert!(cat.snapshot().of_path(r"C:\work\a.txt").is_none());
    }

    #[test]
    fn recycle_keeps_the_path_and_a_permanent_delete_forgets_the_tree() {
        let mut cat = Catalog::default();
        tag(&mut cat, r"C:\w\a.txt");
        tag(&mut cat, r"C:\w\sub\b.txt");
        assert!(cat.set_tree_state(r"C:\w\a.txt", STATE_RECYCLED, None));
        assert_eq!(cat.state_of(r"C:\w\a.txt"), Some(STATE_RECYCLED));
        assert!(cat.snapshot().of_path(r"C:\w\a.txt").is_none());
        assert!(cat.forget_tree(r"C:\w"));
        assert!(cat.path_of(r"C:\w\sub\b.txt").is_none());
    }

    #[test]
    fn a_lost_row_older_than_180_days_is_dropped_on_load() {
        let old = stamp(unix_now() - 181 * DAY_SECS);
        let young = stamp(unix_now() - 10 * DAY_SECS);
        let text = format!(
            r#"{{"version":1,"next_tag_id":2,"tags":[{{"id":1,"name":"A","color":"blue","order":1}}],
            "items":[
              {{"path":"C:\\old.txt","tags":[1],"state":"lost","lost_since":"{old}"}},
              {{"path":"C:\\new.txt","tags":[1],"state":"lost","lost_since":"{young}"}},
              {{"extra":true,"path":"C:\\ok.txt","tags":[1],"state":"ok"}}
            ],"kept":1}}"#,
        );
        let cat = Catalog::load(&text).unwrap();
        assert!(cat.path_of(r"C:\old.txt").is_none());
        assert_eq!(cat.state_of(r"C:\new.txt"), Some(STATE_LOST));
        assert!(cat.snapshot().of_path(r"C:\ok.txt").is_some());
        let bytes = cat.to_bytes();
        assert!(
            serde_json::from_slice::<serde_json::Value>(&bytes)
                .unwrap()
                .get("kept")
                .is_some(),
            "a field this version does not know is written back"
        );
        let again = Catalog::load(&String::from_utf8(bytes).unwrap()).unwrap();
        assert!(again.path_of(r"C:\ok.txt").is_some());
    }

    #[test]
    fn the_same_file_id_comes_back_and_a_different_one_is_lost() {
        let mut cat = Catalog::default();
        tag(&mut cat, r"C:\w\a.txt");
        let id = Identity {
            vol: Some("AA".into()),
            fid: Some("BB".into()),
            size: Some(1),
            mtime: Some(2),
            dir: false,
        };
        assert!(cat.patch_identity(r"C:\w\a.txt", &id));
        assert!(cat.set_tree_state(r"C:\w\a.txt", STATE_RECYCLED, None));
        assert!(cat.note_identity(r"C:\w\a.txt", &id, "2026-01-01T00:00:00Z"));
        assert_eq!(cat.state_of(r"C:\w\a.txt"), Some(STATE_OK));
        let other = Identity {
            fid: Some("CC".into()),
            ..id
        };
        assert!(cat.note_identity(r"C:\w\a.txt", &other, "2026-06-01T00:00:00Z"));
        assert_eq!(cat.state_of(r"C:\w\a.txt"), Some(STATE_LOST));
        assert!(!cat.patch_identity(
            r"C:\w\a.txt",
            &Identity {
                fid: None,
                ..Identity::default()
            }
        ));
    }

    #[test]
    fn a_listing_plans_at_most_64_lookups_and_skips_unc() {
        let rows: Vec<RepairRow> = (0..80)
            .map(|i| RepairRow {
                path: format!(r"C:\w\f{i}.txt"),
                name: format!("f{i}.txt"),
                fid: Some("AA".into()),
            })
            .collect();
        let plan = repair_plan(r"C:\w", &["f0.txt".into()], &rows);
        assert_eq!(plan.len(), 64);
        assert!(matches!(plan[0], RepairStep::Note { .. }));
        assert!(repair_plan(r"\\server\share", &[], &rows).is_empty());
    }

    #[test]
    fn a_found_id_moves_the_tag_and_a_gone_id_marks_it_lost() {
        let mut cat = Catalog::default();
        tag(&mut cat, r"C:\w\a.txt");
        assert!(cat.patch_identity(
            r"C:\w\a.txt",
            &Identity {
                vol: Some("1".into()),
                fid: Some("2".into()),
                ..Identity::default()
            }
        ));
        assert!(cat.apply_id_hit(
            r"C:\w\a.txt",
            &IdHit::Found(r"D:\moved\a.txt".into()),
            "2026-01-01T00:00:00Z"
        ));
        assert!(cat.path_of(r"D:\moved\a.txt").is_some());
        assert!(cat.apply_id_hit(r"D:\moved\a.txt", &IdHit::Gone, "2026-02-01T00:00:00Z"));
        assert_eq!(cat.state_of(r"D:\moved\a.txt"), Some(STATE_LOST));
        assert!(!cat.apply_id_hit(
            r"D:\moved\a.txt",
            &IdHit::Unreachable,
            "2026-02-01T00:00:00Z"
        ));
    }

    #[test]
    fn epoch_is_day_zero() {
        assert_eq!(days_from_civil(1970, 1, 1), 0);
        assert_eq!(civil_from_days(0), (1970, 1, 1));
        assert_eq!(stamp(0), "1970-01-01T00:00:00Z");
    }
}
