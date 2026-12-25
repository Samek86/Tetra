//! File tags: a Tetra-only `tags.json`, an in-memory index, and the chips the Tags column paints.
//!
//! Nothing here reads the disk while a row is painted. The index is an [`model::Snap`] replaced
//! when a tag changes; a folder of 100,000 files looks up a name in a map.

mod follow;
mod model;

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use crate::shell::{FileOp, OpOutcome, Undo};
use gpui::{App, AppContext, Context, Entity, Global, Subscription, Task};

pub(crate) use model::{COLOR_NAMES, Chip, Snap, tint_of};

use follow::Effect;
use model::{Catalog, RepairStep};

const SAVE_DELAY: Duration = Duration::from_millis(500);

struct GlobalTags(Entity<TagStore>);

impl Global for GlobalTags {}

/// The app-wide catalog. Tabs look tags up through [`snapshot`]; it saves itself.
pub(crate) struct TagStore {
    catalog: Catalog,
    snap: Arc<Snap>,
    path: Option<PathBuf>,
    /// The file has been read (always true without a file). Nothing is saved before then:
    /// that would overwrite every tag with only what this start has changed.
    loaded: bool,
    /// Set once the user changes something, so a late load is laid under it, not dropped.
    edited: bool,
    /// Changed since the last save that landed; quitting writes it first.
    dirty: bool,
    /// Bumped by every change, so a save that lands late doesn't clear a newer change.
    generation: u64,
    save_task: Option<Task<()>>,
    _quit: Option<Subscription>,
}

/// Writes the catalog whole or not at all, trying again through a brief lock. Background
/// threads only; it waits between tries.
fn write_tags(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension("json.tmp");
    let mut last = None;
    for attempt in 0..3 {
        match arke_core::fs::replace_file(path, &tmp, bytes.to_vec()) {
            Ok(()) => return Ok(()),
            Err(err) => last = Some(err),
        }
        if attempt < 2 {
            std::thread::sleep(Duration::from_secs(1));
        }
    }
    Err(last.expect("a failed write"))
}

