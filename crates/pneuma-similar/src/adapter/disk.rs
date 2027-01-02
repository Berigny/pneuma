//! The index folders on disk (contract section 5): build beside, swap the
//! `current` pointer with one rename, open, and erase a record from every
//! folder. Nothing here removes a file: a rename replaces the pointer and a
//! rewritten index, and old folders stay until a later step prunes them.
//!
//! One writer at a time builds, swaps and erases (the vault serialises its
//! writers). Readers see either complete index across a swap. The host
//! must fence readers throughout erasure, including any recovery.

#![allow(
    clippy::disallowed_methods,
    clippy::disallowed_types,
    reason = "the adapter reads and writes the index folders beside the vault, the one file access of this crate (foundation 3.1)"
)]

use std::fs;
use std::io::{ErrorKind, Write as _};
use std::path::{Path, PathBuf};

use crate::error::SimilarError;
use crate::folder::{next_generation, Folder};
use crate::index::{drop_lines, SimilarIndex};
use crate::model::{ModelError, SimilarityModel};

/// The pointer file in the similarity folder: the path of the index that
/// serves, and LF.
pub const POINTER: &str = "current";
/// What a swap writes before its one rename onto [`POINTER`].
const POINTER_NEXT: &str = "current.next";
/// The index file in each index folder.
pub const INDEX_FILE: &str = "index";
/// What an erasure writes before its one rename onto [`INDEX_FILE`].
const INDEX_NEXT: &str = "index.next";

/// A build that has not been swapped in yet: its folder, its number of
/// entries, and the records the model gave no entry, each with its reason.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Built {
    folder: Folder,
    entries: usize,
    skipped: Vec<(String, ModelError)>,
}

impl Built {
    /// The folder the build wrote.
    pub fn folder(&self) -> &Folder {
        &self.folder
    }

    /// The number of entries it holds.
    pub fn entries(&self) -> usize {
        self.entries
    }

    /// The records the model gave no entry, in item order.
    pub fn skipped(&self) -> &[(String, ModelError)] {
        &self.skipped
    }
}

fn io(e: std::io::Error) -> SimilarError {
    SimilarError::Io(e.kind())
}

/// Write a whole file and wait until it is on disk.
fn write_synced(path: &Path, bytes: &[u8]) -> Result<(), SimilarError> {
    let mut file = fs::File::create(path).map_err(io)?;
    file.write_all(bytes).map_err(io)?;
    file.sync_all().map_err(io)
}

fn sync_dir(path: &Path) -> Result<(), SimilarError> {
    let mut options = fs::OpenOptions::new();
    options.read(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt as _;
        // Opening a directory needs the flag. Flushing it needs write access.
        const FILE_FLAG_BACKUP_SEMANTICS: u32 = 0x0200_0000;
        options.write(true).custom_flags(FILE_FLAG_BACKUP_SEMANTICS);
    }
    options
        .open(path)
        .and_then(|dir| dir.sync_all())
        .map_err(io)
}

enum DirectoryStep<'a> {
    Sync(&'a Path),
    Rename { from: &'a Path, to: &'a Path },
}

fn run_directory_step(step: DirectoryStep<'_>) -> Result<(), SimilarError> {
    match step {
        DirectoryStep::Sync(path) => sync_dir(path),
        DirectoryStep::Rename { from, to } => fs::rename(from, to).map_err(io),
    }
}

/// The folders directly in `dir`, in name order.
fn folders(dir: &Path) -> Result<Vec<PathBuf>, SimilarError> {
    let mut out = Vec::new();
    for entry in fs::read_dir(dir).map_err(io)? {
        let entry = entry.map_err(io)?;
        if entry.file_type().map_err(io)?.is_dir() {
            out.push(entry.path());
        }
    }
    out.sort();
    Ok(out)
}

/// The index in `folder` under `dir`, refused unless its model's hash is
/// the folder's.
fn read_index(dir: &Path, folder: &Folder) -> Result<SimilarIndex, SimilarError> {
    let generation = dir.join(folder.path());
    // An interrupted erase leaves the old index complete, but unsafe to
    // publish. Neither open nor swap can finish the vault's erasure for it.
    if generation.join(INDEX_NEXT).try_exists().map_err(io)? {
        return Err(SimilarError::Io(ErrorKind::WouldBlock));
    }
    let bytes = fs::read(generation.join(INDEX_FILE)).map_err(io)?;
    let index = SimilarIndex::from_bytes(&bytes)?;
    if index.version().hash() != folder.model() {
        return Err(SimilarError::BadIndex);
    }
    Ok(index)
}

impl SimilarIndex {
    /// Build an index of `items` through `m` in a new folder under `dir`,
    /// the similarity folder under an existing vault (section 5.1): `<model hash>/<generation>`,
    /// one past the model's largest. The index that serves is not touched,
    /// and `current` still names it until [`SimilarIndex::swap`].
    pub fn build_beside(
        dir: &Path,
        m: &dyn SimilarityModel,
        items: &mut dyn Iterator<Item = (String, String)>,
    ) -> Result<Built, SimilarError> {
        Self::build_with(dir, m, items, run_directory_step)
    }

