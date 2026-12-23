//! One memory on several devices, through a git repository the person
//! chooses (E24-T09, `docs/spikes/mcp-thin.md`, "One shared memory").
//!
//! The repository holds hook entries, never the vault: each is sealed with
//! a key that stays on the person's devices, in a folder of the device that
//! wrote it, on a branch of its own. No file is ever changed after it is
//! written and no two devices write one folder, so nothing can conflict.
//! Each device puts the other devices' entries into its own spool, and its
//! own server writes them into its own vault.
//!
//! What is beside the vault, in `<vault>.share`: `key`, `device`, `taken`
//! (the entries already put in the spool), `last.json` (the last sync),
//! `lock`, and `repo`, the clone.
//!
//! Only `share` and `sync` run git, and neither opens the vault. A hook
//! starts `sync` when a reply is done or a chat ends, and a running server
//! starts it twice a minute, each as a process of its own, so the process
//! that holds the vault makes no connection.

use std::collections::BTreeSet;
use std::ffi::OsString;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use pneuma_capture::Client;
use pneuma_vault::aead::{self, NONCE_LEN};
use pneuma_vault::{Entropy, Key, OsEntropy};
use serde_json::{json, Value};

use crate::held::outside_repository;
use crate::hook::{put, MAX_INPUT};
use crate::spool::{client_spool, Entry, CAPTURING};

/// The sealed entry format's name, bound into every seal.
pub const FORMAT: &str = "pneuma-share/0";

/// The branch the entries are on, so a repository's other branches are
/// never touched.
pub const BRANCH: &str = "pneuma-memory";

/// The usage lines.
pub const USAGE: &str = "usage: pneuma-mcp-thin share --vault DIR --url URL [--key FILE]\n       pneuma-mcp-thin sync --vault DIR";

/// The file that shows a key opens this repository's entries.
const CHECK: &str = "check";
const ENTRIES: &str = "entries";
/// How often a running server syncs.
const EVERY: Duration = Duration::from_secs(30);
/// How long a sync waits for another of the same memory to end.
const LOCK_WAIT: Duration = Duration::from_secs(60);
/// How often a push that lost a race to another device is tried again.
const PUSHES: u32 = 4;

/// The sharing folder of a vault: `<vault>.share` beside it.
pub fn share_of(vault: &Path) -> Option<PathBuf> {
    let mut name = vault.file_name()?.to_os_string();
    name.push(".share");
    Some(vault.with_file_name(name))
}

