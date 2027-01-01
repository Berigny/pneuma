//! The key store seam (contract section 5): where each generation's
//! key-encryption key lives, outside the vault folder. `MemKeyStore` for
//! tests, `FileKeyStore` for tests and tools; the system keychain waits for
//! the app.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use crate::durable::{read_if_any, write_file, Durable};
use crate::error::VaultError;
use crate::key::Key;

/// Where key-encryption keys are kept, by generation. Every store keeps the
/// custody rules: at most two generations, each put after the newest, and
/// never a delete of the newest.
pub trait KeyStore {
    /// The generations held, ascending.
    fn generations(&self) -> Result<Vec<u64>, VaultError>;

    /// The key of a generation, if held.
    fn get(&self, generation: u64) -> Result<Option<Key>, VaultError>;

    /// Hold a new generation's key: `stale-generation` unless it is after
    /// the newest held, `third-generation` when two are held already.
    fn put(&mut self, generation: u64, key: Key) -> Result<(), VaultError>;

    /// Forget a generation's key: `delete-newest` for the newest held; a
    /// generation not held is already forgotten.
    fn delete(&mut self, generation: u64) -> Result<(), VaultError>;

    /// The newest generation and its key, or `no-generation`.
    fn current(&self) -> Result<(u64, Key), VaultError> {
        let newest = *self.generations()?.last().ok_or(VaultError::NoGeneration)?;
        let key = self.get(newest)?.ok_or(VaultError::NoGeneration)?;
        Ok((newest, key))
    }
}

/// The custody rules of `put`, over the generations held.
fn check_put(held: &[u64], generation: u64) -> Result<(), VaultError> {
    if held.last().is_some_and(|&newest| generation <= newest) {
        return Err(VaultError::StaleGeneration);
    }
    if held.len() >= 2 {
        return Err(VaultError::ThirdGeneration);
    }
    Ok(())
}

/// The custody rule of `delete`, over the generations held.
fn check_delete(held: &[u64], generation: u64) -> Result<(), VaultError> {
    if held.last() == Some(&generation) {
        return Err(VaultError::DeleteNewest);
    }
    Ok(())
}

/// Keys held in memory.
#[derive(Debug, Default)]
pub struct MemKeyStore {
    keys: BTreeMap<u64, Key>,
}

impl MemKeyStore {
    /// An empty store.
    pub fn new() -> MemKeyStore {
        MemKeyStore::default()
    }
}

impl KeyStore for MemKeyStore {
    fn generations(&self) -> Result<Vec<u64>, VaultError> {
        Ok(self.keys.keys().copied().collect())
    }

    fn get(&self, generation: u64) -> Result<Option<Key>, VaultError> {
        Ok(self.keys.get(&generation).cloned())
    }

    fn put(&mut self, generation: u64, key: Key) -> Result<(), VaultError> {
        check_put(&self.generations()?, generation)?;
        self.keys.insert(generation, key);
        Ok(())
    }

    fn delete(&mut self, generation: u64) -> Result<(), VaultError> {
        check_delete(&self.generations()?, generation)?;
        self.keys.remove(&generation);
        Ok(())
    }
}

/// Keys held as files `kek-<generation>` in a folder of their own, which
/// must not lie under any backup path.
#[derive(Debug)]
pub struct FileKeyStore<D: Durable> {
    dir: PathBuf,
    durable: D,
}

const PREFIX: &str = "kek-";

impl<D: Durable> FileKeyStore<D> {
    /// The store in `dir`, created if need be: `under-backup` when `dir`
    /// is, or lies under, one of `backups` (the vault folder among them).
    /// Both are compared after symbolic links are resolved, and a store
    /// refused makes no folder.
    pub fn open(dir: &Path, backups: &[&Path], durable: D) -> Result<FileKeyStore<D>, VaultError> {
        let resolved = resolve(dir)?;
        for backup in backups {
            if resolved.starts_with(fs::canonicalize(backup)?) {
                return Err(VaultError::UnderBackup);
            }
        }
        fs::create_dir_all(dir)?;
        let dir = fs::canonicalize(dir)?;
        Ok(FileKeyStore { dir, durable })
    }

    fn path(&self, generation: u64) -> PathBuf {
        self.dir.join(format!("{PREFIX}{generation}"))
    }
}

/// `dir` with symbolic links resolved, though its last parts may not exist
/// yet: the nearest folder above it that exists, resolved, then the rest as
/// written. A part that does not exist and has no name (`..`) is
/// `NotFound`.
fn resolve(dir: &Path) -> Result<PathBuf, VaultError> {
    let mut rest = Vec::new();
    let mut at = dir.to_path_buf();
    loop {
        let here = if at.as_os_str().is_empty() {
            Path::new(".")
        } else {
            at.as_path()
        };
        match fs::canonicalize(here) {
            Ok(mut resolved) => {
                // Windows can report a missing child for a component that
                // is actually a file. Never treat that file as a directory.
                if !rest.is_empty() && !fs::metadata(&resolved)?.is_dir() {
                    return Err(std::io::Error::from(std::io::ErrorKind::NotADirectory).into());
                }
                resolved.extend(rest.iter().rev());
                return Ok(resolved);
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                let Some(name) = at.file_name() else {
                    return Err(e.into());
                };
                rest.push(name.to_os_string());
                at.pop();
            }
            Err(e) => return Err(e.into()),
        }
    }
}

/// The generation a file name holds, if it is `kek-` and a decimal as
/// `put` writes it: no sign and no leading zero.
fn generation_of_name(name: &str) -> Option<u64> {
    let digits = name.strip_prefix(PREFIX)?;
    digits
        .parse::<u64>()
        .ok()
        .filter(|g| g.to_string() == digits)
}

impl<D: Durable> KeyStore for FileKeyStore<D> {
    fn generations(&self) -> Result<Vec<u64>, VaultError> {
        let mut out = Vec::new();
        for entry in fs::read_dir(&self.dir)? {
            if let Some(g) = entry?.file_name().to_str().and_then(generation_of_name) {
                out.push(g);
            }
        }
        out.sort_unstable();
        Ok(out)
    }

    fn get(&self, generation: u64) -> Result<Option<Key>, VaultError> {
        read_if_any(&self.path(generation))?
            .map(|bytes| Key::new(&zeroize::Zeroizing::new(bytes)))
            .transpose()
    }

    fn put(&mut self, generation: u64, key: Key) -> Result<(), VaultError> {
        check_put(&self.generations()?, generation)?;
        let name = format!("{PREFIX}{generation}");
        write_file(&self.dir, &name, key.as_bytes(), &self.durable)
    }

    fn delete(&mut self, generation: u64) -> Result<(), VaultError> {
        check_delete(&self.generations()?, generation)?;
        let removed = fs::remove_file(self.path(generation)); // DELETE-OK(custody: retires a replaced generation)
        match removed {
            Err(err) if err.kind() != std::io::ErrorKind::NotFound => Err(err.into()),
            _ => Ok(()),
        }
    }
}
