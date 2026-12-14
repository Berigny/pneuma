//! The start-up sweep (contract section 8.5): a blob no record names is an
//! orphan from a crash before `commit`, and is deleted, with whatever a cut
//! write left beside it. With the erasure module, the only place the vault
//! removes files ([scan.md](../../../docs/contracts/scan.md), section 12).

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use evidence_store::LogRead;

use crate::blob::BlobId;
use crate::durable::Durable;
use crate::error::VaultError;

/// A record's folder name: the 64 lowercase hex digits of its id, which
/// names it as `sha256:` and those digits.
pub(crate) fn record_of_folder(name: &str) -> Option<String> {
    let digits = name.len() == 64 && name.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'));
    digits.then(|| format!("sha256:{name}"))
}

/// Sweep `blobs`: remove every record folder whose record the log does not
/// hold, and in a held record's folder every file that is not a blob file
/// (a temporary file a cut write left). Each folder removed syncs `blobs`
/// once. Returns the blob ids removed that no held record's folder also
/// holds, whose data keys the vault then drops: a copy of a live blob in
/// a stray folder is removed, but its data key is the live blob's.
/// Entries that are not record folders are left alone.
pub(crate) fn sweep(
    blobs: &Path,
    log: &dyn LogRead,
    d: &dyn Durable,
) -> Result<Vec<BlobId>, VaultError> {
    let mut removed = Vec::new();
    let mut live = BTreeSet::new();
    for entry in fs::read_dir(blobs)? {
        let entry = entry?;
        let Some(record) = entry.file_name().to_str().and_then(record_of_folder) else {
            continue;
        };
        if !entry.file_type()?.is_dir() {
            continue;
        }
        let folder = entry.path();
        let held = log.object(&record)?.is_some();
        let mut cut = false;
        for file in fs::read_dir(&folder)? {
            let file = file?;
            let blob = file.file_name().to_str().and_then(BlobId::parse);
            match (held, blob) {
                (true, Some(id)) => {
                    live.insert(id);
                }
                (true, None) => {
                    fs::remove_file(file.path())?; // DELETE-OK(sweep: a cut write's temporary file)
                    cut = true;
                }
                (false, id) => removed.extend(id),
            }
        }
        if !held {
            fs::remove_dir_all(&folder)?; // DELETE-OK(sweep: an orphan blob from a crash before commit)
            d.sync(&fs::File::open(blobs)?, blobs)?;
        } else if cut {
            d.sync(&fs::File::open(&folder)?, &folder)?;
        }
    }
    removed.retain(|id| !live.contains(id));
    Ok(removed)
}
