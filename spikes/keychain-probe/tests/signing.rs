//! E22-T02 on this Mac: a self-signed code-signing identity made in a
//! throwaway keychain, which `codesign` will not use while its certificate
//! is untrusted; a release build of the MCP probe signed ad hoc and
//! verified strictly, as the control; and a synthetic checkpoint signed
//! through the store's `Signer` trait with a test store key the keychain
//! holds, then verified as the vault verifies a checkpoint. Each keychain
//! is deleted at the end, pass or fail, with its key and certificate.
//!
//! The owner's one run, `sign_once`, is ignored: it trusts the certificate
//! for code signing in the person's own trust settings, which raises the
//! system's dialog, and is run only by hand (the ticket's Result). The
//! tests of `trust::sign_once` give it a stand-in trust step that changes
//! nothing.

// Helpers outside #[test] functions unwrap as the tests do.
#![allow(clippy::unwrap_used)]

use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

use pneuma_keychain_probe::codesign::{
    self, display, identities, make_identity, sign_ad_hoc, verify, versions, CERT_FILE,
    CONFIG_FILE, IDENTITY,
};
use pneuma_keychain_probe::keychain::{user_keychains, NOT_FOUND};
use pneuma_keychain_probe::search::{search, Hit};
use pneuma_keychain_probe::signing::{SigningKeychain, FILE};
use pneuma_keychain_probe::synthetic::{self, write_capture, V};
use pneuma_keychain_probe::trust::{self, check_signed, theirs, Trust, UserTrust, BINARY};
use pneuma_keychain_probe::ProbeError;
use pneuma_log::VerifyOptions;
use pneuma_store::{verify_store, LogRead, Signer, SystemClock};
use pneuma_vault::{
    AnchorFile, AnchorVerdict, Key, OsEntropy, RecoverySecret, Vault, VaultError, STORE,
};
use security_framework::os::macos::keychain::SecKeychain;

/// A run's folder, resolved, so every path the check writes is absolute.
fn folder() -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().canonicalize().unwrap();
    (dir, path)
}

/// The MCP probe's release build, built here once if it is not there yet.
fn mcp_probe() -> PathBuf {
    static BUILT: OnceLock<PathBuf> = OnceLock::new();
    BUILT
        .get_or_init(|| {
            let probe = Path::new(env!("CARGO_MANIFEST_DIR")).join("../mcp-probe");
            let built = Command::new(env!("CARGO"))
                .arg("build")
                .arg("--manifest-path")
                .arg(probe.join("Cargo.toml"))
                .args(["--locked", "--release"])
                .status()
                .unwrap();
            assert!(built.success());
            probe
                .join("target/release/pneuma-mcp-probe")
                .canonicalize()
                .unwrap()
        })
        .clone()
}

/// Every file under `dir`.
fn files(dir: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            out.extend(files(&path));
        } else {
            out.push(path);
        }
    }
    out.sort();
    out
}

/// Whether `piece` occurs in `bytes`.
fn holds(bytes: &[u8], piece: &[u8]) -> bool {
    bytes.windows(piece.len()).any(|w| w == piece)
}

/// No file under `root` holds a key or a certificate in PEM, and none is a
/// PKCS #12 file.
fn no_key_or_certificate_file(root: &Path) {
    for file in files(root) {
        let bytes = std::fs::read(&file).unwrap();
        for marker in [&b"PRIVATE KEY"[..], b"BEGIN CERTIFICATE"] {
            assert!(!holds(&bytes, marker), "{}", file.display());
        }
        assert_ne!(file.extension().and_then(|e| e.to_str()), Some("p12"));
    }
}

