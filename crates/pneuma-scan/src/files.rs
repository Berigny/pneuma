//! The files a run reads (`docs/contracts/scan.md`, section 7).

use std::fs;
use std::path::Path;
use std::process::Command;

use crate::ScanError;

/// The repository-relative paths, with `/` separators and sorted, of the
/// files a run under `root` reads. In a Git checkout: every tracked file,
/// and every untracked one Git does not ignore, so a local run sees a new
/// file before its commit. Elsewhere, such as a test's folder: every file
/// under `root`, leaving out names that start with `.` and any `target`
/// folder.
pub fn files(root: &Path) -> Result<Vec<String>, ScanError> {
    let mut out = if root.join(".git").exists() {
        git_files(root)?
    } else {
        let mut out = Vec::new();
        walk(root, "", &mut out)?;
        out
    };
    out.sort();
    out.dedup();
    Ok(out)
}

fn git_files(root: &Path) -> Result<Vec<String>, ScanError> {
    let output = Command::new("git")
        .arg("-C")
        .arg(root)
        .args([
            "ls-files",
            "-z",
            "--cached",
            "--others",
            "--exclude-standard",
        ])
        .output()
        .map_err(|_| ScanError::Git)?;
    if !output.status.success() {
        return Err(ScanError::Git);
    }
    let listing = String::from_utf8(output.stdout).map_err(|_| ScanError::Git)?;
    Ok(listing
        .split('\0')
        .filter(|p| !p.is_empty())
        // A tracked file deleted in the working tree has nothing to read.
        .filter(|p| root.join(p).is_file())
        .map(str::to_owned)
        .collect())
}

fn walk(root: &Path, prefix: &str, out: &mut Vec<String>) -> Result<(), ScanError> {
    let dir = root.join(prefix);
    let read = |_| ScanError::Read {
        path: prefix.to_owned(),
    };
    let mut entries: Vec<_> = fs::read_dir(&dir)
        .map_err(read)?
        .collect::<Result<_, _>>()
        .map_err(read)?;
    entries.sort_by_key(|e| e.file_name());
    for entry in entries {
        let Some(name) = entry.file_name().to_str().map(str::to_owned) else {
            return Err(ScanError::Read {
                path: prefix.to_owned(),
            });
        };
        if name.starts_with('.') || name == "target" {
            continue;
        }
        let path = if prefix.is_empty() {
            name
        } else {
            format!("{prefix}/{name}")
        };
        let kind = entry
            .file_type()
            .map_err(|_| ScanError::Read { path: path.clone() })?;
        if kind.is_dir() {
            walk(root, &path, out)?;
        } else if kind.is_file() {
            out.push(path);
        }
    }
    Ok(())
}
