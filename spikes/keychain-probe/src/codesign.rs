//! E22-T02's code signing: a self-signed code-signing identity made in the
//! signing check's throwaway keychain ([`crate::signing`]), `codesign`
//! asked to sign a binary with it, and the signature checked.
//!
//! The certificate is made by `/usr/bin/openssl` for one day, its key an
//! RSA key of 2048 bits, with key usage digital signature and extended key
//! usage code signing, both critical, and the common name [`IDENTITY`]. Its
//! key goes from `openssl genrsa`'s standard output, in memory, to the
//! standard input of `openssl req` and of `security import`, and is never
//! written to a file. The certificate and openssl's configuration are
//! written to the folder given, which must be an absolute path, and
//! deleted once imported. The key is imported with `/usr/bin/codesign` as
//! the one application its access list trusts, and its partition list is
//! set to Apple's tools, so `codesign` could use it with no dialog.
//!
//! Here the certificate is trusted by no one: nothing is added to any trust
//! settings. `codesign` finds no identity in this keychain then, though the
//! keychain holds one: a search for trusted identities alone finds none
//! ([`identities`] counts both kinds), which is what `codesign` appears to
//! ask for. The owner chose to trust it for code signing for one run of
//! their own, approving the system's dialog themselves ([`crate::trust`]).
//! The same binary signed ad hoc ([`sign_ad_hoc`]), which needs no
//! identity, is the control that `codesign --verify --strict` passes on
//! the Mac.
//!
//! `/usr/bin/security` takes the keychain's password only as an argument,
//! so for `set-key-partition-list` it is on that command line while the
//! command runs. It is the throwaway keychain's synthetic password, drawn
//! for the run.
//!
//! Every tool is named by its full path and given [`WAIT`] to finish. A
//! tool that would wait on a dialog is killed when that runs out, and the
//! check fails rather than waiting for the person.

use std::fs;
use std::io::{Read, Write};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use security_framework::item::{ItemClass, ItemSearchOptions, Limit};
use zeroize::Zeroizing;

use crate::keychain::{NOT_FOUND, SECURITY};
use crate::signing::SigningKeychain;
use crate::ProbeError;

/// The certificate's common name, and the identity `codesign` is given.
pub const IDENTITY: &str = "pneuma signing check";

/// The system's openssl, which on macOS is LibreSSL.
pub const OPENSSL: &str = "/usr/bin/openssl";

/// The system's code-signing tool.
pub const CODESIGN: &str = "/usr/bin/codesign";

/// How long any one tool may take.
pub const WAIT: Duration = Duration::from_secs(120);

/// openssl's configuration: the subject and the certificate's extensions.
const CONFIG: &str = "[req]
distinguished_name = dn
prompt = no
[dn]
CN = pneuma signing check
[ext]
basicConstraints = critical,CA:false
keyUsage = critical,digitalSignature
extendedKeyUsage = critical,codeSigning
subjectKeyIdentifier = hash
";

/// The configuration's file name in the folder.
pub const CONFIG_FILE: &str = "signing-check.cnf";

/// The certificate's file name in the folder, while it is imported.
pub const CERT_FILE: &str = "signing-check.pem";

/// What a tool wrote, and whether it succeeded.
pub struct Ran {
    /// Whether it exited with status 0.
    pub ok: bool,
    /// Its standard output, cleared when dropped.
    pub stdout: Zeroizing<Vec<u8>>,
    /// Its standard error.
    pub stderr: String,
}

/// Run `command`, with `input` on its standard input, and wait at most
/// [`WAIT`] for it. A tool still running then is killed, and `what` is
/// reported as failed.
pub fn run(command: &mut Command, input: &[u8], what: &str) -> Result<Ran, ProbeError> {
    run_within(command, input, what, WAIT)
}

