//! Cuts in the directory operations after writing real staged files.

#![cfg(test)]
#![allow(clippy::unwrap_used, reason = "test fixtures fail on unexpected I/O")]

use super::*;
use crate::TestModel;
use std::sync::atomic::{AtomicU32, Ordering};

const DENIED: SimilarError = SimilarError::Io(ErrorKind::PermissionDenied);
const SURVIVOR: &str = "kept";
const TARGET: &str = "erased";

struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Self {
        static NEXT: AtomicU32 = AtomicU32::new(0);
        let dir = std::env::temp_dir().join(format!(
            "pneuma-similar-cuts-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&dir).unwrap();
        Self(dir)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn items(id: &str) -> impl Iterator<Item = (String, String)> + '_ {
    [(SURVIVOR, "common fixture"), (id, "new fixture")]
        .into_iter()
        .map(|(id, text)| (id.into(), text.into()))
}

fn build(dir: &Path, id: &str) -> Built {
    SimilarIndex::build_beside(dir, &TestModel::new(), &mut items(id)).unwrap()
}

fn assert_current(dir: &Path, expected: &SimilarIndex) {
    for _ in 0..2 {
        assert_eq!(SimilarIndex::open(dir).unwrap().as_ref(), Some(expected));
    }
}

#[test]
fn generation_barriers_refuse_in_order_and_retry_builds_beside() {
    for cut in 0..3 {
        let scratch = Scratch::new();
        let dir = scratch.0.as_path();
        let built = build(dir, "old");
        let model = dir.join(built.folder().model());
        let old = SimilarIndex::swap(dir, built).unwrap();
        let generation = model.join("2");
        let dirs = [&generation, &model, dir];
        let mut called = 0;
        let failed = SimilarIndex::build_with(dir, &TestModel::new(), &mut items("new"), |step| {
            let DirectoryStep::Sync(path) = step else {
                panic!("build attempted a rename");
            };
            assert_eq!(path, dirs[called]);
            assert!(generation.join(INDEX_FILE).is_file());
            called += 1;
            if called == cut + 1 {
                return Err(DENIED);
            }
            run_directory_step(step)
        });
        assert_eq!(failed, Err(DENIED));
        assert_eq!(called, cut + 1);
        assert_current(dir, &old);
        let retry = build(dir, "new");
        assert_eq!(retry.folder().generation(), 3);
        let new = SimilarIndex::swap(dir, retry).unwrap();
        assert!(new.get("new").is_some());
        assert_current(dir, &new);
    }
}

#[test]
fn swap_recovers_from_cuts_before_rename_and_before_directory_flush() {
    for cut_before_rename in [true, false] {
        let scratch = Scratch::new();
        let dir = scratch.0.as_path();
        let old = SimilarIndex::swap(dir, build(dir, "old")).unwrap();
        let built = build(dir, "new");
        let new = read_index(dir, built.folder()).unwrap();
        let staged = dir.join(POINTER_NEXT);
        let current = dir.join(POINTER);
        let pointer = built.folder().pointer_bytes();
        assert_eq!(
            SimilarIndex::swap_with(dir, built.clone(), |step| match step {
                DirectoryStep::Rename { from, to } => {
                    assert_eq!((from, to), (staged.as_path(), current.as_path()));
                    assert_eq!(fs::read(from).unwrap(), pointer);
                    if cut_before_rename {
                        return Err(DENIED);
                    }
                    run_directory_step(step)
                }
                DirectoryStep::Sync(path) => {
                    assert_eq!(path, dir);
                    assert_eq!(fs::read(&current).unwrap(), pointer);
                    Err(DENIED)
                }
            }),
            Err(DENIED)
        );
        assert_eq!(staged.exists(), cut_before_rename);
        assert_current(dir, if cut_before_rename { &old } else { &new });
        assert_eq!(SimilarIndex::swap(dir, built), Ok(new.clone()));
        assert_current(dir, &new);
        assert!(!staged.exists());
    }
}

#[test]
fn erase_retries_partial_rename_and_reflushes_already_erased_generations() {
    for cut_before_rename in [true, false] {
        let scratch = Scratch::new();
        let dir = scratch.0.as_path();
        let first = build(dir, TARGET);
        let first_path = dir.join(first.folder().path());
        let second = build(dir, TARGET);
        let second_path = dir.join(second.folder().path());
        let second_index = second_path.join(INDEX_FILE);
        SimilarIndex::swap(dir, second.clone()).unwrap();
        assert_eq!(
            SimilarIndex::erase_with(dir, TARGET, |step| match step {
                DirectoryStep::Rename { from, to } if to == second_index => {
                    let staged = SimilarIndex::from_bytes(&fs::read(from).unwrap()).unwrap();
                    assert!(staged.get(TARGET).is_none());
                    if cut_before_rename {
                        return Err(DENIED);
                    }
                    run_directory_step(step)
                }
                DirectoryStep::Sync(path) if path == second_path => Err(DENIED),
                _ => run_directory_step(step),
            }),
            Err(DENIED)
        );
        assert!(read_index(dir, first.folder())
            .unwrap()
            .get(TARGET)
            .is_none());
        if cut_before_rename {
            for _ in 0..2 {
                let pending = Err(SimilarError::Io(ErrorKind::WouldBlock));
                assert_eq!(SimilarIndex::open(dir), pending);
                assert_eq!(
                    SimilarIndex::swap(dir, second.clone()),
                    Err(SimilarError::Io(ErrorKind::WouldBlock))
                );
            }
        } else {
            let visible = read_index(dir, second.folder()).unwrap();
            assert!(visible.get(TARGET).is_none());
            assert_current(dir, &visible);
        }

        let mut flushed = Vec::new();
        let retry = SimilarIndex::erase_with(dir, TARGET, |step| {
            if let DirectoryStep::Sync(path) = step {
                flushed.push(path.to_path_buf());
            }
            run_directory_step(step)
        });
        assert_eq!(retry, Ok(u32::from(cut_before_rename)));
        assert_eq!(flushed, [first_path, second_path.clone()]);
        assert!(!second_path.join(INDEX_NEXT).exists());
        assert_eq!(SimilarIndex::erase(dir, TARGET), Ok(0));
        let served = SimilarIndex::open(dir).unwrap().unwrap();
        assert_eq!(served.ids().collect::<Vec<_>>(), [SURVIVOR]);
        assert_current(dir, &served);
    }
}

#[test]
fn first_publication_retries_a_failed_parent_barrier() {
    let scratch = Scratch::new();
    let root = scratch.0.join("nested").join("similar");
    let parent = root.parent().unwrap();
    assert!(matches!(
        SimilarIndex::build_beside(&root, &TestModel::new(), &mut items(TARGET)),
        Err(SimilarError::Io(ErrorKind::NotFound))
    ));
    assert!(!parent.exists());
    fs::create_dir(parent).unwrap();
    let mut synced = Vec::new();
    let first = SimilarIndex::build_with(&root, &TestModel::new(), &mut items(TARGET), |step| {
        let DirectoryStep::Sync(path) = step else {
            panic!("unexpected rename")
        };
        synced.push(path.to_owned());
        if path == parent {
            return Err(DENIED);
        }
        run_directory_step(step)
    });
    assert_eq!(first, Err(DENIED));
    assert_eq!(synced, [parent]);
    assert_eq!(SimilarIndex::open(&root), Ok(None));
    let mut retried = Vec::new();
    let built = SimilarIndex::build_with(&root, &TestModel::new(), &mut items(TARGET), |step| {
        if let DirectoryStep::Sync(path) = step {
            retried.push(path.to_owned());
        }
        run_directory_step(step)
    })
    .unwrap();
    assert_eq!(retried.first().unwrap(), parent);
    let served = SimilarIndex::swap(&root, built).unwrap();
    assert_current(&root, &served);
}
