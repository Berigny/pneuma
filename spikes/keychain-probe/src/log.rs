//! The probe's log: one line per step, appended to a file in the probe's
//! folder, so the search after the run reads it with every other file.
//! No line is given the key; the search checks that none holds it.

use std::fs::{File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};

use crate::ProbeError;

/// The log file's name in the probe's folder.
pub const FILE: &str = "probe.log";

/// The probe's log file.
pub struct ProbeLog {
    file: File,
    path: PathBuf,
}

impl ProbeLog {
    /// The log [`FILE`] in `folder`, created or appended to.
    pub fn open(folder: &Path) -> Result<ProbeLog, ProbeError> {
        let path = folder.join(FILE);
        let file = OpenOptions::new().create(true).append(true).open(&path)?;
        Ok(ProbeLog { file, path })
    }

    /// The log file.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Append one line.
    pub fn line(&mut self, text: &str) -> Result<(), ProbeError> {
        writeln!(self.file, "{text}")?;
        self.file.flush()?;
        Ok(())
    }
}
