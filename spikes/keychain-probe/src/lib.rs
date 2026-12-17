//! A probe for E22-T03: a synthetic vault's recovery key held in the
//! macOS Keychain through `security-framework` 3.7, never in a file; a
//! restore from that key alone into an empty key store after two
//! erasures; and a show-once screen prototype.
//!
//! The keychain is a throwaway file the probe makes in a temporary folder,
//! with a synthetic password drawn for the run, and deletes at the end of
//! every run, pass or fail ([`keychain`]). Keychain Services may show no
//! dialog while the probe runs. The vault, its records and its key are
//! synthetic ([`synthetic`]). The screen shows the key once ([`screen`]),
//! and after the run the probe searches its own files and log for the key
//! ([`search`], [`log`]). macOS only.
//!
//! It is also the probe for E22-T02: a test store key held in a throwaway
//! keychain of its own, signing a synthetic checkpoint through the store's
//! `Signer` trait ([`signing`]), and a self-signed code-signing identity in
//! that keychain signing a release build of the MCP probe ([`codesign`]),
//! which `codesign` uses once the owner trusts it for one run ([`trust`]).

pub mod codesign;
pub mod keychain;
pub mod log;
pub mod screen;
pub mod search;
pub mod signing;
pub mod synthetic;
pub mod trust;

use std::fmt;
use std::io;
use std::path::PathBuf;

use pneuma_vault::VaultError;

/// Why a step of the probe failed.
#[derive(Debug)]
pub enum ProbeError {
    /// A keychain call failed, with Keychain Services' status code.
    Keychain(i32),
    /// The keychain's folder is not an absolute path. Keychain Services
    /// reads a relative path from `~/Library/Keychains`, which is the
    /// person's own, so the probe refuses one.
    Relative(PathBuf),
    /// The keychain file is there already: the probe makes its own.
    Exists(PathBuf),
    /// Keychain Services would still show a dialog.
    DialogsAllowed,
    /// `/usr/bin/security` failed, with what it was asked.
    Tool(String),
    /// The vault refused, with its error.
    Vault(VaultError),
    /// A file could not be read or written.
    Io(io::Error),
    /// A step did not end as the probe expects, with what it found.
    Unexpected(String),
}

impl fmt::Display for ProbeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ProbeError::Keychain(code) => write!(f, "keychain status {code}"),
            ProbeError::Relative(p) => write!(f, "not an absolute folder: {}", p.display()),
            ProbeError::Exists(p) => write!(f, "already there: {}", p.display()),
            ProbeError::DialogsAllowed => f.write_str("keychain dialogs are still allowed"),
            ProbeError::Tool(what) => write!(f, "/usr/bin/security {what} failed"),
            ProbeError::Vault(e) => write!(f, "vault: {e}"),
            ProbeError::Io(e) => write!(f, "io: {e}"),
            ProbeError::Unexpected(what) => f.write_str(what),
        }
    }
}

impl std::error::Error for ProbeError {}

impl From<security_framework::base::Error> for ProbeError {
    fn from(e: security_framework::base::Error) -> ProbeError {
        ProbeError::Keychain(e.code())
    }
}

impl From<VaultError> for ProbeError {
    fn from(e: VaultError) -> ProbeError {
        ProbeError::Vault(e)
    }
}

impl From<io::Error> for ProbeError {
    fn from(e: io::Error) -> ProbeError {
        ProbeError::Io(e)
    }
}