impl TagStore {
    /// Create the catalog and read the file in the background. `path` is `None` to keep it in
    /// memory only (tests, benchmarks).
    pub(crate) fn init(path: Option<PathBuf>, cx: &mut App) -> Entity<Self> {
        let store = cx.new(|cx| Self {
            catalog: Catalog::default(),
            snap: Arc::new(Snap::default()),
            loaded: path.is_none(),
            path: path.clone(),
            edited: false,
            dirty: false,
            generation: 0,
            save_task: None,
            _quit: path
                .is_some()
                .then(|| cx.on_app_quit(Self::save_before_quit)),
        });
        cx.set_global(GlobalTags(store.clone()));
        let Some(path) = path else {
            return store;
        };
        // (catalog, wants saving, may save over the file)
        let (tx, rx) = flume::bounded::<(Catalog, bool, bool)>(1);
        let locale = crate::platform::sys::ui_locale();
        let spawned = std::thread::Builder::new()
            .name("tags-load".into())
            .spawn(move || {
                let loaded = match crate::settings::read_retry(&path) {
                    Ok(bytes) => String::from_utf8(bytes)
                        .ok()
                        .and_then(|text| Catalog::load(&text))
                        .map(|mut catalog| {
                            // A tags.json from before starter tags existed has none.
                            let seeded = catalog.seed_starters_if_needed(&locale);
                            (catalog, seeded, true)
                        }),
                    Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
                        Some((Catalog::starter(&locale), true, true))
                    }
                    Err(_) => None,
                };
                // A file that is there but can't be read is copied aside before anything
                // saves over it; when no copy could be made, nothing saves over it this run.
                let loaded = loaded.unwrap_or_else(|| {
                    if crate::settings::keep_unreadable_file(&path, "tags") {
                        (Catalog::starter(&locale), true, true)
                    } else {
                        (Catalog::starter(&locale), false, false)
                    }
                });
                let _ = tx.send(loaded);
            });
        if spawned.is_err() {
            store.update(cx, |store, cx| {
                store.finish_loading(Catalog::default(), false, false, cx);
            });
            return store;
        }
        if let Ok((catalog, seed, keep_saving)) = rx.recv_timeout(Duration::from_millis(60)) {
            store.update(cx, |store, cx| {
                store.finish_loading(catalog, seed, keep_saving, cx);
            });
            return store;
        }
        let weak = store.downgrade();
        cx.spawn(async move |cx| {
            if let Ok((catalog, seed, keep_saving)) = rx.recv_async().await {
                let _ = weak.update(cx, |store, cx| {
                    store.finish_loading(catalog, seed, keep_saving, cx);
                });
            }
        })
        .detach();
        store
    }

    /// The app-wide catalog; created in memory only if nothing set it up.
    pub(crate) fn global(cx: &mut App) -> Entity<Self> {
        match cx.try_global::<GlobalTags>() {
            Some(g) => g.0.clone(),
            None => Self::init(None, cx),
        }
    }

    fn finish_loading(
        &mut self,
        mut catalog: Catalog,
        seed: bool,
        keep_saving: bool,
        cx: &mut Context<Self>,
    ) {
        if !keep_saving {
            self.path = None;
        }
        if self.edited {
            catalog.absorb_early(std::mem::take(&mut self.catalog));
        }
        self.catalog = catalog;
        self.loaded = true;
        self.snap = Arc::new(self.catalog.snapshot());
        cx.notify();
        crate::workspace::redraw_explorers(cx);
        if seed {
            self.edited = true;
            self.dirty = true;
        }
        if self.dirty {
            self.schedule_save(cx);
        }
    }

    fn edit(&mut self, cx: &mut Context<Self>, f: impl FnOnce(&mut Catalog) -> bool) -> bool {
        if !f(&mut self.catalog) {
            return false;
        }
        self.edited = true;
        self.dirty = true;
        self.generation += 1;
        self.snap = Arc::new(self.catalog.snapshot());
        self.schedule_save(cx);
        cx.notify();
        true
    }

    fn schedule_save(&mut self, cx: &mut Context<Self>) {
        if self.path.is_none() || !self.loaded || !self.dirty {
            return;
        }
        self.save_task = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(SAVE_DELAY).await;
            let ready = this.update(cx, |store, _| {
                store
                    .path
                    .clone()
                    .map(|path| (path, store.catalog.to_bytes(), store.generation))
            });
            let Ok(Some((path, bytes, generation))) = ready else {
                return;
            };
            let written = cx
                .background_executor()
                .spawn(async move { write_tags(&path, &bytes) })
                .await;
            match written {
                Ok(()) => {
                    let _ = this.update(cx, |store, _| {
                        if store.generation == generation {
                            store.dirty = false;
                        }
                    });
                }
                // Still dirty: the next change, and quitting, try again.
                Err(err) => log::warn!("tags.json: {err}"),
            }
        }));
    }

    /// Quitting: a change still inside its save delay, or one whose save failed, is written
    /// before the process ends.
    fn save_before_quit(
        &mut self,
        cx: &mut Context<Self>,
    ) -> impl std::future::Future<Output = ()> + use<> {
        let ready = if self.loaded && self.dirty {
            self.path
                .clone()
                .map(|path| (path, self.catalog.to_bytes()))
        } else {
            None
        };
        let background = cx.background_executor().clone();
        async move {
            if let Some((path, bytes)) = ready
                && let Err(err) = background
                    .spawn(async move { write_tags(&path, &bytes) })
                    .await
            {
                log::warn!("tags.json: {err}");
            }
        }
    }

    pub(crate) fn snapshot(&self) -> Arc<Snap> {
        Arc::clone(&self.snap)
    }
}

/// `%APPDATA%\Tetra\tags.json`, or the portable data folder, next to the settings.
pub(crate) fn default_path() -> Option<PathBuf> {
    crate::paths::roaming_file("tags.json")
}

/// The chips to paint. Empty until the store exists.
pub(crate) fn snapshot(cx: &App) -> Arc<Snap> {
    cx.try_global::<GlobalTags>()
        .map_or_else(|| Arc::new(Snap::default()), |g| g.0.read(cx).snapshot())
}

