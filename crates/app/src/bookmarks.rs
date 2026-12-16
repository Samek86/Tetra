// Derived from Samek86/grids (Maguro), MIT, © 2026 efww
//! One bookmark tree: groups, folder links and file links.
//!
//! The tree operations follow Maguro's favourites tree (tidy paths, groups, rename, delete,
//! drop zones). Later kinds (a special folder, a command, a URL) stay in `kind` and `extra`
//! so a file this version does not understand still round-trips.

use std::path::PathBuf;

use rust_i18n::t;
use serde::de::{self, Deserializer, MapAccess, Visitor};
use serde::ser::{SerializeMap, Serializer};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use crate::place_names::{self, Names};
use crate::settings::{Settings, SettingsStore};
use crate::shell::Place;

/// A node in the bookmark tree. A group has an empty path and does not launch anything.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Bookmark {
    pub(crate) name: String,
    pub(crate) path: String,
    pub(crate) file: bool,
    /// `command`, `url`, `rdp`, or a kind added later. Absent on a plain folder or file.
    pub(crate) kind: Option<String>,
    pub(crate) open: bool,
    pub(crate) children: Vec<Self>,
    /// Keys this version does not model (`server`, `item`, …), written back unchanged.
    pub(crate) extra: Map<String, Value>,
}

impl Bookmark {
    pub(crate) fn group(name: &str) -> Self {
        Self {
            name: name.to_owned(),
            path: String::new(),
            file: false,
            kind: None,
            open: true,
            children: Vec::new(),
            extra: Map::new(),
        }
    }

    pub(crate) fn leaf(path: &str, name: &str, file: bool) -> Self {
        Self {
            name: name.to_owned(),
            path: path.to_owned(),
            file,
            kind: None,
            open: false,
            children: Vec::new(),
            extra: Map::new(),
        }
    }

    /// A group has no path and is not a command, link, or remote desktop item.
    pub(crate) fn is_group(&self) -> bool {
        self.path.is_empty() && !self.launches()
    }

    /// A command, URL, or remote desktop: the bar leaves it alone.
    pub(crate) fn launches(&self) -> bool {
        self.kind.as_deref().is_some_and(kind_launches) || item_kind_launches(&self.extra)
    }

    pub(crate) fn is_file(&self) -> bool {
        self.file || self.kind.as_deref() == Some("file")
    }

    pub(crate) fn path_buf(&self) -> PathBuf {
        PathBuf::from(&self.path)
    }
}

fn kind_launches(kind: &str) -> bool {
    matches!(kind, "command" | "url" | "rdp")
}

fn item_kind_launches(extra: &Map<String, Value>) -> bool {
    extra
        .get("item")
        .and_then(|item| item.get("kind"))
        .and_then(Value::as_str)
        .is_some_and(kind_launches)
}

/// Path kept for navigation and for case-insensitive identity. Drive roots keep their slash.
pub(crate) fn tidy_path(path: &str) -> String {
    let trimmed = path.trim();
    let stripped = trimmed.trim_end_matches(['\\', '/']);
    if stripped.is_empty() {
        return String::new();
    }
    if stripped.ends_with(':') {
        format!("{stripped}\\")
    } else {
        stripped.to_owned()
    }
}

fn same_path(a: &str, b: &str) -> bool {
    tidy_path(a).eq_ignore_ascii_case(&tidy_path(b))
}

/// The name drawn on the bar. An empty stored name uses the path's last part.
pub(crate) fn label_of(node: &Bookmark) -> String {
    let name = node.name.trim();
    if !name.is_empty() {
        return name.to_owned();
    }
    if node.path.is_empty() {
        return String::new();
    }
    short_name(&node.path)
}

fn short_name(path: &str) -> String {
    let bare = path.trim_end_matches(['\\', '/']);
    bare.rsplit(['\\', '/']).next().unwrap_or(bare).to_owned()
}

pub(crate) fn node_ref<'a>(tree: &'a [Bookmark], id: &[usize]) -> Option<&'a Bookmark> {
    let (&index, rest) = id.split_first()?;
    let node = tree.get(index)?;
    if rest.is_empty() {
        Some(node)
    } else {
        node_ref(&node.children, rest)
    }
}

pub(crate) fn node_mut<'a>(tree: &'a mut [Bookmark], id: &[usize]) -> Option<&'a mut Bookmark> {
    let (&index, rest) = id.split_first()?;
    let node = tree.get_mut(index)?;
    if rest.is_empty() {
        Some(node)
    } else {
        node_mut(&mut node.children, rest)
    }
}

/// What a node is, apart from where it sits: captured when an edit or a menu opens on
/// it, so the commit can tell whether the index path still names the same node.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Identity {
    label: String,
    path: String,
    group: bool,
    file: bool,
}

impl Identity {
    pub(crate) fn new(label: String, path: String, group: bool, file: bool) -> Self {
        Self {
            label,
            path,
            group,
            file,
        }
    }

    fn matches(&self, node: &Bookmark) -> bool {
        self.label == label_of(node)
            && self.path == node.path
            && self.group == node.is_group()
            && self.file == node.is_file()
    }
}

/// The identity of `node`, for a later [`resolve_id`].
pub(crate) fn identity_of(node: &Bookmark) -> Identity {
    Identity::new(
        label_of(node),
        node.path.clone(),
        node.is_group(),
        node.is_file(),
    )
}