#[test]
fn codesign_finds_no_identity_in_the_untrusted_self_signed_certificate() {
    let theirs = user_keychains().unwrap();
    let (_dir, root) = folder();
    let built = mcp_probe();

    let keychain = SigningKeychain::create(&root).unwrap();
    assert!(!SecKeychain::user_interaction_allowed().unwrap());
    make_identity(&keychain, &root).unwrap();
    // The configuration and the certificate are gone once imported; the
    // key was never written to a file. Keychain Services keeps a lock
    // file, `.fl` and a hex name, beside a keychain while it is open.
    assert!(!root.join(CONFIG_FILE).exists());
    assert!(!root.join(CERT_FILE).exists());
    let left: Vec<PathBuf> = files(&root)
        .into_iter()
        .filter(|f| !f.file_name().unwrap().to_str().unwrap().starts_with(".fl"))
        .collect();
    assert_eq!(left, vec![keychain.path().to_path_buf()]);

    // The keychain holds the identity, and its certificate is trusted by
    // no one.
    assert_eq!(identities(&keychain, false).unwrap(), 1);
    assert_eq!(identities(&keychain, true).unwrap(), 0);

    // codesign, given this keychain alone, finds no identity to sign
    // with, and leaves the binary without the identity's signature.
    let binary = root.join("pneuma-mcp-probe");
    std::fs::copy(&built, &binary).unwrap();
    match codesign::sign(&keychain, &binary) {
        Err(ProbeError::Tool(what)) => {
            assert!(what.contains("no identity found"), "{what}");
        }
        other => panic!(
            "codesign signed with an untrusted identity: {}",
            other.is_ok()
        ),
    }
    if let Ok(fields) = display(&binary) {
        assert!(
            fields
                .iter()
                .all(|(k, v)| k != "Authority" || v != IDENTITY),
            "{fields:?}"
        );
    }
    no_key_or_certificate_file(&root);

    // Then the keychain goes, with the identity's key and certificate.
    let path = keychain.path().to_path_buf();
    keychain.delete().unwrap();
    assert!(!path.exists());
    assert_eq!(user_keychains().unwrap(), theirs);
}

#[test]
fn the_mcp_probe_signed_ad_hoc_verifies_strictly() {
    let (_dir, root) = folder();
    let built = mcp_probe();

    // The release build, copied, so the build itself is left as it was.
    let binary = root.join("pneuma-mcp-probe");
    std::fs::copy(&built, &binary).unwrap();
    sign_ad_hoc(&binary).unwrap();

    let checked = verify(&binary).unwrap();
    assert!(checked.ok, "{}", checked.stderr);
    assert!(
        checked.stderr.contains("valid on disk"),
        "{}",
        checked.stderr
    );
    assert!(
        checked
            .stderr
            .contains("satisfies its Designated Requirement"),
        "{}",
        checked.stderr
    );

    // What the signature says: ad hoc, no authority, no team id.
    let fields = display(&binary).unwrap();
    let field = |name: &str| -> Vec<&str> {
        fields
            .iter()
            .filter(|(k, _)| k == name)
            .map(|(_, v)| v.as_str())
            .collect()
    };
    assert_eq!(field("Signature"), vec!["adhoc"]);
    assert!(field("Authority").is_empty(), "{fields:?}");
    assert_eq!(field("TeamIdentifier"), vec!["not set"]);
    // Signed ad hoc, the identifier is the file's name and a hash.
    assert!(
        field("Identifier")[0].starts_with("pneuma-mcp-probe"),
        "{fields:?}"
    );
    assert!(field("Format")[0].starts_with("Mach-O"), "{fields:?}");
    for (k, v) in &fields {
        eprintln!("codesign -dvv: {k}={v}");
    }
    for (k, v) in versions().unwrap() {
        eprintln!("version: {k}: {v}");
    }

    // A control: the signed binary with one byte changed fails the check.
    let mut bytes = std::fs::read(&binary).unwrap();
    let at = bytes.len() / 2;
    bytes[at] ^= 0xff;
    let tampered = root.join("tampered");
    std::fs::write(&tampered, &bytes).unwrap();
    let refused = verify(&tampered).unwrap();
    assert!(!refused.ok, "{}", refused.stderr);
}

/// A synthetic vault in `vault`, its key store in `keys`, made with the
/// store key read from `keychain`.
fn vault_with(keychain: &SigningKeychain, vault: &Path, keys: &Path) -> V {
    std::fs::create_dir_all(vault).unwrap();
    let recovery = RecoverySecret::new(Key::draw(&mut OsEntropy).unwrap().as_bytes())
        .unwrap()
        .public();
    let seed = keychain.store_seed().unwrap();
    Vault::init(
        vault,
        synthetic::seams(keys, vault).unwrap(),
        Box::new(SystemClock),
        synthetic::NAME,
        &seed,
        recovery,
        &synthetic::shipped,
    )
    .unwrap()
}