/// Run `f` on the catalog and redraw every pane when it changed.
pub(crate) fn mutate(cx: &mut App, f: impl FnOnce(&mut Catalog) -> bool) -> bool {
    let changed = TagStore::global(cx).update(cx, |store, cx| store.edit(cx, f));
    if changed {
        crate::workspace::redraw_explorers(cx);
    }
    changed
}

/// A Tetra file operation finished. Copies, cancels and failures leave the tags where they were.
pub(crate) fn note_finished<E>(
    verb: &str,
    outcome: &Result<OpOutcome, E>,
    op: Option<&FileOp>,
    undo: Option<&Undo>,
    redo: Option<&FileOp>,
    cx: &mut App,
) {
    let Ok(outcome) = outcome else {
        return;
    };
    let outcome = *outcome;
    let effect = {
        let store = TagStore::global(cx);
        store.update(cx, |store, cx| {
            let mut effect = Effect {
                changed: false,
                reread: Vec::new(),
            };
            store.edit(cx, |cat| {
                effect = follow::apply_finished(cat, verb, outcome, op, undo, redo);
                effect.changed
            });
            effect
        })
    };
    if effect.changed {
        crate::workspace::redraw_explorers(cx);
    }
    if !effect.reread.is_empty() {
        reread(effect.reread, cx);
    }
}

/// The Recycle Bin page restored (`restore`) or purged these items. `from` is the original folder.
pub(crate) fn note_bin(
    restore: bool,
    items: &[(PathBuf, String)],
    to: Option<&Path>,
    cx: &mut App,
) {
    let items = items.to_vec();
    let to = to.map(Path::to_path_buf);
    let changed = TagStore::global(cx).update(cx, |store, cx| {
        store.edit(cx, |cat| {
            follow::apply_bin(cat, restore, &items, to.as_deref())
        })
    });
    if changed {
        crate::workspace::redraw_explorers(cx);
    }
    if restore {
        let paths: Vec<PathBuf> = items
            .iter()
            .map(|(from, name)| {
                to.as_ref()
                    .map_or_else(|| from.join(name), |dir| dir.join(name))
            })
            .collect();
        reread(paths, cx);
    }
}

/// A folder was renamed, including from Properties, which does not emit a file operation.
pub(crate) fn note_rename(from: &Path, to: &Path, cx: &mut App) {
    let from = from.to_path_buf();
    let to = to.to_path_buf();
    mutate(cx, |cat| {
        cat.retarget_tree(&from.display().to_string(), &to.display().to_string())
    });
}

/// The folder listing completed. Missing tagged names are opened by file id, off the UI thread,
/// and only for the tagged rows (at most 64), never for every file in the folder.
pub(crate) fn schedule_repair(folder: &Path, present: Vec<String>, cx: &mut App) {
    let folder_s = folder.display().to_string();
    if model::is_unc(&folder_s) {
        return;
    }
    let rows = TagStore::global(cx)
        .read(cx)
        .catalog
        .rows_in_folder(&folder_s);
    let plan = model::repair_plan(&folder_s, &present, &rows);
    if plan.is_empty() {
        return;
    }
    let root = model::volume_root(&folder_s);
    let (tx, rx) = flume::bounded::<Vec<Probe>>(1);
    let spawned = std::thread::Builder::new()
        .name("tags-repair".into())
        .spawn(move || {
            let probes = plan
                .into_iter()
                .map(|step| match step {
                    RepairStep::Lookup { path, fid } => Probe::Hit(
                        path,
                        follow::hit_of(&arke_platform::file_id::lookup(&root, &fid)),
                    ),
                    RepairStep::Note { path } => Probe::Seen(
                        path.clone(),
                        follow::identity_of(&arke_platform::file_id::read(Path::new(&path))),
                    ),
                })
                .collect();
            let _ = tx.send(probes);
        });
    if spawned.is_err() {
        return;
    }
    cx.spawn(async move |cx| {
        let Ok(probes) = rx.recv_async().await else {
            return;
        };
        cx.update(|cx| apply_probes(probes, cx));
    })
    .detach();
}