/// Where the node captured as `id` + `identity` sits in `tree` now. Index paths shift
/// when another window (or the bar) inserts or deletes a node while an edit or menu is
/// open, so committing by the captured path alone can rename, edit or delete a
/// different bookmark. The captured path wins while it still holds that node; failing
/// that, a single node in the tree with that identity is it; anything else (gone, or
/// indistinguishable duplicates) is `None`, and the caller drops the edit.
pub(crate) fn resolve_id(
    tree: &[Bookmark],
    id: &[usize],
    identity: &Identity,
) -> Option<Vec<usize>> {
    fn walk(
        nodes: &[Bookmark],
        prefix: &[usize],
        identity: &Identity,
        found: &mut Vec<Vec<usize>>,
    ) {
        for (index, node) in nodes.iter().enumerate() {
            let mut id = prefix.to_vec();
            id.push(index);
            if identity.matches(node) {
                found.push(id.clone());
            }
            walk(&node.children, &id, identity, found);
        }
    }
    if node_ref(tree, id).is_some_and(|node| identity.matches(node)) {
        return Some(id.to_vec());
    }
    let mut found = Vec::new();
    walk(tree, &[], identity, &mut found);
    match found.as_slice() {
        [only] => Some(only.clone()),
        _ => None,
    }
}

/// Most bookmark nodes a settings file may bring in, and how deep groups may nest. The tree
/// is walked recursively and cloned for the bar and the manager, so an imported or corrupt
/// file with an unbounded tree would slow every frame and risk the stack on a deep one.
/// Far above a hand-kept tree; enforced when settings are read.
pub(crate) const BOOKMARKS_MAX: usize = 10_000;
pub(crate) const BOOKMARK_DEPTH_MAX: usize = 32;

/// Trims `tree` to [`BOOKMARKS_MAX`] nodes (in tree order) and [`BOOKMARK_DEPTH_MAX`]
/// levels of nesting, dropping what is past either. Whether anything was dropped.
pub(crate) fn cap_tree(tree: &mut Vec<Bookmark>) -> bool {
    fn cap_nodes(nodes: &mut Vec<Bookmark>, budget: &mut usize, depth: usize) -> bool {
        let mut truncated = false;
        nodes.retain_mut(|_| {
            if *budget == 0 {
                truncated = true;
                return false;
            }
            *budget -= 1;
            true
        });
        for node in nodes.iter_mut() {
            if depth >= BOOKMARK_DEPTH_MAX {
                if !node.children.is_empty() {
                    truncated = true;
                    node.children.clear();
                }
            } else {
                truncated |= cap_nodes(&mut node.children, budget, depth + 1);
            }
        }
        truncated
    }
    let mut budget = BOOKMARKS_MAX;
    cap_nodes(tree, &mut budget, 1)
}

/// Whether a folder or file link already uses `path`.
pub(crate) fn contains_path(tree: &[Bookmark], path: &str) -> bool {
    let path = tidy_path(path);
    if path.is_empty() {
        return false;
    }
    tree.iter().any(|node| {
        (!node.path.is_empty() && !node.launches() && same_path(&node.path, &path))
            || (node.is_group() && contains_path(&node.children, &path))
    })
}

/// Adds every node of `src` that `dst` does not already hold, groups merging by label
/// into the group of that name. For a tree built before the settings file was read (on
/// the defaults, so it can only have additions) meeting the file's tree: the additions
/// join it instead of replacing it.
pub(crate) fn merge_missing(dst: &mut Vec<Bookmark>, src: &[Bookmark]) {
    fn held(tree: &[Bookmark], node: &Bookmark) -> bool {
        tree.iter().any(|other| {
            (label_of(other) == label_of(node)
                && other.path == node.path
                && other.kind == node.kind
                && other.file == node.file)
                || held(&other.children, node)
        })
    }
    for node in src {
        if node.is_group() {
            match dst
                .iter_mut()
                .find(|other| other.is_group() && label_of(other) == label_of(node))
            {
                Some(group) => merge_missing(&mut group.children, &node.children),
                None => dst.push(node.clone()),
            }
        } else if !held(dst, node) {
            dst.push(node.clone());
        }
    }
}

/// The id of the link using `path`, wherever it sits, or `None`.
pub(crate) fn find_id(tree: &[Bookmark], path: &str) -> Option<Vec<usize>> {
    fn walk(nodes: &[Bookmark], prefix: &[usize], path: &str) -> Option<Vec<usize>> {
        for (index, node) in nodes.iter().enumerate() {
            let mut id = prefix.to_vec();
            id.push(index);
            if !node.path.is_empty() && !node.launches() && same_path(&node.path, path) {
                return Some(id);
            }
            if node.is_group()
                && let Some(found) = walk(&node.children, &id, path)
            {
                return Some(found);
            }
        }
        None
    }
    let path = tidy_path(path);
    if path.is_empty() {
        return None;
    }
    walk(tree, &[], &path)
}

/// Appends a named link under `parent` (empty is the root). A blank path, one already in the
/// tree, or a parent that is not a group is refused.
pub(crate) fn add_in_group(
    tree: &mut Vec<Bookmark>,
    parent: &[usize],
    path: &str,
    name: &str,
    file: bool,
) -> bool {
    let path = tidy_path(path);
    if path.is_empty() || contains_path(tree, &path) {
        return false;
    }
    insert_child(
        tree,
        parent,
        usize::MAX,
        Bookmark::leaf(&path, name.trim(), file),
    )
    .is_some()
}

/// Every group as `(id, label, depth)`, in tree order, for a picker that indents by depth.
pub(crate) fn group_list(tree: &[Bookmark]) -> Vec<(Vec<usize>, String, usize)> {
    fn walk(nodes: &[Bookmark], prefix: &[usize], out: &mut Vec<(Vec<usize>, String, usize)>) {
        for (index, node) in nodes.iter().enumerate() {
            if !node.is_group() {
                continue;
            }
            let mut id = prefix.to_vec();
            id.push(index);
            out.push((id.clone(), label_of(node), prefix.len()));
            walk(&node.children, &id, out);
        }
    }
    let mut out = Vec::new();
    walk(tree, &[], &mut out);
    out
}

/// Removes every link of `path`, including inside groups. Returns whether one was removed.
pub(crate) fn remove_path(tree: &mut Vec<Bookmark>, path: &str) -> bool {
    let path = tidy_path(path);
    if path.is_empty() {
        return false;
    }
    walk_remove(tree, &path)
}

