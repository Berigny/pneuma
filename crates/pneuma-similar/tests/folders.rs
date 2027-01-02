//! The index folders (contract section 5): build beside and swap, a rebuild
//! while serving, erasure in every folder, identical lists across two runs,
//! and a model that cannot run.

// These tests write throwaway folders and run a reader thread, which the
// library's pure part never does.
#![allow(clippy::disallowed_methods, clippy::disallowed_types)]
// Helpers outside #[test] functions unwrap as the tests do.
#![allow(clippy::unwrap_used)]

mod common;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use common::*;
use pneuma_similar::{
    Hundredths, ModelError, Notice, SimilarError, SimilarIndex, SimilarityModel, TestModel,
    INDEX_FILE, LIMIT, POINTER,
};

const OLD: &[(&str, &str)] = &[
    ("rec-1", "the cat sat on the mat"),
    ("rec-2", "a dog ran in the park"),
    ("rec-3", "the cat ran"),
];

const NEW: &[(&str, &str)] = &[
    ("rec-1", "the cat sat on the mat"),
    ("rec-2", "a dog ran in the park"),
    ("rec-3", "the cat ran"),
    ("rec-4", "the cat sat"),
    ("rec-5", "cat"),
];

const QUERY: &str = "the cat sat";

fn list(index: &SimilarIndex) -> Vec<(String, Hundredths)> {
    index
        .query(&TestModel::new(), QUERY, Hundredths::ZERO, LIMIT)
        .hits
}

fn build(dir: &std::path::Path, pairs: &[(&str, &str)]) -> pneuma_similar::Built {
    let mut it = items(pairs).into_iter();
    SimilarIndex::build_beside(dir, &TestModel::new(), &mut it).unwrap()
}

#[test]
fn nothing_is_open_before_the_first_swap() {
    let s = Scratch::new("none");
    assert_eq!(SimilarIndex::open(s.path()), Ok(None));
    let built = build(s.path(), OLD);
    assert_eq!(SimilarIndex::open(s.path()), Ok(None));
    assert!(!s.path().join(POINTER).exists());
    assert_eq!(built.entries(), 3);
    assert!(built.skipped().is_empty());
}

#[test]
fn build_beside_then_swap() {
    let s = Scratch::new("swap");
    let first = build(s.path(), OLD);
    let hash = TestModel::new().version().hash();
    assert_eq!(first.folder().path(), format!("{hash}/1"));
    assert_eq!(first.folder().model(), hash);
    assert_eq!(first.folder().generation(), 1);
    let old = SimilarIndex::swap(s.path(), first).unwrap();
    assert_eq!(
        std::fs::read(s.path().join(POINTER)).unwrap(),
        format!("{hash}/1\n").into_bytes()
    );
    assert_eq!(SimilarIndex::open(s.path()).unwrap().as_ref(), Some(&old));
    let old_list = list(&old);
    assert_eq!(old.len(), 3);

    // The second build takes generation 2, beside the first, and leaves
    // current and the served index as they were.
    let second = build(s.path(), NEW);
    assert_eq!(second.folder().generation(), 2);
    assert_eq!(second.entries(), 5);
    assert_eq!(SimilarIndex::open(s.path()).unwrap().as_ref(), Some(&old));
    assert_eq!(list(&old), old_list);

    let new = SimilarIndex::swap(s.path(), second).unwrap();
    assert_eq!(new.len(), 5);
    assert_eq!(SimilarIndex::open(s.path()).unwrap().as_ref(), Some(&new));
    assert_ne!(list(&new), old_list);
    // The old folder stays whole; the old index in memory still serves.
    assert!(s
        .path()
        .join(format!("{hash}/1"))
        .join(INDEX_FILE)
        .is_file());
    assert_eq!(list(&old), old_list);
    // The pointer's temporary file is gone into the rename.
    let names: Vec<String> = std::fs::read_dir(s.path())
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect();
    let mut names = names;
    names.sort();
    assert_eq!(names, [hash, POINTER.to_owned()]);
}