#[test]
fn a_synthetic_checkpoint_signed_through_the_keychain_verifies_as_the_vault_does() {
    let theirs = user_keychains().unwrap();
    let (_dir, root) = folder();
    let vault = root.join("vault");
    let keys = root.join("keys");

    let keychain = SigningKeychain::create(&root).unwrap();
    keychain.hold_new_store_key().unwrap();
    // A second key is refused: the item is held once.
    assert!(matches!(
        keychain.hold_new_store_key(),
        Err(ProbeError::Keychain(_))
    ));
    let mut v = vault_with(&keychain, &vault, &keys);
    for n in 1..=2 {
        write_capture(&mut v, n).unwrap();
    }

    // The checkpoint, signed through the trait by the keychain's key.
    let signer = keychain.signer().unwrap();
    assert_eq!(signer.public_key(), v.log().genesis().key);
    v.checkpoint(&signer).unwrap();

    // Verified as the vault verifies one: the anchor file of the newest
    // checkpoint, read back from its bytes, is signed by the store key
    // over its checkpoint, the log agrees with it, and the store verifies.
    let anchor = AnchorFile::parse(&v.anchor_file().unwrap().to_bytes()).unwrap();
    assert_eq!(anchor.store_key, signer.public_key());
    assert_eq!(
        anchor.signed_by().as_deref(),
        Some(v.log().genesis().signer.as_str())
    );
    assert_eq!(v.check_anchor_file(&anchor), AnchorVerdict::Equal);
    let report = verify_store(&vault.join(STORE), VerifyOptions::default()).unwrap();
    assert!(report.findings.is_empty(), "{:?}", report.findings);

    // A control: an anchor whose signature has one character changed is
    // signed by no one.
    let mut forged = anchor.clone();
    let at = forged.signature.find("\"sig\":\"").unwrap() + 7;
    let was = &forged.signature[at..=at];
    let to = if was == "A" { "B" } else { "A" };
    forged.signature.replace_range(at..=at, to);
    assert_ne!(forged.signature, anchor.signature);
    assert_eq!(forged.signed_by(), None);

    // A control: a store key held in another keychain is refused, and the
    // log is as it was.
    let other_folder = root.join("other");
    std::fs::create_dir_all(&other_folder).unwrap();
    let other = SigningKeychain::create(&other_folder).unwrap();
    other.hold_new_store_key().unwrap();
    let wrong = other.signer().unwrap();
    assert_ne!(wrong.public_key(), signer.public_key());
    assert!(matches!(
        v.checkpoint(&wrong),
        Err(VaultError::Store("S_STORE_KEY"))
    ));
    assert_eq!(v.anchor_file().unwrap().to_bytes(), anchor.to_bytes());
    drop(wrong);
    other.delete().unwrap();
    drop(v);

    // The seed is in no file under the run's folder, the keychain files
    // and the vault's sealed key file among them.
    let seed = keychain.store_seed().unwrap();
    let found = search(&root, seed.as_bytes()).unwrap();
    assert!(found.files.iter().any(|f| f == keychain.path()));
    assert!(found.files.len() > 5, "{:?}", found.files);
    assert_eq!(found.hits, Vec::<Hit>::new());
    drop(seed);

    // Then the test key is deleted, and the signer can no longer sign.
    keychain.forget_store_key().unwrap();
    assert!(!keychain.holds_store_key().unwrap());
    assert!(matches!(
        keychain.store_seed(),
        Err(ProbeError::Keychain(NOT_FOUND))
    ));
    let object = "sha256:0000000000000000000000000000000000000000000000000000000000000001";
    let refused = signer
        .sign(object, "witness", "service:x", "2026-12-17T00:00:00.000Z")
        .unwrap_err();
    assert_eq!(refused.code_str(), "S_STORE_KEY");
    drop(signer);
    let path = keychain.path().to_path_buf();
    keychain.delete().unwrap();
    assert!(!path.exists());
    assert_eq!(user_keychains().unwrap(), theirs);
}