fn walk_remove(nodes: &mut Vec<Bookmark>, path: &str) -> bool {
    let mut removed = false;
    nodes.retain(|node| {
        let drop = !node.path.is_empty() && !node.launches() && same_path(&node.path, path);
        if drop {
            removed = true;
        }
        !drop
    });
    for node in nodes.iter_mut() {
        if node.is_group() && walk_remove(&mut node.children, path) {
            removed = true;
        }
    }
    removed
}

/// Adds `path` to the tree's root, or removes it when it is already there. `file`
/// marks a file. Returns whether it is there afterwards. The menus toggle through
/// the settings' pin/unpin, which also knows the derived known folders.
#[cfg(test)]
pub(crate) fn toggle_on_bar(tree: &mut Vec<Bookmark>, path: &str, file: bool) -> bool {
    if contains_path(tree, path) {
        remove_path(tree, path);
        false
    } else {
        add_named(tree, path, "", file)
    }
}

/// Appends a link at the root. A blank path or one already in the tree is refused.
pub(crate) fn add_named(tree: &mut Vec<Bookmark>, path: &str, name: &str, file: bool) -> bool {
    let path = tidy_path(path);
    if path.is_empty() || contains_path(tree, &path) {
        return false;
    }
    tree.push(Bookmark::leaf(&path, name.trim(), file));
    true
}

/// Puts folder links under `parent` (empty is the root), at `at`. Duplicates are skipped.
pub(crate) fn add_links(tree: &mut Vec<Bookmark>, parent: &[usize], at: usize, paths: &[PathBuf]) {
    let mut at = at;
    for path in paths {
        let path = tidy_path(&path.to_string_lossy());
        if path.is_empty() || contains_path(tree, &path) {
            continue;
        }
        let Some(index) = insert_child(tree, parent, at, Bookmark::leaf(&path, "", false)) else {
            continue;
        };
        at = index + 1;
    }
}

/// Inserts a group and returns its id.
pub(crate) fn insert_group(
    tree: &mut Vec<Bookmark>,
    parent: &[usize],
    index: usize,
    name: &str,
) -> Option<Vec<usize>> {
    let name: String = name.trim().chars().take(80).collect();
    if name.is_empty() {
        return None;
    }
    let index = insert_child(tree, parent, index, Bookmark::group(&name))?;
    let mut id = parent.to_vec();
    id.push(index);
    Some(id)
}

pub(crate) fn rename_at(tree: &mut [Bookmark], id: &[usize], name: &str) -> bool {
    let name = name.trim();
    if name.is_empty() {
        return false;
    }
    let Some(node) = node_mut(tree, id) else {
        return false;
    };
    node.name = name.chars().take(80).collect();
    true
}

pub(crate) fn delete_at(tree: &mut Vec<Bookmark>, id: &[usize]) -> bool {
    take_node(tree, id).is_some()
}

/// Opens or closes a group. A link has no disclosure state.
pub(crate) fn set_open(tree: &mut [Bookmark], id: &[usize], open: bool) -> bool {
    let Some(node) = node_mut(tree, id) else {
        return false;
    };
    if !node.is_group() {
        return false;
    }
    node.open = open;
    true
}

/// Moves `from` to the end of `parent`. An empty `parent` is the root.
/// The node's id afterwards, or `None` when the move is not allowed (into itself, or not a group).
pub(crate) fn move_into(
    tree: &mut Vec<Bookmark>,
    from: &[usize],
    parent: &[usize],
) -> Option<Vec<usize>> {
    if from.is_empty() || parent.starts_with(from) {
        return None;
    }
    if !parent.is_empty() && !is_group_id(tree, parent) {
        return None;
    }
    if parent.is_empty() {
        let end = tree.len().checked_sub(1)?;
        if from == [end] {
            return Some(vec![end]);
        }
        return apply_drop(tree, from, &[end], 2);
    }
    let len = child_len(tree, parent);
    if from.len() == parent.len() + 1 && from.starts_with(parent) && from[parent.len()] + 1 == len {
        return Some(from.to_vec());
    }
    apply_drop(tree, from, parent, 1)
}

/// The stored bookmark tree, or an empty one when settings have none yet.
pub(crate) fn load(cx: &gpui::App) -> Vec<Bookmark> {
    SettingsStore::try_global(cx)
        .and_then(|store| store.read(cx).settings.bookmarks.clone())
        .unwrap_or_default()
}

/// Sets a link's name and path. A group has no path to edit.
pub(crate) fn edit_at(tree: &mut [Bookmark], id: &[usize], name: &str, path: &str) -> bool {
    let name = name.trim();
    let path = tidy_path(path);
    if name.is_empty() || path.is_empty() {
        return false;
    }
    let Some(node) = node_mut(tree, id) else {
        return false;
    };
    if node.is_group() {
        return false;
    }
    node.name = name.chars().take(80).collect();
    node.path = path;
    true
}

/// Every group, as `(id, label)`, except `skip` and anything inside it.
pub(crate) fn group_targets(tree: &[Bookmark], skip: &[usize]) -> Vec<(Vec<usize>, String)> {
    fn walk(
        nodes: &[Bookmark],
        prefix: &[usize],
        skip: &[usize],
        out: &mut Vec<(Vec<usize>, String)>,
    ) {
        for (index, node) in nodes.iter().enumerate() {
            if !node.is_group() {
                continue;
            }
            let mut id = prefix.to_vec();
            id.push(index);
            if id.as_slice() == skip || (!skip.is_empty() && id.starts_with(skip)) {
                continue;
            }
            out.push((id.clone(), label_of(node)));
            walk(&node.children, &id, skip, out);
        }
    }
    let mut out = Vec::new();
    walk(tree, &[], skip, &mut out);
    out
}

