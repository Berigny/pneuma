//! The durability seam (contract section 5): every file the vault writes is
//! written to a temporary name, synced, renamed into place, and its folder
//! synced, each sync through `Durable`. A capture batch's blobs are handed
//! to the drive instead, and flushed once at the batch's end (section 8.4).

use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use pneuma_store::open_for_sync;

use crate::error::VaultError;

/// Flush a file to the drive: `File::sync_all`, which issues `F_FULLFSYNC`
/// on Apple targets and `fsync` on Linux.
pub fn sync_durable(f: &File) -> io::Result<()> {
    f.sync_all()
}

/// Hand a file's data and metadata to the drive without flushing the
/// drive's cache: plain `fsync` on Apple targets, where only a later
/// [`sync_durable`] of any file makes it durable, and `File::sync_all`,
/// which is `fsync`, elsewhere (contract section 8.4).
pub fn write_out(f: &File) -> io::Result<()> {
    #[cfg(target_vendor = "apple")]
    {
        rustix::fs::fsync(f).map_err(io::Error::from)
    }
    #[cfg(not(target_vendor = "apple"))]
    {
        f.sync_all()
    }
}

/// The seam every sync goes through, so tests can count and order them.
pub trait Durable {
    /// Sync `f`, opened from `path`: a full flush.
    fn sync(&self, f: &File, path: &Path) -> io::Result<()>;

    /// Hand `f`, opened from `path`, to the drive, for a full flush later
    /// in the same batch to make durable. A seam that does not tell the
    /// two apart syncs it.
    fn write_out(&self, f: &File, path: &Path) -> io::Result<()> {
        self.sync(f, path)
    }
}

/// The real seam: [`sync_durable`], and [`write_out`].
#[derive(Clone, Copy, Debug, Default)]
pub struct SyncDurable;

impl Durable for SyncDurable {
    fn sync(&self, f: &File, _path: &Path) -> io::Result<()> {
        sync_durable(f)
    }

    fn write_out(&self, f: &File, _path: &Path) -> io::Result<()> {
        write_out(f)
    }
}

/// Write `bytes` to `dir/name`: to `dir/.name.tmp` first, synced, renamed
/// over `dir/name`, then `dir` synced. A file holding a key is readable by
/// its owner only.
pub(crate) fn write_file(
    dir: &Path,
    name: &str,
    bytes: &[u8],
    d: &dyn Durable,
) -> Result<(), VaultError> {
    let tmp = write_temp(dir, name, bytes, d)?;
    rename(dir, &tmp, &dir.join(name), d)
}

/// Write `bytes` to `dir/.name.tmp`, readable by its owner only, and sync
/// it: the first step of [`write_file`]. Returns the temporary file's path.
pub(crate) fn write_temp(
    dir: &Path,
    name: &str,
    bytes: &[u8],
    d: &dyn Durable,
) -> Result<PathBuf, VaultError> {
    let (f, tmp) = create_temp(dir, name, bytes)?;
    d.sync(&f, &tmp)?;
    Ok(tmp)
}

/// Write `bytes` to `dir/.name.tmp`, as [`write_temp`] does, and hand it
/// to the drive with [`Durable::write_out`], for a full flush later in the
/// batch. Returns the temporary file's path.
pub(crate) fn write_temp_out(
    dir: &Path,
    name: &str,
    bytes: &[u8],
    d: &dyn Durable,
) -> Result<PathBuf, VaultError> {
    let (f, tmp) = create_temp(dir, name, bytes)?;
    d.write_out(&f, &tmp)?;
    Ok(tmp)
}

/// `dir/.name.tmp` holding `bytes`, readable by its owner only, and its
/// path.
fn create_temp(dir: &Path, name: &str, bytes: &[u8]) -> Result<(File, PathBuf), VaultError> {
    let tmp = dir.join(format!(".{name}.tmp"));
    let mut options = OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let mut f = options.open(&tmp)?;
    f.write_all(bytes)?;
    Ok((f, tmp))
}

/// Rename `from` to `to` within `dir`, then sync `dir`.
pub(crate) fn rename(
    dir: &Path,
    from: &Path,
    to: &Path,
    d: &dyn Durable,
) -> Result<(), VaultError> {
    fs::rename(from, to)?;
    d.sync(&open_for_sync(dir)?, dir)?;
    Ok(())
}

/// The file's bytes, or `None` when there is no file.
pub(crate) fn read_if_any(path: &Path) -> Result<Option<Vec<u8>>, VaultError> {
    match fs::read(path) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(err) => Err(err.into()),
    }
}
