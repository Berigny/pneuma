//! E22-T02 on this Mac: a self-signed code-signing identity made in a
//! throwaway keychain, which `codesign` will not use while its certificate
//! is untrusted; a release build of the MCP probe signed ad hoc and
//! verified strictly, as the control; and a synthetic checkpoint signed
//! through the store's `Signer` trait with a test store key the keychain
//! holds, then verified as the vault verifies a checkpoint. Each keychain
//! is deleted at the end, pass or fail, with its key and certificate.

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
