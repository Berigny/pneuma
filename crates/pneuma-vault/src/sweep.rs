//! The start-up sweep (contract section 8.5): a blob no record names is an
//! orphan from a crash before `commit`, and is deleted, with whatever a cut
//! write left beside it. A record is held when an object entry of the log
//! names it, as the open-time check reads them, and the vault runs the
//! sweep only when that check finds no damage. With the erasure module, the only place the vault
//! removes files ([scan.md](../../../docs/contracts/scan.md), section 12).

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use crate::blob::BlobId;
use crate::durable::Durable;
use crate::error::VaultError;

/// A record's folder name: the 64 lowercase hex digits of its id, which
/// names it as `sha256:` and those digits.
pub(crate) fn record_of_folder(name: &str) -> Option<String> {
    let digits = name.len() == 64 && name.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'));
    digits.then(|| format!("sha256:{name}"))
}

/// The blobs folder as read for the sweep: each record's folder, by its
/// record id, with each file in it and the blob id its name gives. It reads
/// only the folder, so it can be read while the log is, and the sweep
/// judges it once the log says which records are held.
pub(crate) struct Listing(Vec<(String, PathBuf, Files)>);

/// A record folder's files, each with the blob id its name gives.
type Files = Vec<(Option<BlobId>, PathBuf)>;

impl Listing {
    pub(crate) fn read(blobs: &Path) -> Result<Listing, VaultError> {
        let mut folders = Vec::new();
        for entry in fs::read_dir(blobs)? {
            let entry = entry?;
            let Some(record) = entry.file_name().to_str().and_then(record_of_folder) else {
                continue;
            };
            if !entry.file_type()?.is_dir() {
                continue;
            }
            let folder = entry.path();
            let mut files = Vec::new();
            for file in fs::read_dir(&folder)? {
                let file = file?;
                files.push((
                    file.file_name().to_str().and_then(BlobId::parse),
                    file.path(),
                ));
            }
            folders.push((record, folder, files));
        }
        Ok(Listing(folders))
    }
}

/// Orphan folders and temporary files found before any removal. The
/// orphan folders remain reachable until their key removals are durable.
#[derive(Default)]
pub(crate) struct Sweep {
    pub(crate) orphan_keys: BTreeSet<BlobId>,
    orphan_folders: Vec<PathBuf>,
    temporary: Vec<(PathBuf, Vec<PathBuf>)>,
}

impl Sweep {
    /// Collect orphan keys, keeping any key also named by a held folder.
    /// In a held folder, collect temporary files left by a cut write.
    pub(crate) fn scan(listing: Listing, held: &dyn Fn(&str) -> bool) -> Self {
        let mut sweep = Self::default();
        let mut live = BTreeSet::new();
        for (record, folder, files) in listing.0 {
            let held = held(&record);
            let mut temporary = Vec::new();
            for (blob, path) in files {
                match (held, blob) {
                    (true, Some(id)) => {
                        live.insert(id);
                    }
                    (true, None) => temporary.push(path),
                    (false, id) => sweep.orphan_keys.extend(id),
                }
            }
            if !held {
                sweep.orphan_folders.push(folder);
            } else if !temporary.is_empty() {
                sweep.temporary.push((folder, temporary));
            }
        }
        sweep.orphan_keys.retain(|id| !live.contains(id));
        sweep
    }

    pub(crate) fn has_orphans(&self) -> bool {
        !self.orphan_folders.is_empty()
    }

    /// Remove the scanned files after the caller has made the key file
    /// durable. Sync the parent directory after each removal pass.
    pub(crate) fn remove(self, blobs: &Path, d: &dyn Durable) -> Result<(), VaultError> {
        for folder in self.orphan_folders {
            fs::remove_dir_all(&folder)?; // DELETE-OK(sweep: an orphan blob from a crash before commit)
            d.sync(&crate::open_for_sync(blobs)?, blobs)?;
        }
        for (folder, files) in self.temporary {
            for file in files {
                fs::remove_file(file)?; // DELETE-OK(sweep: a cut write's temporary file)
            }
            d.sync(&crate::open_for_sync(&folder)?, &folder)?;
        }
        Ok(())
    }
}