#[test]
fn the_signing_keychain_is_a_throwaway_file_gone_pass_or_fail() {
    let theirs = user_keychains().unwrap();

    // A relative folder is refused before Keychain Services or a tool is
    // called, since Keychain Services would read it from
    // ~/Library/Keychains.
    assert!(matches!(
        SigningKeychain::create(Path::new("relative")),
        Err(ProbeError::Relative(_))
    ));

    let (_dir, root) = folder();
    let made = SigningKeychain::create(&root).unwrap();
    let path = made.path().to_path_buf();
    assert_eq!(path, root.join(FILE));
    assert!(!SecKeychain::user_interaction_allowed().unwrap());
    assert!(!user_keychains().unwrap().contains(path.to_str().unwrap()));
    assert!(matches!(
        make_identity(&made, Path::new("relative")),
        Err(ProbeError::Relative(_))
    ));
    assert!(matches!(
        SigningKeychain::create(&root),
        Err(ProbeError::Exists(_))
    ));
    made.delete().unwrap();
    assert!(!path.exists());

    // A run that fails partway, with the store key and the identity held,
    // still deletes its keychain, and the certificate's files are gone. It
    // uses a new folder: Keychain Services refuses a new keychain at the
    // path of one this process deleted (errSecDuplicateKeychain), and
    // `held` shows the run got as far as holding both keys.
    let again = root.join("failed-run");
    std::fs::create_dir(&again).unwrap();
    let mut held = false;
    let failed = catch_unwind(AssertUnwindSafe(|| {
        let keychain = SigningKeychain::create(&again).unwrap();
        keychain.hold_new_store_key().unwrap();
        make_identity(&keychain, &again).unwrap();
        held = true;
        panic!("a run that fails with the keys held");
    }));
    assert!(failed.is_err());
    assert!(held);
    assert!(!again.join(FILE).exists());
    assert!(files(&root).is_empty(), "{:?}", files(&root));
    assert_eq!(user_keychains().unwrap(), theirs);
}

/// A stand-in for the trust step: it trusts nothing and changes nothing,
/// checks what it is given, and records each call.
#[derive(Default)]
struct StandIn {
    calls: Vec<String>,
    refuse_add: bool,
    panic_in_add: bool,
    refuse_remove: bool,
}

impl Trust for StandIn {
    fn add(&mut self, keychain: &Path, cert: &Path) -> Result<(), ProbeError> {
        // The run's own keychain, and one certificate in PEM with no key.
        assert!(keychain.is_absolute() && keychain.is_file());
        assert_eq!(keychain.file_name().unwrap(), FILE);
        let pem = std::fs::read(cert).unwrap();
        assert!(pem.starts_with(b"-----BEGIN CERTIFICATE-----"));
        assert!(!holds(&pem, b"PRIVATE KEY"));
        assert_eq!(cert.parent(), keychain.parent());
        self.calls.push(format!(
            "add {}",
            cert.file_name().unwrap().to_str().unwrap()
        ));
        if self.panic_in_add {
            panic!("a trust step that never returns");
        }
        if self.refuse_add {
            return Err(ProbeError::Tool("add-trusted-cert: refused".into()));
        }
        Ok(())
    }

    fn remove(&mut self, cert: &Path) -> Result<(), ProbeError> {
        let pem = std::fs::read(cert).unwrap();
        assert!(pem.starts_with(b"-----BEGIN CERTIFICATE-----"));
        self.calls.push(format!(
            "remove {}",
            cert.file_name().unwrap().to_str().unwrap()
        ));
        if self.refuse_remove {
            return Err(ProbeError::Tool("remove-trusted-cert: refused".into()));
        }
        Ok(())
    }
}

const ADD: &str = "add signing-check.pem";
const REMOVE: &str = "remove signing-check.pem";

/// Run `trust::sign_once` with `stand_in`, in a new run's folder, and
/// return its outcome, what it said, the run's folder and the folder it
/// keeps a certificate in, each with its guard.
#[allow(clippy::type_complexity)]
fn sign_once_with(
    stand_in: &mut StandIn,
) -> (
    Result<trust::Signed, ProbeError>,
    Vec<String>,
    (tempfile::TempDir, PathBuf),
    (tempfile::TempDir, PathBuf),
) {
    let built = mcp_probe();
    let run = folder();
    let keep = folder();
    let mut said = Vec::new();
    let out = trust::sign_once(&run.1, &keep.1, &built, stand_in, &mut |s: &str| {
        said.push(s.to_string())
    });
    (out, said, run, keep)
}