/// A memory's sharing, as its folder holds it.
pub struct Share {
    root: PathBuf,
    key: Key,
    device: String,
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn is_hex(s: &str, len: usize) -> bool {
    s.len() == len
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// An entry's name as the hook gives it: 20 digits, `-`, 10 digits.
fn is_name(s: &str) -> bool {
    s.len() == 31
        && s.bytes().enumerate().all(|(i, b)| match i {
            20 => b == b'-',
            _ => b.is_ascii_digit(),
        })
}

fn read_key(path: &Path) -> Result<Key, String> {
    let text = fs::read_to_string(path).map_err(|e| format!("the key: {}", e.kind()))?;
    let digits = text.trim();
    if !is_hex(digits, 64) {
        return Err("the key file does not hold a sharing key".into());
    }
    let bytes: Vec<u8> = (0..64)
        .step_by(2)
        .filter_map(|i| u8::from_str_radix(&digits[i..i + 2], 16).ok())
        .collect();
    Key::new(&bytes).map_err(|e| e.code().to_string())
}

fn seal(key: &Key, bound: &str, plain: &[u8]) -> Result<Vec<u8>, String> {
    let mut nonce = [0u8; NONCE_LEN];
    OsEntropy
        .fill(&mut nonce)
        .map_err(|e| e.code().to_string())?;
    let aad = format!("{FORMAT}\n{bound}");
    let sealed =
        aead::seal(key, &nonce, aad.as_bytes(), plain).map_err(|e| e.code().to_string())?;
    Ok([nonce.as_slice(), &sealed].concat())
}

fn open(key: &Key, bound: &str, bytes: &[u8]) -> Option<Vec<u8>> {
    let (nonce, sealed) = bytes.split_at_checked(NONCE_LEN)?;
    let aad = format!("{FORMAT}\n{bound}");
    aead::open(key, nonce.try_into().ok()?, aad.as_bytes(), sealed)
        .ok()
        .map(|p| p.to_vec())
}

/// Write a file its owner alone can read, through a temporary one.
fn keep(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let (Some(dir), Some(name)) = (path.parent(), path.file_name().and_then(|n| n.to_str())) else {
        return Err(io::ErrorKind::InvalidInput.into());
    };
    put(dir, name, bytes).map(drop)
}

/// The bytes of a regular file of at most the hook's largest input; never
/// through a link, since other devices write the repository.
fn plain_file(path: &Path) -> Option<Vec<u8>> {
    let m = fs::symlink_metadata(path).ok()?;
    if !m.is_file() || m.len() > 2 * MAX_INPUT {
        return None;
    }
    fs::read(path).ok()
}

fn names(dir: &Path) -> Vec<String> {
    // A folder of the repository may be a link that another device made.
    if !fs::symlink_metadata(dir).is_ok_and(|m| m.is_dir()) {
        return Vec::new();
    }
    let mut out: Vec<String> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .filter_map(|e| e.ok()?.file_name().into_string().ok())
        .collect();
    out.sort();
    out
}

/// What one sync did.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Synced {
    /// This device's entries put on the branch.
    pub sent: usize,
    /// Other devices' entries put in this device's spool.
    pub taken: usize,
    /// Entries that this key does not open, or that are not entries.
    pub refused: usize,
    /// Why the repository was not reached or not written, if it was not.
    pub why_not: Option<&'static str>,
}

impl Share {
    /// The sharing of a vault, or none when it is not shared.
    pub fn of(vault: &Path) -> Result<Option<Share>, String> {
        let Some(root) = share_of(vault).filter(|r| r.is_dir()) else {
            return Ok(None);
        };
        let key = read_key(&root.join("key"))?;
        let device = fs::read_to_string(root.join("device"))
            .map_err(|e| format!("the device's name: {}", e.kind()))?;
        let device = device.trim().to_string();
        if !is_hex(&device, 32) {
            return Err("the device's name is not one".into());
        }
        Ok(Some(Share { root, key, device }))
    }

    fn repo(&self) -> PathBuf {
        self.root.join("repo")
    }

    /// Seal one entry into this device's folder of the clone, for the next
    /// sync to send.
    pub fn send(&self, client: Client, name: &str, entry: &Value) -> Result<(), String> {
        let plain = json!({"client": client.name(), "entry": entry}).to_string();
        let bound = format!("{}/{name}", self.device);
        let sealed = seal(&self.key, &bound, plain.as_bytes())?;
        let to = self.repo().join(ENTRIES).join(&self.device).join(name);
        keep(&to, &sealed).map_err(|e| format!("share: {}", e.kind()))
    }