enum Probe {
    Hit(String, model::IdHit),
    Seen(String, model::Identity),
}

fn apply_probes(probes: Vec<Probe>, cx: &mut App) {
    let stamp = model::stamp_now();
    mutate(cx, |cat| {
        let mut changed = false;
        for probe in &probes {
            changed |= match probe {
                Probe::Hit(path, hit) => cat.apply_id_hit(path, hit, &stamp),
                Probe::Seen(path, id) => cat.note_identity(path, id, &stamp),
            };
        }
        changed
    });
}

/// Read file ids for paths that were just tagged or moved. A read that finds no id leaves the
/// stored one alone.
fn reread(paths: Vec<PathBuf>, cx: &mut App) {
    let (tx, rx) = flume::bounded::<Vec<(String, model::Identity)>>(1);
    let spawned = std::thread::Builder::new()
        .name("tags-id".into())
        .spawn(move || {
            let found = paths
                .into_iter()
                .map(|path| {
                    let id = follow::identity_of(&arke_platform::file_id::read(&path));
                    (path.display().to_string(), id)
                })
                .collect();
            let _ = tx.send(found);
        });
    if spawned.is_err() {
        return;
    }
    cx.spawn(async move |cx| {
        let Ok(found) = rx.recv_async().await else {
            return;
        };
        cx.update(|cx| {
            mutate(cx, |cat| {
                let mut changed = false;
                for (path, id) in &found {
                    changed |= cat.patch_identity(path, id);
                }
                changed
            });
        });
    })
    .detach();
}

/// Assign or clear tags from the menu. `paths` are the selection.
pub(crate) fn toggle(paths: &[PathBuf], id: u32, cx: &mut App) {
    let owned: Vec<String> = paths.iter().map(|p| p.display().to_string()).collect();
    let refs: Vec<&str> = owned.iter().map(String::as_str).collect();
    let (changed, missing) = {
        let store = TagStore::global(cx);
        store.update(cx, |store, cx| {
            let mut missing = Vec::new();
            let changed = store.edit(cx, |cat| {
                let changed = cat.toggle(&refs, id);
                if changed {
                    missing = cat.missing_ids(&refs);
                }
                changed
            });
            (changed, missing)
        })
    };
    if changed {
        crate::workspace::redraw_explorers(cx);
    }
    if !missing.is_empty() {
        reread(missing.into_iter().map(PathBuf::from).collect(), cx);
    }
}

pub(crate) fn clear(paths: &[PathBuf], cx: &mut App) {
    let owned: Vec<String> = paths.iter().map(|p| p.display().to_string()).collect();
    let refs: Vec<&str> = owned.iter().map(String::as_str).collect();
    mutate(cx, |cat| cat.clear(&refs));
}

/// Delete the tag definition and take it off every file.
pub(crate) fn delete(id: u32, cx: &mut App) {
    mutate(cx, |cat| cat.delete_tag(id));
}

/// Every tag, in menu order (the search panel's tag chips).
pub(crate) fn all_tags(cx: &App) -> Vec<Chip> {
    cx.try_global::<GlobalTags>()
        .map_or_default(|tags| tags.0.read(cx).catalog.all_tags())
}

/// Back to the five starter tags in the UI language (Settings › General › Settings data).
/// Files keep a starter tag they carry; every other tag is deleted and taken off its files
/// (`Catalog::reset_to_starters`).
pub(crate) fn reset_to_starters(cx: &mut App) {
    let locale = rust_i18n::locale().to_owned();
    mutate(cx, |cat| cat.reset_to_starters(&locale));
}

/// Paths that carry any name in `wants` (several names are ORed), with whether each is a folder.
pub(crate) fn tagged_paths(wants: &[String], cx: &App) -> Vec<(String, bool)> {
    cx.try_global::<GlobalTags>()
        .map_or_default(|tags| tags.0.read(cx).catalog.matching_items(wants))
}

