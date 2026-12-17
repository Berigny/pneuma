//! E22-T02's signed binary, in one run the owner starts on their Mac.
//!
//! `codesign` signs only with an identity whose certificate is trusted for
//! code signing ([`crate::codesign`]). The owner chose to trust the
//! self-signed certificate once, approving the system's dialog themselves
//! (decisions, 2026-12-17). [`sign_once`] makes the certificate in a
//! throwaway keychain as the signing tests do, asks [`Trust`] to trust it
//! for code signing only, signs a copy of the MCP probe's release build,
//! checks the signature with `codesign --verify --strict --verbose=2`, and
//! reads the fields of `codesign -dvv` that hold no key material. Then,
//! pass or fail, it removes the trust setting and deletes the keychain,
//! and checks that the person's search list, default keychain and trust
//! settings are as they were before the run.
//!
//! [`UserTrust`], the real step, changes the person's own trust settings in
//! the user domain through `/usr/bin/security add-trusted-cert -p codeSign`,
//! which the system allows only after the person approves its dialog, and
//! removes them through `security remove-trusted-cert`, which asks again.
//! It is used only by the one ignored test the owner runs by hand. Every
//! other test gives [`sign_once`] a stand-in that changes nothing.

use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use crate::codesign::{self, display, identities, make_identity, run, run_within, verify};
use crate::codesign::{CERT_FILE, IDENTITY};
use crate::keychain::{user_keychains, SECURITY};
use crate::signing::SigningKeychain;
use crate::ProbeError;

/// How long the person has to answer a trust dialog.
pub const DIALOG_WAIT: Duration = Duration::from_secs(300);

/// The signed copy's file name in the run's folder.
pub const BINARY: &str = "pneuma-mcp-probe";

/// The step that trusts the certificate for code signing, and takes the
/// trust away again.
pub trait Trust {
    /// Trust the certificate in the file `cert` for code signing, with
    /// `keychain` the one keychain it may be added to.
    fn add(&mut self, keychain: &Path, cert: &Path) -> Result<(), ProbeError>;

    /// Remove the trust setting of the certificate in the file `cert`.
    fn remove(&mut self, cert: &Path) -> Result<(), ProbeError>;
}

/// The person's own trust settings, in the user domain. Each call raises
/// the system's dialog, which the person approves or refuses.
pub struct UserTrust;

impl Trust for UserTrust {
    fn add(&mut self, keychain: &Path, cert: &Path) -> Result<(), ProbeError> {
        let ran = run_within(
            Command::new(SECURITY)
                .args(["add-trusted-cert", "-r", "trustRoot", "-p", "codeSign"])
                .arg("-k")
                .arg(keychain)
                .arg(cert),
            b"",
            "add-trusted-cert",
            DIALOG_WAIT,
        )?;
        if !ran.ok {
            return Err(ProbeError::Tool(format!(
                "add-trusted-cert: {}",
                ran.stderr.trim()
            )));
        }
        Ok(())
    }

    fn remove(&mut self, cert: &Path) -> Result<(), ProbeError> {
        let ran = run_within(
            Command::new(SECURITY).arg("remove-trusted-cert").arg(cert),
            b"",
            "remove-trusted-cert",
            DIALOG_WAIT,
        )?;
        if !ran.ok {
            return Err(ProbeError::Tool(format!(
                "remove-trusted-cert: {}",
                ran.stderr.trim()
            )));
        }
        Ok(())
    }
}

/// The person's search list and default keychain, and their trust
/// settings in the user and admin domains, code signing's among them, as
/// `security` prints them. Only compared: its `Debug` prints sizes, never
/// what a setting names.
#[derive(Clone, PartialEq, Eq)]
pub struct Theirs {
    keychains: String,
    trust: Vec<(bool, Vec<u8>, String)>,
}