/// Run `command` as [`run`] does, waiting at most `wait` for it.
pub fn run_within(
    command: &mut Command,
    input: &[u8],
    what: &str,
    wait: Duration,
) -> Result<Ran, ProbeError> {
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let mut stdin = child
        .stdin
        .take()
        .ok_or_else(|| ProbeError::Tool(what.into()))?;
    let mut stdout = child
        .stdout
        .take()
        .ok_or_else(|| ProbeError::Tool(what.into()))?;
    let mut stderr = child
        .stderr
        .take()
        .ok_or_else(|| ProbeError::Tool(what.into()))?;
    let input = Zeroizing::new(input.to_vec());
    let writer = thread::spawn(move || {
        let _ = stdin.write_all(&input);
    });
    let errors = thread::spawn(move || {
        let mut err = Vec::new();
        stderr.read_to_end(&mut err).map(|_| err)
    });
    let (sent, got) = mpsc::channel();
    let reader = thread::spawn(move || {
        let mut out = Zeroizing::new(Vec::new());
        let read = stdout.read_to_end(&mut out).map(|_| out);
        let _ = sent.send(read);
    });
    let Ok(out) = got.recv_timeout(wait) else {
        let _ = child.kill();
        let _ = child.wait();
        return Err(ProbeError::Tool(format!(
            "{what} (did not finish in {} s; a dialog may have been waiting)",
            wait.as_secs()
        )));
    };
    let status = child.wait()?;
    let _ = writer.join();
    let _ = reader.join();
    let err = errors.join().map_err(|_| ProbeError::Tool(what.into()))??;
    let out = out?;
    Ok(Ran {
        ok: status.success(),
        stdout: out,
        stderr: String::from_utf8_lossy(&err).into_owned(),
    })
}

/// Run `command` as [`run`] does, and fail unless it succeeds.
fn must(command: &mut Command, input: &[u8], what: &str) -> Result<Ran, ProbeError> {
    let ran = run(command, input, what)?;
    if !ran.ok {
        return Err(ProbeError::Tool(format!("{what}: {}", ran.stderr.trim())));
    }
    Ok(ran)
}

/// Make the self-signed code-signing identity [`IDENTITY`] in `keychain`,
/// writing only the configuration and the certificate to `folder`, an
/// absolute path, and deleting both before returning, pass or fail. It
/// returns the certificate in PEM, which is public: no key is in it.
pub fn make_identity(keychain: &SigningKeychain, folder: &Path) -> Result<Vec<u8>, ProbeError> {
    if !folder.is_absolute() {
        return Err(ProbeError::Relative(folder.to_path_buf()));
    }
    let config = folder.join(CONFIG_FILE);
    let cert = folder.join(CERT_FILE);
    let made = make_identity_with(keychain, &config, &cert);
    let mut gone = Ok(());
    for file in [&config, &cert] {
        if file.exists() {
            // The check's own configuration and certificate, never a key.
            let removed = fs::remove_file(file); // DELETE-OK(the signing check's certificate and configuration)
            if let Err(e) = removed {
                gone = Err(e.into());
            }
        }
    }
    made.and_then(|pem| gone.map(|()| pem))
}

fn make_identity_with(
    keychain: &SigningKeychain,
    config: &Path,
    cert: &Path,
) -> Result<Vec<u8>, ProbeError> {
    fs::write(config, CONFIG)?;
    let key = must(
        Command::new(OPENSSL).args(["genrsa", "2048"]),
        b"",
        "openssl genrsa",
    )?
    .stdout;
    if !key.starts_with(b"-----BEGIN RSA PRIVATE KEY-----") {
        return Err(ProbeError::Unexpected("openssl gave no key".into()));
    }
    must(
        Command::new(OPENSSL)
            .args(["req", "-new", "-x509", "-key", "/dev/stdin", "-days", "1"])
            .arg("-out")
            .arg(cert)
            .arg("-config")
            .arg(config)
            .args(["-extensions", "ext"]),
        &key,
        "openssl req",
    )?;
    keychain.unlocked()?;
    must(
        Command::new(SECURITY)
            .args(["import", "/dev/stdin", "-k"])
            .arg(keychain.path())
            .args(["-t", "priv", "-f", "openssl", "-x", "-T", CODESIGN]),
        &key,
        "import of the key",
    )?;
    drop(key);
    must(
        Command::new(SECURITY)
            .arg("import")
            .arg(cert)
            .arg("-k")
            .arg(keychain.path())
            .args(["-t", "cert", "-f", "openssl"]),
        b"",
        "import of the certificate",
    )?;
    must(
        Command::new(SECURITY)
            .args(["set-key-partition-list", "-S", "apple-tool:,apple:", "-s"])
            .args(["-k", keychain.password()])
            .arg(keychain.path()),
        b"",
        "set-key-partition-list",
    )?;
    let pem = fs::read(cert)?;
    if !pem.starts_with(b"-----BEGIN CERTIFICATE-----") || holds(&pem, b"PRIVATE KEY") {
        return Err(ProbeError::Unexpected(
            "openssl's certificate is not one certificate in PEM".into(),
        ));
    }
    Ok(pem)
}