    /// Put the other devices' entries that are not yet taken into the
    /// spools beside the vault, oldest first. An entry's name in the spool
    /// is its name and its device, so a second taking changes nothing.
    fn take(&self, vault: &Path, out: &mut Synced) -> Result<(), String> {
        let list = self.root.join("taken");
        let held = fs::read_to_string(&list).unwrap_or_default();
        let held: BTreeSet<&str> = held.lines().collect();
        let mut found = Vec::new();
        let all = self.repo().join(ENTRIES);
        for device in names(&all) {
            if device == self.device || !is_hex(&device, 32) {
                continue;
            }
            for name in names(&all.join(&device)) {
                if is_name(&name) && !held.contains(format!("{device}/{name}").as_str()) {
                    found.push((name, device.clone()));
                }
            }
        }
        found.sort();
        let mut options = OpenOptions::new();
        options.create(true).append(true);
        let mut list = options
            .open(&list)
            .map_err(|e| format!("taken: {}", e.kind()))?;
        for (name, device) in found {
            let bound = format!("{device}/{name}");
            let read = plain_file(&all.join(&device).join(&name))
                .and_then(|b| open(&self.key, &bound, &b))
                .and_then(|p| serde_json::from_slice::<Value>(&p).ok())
                .and_then(|v| {
                    let client = v["client"].as_str().and_then(Client::from_name)?;
                    let body = v["entry"].to_string().into_bytes();
                    let known = CAPTURING.contains(&client) && Entry::from_bytes(&body).is_ok();
                    known.then_some((client, body))
                });
            let Some((client, body)) = read else {
                out.refused += 1;
                continue;
            };
            let spool = client_spool(vault, client).ok_or("--vault names no folder")?;
            put(&spool, &format!("{name}-{device}.json"), &body)
                .and_then(|_| writeln!(list, "{bound}"))
                .map_err(|e| format!("spool: {}", e.kind()))?;
            out.taken += 1;
        }
        Ok(())
    }

    /// Send this device's entries and take the others'. What was sealed
    /// stays in the clone when the repository is not reached, and goes with
    /// the next sync.
    pub fn sync(&self, vault: &Path) -> Result<Synced, String> {
        let lock = File::create(self.root.join("lock")).map_err(|e| e.kind().to_string())?;
        let since = Instant::now();
        while lock.try_lock().is_err() {
            if since.elapsed() > LOCK_WAIT {
                return Err("another sync of this memory is still running".into());
            }
            thread::sleep(Duration::from_millis(100));
        }
        let mut out = Synced::default();
        out.why_not = self.exchange(&mut out.sent).err();
        self.take(vault, &mut out)?;
        let last = json!({
            "sent": out.sent.to_string(), "taken": out.taken.to_string(),
            "refused": out.refused.to_string(), "why_not": out.why_not,
        });
        keep(&self.root.join("last.json"), last.to_string().as_bytes())
            .map_err(|e| format!("last.json: {}", e.kind()))?;
        Ok(out)
    }

    fn exchange(&self, sent: &mut usize) -> Result<(), &'static str> {
        let repo = self.repo();
        let git = Git::quiet(&repo);
        let mine = format!("{ENTRIES}/{}", self.device);
        if self.repo().join(&mine).is_dir() {
            git.run(&["add", "--", &mine]).ok_or("git-add")?;
            let staged = git
                .run(&["diff", "--cached", "--name-only"])
                .ok_or("git-diff")?;
            if !staged.trim().is_empty() {
                git.run(&["commit", "-q", "-m", "Entries"])
                    .ok_or("git-commit")?;
            }
        }
        let theirs = format!("refs/remotes/origin/{BRANCH}");
        let spec = format!("+refs/heads/{BRANCH}:{theirs}");
        for _ in 0..PUSHES {
            git.run(&["fetch", "-q", "origin", &spec])
                .ok_or("not-reached")?;
            if git.run(&["rebase", "-q", &theirs]).is_none() {
                let _ = git.run(&["rebase", "--abort"]);
                return Err("not-joined");
            }
            let ahead = git
                .run(&["diff", "--name-only", &theirs, "HEAD"])
                .ok_or("git-diff")?;
            let n = ahead.lines().count();
            if n == 0 {
                return Ok(());
            }
            let to = format!("HEAD:refs/heads/{BRANCH}");
            if git.run(&["push", "-q", "origin", &to]).is_some() {
                *sent = n;
                return Ok(());
            }
        }
        Err("not-sent")
    }
}