    fn build_with(
        dir: &Path,
        m: &dyn SimilarityModel,
        items: &mut dyn Iterator<Item = (String, String)>,
        mut step: impl FnMut(DirectoryStep<'_>) -> Result<(), SimilarError>,
    ) -> Result<Built, SimilarError> {
        let (index, skipped) = SimilarIndex::build(m, items)?;
        let model = index.version().hash();
        let model_dir = dir.join(&model);
        // The host supplies the vault directory. On first publication,
        // persist the similarity root in it before creating a generation.
        // Repeat this barrier on retry even when the new root is visible.
        if !dir.join(POINTER).try_exists().map_err(io)? {
            if !dir.try_exists().map_err(io)? {
                // A retry cannot tell whether a missing ancestor was
                // durably created. Require the existing vault as parent.
                fs::create_dir(dir).map_err(io)?;
            }
            if let Some(parent) = dir.parent() {
                let parent = if parent.as_os_str().is_empty() {
                    Path::new(".")
                } else {
                    parent
                };
                step(DirectoryStep::Sync(parent))?;
            }
        }
        if !model_dir.try_exists().map_err(io)? {
            fs::create_dir(&model_dir).map_err(io)?;
        }
        let mut names = Vec::new();
        for entry in fs::read_dir(&model_dir).map_err(io)? {
            names.push(entry.map_err(io)?.file_name());
        }
        let generation = next_generation(names.iter().filter_map(|n| n.to_str()))
            .ok_or(SimilarError::NoGenerationLeft)?;
        let folder = Folder::new(&model, generation).ok_or(SimilarError::BadIndex)?;
        let path = dir.join(folder.path());
        // Not create_dir_all: a folder that is already there is refused.
        fs::create_dir(&path).map_err(io)?;
        write_synced(&path.join(INDEX_FILE), &index.to_bytes())?;
        // Persist the index name, then the generation and model directory names.
        step(DirectoryStep::Sync(&path))?;
        step(DirectoryStep::Sync(&model_dir))?;
        step(DirectoryStep::Sync(dir))?;
        Ok(Built {
            folder,
            entries: index.len(),
            skipped,
        })
    }

    /// Make a build the index that serves (section 5.1): read it back from
    /// its folder, then write its path to `current.next` and rename that
    /// onto `current`, so a reader finds the old pointer or the new one,
    /// never a part. Gives the index as read from disk, so an erasure since
    /// the build holds.
    pub fn swap(dir: &Path, b: Built) -> Result<SimilarIndex, SimilarError> {
        Self::swap_with(dir, b, run_directory_step)
    }

    fn swap_with(
        dir: &Path,
        b: Built,
        mut step: impl FnMut(DirectoryStep<'_>) -> Result<(), SimilarError>,
    ) -> Result<SimilarIndex, SimilarError> {
        let index = read_index(dir, &b.folder)?;
        let next = dir.join(POINTER_NEXT);
        write_synced(&next, &b.folder.pointer_bytes())?;
        step(DirectoryStep::Rename {
            from: &next,
            to: &dir.join(POINTER),
        })?;
        step(DirectoryStep::Sync(dir))?;
        Ok(index)
    }

    /// The index that `current` names under `dir`, or `None` when nothing
    /// has been swapped in yet.
    pub fn open(dir: &Path) -> Result<Option<SimilarIndex>, SimilarError> {
        let bytes = match fs::read(dir.join(POINTER)) {
            Ok(bytes) => bytes,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(io(e)),
        };
        let folder = Folder::parse_pointer(&bytes)?;
        read_index(dir, &folder).map(Some)
    }

    /// Take the record `id` out of every index folder under `dir`
    /// (section 5.3): each `index` file two folders down, whatever the
    /// folders' names, served or not, is rewritten without the record's
    /// lines through `index.next` and one rename. Gives the number of lines
    /// taken out. A reader that opened the old file keeps it whole.
    pub fn erase(dir: &Path, id: &str) -> Result<u32, SimilarError> {
        Self::erase_with(dir, id, run_directory_step)
    }

    fn erase_with(
        dir: &Path,
        id: &str,
        mut step: impl FnMut(DirectoryStep<'_>) -> Result<(), SimilarError>,
    ) -> Result<u32, SimilarError> {
        let mut removed = 0u32;
        for model in folders(dir)? {
            for folder in folders(&model)? {
                let file = folder.join(INDEX_FILE);
                let bytes = match fs::read(&file) {
                    Ok(bytes) => bytes,
                    Err(e) if e.kind() == ErrorKind::NotFound => continue,
                    Err(e) => return Err(io(e)),
                };
                if let Some((kept, n)) = drop_lines(&bytes, id) {
                    let next = folder.join(INDEX_NEXT);
                    write_synced(&next, &kept)?;
                    step(DirectoryStep::Rename {
                        from: &next,
                        to: &file,
                    })?;
                    removed += n;
                }
                // A previous attempt may have renamed successfully and then
                // failed here. Seeing the new file is not a durability check.
                step(DirectoryStep::Sync(&folder))?;
            }
        }
        Ok(removed)
    }
}

#[cfg(test)]
mod tests;