#[test]
fn a_rebuild_while_serving() {
    let s = Scratch::new("serving");
    let old = SimilarIndex::swap(s.path(), build(s.path(), OLD)).unwrap();
    let old_list = list(&old);
    let mut want_new = {
        let mut it = items(NEW).into_iter();
        SimilarIndex::build(&TestModel::new(), &mut it).unwrap().0
    };
    let new_list = list(&want_new);
    assert_ne!(old_list, new_list);

    let done = Arc::new(AtomicBool::new(false));
    let reader = {
        let (dir, done) = (s.path().to_path_buf(), Arc::clone(&done));
        let (old_list, new_list) = (old_list.clone(), new_list.clone());
        std::thread::spawn(move || {
            let (mut olds, mut news) = (0u32, 0u32);
            loop {
                let finished = done.load(Ordering::SeqCst);
                let index = SimilarIndex::open(&dir).unwrap().unwrap();
                let got = list(&index);
                if got == old_list {
                    olds += 1;
                } else if got == new_list {
                    news += 1;
                } else {
                    panic!("a list that is neither the old nor the new");
                }
                if finished {
                    return (olds, news, got);
                }
            }
        })
    };
    for _ in 0..6 {
        // Served throughout the build: the old index, in memory and on disk.
        let built = build(s.path(), NEW);
        assert_eq!(list(&old), old_list);
        assert_eq!(
            list(&SimilarIndex::open(s.path()).unwrap().unwrap()),
            old_list
        );
        want_new = SimilarIndex::swap(s.path(), built).unwrap();
        assert_eq!(list(&want_new), new_list);
        // Back to the old items, so the reader meets both many times.
        SimilarIndex::swap(s.path(), build(s.path(), OLD)).unwrap();
    }
    SimilarIndex::swap(s.path(), build(s.path(), NEW)).unwrap();
    done.store(true, Ordering::SeqCst);
    let (olds, news, last) = reader.join().unwrap();
    assert!(olds > 0);
    assert_eq!(
        last, new_list,
        "after the swap the reader gets the new list"
    );
    assert!(olds + news > 1);
}

#[test]
fn erasure_removes_entries_in_every_folder() {
    let s = Scratch::new("erase");
    // Two generations of one model, the second served, and a third folder
    // of another model.
    let first = build(s.path(), OLD);
    let second = build(s.path(), NEW);
    let other = TestModel::with_max_words(100).unwrap();
    let mut it = items(OLD).into_iter();
    let third = SimilarIndex::build_beside(s.path(), &other, &mut it).unwrap();
    assert_ne!(third.folder().model(), second.folder().model());
    let mut served = SimilarIndex::swap(s.path(), second).unwrap();
    let id = "rec-3";
    let holding: Vec<_> = files_under(s.path())
        .into_iter()
        .filter(|f| String::from_utf8_lossy(&std::fs::read(f).unwrap()).contains(id))
        .collect();
    assert_eq!(holding.len(), 3);

    assert_eq!(SimilarIndex::erase(s.path(), id), Ok(3));
    for f in files_under(s.path()) {
        let text = String::from_utf8(std::fs::read(&f).unwrap()).unwrap();
        assert!(!text.contains(id), "{} still holds the record", f.display());
    }
    // Every folder still reads, without the record and with the rest.
    for folder in [first.folder(), third.folder()] {
        let bytes = std::fs::read(s.path().join(folder.path()).join(INDEX_FILE)).unwrap();
        let index = SimilarIndex::from_bytes(&bytes).unwrap();
        assert_eq!(index.ids().collect::<Vec<_>>(), ["rec-1", "rec-2"]);
    }
    let opened = SimilarIndex::open(s.path()).unwrap().unwrap();
    assert_eq!(opened.len(), 4);
    assert!(opened.get(id).is_none());
    // The served index drops it in memory too.
    assert!(served.drop_record(id));
    assert!(!served.drop_record(id));
    assert_eq!(served, opened);
    assert!(list(&opened).iter().all(|(r, _)| r != id));
    // Erasing again finds nothing to take out.
    assert_eq!(SimilarIndex::erase(s.path(), id), Ok(0));
    assert_eq!(SimilarIndex::erase(s.path(), "rec-9"), Ok(0));
}