/// Split `tag:name` terms out of a search box. Several names are ORed: any one of them
/// on the file is enough.
/// `tag:` with nothing after it stays in the text.
pub(crate) fn peel_terms(input: &str) -> (String, Vec<String>) {
    let mut rest = Vec::new();
    let mut tags = Vec::new();
    for token in search_tokens(input) {
        match tag_name(&token) {
            Some(name) => tags.push(name),
            None => rest.push(token),
        }
    }
    (rest.join(" "), tags)
}

/// The search-box term for `name`: quoted when the name has a space (`tag:"home notes"`).
pub(crate) fn term_for(name: &str) -> String {
    // A quote in a name can't be written in the box syntax; it is left out of the term.
    let name = name.replace('"', "");
    if name.chars().any(char::is_whitespace) {
        format!("tag:\"{name}\"")
    } else {
        format!("tag:{name}")
    }
}

/// `query` with `name`'s `tag:` term added, or taken out when it is already there (the
/// search panel's chips). Other words and terms keep their order.
pub(crate) fn toggle_term(query: &str, name: &str) -> String {
    let mut tokens = search_tokens(query);
    let before = tokens.len();
    tokens.retain(|token| tag_name(token).is_none_or(|found| !found.eq_ignore_ascii_case(name)));
    if tokens.len() == before {
        tokens.push(term_for(name));
    }
    tokens.join(" ")
}

/// The `tag:` terms in `input`, in order, and the text left: the search box shows them as
/// tokens beside the filter conditions (`explorer/search_tokens.rs`), so typing goes on after
/// them instead of into the last term. `finished_only`: a term still being typed (the last
/// one, with nothing after it) stays in the text.
pub(crate) fn take_terms(input: &str, finished_only: bool) -> (Vec<String>, String) {
    let tokens = search_tokens(input);
    let count = tokens.len();
    let typing = finished_only && !input.ends_with(char::is_whitespace);
    let mut terms = Vec::new();
    let mut rest = Vec::new();
    for (ix, token) in tokens.into_iter().enumerate() {
        let last = ix + 1 == count;
        if tag_name(&token).is_some() && !(typing && last) {
            terms.push(token);
        } else {
            rest.push(token);
        }
    }
    (terms, rest.join(" "))
}

fn search_tokens(input: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut current = String::new();
    let mut quoted = false;
    for ch in input.chars() {
        if ch == '"' {
            quoted = !quoted;
            current.push(ch);
            continue;
        }
        if ch.is_whitespace() && !quoted {
            if !current.is_empty() {
                out.push(std::mem::take(&mut current));
            }
        } else {
            current.push(ch);
        }
    }
    if !current.is_empty() {
        out.push(current);
    }
    out
}

fn tag_name(token: &str) -> Option<String> {
    let (key, value) = token.split_once(':')?;
    if !key.eq_ignore_ascii_case("tag") {
        return None;
    }
    let name = value.trim().trim_matches('"').trim();
    if name.is_empty() {
        return None;
    }
    Some(name.to_owned())
}

/// File names in `folder` whose chips include every name in `wants`.
pub(crate) fn names_with_tags(
    folder: &Path,
    entries: &[arke_core::Entry],
    wants: &[String],
    cx: &App,
) -> std::collections::HashSet<Arc<str>> {
    let snap = snapshot(cx);
    entries
        .iter()
        .filter(|entry| {
            let path = folder.join(&*entry.name);
            let Some(chips) = snap.of_path(&path.display().to_string()) else {
                return false;
            };
            wants.iter().all(|want| {
                chips
                    .iter()
                    .any(|chip| chip.name.eq_ignore_ascii_case(want))
            })
        })
        .map(|entry| Arc::clone(&entry.name))
        .collect()
}

/// Joined tag names for a tag sort, one per file that has a tag. Missing means no tags.
pub(crate) fn sort_keys(
    folder: &Path,
    entries: &[arke_core::Entry],
    cx: &App,
) -> std::collections::HashMap<Arc<str>, Arc<str>> {
    let snap = snapshot(cx);
    entries
        .iter()
        .filter_map(|entry| {
            let path = folder.join(&*entry.name);
            let chips = snap.of_path(&path.display().to_string())?;
            if chips.is_empty() {
                return None;
            }
            let key = chips
                .iter()
                .map(|chip| chip.name.as_ref())
                .collect::<Vec<_>>()
                .join("\u{1f}");
            Some((Arc::clone(&entry.name), Arc::<str>::from(key)))
        })
        .collect()
}