impl fmt::Debug for Theirs {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Theirs {{ keychains: {} bytes", self.keychains.len())?;
        for (domain, (ok, out, err)) in ["user", "admin"].iter().zip(&self.trust) {
            write!(
                f,
                ", {domain} trust: {ok}, {} and {} bytes",
                out.len(),
                err.len()
            )?;
        }
        f.write_str(" }")
    }
}

impl Theirs {
    /// Whether the trust settings, alone, are the same as `other`'s.
    pub fn same_trust(&self, other: &Theirs) -> bool {
        self.trust == other.trust
    }
}

/// Read [`Theirs`]: `security list-keychains -d user`, `security
/// default-keychain -d user`, and `security dump-trust-settings` for the
/// user domain and with `-d` for the admin domain. Reading changes
/// nothing and asks for nothing. A domain with no settings is read as
/// `security` reports it, a failure with its message, and compared so.
pub fn theirs() -> Result<Theirs, ProbeError> {
    let keychains = user_keychains()?;
    let mut trust = Vec::new();
    for args in [&["dump-trust-settings"][..], &["dump-trust-settings", "-d"]] {
        let ran = run(
            Command::new(SECURITY).args(args),
            b"",
            "dump-trust-settings",
        )?;
        trust.push((ran.ok, ran.stdout.to_vec(), ran.stderr));
    }
    Ok(Theirs { keychains, trust })
}

/// What the signed copy shows.
#[derive(Debug)]
pub struct Signed {
    /// `codesign --verify --strict --verbose=2`'s lines, with the copy's
    /// path given as [`BINARY`].
    pub verified: Vec<String>,
    /// The fields of `codesign -dvv` ([`codesign::FIELDS`]).
    pub fields: Vec<(String, String)>,
    /// How many identities in the keychain were trusted when it signed.
    pub trusted_identities: usize,
}

/// Check that `binary` passes `codesign --verify --strict --verbose=2` and
/// is signed by [`IDENTITY`], not ad hoc, and read what it shows.
pub fn check_signed(binary: &Path) -> Result<Signed, ProbeError> {
    let checked = verify(binary)?;
    let path = binary.display().to_string();
    let verified: Vec<String> = checked
        .stderr
        .lines()
        .map(|l| l.replace(&path, BINARY))
        .collect();
    let valid = verified.iter().any(|l| l.ends_with("valid on disk"))
        && verified
            .iter()
            .any(|l| l.ends_with("satisfies its Designated Requirement"));
    if !checked.ok || !valid {
        return Err(ProbeError::Unexpected(format!(
            "codesign --verify --strict refused the signed copy: {}",
            verified.join(" / ")
        )));
    }
    let fields = display(binary)?;
    let first = |name: &str| {
        fields
            .iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.as_str())
    };
    if first("Authority") != Some(IDENTITY) || first("Signature") == Some("adhoc") {
        return Err(ProbeError::Unexpected(format!(
            "the copy is not signed by \"{IDENTITY}\": Authority {:?}, Signature {:?}",
            first("Authority"),
            first("Signature")
        )));
    }
    Ok(Signed {
        verified,
        fields,
        trusted_identities: 0,
    })
}

/// The trust step, held while the certificate may be trusted. Finished or
/// dropped, it removes the trust setting when the step said it was added,
/// when the step never returned, or when the trust settings differ from
/// before; then it deletes the certificate's file.
struct Trusted<'a> {
    trust: &'a mut dyn Trust,
    cert: PathBuf,
    keep: PathBuf,
    pem: Vec<u8>,
    before: Theirs,
    asked: bool,
    added: Option<bool>,
    done: bool,
}

impl Trusted<'_> {
    fn add(&mut self, keychain: &Path) -> Result<(), ProbeError> {
        fs::write(&self.cert, &self.pem)?;
        self.asked = true;
        let added = self.trust.add(keychain, &self.cert);
        self.added = Some(added.is_ok());
        added
    }

    /// Whether the trust setting must be removed.
    fn to_remove(&self) -> bool {
        if !self.asked {
            return false;
        }
        let changed = match theirs() {
            Ok(now) => !now.same_trust(&self.before),
            Err(_) => true,
        };
        self.added != Some(false) || changed
    }

    fn finish(&mut self, say: &mut dyn FnMut(&str)) -> Result<bool, ProbeError> {
        self.done = true;
        let mut out = Ok(false);
        if self.to_remove() {
            say("removing the trust setting: approve the system's dialog");
            out = self.remove().map(|()| true);
        }
        if self.cert.exists() {
            // The certificate, which is public, written for the trust step.
            let removed = fs::remove_file(&self.cert); // DELETE-OK(the signing check's certificate)
            if let Err(e) = removed {
                out = out.and(Err(e.into()));
            }
        }
        out
    }

    fn remove(&mut self) -> Result<(), ProbeError> {
        if !self.cert.exists() {
            fs::write(&self.cert, &self.pem)?;
        }
        let Err(e) = self.trust.remove(&self.cert) else {
            return Ok(());
        };
        // The trust setting stays: keep the certificate outside the run's
        // folder, so the person can remove it by hand.
        let kept = self
            .keep
            .join(format!("pneuma-signing-check-{}.pem", std::process::id()));
        let how = match fs::write(&kept, &self.pem) {
            Ok(()) => format!(
                "remove it with `/usr/bin/security remove-trusted-cert {}`, then delete that file",
                kept.display()
            ),
            Err(w) => format!("the certificate could not be kept either ({w})"),
        };
        Err(ProbeError::Unexpected(format!(
            "the trust setting of \"{IDENTITY}\" was not removed ({e}); {how}"
        )))
    }
}