#[test]
fn sign_once_asks_once_removes_once_and_leaves_their_settings() {
    let before = theirs().unwrap();
    assert_eq!(theirs().unwrap(), before);
    let mut stand_in = StandIn::default();
    let (out, said, (_dir, root), (_kept, keep)) = sign_once_with(&mut stand_in);

    // The stand-in trusts nothing, so codesign still finds no identity:
    // the run fails as the untrusted certificate does.
    match out {
        Err(ProbeError::Tool(what)) => assert!(what.contains("no identity found"), "{what}"),
        other => panic!("{:?}", other.map(|s| s.fields)),
    }
    assert_eq!(stand_in.calls, vec![ADD, REMOVE]);
    for step in [
        "made a throwaway keychain",
        "asking to trust the certificate for code signing: approve the system's dialog",
        "trusted for code signing",
        "trusted identities in the keychain: 0",
        "removing the trust setting: approve the system's dialog",
        "removed the trust setting",
        "deleted the throwaway keychain",
        "the search list, default keychain and trust settings are as they were",
    ] {
        assert!(said.iter().any(|s| s == step), "{step}: {said:?}");
    }

    // Only the unsigned copy is left: no keychain, no certificate, no
    // configuration, and nothing kept.
    assert_eq!(files(&root), vec![root.join(BINARY)]);
    assert!(files(&keep).is_empty());
    no_key_or_certificate_file(&root);
    assert_eq!(theirs().unwrap(), before);
}

#[test]
fn sign_once_whose_trust_is_refused_removes_nothing() {
    let before = theirs().unwrap();
    let mut stand_in = StandIn {
        refuse_add: true,
        ..StandIn::default()
    };
    let (out, said, (_dir, root), (_kept, keep)) = sign_once_with(&mut stand_in);

    // Refused, with the trust settings as they were: nothing to take away,
    // so no second dialog.
    match out {
        Err(ProbeError::Tool(what)) => assert_eq!(what, "add-trusted-cert: refused"),
        other => panic!("{:?}", other.map(|s| s.fields)),
    }
    assert_eq!(stand_in.calls, vec![ADD]);
    assert!(
        said.iter().any(|s| s == "no trust setting to remove"),
        "{said:?}"
    );
    assert!(!said.iter().any(|s| s.starts_with("removing")), "{said:?}");
    assert_eq!(files(&root), vec![root.join(BINARY)]);
    assert!(files(&keep).is_empty());
    assert_eq!(theirs().unwrap(), before);
}

#[test]
fn sign_once_that_panics_while_trusting_still_removes_the_trust_and_the_keychain() {
    let before = theirs().unwrap();
    let mut stand_in = StandIn {
        panic_in_add: true,
        ..StandIn::default()
    };
    let built = mcp_probe();
    let (_dir, root) = folder();
    let (_kept, keep) = folder();
    let failed = catch_unwind(AssertUnwindSafe(|| {
        trust::sign_once(&root, &keep, &built, &mut stand_in, &mut |_: &str| {})
    }));
    assert!(failed.is_err());

    // The step never returned, so its trust is taken away as if it had
    // been added, and the keychain goes with the unwinding.
    assert_eq!(stand_in.calls, vec![ADD, REMOVE]);
    assert!(!root.join(FILE).exists());
    assert_eq!(files(&root), vec![root.join(BINARY)]);
    assert!(files(&keep).is_empty());
    assert_eq!(theirs().unwrap(), before);
}

