//! The search after a run: every file under the probe's folder, its log
//! included, read whole and searched for any 8 bytes of the recovery key
//! in each form the probe could have written them: the raw bytes, hex in
//! either case, and the screen's lines.

use std::fs;
use std::path::{Path, PathBuf};

use zeroize::Zeroizing;

use crate::screen::key_lines;
use crate::ProbeError;

/// A piece of the key found in a file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hit {
    /// The file.
    pub file: PathBuf,
    /// The form the piece was in: `raw`, `hex`, `HEX` or `screen`.
    pub form: &'static str,
}

/// What a search read and found.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Searched {
    /// The files read.
    pub files: Vec<PathBuf>,
    /// Each file and form that holds a piece of the key.
    pub hits: Vec<Hit>,
}

/// Each 8-byte piece of the key in each form, with the form's name. A
/// piece of 64 random bits does not turn up by chance.
pub fn pieces(key: &[u8]) -> Vec<(&'static str, Zeroizing<Vec<u8>>)> {
    let mut out = Vec::new();
    for eight in key.chunks(8) {
        out.push(("raw", Zeroizing::new(eight.to_vec())));
        let mut lower = Zeroizing::new(Vec::with_capacity(16));
        let mut upper = Zeroizing::new(Vec::with_capacity(16));
        for b in eight {
            for d in [b >> 4, b & 0xf] {
                lower.push(b"0123456789abcdef"[usize::from(d)]);
                upper.push(b"0123456789ABCDEF"[usize::from(d)]);
            }
        }
        out.push(("hex", lower));
        out.push(("HEX", upper));
    }
    for line in key_lines(key) {
        out.push(("screen", Zeroizing::new(line.as_bytes().to_vec())));
    }
    out
}

/// Search every file under `root` for the key's pieces. Links are not
/// followed.
pub fn search(root: &Path, key: &[u8]) -> Result<Searched, ProbeError> {
    let pieces = pieces(key);
    let mut found = Searched::default();
    let mut folders = vec![root.to_path_buf()];
    while let Some(folder) = folders.pop() {
        let mut entries = fs::read_dir(&folder)?.collect::<Result<Vec<_>, _>>()?;
        entries.sort_by_key(|e| e.path());
        for entry in entries {
            let kind = entry.file_type()?;
            let path = entry.path();
            if kind.is_dir() {
                folders.push(path);
            } else if kind.is_file() {
                let bytes = Zeroizing::new(fs::read(&path)?);
                let mut forms: Vec<&'static str> = pieces
                    .iter()
                    .filter(|(_, piece)| holds(&bytes, piece))
                    .map(|(form, _)| *form)
                    .collect();
                forms.sort_unstable();
                forms.dedup();
                for form in forms {
                    found.hits.push(Hit {
                        file: path.clone(),
                        form,
                    });
                }
                found.files.push(path);
            }
        }
    }
    Ok(found)
}

/// Whether `bytes` holds `piece`.
fn holds(bytes: &[u8], piece: &[u8]) -> bool {
    !piece.is_empty() && bytes.windows(piece.len()).any(|w| w == piece)
}
