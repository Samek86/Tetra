//! Keep tags with a file Tetra itself renamed, moved, recycled, deleted, or restored.
//!
//! Derived from Samek86/grids (Maguro), MIT, © 2026 efww.
//!
//! A copy does not take the tags. A cancel or a failure changes nothing. Paths are retargeted
//! from what the copy engine reported (`Undo::PutBack`), so a "keep both" name is the one that
//! landed.

use std::path::{Path, PathBuf};

use crate::shell::{FileOp, OpOutcome, Undo};

use super::model::{self, Catalog, IdHit, Identity, STATE_OK, STATE_RECYCLED};

/// What a finished operation did to the catalog, and which paths should have their file id read
/// again (a cross-volume move). A failed read must not clear the id already stored.
pub(crate) struct Effect {
    pub(crate) changed: bool,
    pub(crate) reread: Vec<PathBuf>,
}

/// `outcome` is what the operation reported. Only [`OpOutcome::Done`] is applied.
pub(crate) fn apply_finished(
    cat: &mut Catalog,
    verb: &str,
    outcome: OpOutcome,
    op: Option<&FileOp>,
    undo: Option<&Undo>,
    redo: Option<&FileOp>,
) -> Effect {
    if outcome != OpOutcome::Done {
        return Effect {
            changed: false,
            reread: Vec::new(),
        };
    }
    if verb == "op.undo" {
        return undo_of(cat, redo);
    }
    let Some(op) = op else {
        return Effect {
            changed: false,
            reread: Vec::new(),
        };
    };
    match op {
        FileOp::Copy { .. } | FileOp::NewFolder { .. } | FileOp::NewFile { .. } => Effect {
            changed: false,
            reread: Vec::new(),
        },
        FileOp::Delete {
            paths,
            recycle: true,
        } => Effect {
            changed: paths
                .iter()
                .any(|p| cat.set_tree_state(&p.display().to_string(), STATE_RECYCLED, None)),
            reread: Vec::new(),
        },
        FileOp::Delete {
            paths,
            recycle: false,
        } => Effect {
            changed: paths
                .iter()
                .any(|p| cat.forget_tree(&p.display().to_string())),
            reread: Vec::new(),
        },
        FileOp::Rename { path, new_name } => move_one(cat, path, &renamed(path, new_name), undo),
        FileOp::RenameMany { items } => {
            let mut effect = Effect {
                changed: false,
                reread: Vec::new(),
            };
            for (path, new_name) in items {
                let one = move_one(cat, path, &renamed(path, new_name), undo);
                effect.changed |= one.changed;
                effect.reread.extend(one.reread);
            }
            effect
        }
        FileOp::Move { sources, dest } => move_many(cat, sources, dest, undo),
    }
}

/// The Recycle Bin page restored or purged `items`. `to` is set when they were restored into a
/// chosen folder.
pub(crate) fn apply_bin(
    cat: &mut Catalog,
    restore: bool,
    items: &[(PathBuf, String)],
    to: Option<&Path>,
) -> bool {
    let mut changed = false;
    for (from, name) in items {
        let origin = from.join(name);
        if restore {
            let dest = to.map_or_else(|| origin.clone(), |dir| dir.join(name));
            if origin != dest {
                changed |=
                    cat.retarget_tree(&origin.display().to_string(), &dest.display().to_string());
            }
            changed |= cat.arrive_ok(&dest.display().to_string());
        } else {
            changed |= cat.forget_tree(&origin.display().to_string());
        }
    }
    changed
}

fn undo_of(cat: &mut Catalog, redo: Option<&FileOp>) -> Effect {
    let Some(op) = redo else {
        return Effect {
            changed: false,
            reread: Vec::new(),
        };
    };
    match op {
        FileOp::Delete {
            paths,
            recycle: true,
        } => Effect {
            changed: paths
                .iter()
                .any(|p| cat.arrive_ok(&p.display().to_string())),
            reread: paths.clone(),
        },
        FileOp::Move { sources, dest } => {
            let mut changed = false;
            let mut reread = Vec::new();
            for src in sources {
                let Some(name) = src.file_name() else {
                    continue;
                };
                let at = dest.join(name);
                if cat.retarget_tree(&at.display().to_string(), &src.display().to_string()) {
                    changed = true;
                    cat.arrive_ok(&src.display().to_string());
                    reread.push(src.clone());
                }
            }
            Effect { changed, reread }
        }
        FileOp::Rename { path, new_name } => {
            let now = renamed(path, new_name);
            Effect {
                changed: cat.retarget_tree(&now.display().to_string(), &path.display().to_string()),
                reread: vec![path.clone()],
            }
        }
        FileOp::RenameMany { items } => {
            let mut changed = false;
            let mut reread = Vec::new();
            for (path, new_name) in items {
                let now = renamed(path, new_name);
                if cat.retarget_tree(&now.display().to_string(), &path.display().to_string()) {
                    changed = true;
                    reread.push(path.clone());
                }
            }
            Effect { changed, reread }
        }
        FileOp::Copy { .. }
        | FileOp::NewFolder { .. }
        | FileOp::NewFile { .. }
        | FileOp::Delete { .. } => Effect {
            changed: false,
            reread: Vec::new(),
        },
    }
}

fn move_many(cat: &mut Catalog, sources: &[PathBuf], dest: &Path, undo: Option<&Undo>) -> Effect {
    if let Some(Undo::PutBack(items)) = undo {
        let mut effect = Effect {
            changed: false,
            reread: Vec::new(),
        };
        for item in items {
            let from = item.parent.join(&item.name);
            let one = land(cat, &from, Path::new(&item.now));
            effect.changed |= one.changed;
            effect.reread.extend(one.reread);
        }
        return effect;
    }
    let mut effect = Effect {
        changed: false,
        reread: Vec::new(),
    };
    for src in sources {
        let Some(name) = src.file_name() else {
            continue;
        };
        let one = land(cat, src, &dest.join(name));
        effect.changed |= one.changed;
        effect.reread.extend(one.reread);
    }
    effect
}

