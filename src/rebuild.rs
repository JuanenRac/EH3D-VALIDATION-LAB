// =============================================================================
// EH3D-VALIDATION-LAB - src/rebuild.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
// SPDX-License-Identifier: GPL-3.0-or-later
//! A new, clean copy of a golden set made from the intact files of damaged redundant copies.
//!
//! For every file of the manifest the first copy that holds it with the listed SHA-256 is taken; if one file has no intact copy, nothing at all is written.
//! The copies are only read. The target must not exist and must not be inside a copy; every file written is read back and compared, and the manifest is
//! written beside them.

use crate::config::Config;
use crate::corpus::resolve;
use crate::error::LabError;
use crate::hash::sha256_reader;
use crate::manifest::{Manifest, MANIFEST_NAME};
use crate::verify::{verify_copies, EntryStatus};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

/// What a rebuild did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rebuilt {
    /// Files written to the new copy (0 when a file has no intact copy).
    pub written: usize,
    /// Files that no copy holds intact, sorted.
    pub lost: Vec<String>,
    /// How many files were taken from each copy, in the order given.
    pub taken: Vec<usize>,
}

/// Build in `target` a copy of the set that `manifest` lists, out of the intact files of `copies`.
pub fn rebuild(
    manifest: &Manifest,
    copies: &[PathBuf],
    target: &Path,
    config: &Config,
) -> Result<Rebuilt, LabError> {
    if target.exists() {
        return Err(LabError::UnsafeTarget);
    }
    let real = resolve(target)?;
    for copy in copies {
        let inside = fs::canonicalize(copy).map_err(|source| LabError::Io {
            path: copy.clone(),
            source,
        })?;
        if real.starts_with(&inside) {
            return Err(LabError::UnsafeTarget);
        }
    }
    let report = verify_copies(manifest, copies, config)?;
    let listed_paths: BTreeMap<&str, &str> = manifest.iter().map(|(p, _)| (p, p)).collect();
    let mut source: BTreeMap<&str, usize> = BTreeMap::new();
    for (index, copy) in report.copies.iter().enumerate() {
        for (path, status) in &copy.entries {
            if *status == EntryStatus::Ok {
                if let Some(listed) = listed_paths.get(path.as_str()) {
                    source.entry(*listed).or_insert(index);
                }
            }
        }
    }
    let mut taken = vec![0; copies.len()];
    let lost: Vec<String> = manifest
        .iter()
        .filter(|(path, _)| !source.contains_key(path))
        .map(|(path, _)| path.to_string())
        .collect();
    if !lost.is_empty() {
        return Ok(Rebuilt {
            written: 0,
            lost,
            taken,
        });
    }
    let mut written = 0;
    publish(target, |staging| {
        for (path, expected) in manifest.iter() {
            let index = source[path];
            let to = staging.join(path);
            if let Some(parent) = to.parent() {
                fs::create_dir_all(parent).map_err(io(parent))?;
            }
            fs::copy(copies[index].join(path), &to).map_err(io(&to))?;
            let read = fs::File::open(&to)
                .and_then(sha256_reader)
                .map_err(io(&to))?;
            if read != expected {
                return Err(LabError::CopyMismatch);
            }
            taken[index] += 1;
            written += 1;
        }
        let sums = staging.join(MANIFEST_NAME);
        fs::write(&sums, manifest.render()).map_err(io(&sums))
    })?;
    Ok(Rebuilt {
        written,
        lost,
        taken,
    })
}

fn io(path: &Path) -> impl FnOnce(std::io::Error) -> LabError {
    let path = path.to_path_buf();
    move |source| LabError::Io { path, source }
}

/// Fill a new folder beside `target` and give it the name of the target only when `fill` succeeded; after a failure the folder is removed.
fn publish(
    target: &Path,
    fill: impl FnOnce(&Path) -> Result<(), LabError>,
) -> Result<(), LabError> {
    let mut name = target
        .file_name()
        .ok_or(LabError::UnsafeTarget)?
        .to_os_string();
    name.push(format!(".part-{}", std::process::id()));
    let staging = target.with_file_name(name);
    // create_dir, not create_dir_all: a folder that is already there is not ours to fill or to remove
    fs::create_dir(&staging).map_err(io(&staging))?;
    let done = fill(&staging).and_then(|()| fs::rename(&staging, target).map_err(io(target)));
    if done.is_err() {
        let _ = fs::remove_dir_all(&staging);
    }
    done
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::verify::verify_copy;

    fn set(dir: &Path) {
        fs::create_dir_all(dir.join("set")).unwrap();
        fs::write(dir.join("set").join("one.txt"), b"first").unwrap();
        fs::write(dir.join("two.txt"), b"second").unwrap();
    }

    #[test]
    fn damaged_copies_give_a_clean_one_when_every_file_is_intact_somewhere() {
        let work = tempfile::tempdir().unwrap();
        let (a, b, new) = (
            work.path().join("a"),
            work.path().join("b"),
            work.path().join("new"),
        );
        set(&a);
        set(&b);
        let config = Config::default();
        let manifest = Manifest::from_dir(&a, &config).unwrap();
        fs::write(a.join("two.txt"), b"rotten").unwrap();
        fs::remove_file(b.join("set").join("one.txt")).unwrap();
        let done = rebuild(&manifest, &[a.clone(), b.clone()], &new, &config).unwrap();
        assert_eq!((done.written, done.taken.clone()), (2, vec![1, 1]));
        assert!(verify_copy(&manifest, &new, &config)
            .unwrap()
            .is_clean(&config));
        assert_eq!(
            fs::read(a.join("two.txt")).unwrap(),
            b"rotten",
            "a copy is only read"
        );
    }

    #[test]
    fn a_file_without_an_intact_copy_means_that_nothing_is_written() {
        let work = tempfile::tempdir().unwrap();
        let (a, b, new) = (
            work.path().join("a"),
            work.path().join("b"),
            work.path().join("new"),
        );
        set(&a);
        set(&b);
        let config = Config::default();
        let manifest = Manifest::from_dir(&a, &config).unwrap();
        fs::write(a.join("two.txt"), b"rotten").unwrap();
        fs::remove_file(b.join("two.txt")).unwrap();
        let done = rebuild(&manifest, &[a, b], &new, &config).unwrap();
        assert_eq!(done.written, 0);
        assert_eq!(done.lost, ["two.txt"]);
        assert!(!new.exists());
    }

    #[test]
    fn a_copy_that_stops_halfway_leaves_neither_the_target_nor_a_part_of_it() {
        let work = tempfile::tempdir().unwrap();
        let new = work.path().join("new");
        let stopped = publish(&new, |staging| {
            fs::write(staging.join("one.txt"), b"first").unwrap();
            Err(LabError::CopyMismatch)
        });
        assert!(
            matches!(stopped, Err(LabError::CopyMismatch)),
            "{stopped:?}"
        );
        assert!(!new.exists());
        assert_eq!(fs::read_dir(work.path()).unwrap().count(), 0);
    }

    #[test]
    fn a_target_that_exists_or_is_inside_a_copy_is_refused() {
        let work = tempfile::tempdir().unwrap();
        let a = work.path().join("a");
        set(&a);
        let config = Config::default();
        let manifest = Manifest::from_dir(&a, &config).unwrap();
        for target in [a.clone(), a.join("inner"), work.path().to_path_buf()] {
            let error = rebuild(&manifest, std::slice::from_ref(&a), &target, &config);
            assert!(
                matches!(error, Err(LabError::UnsafeTarget)),
                "{target:?}: {error:?}"
            );
        }
        assert!(!a.join("inner").exists());
    }
}