#[test]
fn erasure_between_build_and_swap_holds() {
    let s = Scratch::new("erase-built");
    let built = build(s.path(), NEW);
    assert_eq!(SimilarIndex::erase(s.path(), "rec-4"), Ok(1));
    let index = SimilarIndex::swap(s.path(), built).unwrap();
    assert!(index.get("rec-4").is_none());
    assert_eq!(index.len(), 4);
}

#[test]
fn a_staged_pointer_and_stale_builds_cannot_revive_an_erased_record() {
    let s = Scratch::new("erase-stale");
    let first = build(s.path(), OLD);
    let second = build(s.path(), NEW);
    let old = SimilarIndex::swap(s.path(), first.clone()).unwrap();
    // A swap stopped after staging the pointer to the second generation.
    let staged = s.path().join("current.next");
    std::fs::write(&staged, format!("{}\n", second.folder().path())).unwrap();
    assert_eq!(SimilarIndex::open(s.path()), Ok(Some(old)));

    assert_eq!(SimilarIndex::erase(s.path(), "rec-3"), Ok(2));
    for built in [second, first] {
        let swapped = SimilarIndex::swap(s.path(), built).unwrap();
        assert!(swapped.get("rec-3").is_none());
        assert!(swapped.get("rec-1").is_some());
        for _ in 0..2 {
            assert_eq!(
                SimilarIndex::open(s.path()).unwrap().as_ref(),
                Some(&swapped)
            );
        }
    }
    assert!(!staged.exists());
    assert_eq!(SimilarIndex::erase(s.path(), "rec-3"), Ok(0));
}

#[test]
fn erasure_overwrites_a_file_left_by_a_crash() {
    let s = Scratch::new("erase-crash");
    let built = build(s.path(), NEW);
    let folder = s.path().join(built.folder().path());
    // A crash after writing index.next for rec-1 and before its rename.
    let bytes = std::fs::read(folder.join(INDEX_FILE)).unwrap();
    let (kept, n) = pneuma_similar::drop_lines(&bytes, "rec-1").unwrap();
    assert_eq!(n, 1);
    std::fs::write(folder.join("index.next"), &kept).unwrap();
    // Erasing rec-2, which index.next holds, leaves it nowhere.
    assert_eq!(SimilarIndex::erase(s.path(), "rec-2"), Ok(1));
    for f in files_under(s.path()) {
        let text = String::from_utf8(std::fs::read(&f).unwrap()).unwrap();
        assert!(
            !text.contains("rec-2"),
            "{} still holds the record",
            f.display()
        );
    }
    assert!(!folder.join("index.next").exists());
    // A folder with no index file, and a file at the top, are passed over.
    std::fs::create_dir_all(s.path().join("stray/1")).unwrap();
    std::fs::write(s.path().join("note"), b"rec-3").unwrap();
    assert_eq!(SimilarIndex::erase(s.path(), "rec-3"), Ok(1));
}

#[test]
fn erasure_of_a_folder_that_cannot_be_read_fails() {
    let s = Scratch::new("erase-missing");
    assert!(matches!(
        SimilarIndex::erase(&s.path().join("absent"), "rec-1"),
        Err(SimilarError::Io(_))
    ));
    // An index path that is a folder cannot be read as a file.
    std::fs::create_dir_all(s.path().join("m/1").join(INDEX_FILE)).unwrap();
    assert!(matches!(
        SimilarIndex::erase(s.path(), "rec-1"),
        Err(SimilarError::Io(_))
    ));
}

