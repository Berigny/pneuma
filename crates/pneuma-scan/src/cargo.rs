//! How a run asks Cargo about the workspace (`docs/contracts/scan.md`,
//! section 9.1): `cargo metadata` for the dependency rules, and `cargo
//! tree` for the purity check's reading of each pure crate's tree.

use std::fmt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::ScanError;

/// What a run asks Cargo. The binary asks the real Cargo; a test may answer
/// from a fixture.
pub trait Cargo: fmt::Debug {
    /// The output of `cargo metadata --format-version 1`, parsed.
    fn metadata(&self) -> Result<serde_json::Value, ScanError>;

    /// The output of `cargo tree -p <package> -e normal --prefix none
    /// --target all`: one package per line.
    fn tree(&self, package: &str) -> Result<String, ScanError>;
}

/// The real Cargo, run in a workspace folder with extra arguments, such as
/// `--locked` for the repository or `--offline` for a fixture.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CargoCommand {
    root: PathBuf,
    args: Vec<String>,
}

impl CargoCommand {
    /// Cargo in the workspace at `root`, with `args` after each command's
    /// own.
    pub fn new(root: &Path, args: &[&str]) -> CargoCommand {
        CargoCommand {
            root: root.to_path_buf(),
            args: args.iter().map(|a| (*a).to_owned()).collect(),
        }
    }

    /// Runs `cargo <command>` and returns its standard output. Cargo's own
    /// messages go to standard error unchanged, so a failure explains
    /// itself; the error names only the command.
    fn run(&self, command: &'static str, args: &[&str]) -> Result<String, ScanError> {
        // The Cargo that runs this binary or test, when there is one.
        let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
        let failed = || ScanError::Cargo { command };
        let output = Command::new(cargo)
            .arg(command)
            .args(args)
            .arg("--quiet")
            .args(&self.args)
            .current_dir(&self.root)
            .stdin(Stdio::null())
            .stderr(Stdio::inherit())
            .output()
            .map_err(|_| failed())?;
        if !output.status.success() {
            return Err(failed());
        }
        String::from_utf8(output.stdout).map_err(|_| failed())
    }
}

impl Cargo for CargoCommand {
    fn metadata(&self) -> Result<serde_json::Value, ScanError> {
        let out = self.run("metadata", &["--format-version", "1"])?;
        serde_json::from_str(&out).map_err(|_| ScanError::Cargo {
            command: "metadata",
        })
    }

    fn tree(&self, package: &str) -> Result<String, ScanError> {
        self.run(
            "tree",
            &[
                "-p", package, "-e", "normal", "--prefix", "none", "--target", "all",
            ],
        )
    }
}