/// git in the clone. Its settings are the clone's own, so the person's name,
/// email address, signing key and git hooks stay out of the shared branch.
struct Git<'r> {
    repo: &'r Path,
    ask: bool,
}

impl<'r> Git<'r> {
    /// git that never waits for a person.
    fn quiet(repo: &'r Path) -> Git<'r> {
        Git { repo, ask: false }
    }

    fn run(&self, args: &[&str]) -> Option<String> {
        let mut c = Command::new("git");
        c.arg("-C").arg(self.repo).args(args);
        for v in ["GIT_DIR", "GIT_WORK_TREE", "GIT_INDEX_FILE", "GIT_PREFIX"] {
            c.env_remove(v);
        }
        for who in ["AUTHOR", "COMMITTER"] {
            c.env(format!("GIT_{who}_NAME"), "pneuma trial");
            c.env(format!("GIT_{who}_EMAIL"), "pneuma@localhost");
        }
        if !self.ask {
            c.env("GIT_TERMINAL_PROMPT", "0")
                .env("GCM_INTERACTIVE", "never");
            if std::env::var_os("GIT_SSH_COMMAND").is_none() {
                c.env(
                    "GIT_SSH_COMMAND",
                    "ssh -o BatchMode=yes -o ConnectTimeout=15",
                );
            }
            c.stdin(Stdio::null()).stderr(Stdio::null());
        }
        let out = c.stdout(Stdio::piped()).output().ok()?;
        out.status
            .success()
            .then(|| String::from_utf8_lossy(&out.stdout).into_owned())
    }
}

/// Share a memory through a repository: its clone, this device's name and
/// the key, made here for a repository that holds no memory yet and given by
/// the person for one that does. All or nothing.
pub fn share(vault: &Path, url: &str, key: Option<&Path>) -> Result<(), String> {
    outside_repository(vault).map_err(|r| format!("refused: {}: {}", r.code, r.detail))?;
    let root = share_of(vault).ok_or("--vault names no folder")?;
    if root.exists() {
        let now = Git::quiet(&root.join("repo")).run(&["remote", "get-url", "origin"]);
        return match now {
            Some(u) if u.trim() == url => Ok(()),
            _ => Err("this memory is already shared through another repository".into()),
        };
    }
    if url.is_empty() || url.starts_with('-') {
        return Err("--url is not a repository's address".into());
    }
    let given = key.map(read_key).transpose()?;
    let mut mark = [0u8; 16];
    OsEntropy
        .fill(&mut mark)
        .map_err(|e| e.code().to_string())?;
    let mut new = root.clone().into_os_string();
    new.push(format!(".{}", hex(&mark[..4])));
    let new = PathBuf::from(new);
    let made = fill(&new, url, given, &hex(&mark)).and_then(|()| {
        fs::rename(&new, &root).map_err(|e| format!("the sharing folder: {}", e.kind()))
    });
    if made.is_err() {
        let _ = fs::remove_dir_all(&new); // DELETE-OK(a sharing folder made by this call and not finished)
    }
    made
}

fn fill(root: &Path, url: &str, given: Option<Key>, device: &str) -> Result<(), String> {
    let repo = root.join("repo");
    keep(&root.join("device"), device.as_bytes()).map_err(|e| e.kind().to_string())?;
    fs::create_dir_all(&repo).map_err(|e| e.kind().to_string())?;
    let git = Git {
        repo: &repo,
        ask: true,
    };
    let run = |args: &[&str], why: &str| git.run(args).ok_or_else(|| why.to_string());
    run(&["init", "-q"], "git is needed to share a memory")?;
    for (name, value) in [
        ("commit.gpgsign", "false"),
        ("core.autocrlf", "false"),
        ("core.symlinks", "false"),
        ("core.hooksPath", ".git/no-hooks"),
        ("http.lowSpeedLimit", "1000"),
        ("http.lowSpeedTime", "20"),
    ] {
        run(&["config", name, value], "git took no settings")?;
    }
    // Sealed bytes are never read as text or changed by a filter.
    fs::create_dir_all(repo.join(".git/info"))
        .and_then(|()| fs::write(repo.join(".git/info/attributes"), "* -text -filter\n"))
        // What a hook that was stopped part-way leaves.
        .and_then(|()| fs::write(repo.join(".git/info/exclude"), ".tmp-*\n"))
        .map_err(|e| e.kind().to_string())?;
    run(
        &["remote", "add", "origin", url],
        "the address was not taken",
    )?;
    let head = format!("refs/heads/{BRANCH}");
    let theirs = format!("refs/remotes/origin/{BRANCH}");
    let there = run(
        &["ls-remote", "origin", &head],
        "the repository was not reached",
    )?;
    let key = if there.trim().is_empty() {
        let key = match given {
            Some(k) => k,
            None => Key::draw(&mut OsEntropy).map_err(|e| e.code().to_string())?,
        };
        run(&["symbolic-ref", "HEAD", &head], "git made no branch")?;
        let sealed = seal(&key, CHECK, FORMAT.as_bytes())?;
        fs::write(repo.join(CHECK), sealed).map_err(|e| e.kind().to_string())?;
        run(&["add", "--", CHECK], "git took no file")?;
        run(
            &["commit", "-q", "-m", "Start a shared memory"],
            "git made no commit",
        )?;
        run(
            &["push", "-q", "origin", &format!("HEAD:{head}")],
            "the repository took no push",
        )?;
        key
    } else {
        let key = given.ok_or(
            "this repository already holds a shared memory: give the key file of a device that uses it",
        )?;
        let spec = format!("+{head}:{theirs}");
        run(
            &["fetch", "-q", "origin", &spec],
            "the repository was not reached",
        )?;
        run(
            &["checkout", "-q", "-B", BRANCH, &theirs],
            "git made no branch",
        )?;
        let opened = plain_file(&repo.join(CHECK)).and_then(|b| open(&key, CHECK, &b));
        if opened.as_deref() != Some(FORMAT.as_bytes()) {
            return Err("this key does not open the repository's memory".into());
        }
        key
    };
    keep(
        &root.join("key"),
        format!("{}\n", hex(key.as_bytes())).as_bytes(),
    )
    .map_err(|e| e.kind().to_string())
}

/// What the last sync of a vault's memory said, for a tool's result: none
/// when it is not shared.
pub fn last(vault: &Path) -> Option<Value> {
    let root = share_of(vault).filter(|r| r.is_dir())?;
    let read = fs::read(root.join("last.json")).ok();
    Some(
        read.and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_else(|| json!({"why_not": "not-synced-yet"})),
    )
}

/// `sync` for a vault, as a process with no channel to a client.
fn sync_command(vault: &Path) -> io::Result<Command> {
    let mut c = Command::new(std::env::current_exe()?);
    c.arg("sync").arg("--vault").arg(vault);
    c.stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    Ok(c)
}

/// While the server runs, sync the vault's memory at the start and twice a
/// minute. Does nothing for a memory that is not shared.
pub fn watch(vault: PathBuf) {
    let spawned = thread::Builder::new()
        .name("sync".into())
        .spawn(move || loop {
            if share_of(&vault).is_some_and(|r| r.is_dir()) {
                let _ = sync_command(&vault).and_then(|mut c| c.status());
            }
            thread::sleep(EVERY);
        });
    if let Err(e) = spawned {
        tracing::warn!(kind = %e.kind(), "no sync");
    }
}

/// Start a sync that outlives this process, and do not wait for it: a hook's
/// client waits for the hook, and may end its server with the chat.
#[cfg(not(windows))]
pub fn sync_after(vault: &Path) {
    let started = sync_command(vault).and_then(|mut c| {
        #[cfg(unix)]
        std::os::unix::process::CommandExt::process_group(&mut c, 0);
        c.spawn()
    });
    drop(started);
}

/// The same on Windows, where a process started here would keep the hook's
/// own channels, and the client would wait for it to close them.
/// `Start-Process` passes on none. The paths go through the environment, so
/// no shell reads them.
#[cfg(windows)]
pub fn sync_after(vault: &Path) {
    let Ok(me) = std::env::current_exe() else {
        return;
    };
    let script = "Start-Process -WindowStyle Hidden -FilePath $env:PNEUMA_SYNC_PROGRAM -ArgumentList 'sync','--vault',('\"' + $env:PNEUMA_SYNC_VAULT + '\"')";
    let _ = Command::new("powershell.exe")
        .args(["-NoProfile", "-NonInteractive", "-Command", script])
        .env("PNEUMA_SYNC_PROGRAM", me)
        .env("PNEUMA_SYNC_VAULT", vault)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}

/// `share` or `sync`, with the arguments after its name: exit 0 when done, 1
/// when not, 2 on a usage error. Nothing on standard output.
pub fn main(command: &str, args: &[OsString]) -> ExitCode {
    let (mut vault, mut url, mut key) = (None, None, None);
    let mut it = args.iter();
    while let Some(flag) = it.next() {
        let slot = match flag.to_str() {
            Some("--vault") => &mut vault,
            Some("--url") if command == "share" => &mut url,
            Some("--key") if command == "share" => &mut key,
            _ => return usage(),
        };
        let Some(value) = it.next().filter(|_| slot.is_none()) else {
            return usage();
        };
        *slot = Some(value.clone());
    }
    let Some(vault) = vault.map(PathBuf::from) else {
        return usage();
    };
    let done = if command == "share" {
        let Some(url) = url.as_ref().and_then(|u| u.to_str()) else {
            return usage();
        };
        share(&vault, url, key.as_ref().map(Path::new))
    } else {
        sync(&vault)
    };
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(why) => {
            eprintln!("pneuma-mcp-thin {command}: {why}");
            ExitCode::from(1)
        }
    }
}