impl Drop for Trusted<'_> {
    fn drop(&mut self) {
        if !self.done {
            // A run that panicked: take the trust away all the same.
            let _ = self.finish(&mut |_: &str| {});
        }
    }
}

/// Make the identity in a throwaway keychain in `root`, trust it for code
/// signing through `trust`, sign a copy of `built` in `root` with it, and
/// check the signature; then, pass or fail, remove the trust setting,
/// delete the keychain and check that [`theirs`] is as it was. `root` and
/// `keep` must be absolute; `keep` holds the certificate only when the
/// trust setting could not be removed. `say` is told each step.
pub fn sign_once(
    root: &Path,
    keep: &Path,
    built: &Path,
    trust: &mut dyn Trust,
    say: &mut dyn FnMut(&str),
) -> Result<Signed, ProbeError> {
    for folder in [root, keep] {
        if !folder.is_absolute() {
            return Err(ProbeError::Relative(folder.to_path_buf()));
        }
    }
    let before = theirs()?;
    say("read the search list, default keychain and trust settings");
    let keychain = SigningKeychain::create(root)?;
    say("made a throwaway keychain");
    let pem = make_identity(&keychain, root)?;
    say(&format!("made the certificate \"{IDENTITY}\" in it"));
    let binary = root.join(BINARY);
    fs::copy(built, &binary)?;

    let mut trusted = Trusted {
        trust,
        cert: root.join(CERT_FILE),
        keep: keep.to_path_buf(),
        pem,
        before: before.clone(),
        asked: false,
        added: None,
        done: false,
    };
    let signed = sign_trusted(&keychain, &binary, &mut trusted, say);
    let removed = trusted.finish(say);
    drop(trusted);
    match &removed {
        Ok(true) => say("removed the trust setting"),
        Ok(false) => say("no trust setting to remove"),
        Err(_) => say("could not remove the trust setting"),
    }

    let path = keychain.path().to_path_buf();
    let deleted = keychain.delete().and_then(|()| {
        if path.exists() {
            Err(ProbeError::Unexpected(
                "the keychain file is still there".into(),
            ))
        } else {
            Ok(())
        }
    });
    if deleted.is_ok() {
        say("deleted the throwaway keychain");
    }
    let same = theirs().and_then(|after| {
        if after == before {
            Ok(())
        } else {
            Err(ProbeError::Unexpected(format!(
                "the search list, default keychain or trust settings differ from before the run: {before:?} then {after:?}"
            )))
        }
    });
    if same.is_ok() {
        say("the search list, default keychain and trust settings are as they were");
    }

    let cleanup: Vec<String> = [removed.map(|_| ()), deleted, same]
        .into_iter()
        .filter_map(Result::err)
        .map(|e| e.to_string())
        .collect();
    match (signed, cleanup.is_empty()) {
        (signed, true) => signed,
        (Ok(_), false) => Err(ProbeError::Unexpected(cleanup.join("; "))),
        (Err(e), false) => Err(ProbeError::Unexpected(format!(
            "{e}; then {}",
            cleanup.join("; ")
        ))),
    }
}

/// The steps between trusting the certificate and checking the signature.
fn sign_trusted(
    keychain: &SigningKeychain,
    binary: &Path,
    trusted: &mut Trusted<'_>,
    say: &mut dyn FnMut(&str),
) -> Result<Signed, ProbeError> {
    say("asking to trust the certificate for code signing: approve the system's dialog");
    trusted.add(keychain.path())?;
    say("trusted for code signing");
    let count = identities(keychain, true)?;
    say(&format!("trusted identities in the keychain: {count}"));
    codesign::sign(keychain, binary)?;
    say("signed the copy");
    let mut signed = check_signed(binary)?;
    signed.trusted_identities = count;
    Ok(signed)
}