#[test]
fn identical_lists_across_two_runs() {
    let (a, b) = (Scratch::new("run-a"), Scratch::new("run-b"));
    let forward = items(NEW);
    let mut backward = items(NEW);
    backward.reverse();
    let ia = SimilarIndex::swap(
        a.path(),
        SimilarIndex::build_beside(a.path(), &TestModel::new(), &mut forward.into_iter()).unwrap(),
    )
    .unwrap();
    let ib = SimilarIndex::swap(
        b.path(),
        SimilarIndex::build_beside(b.path(), &TestModel::new(), &mut backward.into_iter()).unwrap(),
    )
    .unwrap();
    assert_eq!(ia, ib);
    let (fa, fb) = (files_under(a.path()), files_under(b.path()));
    assert_eq!(fa.len(), fb.len());
    for (x, y) in fa.iter().zip(&fb) {
        assert_eq!(std::fs::read(x).unwrap(), std::fs::read(y).unwrap());
    }
    for query in [
        "the cat sat",
        "dog",
        "park ran the",
        "",
        "nothing here matches",
    ] {
        for floor in [0u8, 1, 50, 100] {
            let f = Hundredths::new(floor).unwrap();
            let m = TestModel::new();
            assert_eq!(
                ia.query(&m, query, f, LIMIT),
                ib.query(&m, query, f, LIMIT),
                "{query} at {floor}"
            );
        }
    }
}

#[test]
fn a_failing_model_gives_an_empty_list_and_a_notice() {
    let s = Scratch::new("failing");
    let index = SimilarIndex::swap(s.path(), build(s.path(), OLD)).unwrap();
    for query in ["the cat sat", "", "dog"] {
        let got = index.query(&Unavailable, query, Hundredths::ZERO, LIMIT);
        assert!(got.hits.is_empty());
        assert_eq!(
            got.notice,
            Some(Notice::ModelFailed(ModelError::Unavailable))
        );
        assert_eq!(got.notice.map(|n| n.code()), Some("model-failed"));
        assert_eq!(
            got.notice.and_then(|n| n.why()),
            Some(ModelError::Unavailable)
        );
    }
    // A build through it skips every record, in item order, and swaps in an
    // empty index.
    let mut it = items(OLD).into_iter();
    let built = SimilarIndex::build_beside(s.path(), &Unavailable, &mut it).unwrap();
    let skipped: Vec<&str> = built.skipped().iter().map(|(id, _)| id.as_str()).collect();
    assert_eq!(skipped, ["rec-1", "rec-2", "rec-3"]);
    assert!(built
        .skipped()
        .iter()
        .all(|(_, e)| *e == ModelError::Unavailable));
    assert_eq!(built.entries(), 0);
    let empty = SimilarIndex::swap(s.path(), built).unwrap();
    assert!(empty.is_empty());
    let got = empty.query(&TestModel::new(), "the cat", Hundredths::ZERO, LIMIT);
    assert_eq!(got.hits, []);
    assert_eq!(got.notice, None);
    // Another model's version gives the other notice.
    let other = TestModel::with_max_words(7).unwrap();
    let got = index.query(&other, "the cat", Hundredths::ZERO, LIMIT);
    assert_eq!(got.hits, []);
    assert_eq!(got.notice, Some(Notice::ModelChanged));
    assert_eq!(got.notice.map(|n| n.code()), Some("model-changed"));
    assert_eq!(got.notice.and_then(|n| n.why()), None);
}