/// Make a tag (or reuse one of the same name) and put it on `paths`.
pub(crate) fn create_and_assign(name: &str, color: &str, paths: &[PathBuf], cx: &mut App) -> bool {
    let owned: Vec<String> = paths.iter().map(|p| p.display().to_string()).collect();
    let refs: Vec<&str> = owned.iter().map(String::as_str).collect();
    let name = name.to_owned();
    let color = color.to_owned();
    let missing = {
        let store = TagStore::global(cx);
        store.update(cx, |store, cx| {
            let mut missing = Vec::new();
            let changed = store.edit(cx, |cat| {
                let Some(id) = cat.create_tag(&name, &color) else {
                    return false;
                };
                cat.assign(&refs, id);
                missing = cat.missing_ids(&refs);
                true
            });
            changed.then_some(missing)
        })
    };
    let Some(missing) = missing else {
        return false;
    };
    crate::workspace::redraw_explorers(cx);
    if !missing.is_empty() {
        reread(missing.into_iter().map(PathBuf::from).collect(), cx);
    }
    true
}

pub(crate) fn menu_state(paths: &[PathBuf], cx: &App) -> (Vec<model::TagChoice>, bool) {
    let Some(global) = cx.try_global::<GlobalTags>() else {
        return (Vec::new(), false);
    };
    let owned: Vec<String> = paths.iter().map(|p| p.display().to_string()).collect();
    let refs: Vec<&str> = owned.iter().map(String::as_str).collect();
    global.0.read(cx).catalog.menu(&refs)
}

/// Folder key for the chips of the folder on screen.
pub(crate) fn folder_key(path: &Path) -> String {
    model::path_key(&path.display().to_string()).unwrap_or_default()
}

/// Whether `path` can take a tag.
pub(crate) fn eligible(path: &Path) -> bool {
    model::eligible(&path.display().to_string())
}

#[cfg(test)]
mod peel_tests {
    use super::{peel_terms, take_terms, toggle_term};

    #[test]
    fn tag_terms_leave_the_name_search() {
        let (rest, tags) = peel_terms(r#"report tag:Work tag:"home notes" type:image"#);
        assert_eq!(rest, "report type:image");
        assert_eq!(tags, ["Work", "home notes"]);
        let (rest, tags) = peel_terms("tag:");
        assert_eq!(rest, "tag:");
        assert!(tags.is_empty());
    }

    #[test]
    fn toggling_a_tag_term_adds_and_removes_it_beside_the_other_words() {
        // Added at the end, quoted when the name has a space; several tags are an AND.
        assert_eq!(toggle_term("report", "업무"), "report tag:업무");
        assert_eq!(
            toggle_term("report tag:업무", "home notes"),
            "report tag:업무 tag:\"home notes\""
        );
        // Taken out again, whatever its case, leaving the rest in order.
        assert_eq!(
            toggle_term("report tag:업무 type:image", "업무"),
            "report type:image"
        );
        assert_eq!(toggle_term(r#"tag:"Home Notes""#, "home notes"), "");
        assert_eq!(toggle_term("", "업무"), "tag:업무");
    }

    #[test]
    fn tag_terms_become_box_tokens_once_finished() {
        assert_eq!(
            take_terms(r#"report tag:업무 tag:"home notes""#, false),
            (
                vec!["tag:업무".into(), r#"tag:"home notes""#.into()],
                "report".into()
            )
        );
        // Still being typed: the last term stays in the text until a space ends it.
        assert_eq!(
            take_terms("report tag:업", true),
            (Vec::new(), "report tag:업".into())
        );
        assert_eq!(
            take_terms("report tag:업무 ", true),
            (vec!["tag:업무".into()], "report".into())
        );
    }
}