#[test]
fn sign_once_that_cannot_remove_the_trust_keeps_the_certificate_and_says_how() {
    let before = theirs().unwrap();
    let mut stand_in = StandIn {
        refuse_remove: true,
        ..StandIn::default()
    };
    let (out, said, (_dir, root), (_kept, keep)) = sign_once_with(&mut stand_in);

    // The run fails with codesign's refusal and then the removal's.
    let what = match out {
        Err(ProbeError::Unexpected(what)) => what,
        other => panic!("{:?}", other.map(|s| s.fields)),
    };
    assert!(what.contains("no identity found"), "{what}");
    assert!(what.contains("was not removed"), "{what}");
    assert_eq!(stand_in.calls, vec![ADD, REMOVE]);
    assert!(
        said.iter()
            .any(|s| s == "could not remove the trust setting"),
        "{said:?}"
    );

    // The certificate, and only it, is kept outside the run's folder, and
    // the message names the command that removes its trust.
    let kept = files(&keep);
    assert_eq!(kept.len(), 1, "{kept:?}");
    let pem = std::fs::read(&kept[0]).unwrap();
    assert!(pem.starts_with(b"-----BEGIN CERTIFICATE-----"));
    assert!(!holds(&pem, b"PRIVATE KEY"));
    assert!(
        what.contains(&format!(
            "/usr/bin/security remove-trusted-cert {}",
            kept[0].display()
        )),
        "{what}"
    );
    // The keychain is deleted all the same.
    assert_eq!(files(&root), vec![root.join(BINARY)]);
    assert_eq!(theirs().unwrap(), before);
}

#[test]
fn sign_once_refuses_a_relative_folder_before_anything() {
    let built = mcp_probe();
    let (_dir, root) = folder();
    let mut stand_in = StandIn::default();
    for (run, keep) in [
        (Path::new("relative"), root.as_path()),
        (root.as_path(), Path::new("relative")),
    ] {
        assert!(matches!(
            trust::sign_once(run, keep, &built, &mut stand_in, &mut |_: &str| {}),
            Err(ProbeError::Relative(_))
        ));
    }
    assert!(stand_in.calls.is_empty());
    assert!(files(&root).is_empty());
}

#[test]
fn the_signature_check_wants_the_identity_not_ad_hoc() {
    let (_dir, root) = folder();
    let binary = root.join(BINARY);
    std::fs::copy(mcp_probe(), &binary).unwrap();

    // Unsigned by the identity: the check refuses.
    assert!(matches!(
        check_signed(&binary),
        Err(ProbeError::Unexpected(_))
    ));

    // Signed ad hoc, it verifies strictly, but no identity signed it.
    sign_ad_hoc(&binary).unwrap();
    match check_signed(&binary) {
        Err(ProbeError::Unexpected(what)) => {
            assert!(
                what.contains("not signed by \"pneuma signing check\""),
                "{what}"
            );
        }
        other => panic!("{:?}", other.map(|s| s.fields)),
    }

    // With one byte changed, it fails verification first.
    let mut bytes = std::fs::read(&binary).unwrap();
    let at = bytes.len() / 2;
    bytes[at] ^= 0xff;
    std::fs::write(&binary, &bytes).unwrap();
    match check_signed(&binary) {
        Err(ProbeError::Unexpected(what)) => {
            assert!(what.contains("refused the signed copy"), "{what}");
            assert!(!what.contains(root.to_str().unwrap()), "{what}");
        }
        other => panic!("{:?}", other.map(|s| s.fields)),
    }
}

/// The owner's one run (E22-T02): it changes the person's own trust
/// settings, so it is ignored and run only by hand, from the repository
/// root, with
///
/// ```sh
/// cargo test --manifest-path spikes/keychain-probe/Cargo.toml --locked --test signing -- --ignored --exact sign_once --nocapture
/// ```
///
/// The system asks twice, once to trust the certificate for code signing
/// and once to take that trust away.
#[test]
#[ignore = "the owner's one run: it raises the system's trust dialog twice"]
fn sign_once() {
    let before = theirs().unwrap();
    let (_dir, root) = folder();
    let keep = std::env::temp_dir().canonicalize().unwrap();
    let built = mcp_probe();
    for (k, v) in versions().unwrap() {
        eprintln!("version: {k}: {v}");
    }
    let signed = trust::sign_once(&root, &keep, &built, &mut UserTrust, &mut |s: &str| {
        eprintln!("sign once: {s}")
    });
    match &signed {
        Ok(s) => {
            for line in &s.verified {
                eprintln!("codesign --verify: {line}");
            }
            for (k, v) in &s.fields {
                eprintln!("codesign -dvv: {k}={v}");
            }
        }
        Err(e) => eprintln!("sign once failed: {e}"),
    }
    no_key_or_certificate_file(&root);
    assert_eq!(theirs().unwrap(), before);
    let signed = signed.unwrap();
    assert!(signed.trusted_identities >= 1);
}