/// `zone`: 0 before `onto`, 1 into `onto` when it is a group, 2 after `onto`.
/// On success, the moved node's id afterwards.
pub(crate) fn apply_drop(
    tree: &mut Vec<Bookmark>,
    from: &[usize],
    onto: &[usize],
    zone: u8,
) -> Option<Vec<usize>> {
    if from.is_empty() || onto.is_empty() || from == onto || onto.starts_with(from) {
        return None;
    }
    let into = zone == 1 && is_group_id(tree, onto);
    let parent: Vec<usize> = if into {
        onto.to_vec()
    } else {
        onto[..onto.len() - 1].to_vec()
    };
    let mut index = if into {
        child_len(tree, onto)
    } else if zone == 0 {
        onto[onto.len() - 1]
    } else {
        onto[onto.len() - 1] + 1
    };
    if from[..from.len() - 1] == parent[..] && from[from.len() - 1] < index {
        index -= 1;
    }
    let mut next = tree.clone();
    let node = take_node(&mut next, from)?;
    let parent = adjust(&parent, from).unwrap_or(parent);
    let index = index.min(child_len(&next, &parent));
    insert_child(&mut next, &parent, index, node)?;
    *tree = next;
    let mut id = parent;
    id.push(index);
    Some(id)
}

/// Top quarter / middle / bottom quarter of a row. A leaf has no middle.
pub(crate) fn drop_zone(group: bool, y: i32, height: i32) -> u8 {
    if height <= 0 {
        return 2;
    }
    if !group {
        return if y < height / 2 { 0 } else { 2 };
    }
    if y < height / 4 {
        0
    } else if y >= height * 3 / 4 {
        2
    } else {
        1
    }
}

fn is_group_id(tree: &[Bookmark], id: &[usize]) -> bool {
    node_ref(tree, id).is_some_and(Bookmark::is_group)
}

fn child_len(tree: &[Bookmark], parent: &[usize]) -> usize {
    if parent.is_empty() {
        return tree.len();
    }
    node_ref(tree, parent).map_or(0, |node| node.children.len())
}

fn insert_child(
    tree: &mut Vec<Bookmark>,
    parent: &[usize],
    index: usize,
    node: Bookmark,
) -> Option<usize> {
    fn rec(
        nodes: &mut Vec<Bookmark>,
        parent: &[usize],
        index: usize,
        node: Bookmark,
    ) -> Option<usize> {
        if parent.is_empty() {
            let index = index.min(nodes.len());
            nodes.insert(index, node);
            return Some(index);
        }
        let (&index_at, rest) = parent.split_first()?;
        let parent_node = nodes.get_mut(index_at)?;
        if !parent_node.is_group() {
            return None;
        }
        rec(&mut parent_node.children, rest, index, node)
    }
    rec(tree, parent, index, node)
}

fn take_node(tree: &mut Vec<Bookmark>, id: &[usize]) -> Option<Bookmark> {
    fn rec(nodes: &mut Vec<Bookmark>, parent: &[usize], index: usize) -> Option<Bookmark> {
        if parent.is_empty() {
            return (index < nodes.len()).then(|| nodes.remove(index));
        }
        let (&parent_at, rest) = parent.split_first()?;
        let parent_node = nodes.get_mut(parent_at)?;
        rec(&mut parent_node.children, rest, index)
    }
    let (&index, parent) = id.split_last()?;
    rec(tree, parent, index)
}

fn adjust(path: &[usize], removed: &[usize]) -> Option<Vec<usize>> {
    if !removed.is_empty() && path.starts_with(removed) {
        return None;
    }
    let mut out = path.to_vec();
    let depth = removed.len().saturating_sub(1);
    if !removed.is_empty()
        && path.len() > depth
        && removed[..depth] == path[..depth]
        && removed[depth] < path[depth]
    {
        out[depth] -= 1;
    }
    Some(out)
}

const KNOWN: &[&str] = &["name", "path", "file", "open", "children", "kind"];

impl Serialize for Bookmark {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = self.extra.clone();
        for key in KNOWN {
            map.remove(*key);
        }
        if !self.name.is_empty() {
            map.insert("name".into(), json!(self.name));
        }
        if !self.path.is_empty() {
            map.insert("path".into(), json!(self.path));
        }
        if self.file {
            map.insert("file".into(), json!(true));
        }
        if self.kind.is_some() {
            map.insert("kind".into(), json!(self.kind));
        }
        if self.is_group() && !self.open {
            map.insert("open".into(), json!(false));
        }
        if !self.children.is_empty() {
            map.insert("children".into(), json!(self.children));
        }
        let mut out = serializer.serialize_map(Some(map.len()))?;
        for (key, value) in &map {
            out.serialize_entry(key, value)?;
        }
        out.end()
    }
}

impl<'de> Deserialize<'de> for Bookmark {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct BookmarkVisitor;

        impl<'de> Visitor<'de> for BookmarkVisitor {
            type Value = Bookmark;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("a bookmark object")
            }

            fn visit_map<A: MapAccess<'de>>(self, mut access: A) -> Result<Bookmark, A::Error> {
                let mut extra = Map::new();
                while let Some((key, value)) = access.next_entry::<String, Value>()? {
                    extra.insert(key, value);
                }
                bookmark_from_map(extra).ok_or_else(|| de::Error::custom("empty bookmark"))
            }
        }

        deserializer.deserialize_map(BookmarkVisitor)
    }
}

fn bookmark_from_map(mut extra: Map<String, Value>) -> Option<Bookmark> {
    let name = take_string(&mut extra, "name");
    let path = tidy_path(&take_string(&mut extra, "path"));
    let file = extra
        .remove("file")
        .and_then(|value| value.as_bool())
        .unwrap_or(false);
    let kind = extra
        .remove("kind")
        .and_then(|value| value.as_str().map(str::to_owned));
    let children: Vec<Bookmark> = extra
        .remove("children")
        .and_then(|value| value.as_array().cloned())
        .map_or(Vec::new(), |nodes| {
            nodes
                .into_iter()
                .filter_map(|node| serde_json::from_value(node).ok())
                .collect()
        });
    let open = extra
        .remove("open")
        .and_then(|value| value.as_bool())
        .unwrap_or(true);
    if path.is_empty()
        && name.is_empty()
        && children.is_empty()
        && kind.is_none()
        && extra.is_empty()
    {
        return None;
    }
    let mut node = Bookmark {
        name,
        path,
        file,
        kind,
        open,
        children,
        extra,
    };
    if !node.is_group() {
        node.open = false;
    }
    Some(node)
}