fn usage() -> ExitCode {
    eprintln!("{USAGE}");
    ExitCode::from(2)
}

fn sync(vault: &Path) -> Result<(), String> {
    let share = Share::of(vault)?.ok_or("this memory is not shared through a repository")?;
    let did = share.sync(vault)?;
    eprintln!(
        "sent {}, received {}, not opened {}",
        did.sent, did.taken, did.refused
    );
    did.why_not.map_or(Ok(()), |w| {
        Err(format!("{w}: this device's entries wait for the next sync"))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_seal_opens_only_with_its_key_under_its_own_name() {
        let key = Key::draw(&mut OsEntropy).expect("a key");
        let other = Key::draw(&mut OsEntropy).expect("a key");
        let sealed = seal(&key, "device/name", b"synthetic").expect("sealed");
        assert_eq!(
            open(&key, "device/name", &sealed),
            Some(b"synthetic".to_vec())
        );
        assert_eq!(open(&other, "device/name", &sealed), None);
        assert_eq!(open(&key, "device/other", &sealed), None);
        assert_eq!(open(&key, "device/name", &sealed[..10]), None);
        let mut changed = sealed.clone();
        changed[NONCE_LEN] ^= 1;
        assert_eq!(open(&key, "device/name", &changed), None);
        assert_ne!(
            seal(&key, "device/name", b"synthetic").expect("again"),
            sealed
        );
    }

    #[test]
    fn only_the_hooks_own_names_are_read() {
        assert!(is_name("01798016735729913000-0000088162"));
        for bad in [
            "",
            "../../../../../../../etc/passwd",
            "01798016735729913000-000008816x",
            "01798016735729913000_0000088162",
        ] {
            assert!(!is_name(bad), "{bad}");
        }
        assert!(is_hex("00ff", 4) && !is_hex("00FF", 4) && !is_hex("00f", 4));
    }
}
