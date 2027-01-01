//! Shared by the crate's tests: the vector files of `spikes/vectors/vault/`
//! and the seams tests use.

#![allow(dead_code)]
// Reads the vector files from disk, which the library leaves to callers.
#![allow(clippy::disallowed_methods)]
// Helpers outside #[test] functions unwrap as the tests do.
#![allow(clippy::unwrap_used)]

use std::cell::{Cell, RefCell};
use std::fs::File;
use std::io;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use pneuma_vault::{Durable, VaultError};
use serde_json::Value;

pub mod canary;
pub mod erasure;
pub mod reads;
pub mod rotation;
pub mod writes;

/// The repository's root.
pub fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// The cases of one vector file.
pub fn cases(file: &str) -> Vec<Value> {
    let path = root().join("spikes/vectors/vault").join(file);
    let value: Value =
        serde_json::from_slice(&std::fs::read(path).expect("vector file")).expect("vector JSON");
    assert_eq!(value["contract"], "vault", "{file}");
    assert_eq!(value["version"], "1", "{file}");
    value["cases"].as_array().expect("cases").clone()
}

/// A case's name.
pub fn name(case: &Value) -> &str {
    case["name"].as_str().expect("name")
}

/// Bytes from a hex string or a `utf8_hex` carrier.
pub fn bytes(v: &Value) -> Vec<u8> {
    let text = v.get("utf8_hex").unwrap_or(v).as_str().expect("hex text");
    assert!(text.len().is_multiple_of(2), "odd hex");
    (0..text.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&text[i..i + 2], 16).expect("hex digit"))
        .collect()
}

/// A fixed-size array from hex.
pub fn array<const N: usize>(v: &Value) -> [u8; N] {
    bytes(v).try_into().expect("length")
}

/// A decimal string as a u64.
pub fn decimal(v: &Value) -> u64 {
    v.as_str()
        .expect("decimal string")
        .parse()
        .expect("decimal")
}

/// The error a case expects, as a code.
pub fn error(case: &Value) -> Option<&str> {
    case.get("error").map(|e| e.as_str().expect("error code"))
}

/// The code of a result's error, or "ok".
pub fn code<T>(r: &Result<T, VaultError>) -> &'static str {
    match r {
        Ok(_) => "ok",
        Err(e) => e.code(),
    }
}

/// A durability seam that records each sync's path, then syncs.
#[derive(Clone, Default)]
pub struct Recording(pub Rc<RefCell<Vec<PathBuf>>>);

impl Recording {
    pub fn paths(&self) -> Vec<PathBuf> {
        self.0.borrow().clone()
    }

    pub fn count(&self) -> usize {
        self.0.borrow().len()
    }
}

impl Durable for Recording {
    fn sync(&self, f: &File, path: &Path) -> io::Result<()> {
        self.0.borrow_mut().push(path.to_path_buf());
        pneuma_vault::sync_durable(f)
    }
}

/// Refuse the next sync after allowing a given number of calls. Paths are
/// recorded up to and including the refused call.
#[derive(Clone, Default)]
pub struct SyncCut {
    remaining: Rc<Cell<Option<usize>>>,
    paths: Rc<RefCell<Vec<PathBuf>>>,
}

impl SyncCut {
    pub fn arm(&self, after: usize) {
        self.paths.borrow_mut().clear();
        self.remaining.set(Some(after));
    }

    pub fn paths(&self) -> Vec<PathBuf> {
        self.paths.borrow().clone()
    }

    fn check(&self, path: &Path) -> io::Result<()> {
        if let Some(remaining) = self.remaining.get() {
            self.paths.borrow_mut().push(path.to_path_buf());
            self.remaining.set(remaining.checked_sub(1));
            if remaining == 0 {
                return Err(io::ErrorKind::Interrupted.into());
            }
        }
        Ok(())
    }
}

impl Durable for SyncCut {
    fn sync(&self, f: &File, path: &Path) -> io::Result<()> {
        self.check(path)?;
        pneuma_vault::sync_durable(f)
    }

    fn write_out(&self, f: &File, path: &Path) -> io::Result<()> {
        self.check(path)?;
        pneuma_vault::write_out(f)
    }
}

/// Windows locks prevent a second ordinary read of the test writer's
/// control files. Take a read-only view of the full synthetic fixture
/// through the test runner's Python standard library. Keep the lease held.
#[cfg(windows)]
fn mapped_control_file(path: &Path) -> Vec<u8> {
    let read = r#"import mmap, sys
with open(sys.argv[1], 'rb') as source:
    with mmap.mmap(source.fileno(), 0, access=mmap.ACCESS_READ) as view:
        sys.stdout.buffer.write(view[:])
"#;
    let output = std::process::Command::new("python3")
        .args(["-I", "-S", "-c", read])
        .arg(path)
        .output()
        .expect("Python for Windows fixture inspection");
    assert!(output.status.success(), "could not read {path:?}");
    assert_eq!(output.stdout.len() as u64, path.metadata().unwrap().len());
    output.stdout
}

/// Every file under a folder, as (path, bytes).
pub fn files_under(dir: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let mut out = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        for entry in std::fs::read_dir(&d).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                stack.push(path);
            } else {
                let b = std::fs::read(&path).unwrap_or_else(|e| {
                    #[cfg(windows)]
                    if e.raw_os_error() == Some(33)
                        && (path.ends_with("store/LOCK") || path.ends_with("store/log.db-shm"))
                    {
                        return mapped_control_file(&path);
                    }
                    panic!("reading {path:?}: {e}")
                });
                out.push((path, b));
            }
        }
    }
    out.sort();
    out
}

/// Whether `needle` occurs in `hay`.
pub fn contains(hay: &[u8], needle: &[u8]) -> bool {
    hay.windows(needle.len()).any(|w| w == needle)
}