fn take_string(map: &mut Map<String, Value>, key: &str) -> String {
    map.remove(key)
        .and_then(|value| value.as_str().map(ToOwned::to_owned))
        .unwrap_or_default()
        .trim()
        .to_owned()
}

/// The favorites the sidebar used to show, as one group of folder links, or nothing when there
/// were none. The links keep their old order and names.
pub(crate) fn from_legacy(tiles: &[PathBuf], pinned: &[PathBuf], names: &Names) -> Vec<Bookmark> {
    let mut links = Vec::new();
    for path in tiles.iter().chain(pinned) {
        let name = place_names::shown_name(names, path).unwrap_or_default();
        add_named(&mut links, &path.to_string_lossy(), &name, false);
    }
    if links.is_empty() {
        return Vec::new();
    }
    let mut group = Bookmark::group(t!("bookmarks.previous_favorites").as_ref());
    group.children = links;
    vec![group]
}

/// The name the one-time copy of the old favorites was given, in every UI language
/// (`bookmarks.previous_favorites`): a root group still called that is that copy, not a
/// group the user made, so unifying the favorites may take its old-favorite links back out.
const PREVIOUS_FAVORITES: [&str; 10] = [
    "Previous favorites",
    "以前のお気に入り",
    "이전 즐겨찾기",
    "先前的最愛",
    "以前的收藏夹",
    "Frühere Favoriten",
    "Favoritos anteriores",
    "Anciens favoris",
    "Favoritos anteriores",
    "Прежнее избранное",
];

/// A root link to a folder: what the sidebar's tiles and list and Home's top section show.
/// File links and launchers at the root are favorites too, but they are not folder tiles.
pub(crate) fn is_loose_folder(node: &Bookmark) -> bool {
    !node.is_group() && !node.is_file() && !node.launches() && !node.path.is_empty()
}

/// The root folder links, in tree order.
pub(crate) fn loose_folders(tree: &[Bookmark]) -> Vec<PathBuf> {
    tree.iter()
        .filter(|node| is_loose_folder(node))
        .map(Bookmark::path_buf)
        .collect()
}

/// Merges the old home/sidebar favorites (`legacy`, in their order, with their names) into
/// the one tree: a folder already in the tree stays where the user put it (a name it lacks
/// is filled in), a folder only in the auto-made "Previous favorites" group comes back to
/// the root, and any other old favorite is appended at the root. Nothing is duplicated.
pub(crate) fn unify_legacy(tree: &mut Vec<Bookmark>, legacy: &[PathBuf], names: &Names) {
    // `same_path` as a key, so each lookup below is one map probe instead of a
    // scan of the tree: a settings file can carry thousands of both, and the
    // scans made reading it quadratic.
    let legacy_keys: std::collections::HashSet<String> = legacy
        .iter()
        .map(|path| unify_path_key(&path.to_string_lossy()))
        .collect();
    // Take the old favorites out of the auto-made group first, keeping their nodes (and
    // any name or extra keys they carry); what else the user put in it stays.
    let mut rescued: Vec<Option<Bookmark>> = Vec::new();
    if let Some(at) = tree
        .iter()
        .position(|node| node.is_group() && PREVIOUS_FAVORITES.contains(&node.name.trim()))
    {
        let mut kept = Vec::new();
        for child in std::mem::take(&mut tree[at].children) {
            if !child.is_group() && legacy_keys.contains(&unify_path_key(&child.path)) {
                rescued.push(Some(child));
            } else {
                kept.push(child);
            }
        }
        tree[at].children = kept;
        if tree[at].children.is_empty() {
            tree.remove(at);
        }
    }
    // Where each link already in the tree sits, first one winning, as
    // `find_id` finds it; kept current as links are appended below.
    let mut in_tree: std::collections::HashMap<String, Vec<usize>> =
        std::collections::HashMap::new();
    index_links(tree, &[], &mut in_tree);
    let mut rescued_at: std::collections::HashMap<String, std::collections::VecDeque<usize>> =
        std::collections::HashMap::new();
    for (at, node) in rescued.iter().enumerate() {
        if let Some(node) = node {
            rescued_at
                .entry(unify_path_key(&node.path))
                .or_default()
                .push_back(at);
        }
    }
    for path in legacy {
        let text = path.to_string_lossy();
        let key = unify_path_key(&text);
        if let Some(at) = rescued_at
            .get_mut(&key)
            .and_then(std::collections::VecDeque::pop_front)
            && let Some(mut node) = rescued[at].take()
        {
            if node.name.trim().is_empty()
                && let Some(name) = place_names::shown_name(names, path)
            {
                node.name = name;
            }
            if !node.path.is_empty() && !node.launches() {
                in_tree.entry(key).or_insert_with(|| vec![tree.len()]);
            }
            tree.push(node);
            continue;
        }
        if let Some(id) = (!key.is_empty())
            .then(|| in_tree.get(&key).cloned())
            .flatten()
        {
            if let Some(node) = node_mut(tree, &id)
                && node.name.trim().is_empty()
                && let Some(name) = place_names::shown_name(names, path)
            {
                node.name = name;
            }
        } else {
            // As `add_named`: a blank path is refused, the rest appended.
            let tidy = tidy_path(&text);
            if !tidy.is_empty() {
                let name = place_names::shown_name(names, path).unwrap_or_default();
                in_tree.insert(key, vec![tree.len()]);
                tree.push(Bookmark::leaf(&tidy, name.trim(), false));
            }
        }
    }
    // Rescued links the legacy list no longer names (removed there since) go back to the
    // root rather than being lost.
    tree.extend(rescued.into_iter().flatten());
}