#[test]
fn a_build_refuses_bad_and_repeated_ids_and_writes_nothing() {
    let s = Scratch::new("bad-ids");
    for pairs in [
        &[("rec 1", "x")][..],
        &[("", "x")][..],
        &[("rec-1", "x"), ("rec-1", "y")][..],
    ] {
        let mut it = items(pairs).into_iter();
        let got = SimilarIndex::build_beside(s.path(), &TestModel::new(), &mut it);
        assert!(matches!(
            got,
            Err(SimilarError::BadId) | Err(SimilarError::RepeatedId)
        ));
    }
    assert!(files_under(s.path()).is_empty());
    // A repeated id refuses even when the model skipped the first.
    let mut it = items(&[("rec-1", "x"), ("rec-1", "y")]).into_iter();
    assert_eq!(
        SimilarIndex::build(&Unavailable, &mut it).map(|_| ()),
        Err(SimilarError::RepeatedId)
    );
    let mut it = items(&[("rec\u{e9}", "x")]).into_iter();
    assert_eq!(
        SimilarIndex::build(&TestModel::new(), &mut it).map(|_| ()),
        Err(SimilarError::BadId)
    );
}

#[test]
fn a_swap_or_open_refuses_what_is_not_an_index() {
    let s = Scratch::new("refuse");
    // A pointer that is not in its form.
    std::fs::write(s.path().join(POINTER), b"not a pointer\n").unwrap();
    assert_eq!(SimilarIndex::open(s.path()), Err(SimilarError::BadPointer));
    // A pointer to a folder that is not there.
    let hash = TestModel::new().version().hash();
    std::fs::write(s.path().join(POINTER), format!("{hash}/9\n")).unwrap();
    assert!(matches!(
        SimilarIndex::open(s.path()),
        Err(SimilarError::Io(_))
    ));
    // An index whose model's hash is not its folder's.
    let built = build(s.path(), OLD);
    let path = s.path().join(built.folder().path()).join(INDEX_FILE);
    let other = {
        let mut it = items(OLD).into_iter();
        SimilarIndex::build(&TestModel::with_max_words(9).unwrap(), &mut it)
            .unwrap()
            .0
    };
    std::fs::write(&path, other.to_bytes()).unwrap();
    assert_eq!(
        SimilarIndex::swap(s.path(), built.clone()),
        Err(SimilarError::BadIndex)
    );
    // The pointer is left as it was.
    assert_eq!(
        std::fs::read(s.path().join(POINTER)).unwrap(),
        format!("{hash}/9\n").into_bytes()
    );
    // A pointer that is a folder cannot be read.
    let t = Scratch::new("refuse-dir");
    std::fs::create_dir(t.path().join(POINTER)).unwrap();
    assert!(matches!(
        SimilarIndex::open(t.path()),
        Err(SimilarError::Io(_))
    ));
}

#[test]
fn a_build_refuses_a_folder_it_cannot_make() {
    let s = Scratch::new("cannot");
    let hash = TestModel::new().version().hash();
    // The model's folder is a file.
    std::fs::write(s.path().join(&hash), b"").unwrap();
    let mut it = items(OLD).into_iter();
    assert!(matches!(
        SimilarIndex::build_beside(s.path(), &TestModel::new(), &mut it),
        Err(SimilarError::Io(_))
    ));
    // A model folder at the last generation has none left.
    let t = Scratch::new("full");
    std::fs::create_dir_all(t.path().join(&hash).join(u32::MAX.to_string())).unwrap();
    let mut it = items(OLD).into_iter();
    assert_eq!(
        SimilarIndex::build_beside(t.path(), &TestModel::new(), &mut it).map(|_| ()),
        Err(SimilarError::NoGenerationLeft)
    );
    // Names that are not generations are passed over.
    let u = Scratch::new("names");
    for name in ["07", "x", "0"] {
        std::fs::create_dir_all(u.path().join(&hash).join(name)).unwrap();
    }
    std::fs::create_dir_all(u.path().join(&hash).join("3")).unwrap();
    let mut it = items(OLD).into_iter();
    let built = SimilarIndex::build_beside(u.path(), &TestModel::new(), &mut it).unwrap();
    assert_eq!(built.folder().generation(), 4);
}