fn move_one(cat: &mut Catalog, from: &Path, to: &Path, undo: Option<&Undo>) -> Effect {
    if let Some(Undo::PutBack(items)) = undo
        && let Some(item) = items.iter().find(|i| i.parent.join(&i.name) == from)
    {
        return land(cat, from, Path::new(&item.now));
    }
    land(cat, from, to)
}

/// Retarget `from` onto `to`. A parsing name (the Recycle Bin's) is not a path: the row stays,
/// and a row already at a normal `to` that was recycled or lost becomes ok (an undo of recycle).
fn land(cat: &mut Catalog, from: &Path, to: &Path) -> Effect {
    let to_s = to.display().to_string();
    if model::in_recycle_bin(&to_s) || !to_s.contains('\\') && !to_s.contains('/') {
        return Effect {
            changed: cat.set_tree_state(&from.display().to_string(), STATE_RECYCLED, None),
            reread: Vec::new(),
        };
    }
    let moved = cat.retarget_tree(&from.display().to_string(), &to_s);
    let changed = if moved {
        cat.set_tree_state(&to_s, STATE_OK, None) || moved
    } else {
        cat.arrive_ok(&to_s)
    };
    Effect {
        changed,
        reread: if changed {
            vec![to.to_path_buf()]
        } else {
            Vec::new()
        },
    }
}

fn renamed(path: &Path, new_name: &str) -> PathBuf {
    path.with_file_name(new_name)
}

/// Map a platform identity into the catalog's. A read with no file id is ignored by the catalog.
pub(crate) fn identity_of(id: &arke_platform::file_id::FileIdentity) -> Identity {
    Identity {
        vol: id.vol.clone(),
        fid: id.fid.clone(),
        size: id.size,
        mtime: id.mtime,
        dir: id.dir,
    }
}

pub(crate) fn hit_of(hit: &arke_platform::file_id::IdHit) -> IdHit {
    match hit {
        arke_platform::file_id::IdHit::Found(path) => IdHit::Found(path.clone()),
        arke_platform::file_id::IdHit::Gone => IdHit::Gone,
        arke_platform::file_id::IdHit::Unreachable => IdHit::Unreachable,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shell::PutBack;

    fn tagged(path: &str) -> Catalog {
        let mut cat = Catalog::default();
        let id = cat.create_tag("Work", "blue").unwrap();
        assert!(cat.toggle(&[path], id));
        cat
    }

    #[test]
    fn a_copy_leaves_tags_where_they_were() {
        let mut cat = tagged(r"C:\w\a.txt");
        let op = FileOp::Copy {
            sources: vec![PathBuf::from(r"C:\w\a.txt")],
            dest: PathBuf::from(r"D:\out"),
        };
        let effect = apply_finished(&mut cat, "op.copy", OpOutcome::Done, Some(&op), None, None);
        assert!(!effect.changed);
        assert!(cat.snapshot().of_path(r"C:\w\a.txt").is_some());
        assert!(cat.snapshot().of_path(r"D:\out\a.txt").is_none());
    }

    #[test]
    #[cfg_attr(not(windows), ignore = "written with Windows paths")]
    fn a_move_follows_the_name_the_engine_kept() {
        let mut cat = tagged(r"C:\w\a.txt");
        let op = FileOp::Move {
            sources: vec![PathBuf::from(r"C:\w\a.txt")],
            dest: PathBuf::from(r"D:\out"),
        };
        let undo = Undo::PutBack(vec![PutBack {
            now: r"D:\out\a (2).txt".into(),
            parent: PathBuf::from(r"C:\w"),
            name: "a.txt".into(),
        }]);
        let effect = apply_finished(
            &mut cat,
            "op.move",
            OpOutcome::Done,
            Some(&op),
            Some(&undo),
            None,
        );
        assert!(effect.changed);
        assert!(cat.snapshot().of_path(r"D:\out\a (2).txt").is_some());
        assert!(effect.reread.iter().any(|p| p.ends_with("a (2).txt")));
    }

    #[test]
    fn recycle_keeps_the_original_path_and_undo_brings_it_back() {
        let mut cat = tagged(r"C:\w\a.txt");
        let op = FileOp::Delete {
            paths: vec![PathBuf::from(r"C:\w\a.txt")],
            recycle: true,
        };
        let undo = Undo::PutBack(vec![PutBack {
            now: r"C:\$Recycle.Bin\S\$Rabc.txt".into(),
            parent: PathBuf::from(r"C:\w"),
            name: "a.txt".into(),
        }]);
        apply_finished(
            &mut cat,
            "op.recycle",
            OpOutcome::Done,
            Some(&op),
            Some(&undo),
            None,
        );
        assert!(cat.snapshot().of_path(r"C:\w\a.txt").is_none());
        apply_finished(&mut cat, "op.undo", OpOutcome::Done, None, None, Some(&op));
        assert!(cat.snapshot().of_path(r"C:\w\a.txt").is_some());
    }

    #[test]
    fn a_cancelled_rename_changes_nothing() {
        let mut cat = tagged(r"C:\w\a.txt");
        let op = FileOp::Rename {
            path: PathBuf::from(r"C:\w\a.txt"),
            new_name: "b.txt".into(),
        };
        let effect = apply_finished(
            &mut cat,
            "op.rename",
            OpOutcome::Cancelled,
            Some(&op),
            None,
            None,
        );
        assert!(!effect.changed);
        assert!(cat.snapshot().of_path(r"C:\w\a.txt").is_some());
    }
}