/// Moves the leaf at `id` to card `to` among its parent's leaf cards (folder and file
/// links, in order; groups and launchers between them keep their places as far as the
/// move allows). For Home's cards, which reorder inside their group only.
pub(crate) fn move_leaf_to_card(tree: &mut Vec<Bookmark>, id: &[usize], to: usize) -> bool {
    let Some((&index, parent)) = id.split_last() else {
        return false;
    };
    let parent = parent.to_vec();
    let cards: Vec<usize> = match group_children(tree, &parent) {
        Some(children) => children
            .iter()
            .enumerate()
            .filter(|(_, node)| !node.is_group() && !node.launches() && !node.path.is_empty())
            .map(|(ix, _)| ix)
            .collect(),
        None => return false,
    };
    let Some(from_card) = cards.iter().position(|&ix| ix == index) else {
        return false;
    };
    let to = to.min(cards.len().saturating_sub(1));
    if from_card == to {
        return true;
    }
    // The child index the leaf ends at: the card it takes the place of, counted after
    // the leaf itself is taken out.
    let target = cards[to];
    let Some(node) = take_node(tree, id) else {
        return false;
    };
    // Inserting at the target card's old index puts the leaf in its card place,
    // whether it came from before it (the target shifted down) or after it.
    insert_child(tree, &parent, target, node).is_some()
}

/// Fills `bookmarks` once, from the favorites the sidebar was showing, when a loaded file has
/// none. An explicit list (including an empty one) is left alone. Called again does nothing.
pub(crate) fn ensure(cx: &mut gpui::App, places: &[Place]) {
    let store = SettingsStore::global(cx);
    let ready = {
        let state = store.read(cx);
        let settings = &state.settings;
        state.loaded
            && settings.bookmarks.is_none()
            && !places.is_empty()
            && (settings.favorites.is_some() || !settings.pinned.is_empty())
    };
    if !ready {
        return;
    }
    let places = places.to_vec();
    store.update(cx, |store, cx| {
        store.update(|settings| seed_if_absent(settings, &places), cx);
    });
}

fn seed_if_absent(settings: &mut Settings, _places: &[Place]) {
    if settings.bookmarks.is_some() {
        return;
    }
    // The old favorites merge into the one tree at the root, in their order. Known
    // folders the sidebar derives (favorites still None) are not a stored choice
    // and stay derived.
    settings.unify_favorites();
    if settings.bookmarks.is_none() && settings.favorites.is_some() {
        settings.bookmarks = Some(Vec::new());
    }
}

/// The node's children when `parent` is a group. The root when `parent` is empty.
pub(crate) fn group_children<'a>(tree: &'a [Bookmark], parent: &[usize]) -> Option<&'a [Bookmark]> {
    if parent.is_empty() {
        return Some(tree);
    }
    let node = node_ref(tree, parent)?;
    node.is_group().then_some(node.children.as_slice())
}

fn index_links(
    nodes: &[Bookmark],
    prefix: &[usize],
    out: &mut std::collections::HashMap<String, Vec<usize>>,
) {
    for (index, node) in nodes.iter().enumerate() {
        let mut id = prefix.to_vec();
        id.push(index);
        if !node.path.is_empty() && !node.launches() {
            out.entry(unify_path_key(&node.path))
                .or_insert_with(|| id.clone());
        }
        if node.is_group() {
            index_links(&node.children, &id, out);
        }
    }
}