/// Whether `piece` occurs in `bytes`.
fn holds(bytes: &[u8], piece: &[u8]) -> bool {
    bytes.windows(piece.len()).any(|w| w == piece)
}

/// Sign `binary` in place with [`IDENTITY`] from `keychain` alone, with no
/// timestamp, so nothing goes to the network.
pub fn sign(keychain: &SigningKeychain, binary: &Path) -> Result<Ran, ProbeError> {
    keychain.unlocked()?;
    must(
        Command::new(CODESIGN)
            .args(["--sign", IDENTITY, "--keychain"])
            .arg(keychain.path())
            .args(["--timestamp=none", "--force"])
            .arg(binary),
        b"",
        "codesign --sign",
    )
}

/// Sign `binary` in place ad hoc (`--sign -`): no identity, no
/// certificate and no timestamp.
pub fn sign_ad_hoc(binary: &Path) -> Result<Ran, ProbeError> {
    must(
        Command::new(CODESIGN)
            .args(["--sign", "-", "--timestamp=none", "--force"])
            .arg(binary),
        b"",
        "codesign --sign -",
    )
}

/// How many identities `keychain` holds: all of them, or with
/// `trusted_only` only those whose certificate is trusted.
pub fn identities(keychain: &SigningKeychain, trusted_only: bool) -> Result<usize, ProbeError> {
    let found = ItemSearchOptions::new()
        .class(ItemClass::identity())
        .keychains(&[keychain.unlocked()?])
        .trusted_only(Some(trusted_only))
        .load_refs(true)
        .limit(Limit::All)
        .search();
    match found {
        Ok(items) => Ok(items.len()),
        Err(e) if e.code() == NOT_FOUND => Ok(0),
        Err(e) => Err(e.into()),
    }
}

/// `codesign --verify --strict --verbose=2` of `binary`.
pub fn verify(binary: &Path) -> Result<Ran, ProbeError> {
    run(
        Command::new(CODESIGN)
            .args(["--verify", "--strict", "--verbose=2"])
            .arg(binary),
        b"",
        "codesign --verify",
    )
}

/// The fields of `codesign -dvv` that hold no key material and no path:
/// the identifier, the format, the authorities or `adhoc`, the team id,
/// the signature's size and what it seals.
pub const FIELDS: [&str; 8] = [
    "Identifier",
    "Format",
    "Authority",
    "Signature",
    "Signature size",
    "Info.plist",
    "TeamIdentifier",
    "Sealed Resources",
];

/// The [`FIELDS`] of `codesign -dvv` of `binary`, in its order, each as it
/// printed them.
pub fn display(binary: &Path) -> Result<Vec<(String, String)>, ProbeError> {
    let ran = must(
        Command::new(CODESIGN).arg("-dvv").arg(binary),
        b"",
        "codesign -dvv",
    )?;
    Ok(ran
        .stderr
        .lines()
        .filter_map(|l| l.split_once('='))
        .filter(|(k, _)| FIELDS.contains(k))
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect())
}

/// The versions the check records: macOS's (`sw_vers`), openssl's, and the
/// Command Line Tools' package (`pkgutil`), or `none` where there is none.
/// `codesign` and `security` print no version of their own.
pub fn versions() -> Result<Vec<(String, String)>, ProbeError> {
    let text = |command: &mut Command, what: &str| -> Result<String, ProbeError> {
        let ran = run(command, b"", what)?;
        Ok(if ran.ok {
            String::from_utf8_lossy(&ran.stdout).trim().to_string()
        } else {
            "none".to_string()
        })
    };
    let macos = format!(
        "{} ({})",
        text(
            Command::new("/usr/bin/sw_vers").arg("-productVersion"),
            "sw_vers"
        )?,
        text(
            Command::new("/usr/bin/sw_vers").arg("-buildVersion"),
            "sw_vers"
        )?
    );
    let openssl = text(Command::new(OPENSSL).arg("version"), "openssl version")?;
    let tools = text(
        Command::new("/usr/sbin/pkgutil").arg("--pkg-info=com.apple.pkg.CLTools_Executables"),
        "pkgutil",
    )?;
    let tools = tools
        .lines()
        .find_map(|l| l.strip_prefix("version: "))
        .unwrap_or("none")
        .to_string();
    let arch = text(Command::new("/usr/bin/uname").arg("-m"), "uname")?;
    Ok(vec![
        ("macOS".into(), macos),
        ("machine".into(), arch),
        ("openssl".into(), openssl),
        ("Command Line Tools".into(), tools),
    ])
}