/// `same_path` as a key for the unify merge's map probes.
fn unify_path_key(path: &str) -> String {
    tidy_path(path).to_ascii_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tidy_path_keeps_a_drive_root_and_drops_a_trailing_slash() {
        assert_eq!(tidy_path(r"  D:  "), r"D:\");
        assert_eq!(tidy_path(r"D:\"), r"D:\");
        assert_eq!(tidy_path(r"C:\Work\"), r"C:\Work");
        assert_eq!(tidy_path("  "), "");
    }

    #[test]
    fn toggling_adds_a_link_and_removes_it_again() {
        let mut tree = Vec::new();
        assert!(toggle_on_bar(&mut tree, r"C:\Work", false));
        assert!(contains_path(&tree, r"c:\work\"));
        assert!(!toggle_on_bar(&mut tree, r"C:\Work", false));
        assert!(tree.is_empty());
        let mut group = Bookmark::group("Keep");
        group
            .children
            .push(Bookmark::leaf(r"C:\Notes.txt", "", true));
        tree.push(group);
        assert!(remove_path(&mut tree, r"C:\Notes.txt"));
        assert!(tree[0].children.is_empty());
    }

    #[test]
    fn a_path_is_kept_once_ignoring_case() {
        let mut tree = Vec::new();
        assert!(add_named(&mut tree, r"C:\Work", "Work", false));
        assert!(!add_named(&mut tree, r"c:\work\", "", false));
        assert!(add_named(&mut tree, r"C:\Notes.txt", "", true));
        assert_eq!(tree.len(), 2);
        assert!(tree[1].file);
        assert!(contains_path(&tree, r"C:\WORK"));
    }

    #[test]
    fn a_link_is_found_and_added_inside_a_group() {
        let mut tree = vec![Bookmark::group("Work"), Bookmark::group("Media")];
        assert!(add_in_group(&mut tree, &[0], r"C:\Docs", "Docs", false));
        assert!(add_in_group(&mut tree, &[], r"C:\Notes.txt", "", true));
        assert!(!add_in_group(&mut tree, &[1], r"c:\docs\", "", false));
        assert_eq!(find_id(&tree, r"C:\DOCS"), Some(vec![0, 0]));
        assert_eq!(find_id(&tree, r"C:\Notes.txt"), Some(vec![2]));
        assert_eq!(find_id(&tree, r"C:\Missing"), None);
        let groups = group_list(&tree);
        assert_eq!(groups.len(), 2);
        assert_eq!(groups[0].1, "Work");
        assert_eq!(groups[0].2, 0);
    }

    #[test]
    fn groups_rename_and_delete() {
        let mut tree = Vec::new();
        let group = insert_group(&mut tree, &[], 0, "Places").unwrap();
        assert!(add_named(&mut tree, r"C:\A", "", false));
        add_links(&mut tree, &group, usize::MAX, &[PathBuf::from(r"C:\B")]);
        assert_eq!(tree[0].children.len(), 1);
        assert!(rename_at(&mut tree, &group, "  Desk  "));
        assert_eq!(tree[0].name, "Desk");
        let long = "n".repeat(90);
        assert!(rename_at(&mut tree, &group, &long));
        assert_eq!(tree[0].name.chars().count(), 80);
        assert!(!rename_at(&mut tree, &group, "   "));
        assert!(delete_at(&mut tree, &group));
        assert_eq!(tree.len(), 1);
        assert_eq!(tree[0].path, r"C:\A");
    }

    #[test]
    fn a_node_moves_into_another_group_or_the_root() {
        let mut tree = vec![Bookmark::group("Places"), Bookmark::group("Other")];
        add_links(&mut tree, &[0], 0, &[PathBuf::from(r"C:\A")]);
        let moved = move_into(&mut tree, &[0, 0], &[1]).unwrap();
        assert_eq!(moved, vec![1, 0]);
        assert!(tree[0].children.is_empty());
        assert_eq!(tree[1].children[0].path, r"C:\A");
        let rooted = move_into(&mut tree, &[1, 0], &[]).unwrap();
        assert_eq!(tree[rooted[0]].path, r"C:\A");
        assert!(tree[1].children.is_empty());
        assert!(
            move_into(&mut tree, &[0], &[0]).is_none(),
            "not into itself"
        );
        assert!(set_open(&mut tree, &[0], false));
        assert!(!tree[0].open);
        assert!(!set_open(&mut tree, &rooted, true));
    }

    #[test]
    fn a_link_can_be_edited_and_a_group_lists_other_groups() {
        let mut tree = Vec::new();
        let group = insert_group(&mut tree, &[], 0, "Places").unwrap();
        assert!(add_named(&mut tree, r"C:\A", "A", false));
        assert!(edit_at(&mut tree, &[1], "Notes", r"C:\Notes\"));
        assert_eq!(tree[1].name, "Notes");
        assert_eq!(tree[1].path, r"C:\Notes");
        assert!(!edit_at(&mut tree, &group, "Renamed", r"C:\Nope"));
        let targets = group_targets(&tree, &group);
        assert!(targets.is_empty());
        let _ = insert_group(&mut tree, &[], 1, "Other");
        let targets = group_targets(&tree, &group);
        assert_eq!(targets.len(), 1);
        assert_eq!(targets[0].1, "Other");
    }

    #[test]
    fn a_drop_moves_before_into_and_after_a_group() {
        let mut tree = vec![
            Bookmark::leaf(r"C:\A", "", false),
            Bookmark::group("Box"),
            Bookmark::leaf(r"C:\C", "", false),
        ];
        add_links(&mut tree, &[1], usize::MAX, &[PathBuf::from(r"C:\B")]);
        let moved = apply_drop(&mut tree, &[2], &[0], 0).unwrap();
        assert_eq!(moved, vec![0]);
        assert_eq!(tree[0].path, r"C:\C");
        // C moved in front of A, so the group is now the last root.
        let into = apply_drop(&mut tree, &[0], &[2], 1).unwrap();
        assert_eq!(into, vec![1, 1]);
        assert!(tree[1].is_group());
        assert_eq!(tree[1].children.len(), 2);
        assert_eq!(drop_zone(true, 1, 20), 0);
        assert_eq!(drop_zone(true, 10, 20), 1);
        assert_eq!(drop_zone(false, 1, 20), 0);
        assert_eq!(drop_zone(false, 15, 20), 2);
    }

    #[test]
    fn unknown_kind_and_extra_keys_round_trip() {
        let raw = r#"[{"name":"Go","kind":"url","path":"https://example","item":{"kind":"url","memo":"x"}},{"name":"Later","server":{"kind":"sftp","host":"nas"}}]"#;
        let tree: Vec<Bookmark> = serde_json::from_str(raw).unwrap();
        assert!(tree[0].launches());
        assert!(!tree[0].is_group());
        assert!(tree[1].is_group());
        assert_eq!(tree[1].extra["server"]["host"], "nas");
        let back = serde_json::to_value(&tree).unwrap();
        assert_eq!(back[0]["kind"], "url");
        assert_eq!(back[0]["item"]["memo"], "x");
        assert_eq!(back[1]["server"]["kind"], "sftp");
        assert!(back[1].get("path").is_none());
        let again: Vec<Bookmark> = serde_json::from_value(back).unwrap();
        assert_eq!(again, tree);
    }

    #[test]
    fn legacy_favorites_become_one_group_not_loose_links() {
        let tiles = [
            PathBuf::from(r"C:\Users\u\Desktop"),
            PathBuf::from(r"C:\Users\u\Documents"),
        ];
        let pinned = [
            PathBuf::from(r"D:\projects"),
            PathBuf::from(r"C:\Users\u\Desktop"),
        ];
        let mut names = Names::new();
        names.insert(
            place_names::key(std::path::Path::new(r"D:\projects")),
            "Projects".into(),
        );
        let tree = from_legacy(&tiles, &pinned, &names);
        assert_eq!(tree.len(), 1, "one group, no loose links at the root");
        let group = &tree[0];
        assert!(group.is_group());
        assert!(group.open);
        assert_eq!(group.name, t!("bookmarks.previous_favorites").as_ref());
        let paths: Vec<&str> = group.children.iter().map(|n| n.path.as_str()).collect();
        assert_eq!(
            paths,
            [
                r"C:\Users\u\Desktop",
                r"C:\Users\u\Documents",
                r"D:\projects"
            ]
        );
        assert!(group.children.iter().all(|n| !n.file));
        assert_eq!(
            group.children[2].name,
            place_names::shown_name(&names, std::path::Path::new(r"D:\projects")).unwrap()
        );
    }

    #[test]
    fn no_legacy_favorites_make_no_group() {
        assert!(from_legacy(&[], &[], &Names::new()).is_empty());
    }

    /// An edit captured by index path follows its node when another window shifts the
    /// indices, and is dropped rather than landing on a neighbour when the node is gone
    /// or indistinguishable from another.
    #[test]
    fn resolve_id_follows_the_node_not_the_index() {
        let leaf = |name: &str| Bookmark::leaf(&format!(r"C:\{name}"), name, false);
        let mut tree = vec![leaf("a"), leaf("b"), leaf("c")];
        let identity = identity_of(&tree[1]);
        // Unshifted: the captured id itself.
        assert_eq!(resolve_id(&tree, &[1], &identity), Some(vec![1]));
        // A node inserted before it in another window: b is now at 2.
        tree.insert(0, leaf("x"));
        assert_eq!(resolve_id(&tree, &[1], &identity), Some(vec![2]));
        // Deleted there: no match, the edit is dropped.
        tree.remove(2);
        assert_eq!(resolve_id(&tree, &[1], &identity), None);
        // Two identical groups and the captured path now holds a third node: ambiguous.
        let group = || Bookmark::group("same");
        let tree = vec![leaf("a"), group(), group()];
        let identity = identity_of(&tree[1]);
        assert_eq!(resolve_id(&tree, &[0], &identity), None);
        // But while the captured path still holds one of them, it is that one.
        assert_eq!(resolve_id(&tree, &[2], &identity), Some(vec![2]));
    }

    /// A tree from an imported or corrupt file is trimmed to the node and depth bounds.
    #[test]
    fn cap_tree_bounds_nodes_and_depth() {
        fn depth(nodes: &[Bookmark]) -> usize {
            nodes
                .iter()
                .map(|node| 1 + depth(&node.children))
                .max()
                .unwrap_or(0)
        }
        let mut tree: Vec<Bookmark> = (0..BOOKMARKS_MAX + 5)
            .map(|n| Bookmark::leaf(&format!(r"C:\{n}"), "", false))
            .collect();
        assert!(cap_tree(&mut tree));
        assert_eq!(tree.len(), BOOKMARKS_MAX);
        assert!(!cap_tree(&mut tree), "already within bounds");

        let mut deep = Bookmark::group("leaf group");
        for _ in 0..BOOKMARK_DEPTH_MAX + 5 {
            let mut group = Bookmark::group("g");
            group.children = vec![deep];
            deep = group;
        }
        let mut tree = vec![deep];
        assert!(cap_tree(&mut tree));
        assert_eq!(depth(&tree), BOOKMARK_DEPTH_MAX);
    }

    /// Additions made before the settings file was read join the file's tree, groups
    /// merging by name, instead of replacing it.
    #[test]
    fn merge_missing_adds_only_what_is_not_held() {
        let leaf = |name: &str| Bookmark::leaf(&format!(r"C:\{name}"), name, false);
        let mut group = Bookmark::group("work");
        group.children = vec![leaf("a")];
        let mut dst = vec![group, leaf("b")];
        let mut src_group = Bookmark::group("work");
        src_group.children = vec![leaf("a"), leaf("c")];
        merge_missing(&mut dst, &[src_group, leaf("b"), leaf("d")]);
        let labels: Vec<String> = dst.iter().map(label_of).collect();
        assert_eq!(labels, ["work", "b", "d"]);
        let children: Vec<String> = dst[0].children.iter().map(label_of).collect();
        assert_eq!(children, ["a", "c"]);
    }

    #[test]
    fn seeding_puts_legacy_favorites_at_the_root() {
        let mut settings = Settings {
            favorites: Some(vec![PathBuf::from(r"D:\projects")]),
            pinned: vec![PathBuf::from(r"C:\Work")],
            ..Settings::default()
        };
        seed_if_absent(&mut settings, &[]);
        let tree = settings.bookmarks.as_ref().expect("seeded");
        let paths: Vec<&str> = tree.iter().map(|n| n.path.as_str()).collect();
        assert_eq!(paths, [r"D:\projects", r"C:\Work"]);
        assert!(tree.iter().all(|n| !n.is_group() && !n.file));
    }

    /// Unifying: a legacy favorite already in a user group stays there, one only in
    /// the auto-made group returns to the root, the rest append at the root, and
    /// nothing is duplicated.
    #[test]
    fn unify_legacy_merges_without_duplicates() {
        let mut work = Bookmark::group("Work");
        work.children = vec![Bookmark::leaf(r"C:\kept", "", false)];
        let mut previous = Bookmark::group("Previous favorites");
        previous.children = vec![
            Bookmark::leaf(r"C:\rescued", "Rescued", false),
            Bookmark::leaf(r"C:\mine", "", false),
        ];
        let mut tree = vec![work, previous, Bookmark::leaf(r"C:\root", "", false)];
        let legacy = vec![
            PathBuf::from(r"C:\kept"),
            PathBuf::from(r"C:\rescued"),
            PathBuf::from(r"C:\new"),
            PathBuf::from(r"c:\KEPT"),
        ];
        let mut names = Names::new();
        names.insert(
            place_names::key(std::path::Path::new(r"C:\kept")),
            "Kept".into(),
        );
        unify_legacy(&mut tree, &legacy, &names);
        // Work group (kept, named), Previous favorites (only the user's own link),
        // then root, rescued and new in legacy order.
        assert_eq!(tree.len(), 5);
        assert_eq!(tree[0].children[0].name, "Kept");
        assert_eq!(tree[1].children.len(), 1);
        assert_eq!(tree[1].children[0].path, r"C:\mine");
        let root: Vec<&str> = tree[2..].iter().map(|n| n.path.as_str()).collect();
        assert_eq!(root, [r"C:\root", r"C:\rescued", r"C:\new"]);
        assert_eq!(tree[3].name, "Rescued");
    }
}
