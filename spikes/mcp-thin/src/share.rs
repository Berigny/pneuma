//! One memory on several devices, through a git repository the person
//! chooses (E24-T09, `docs/spikes/mcp-thin.md`, "One shared memory").
//!
//! The repository holds hook entries, never the vault: each is signed by
//! the device that wrote it and sealed with a key that only the person's
//! devices are given ([`crate::roster`]), in a folder of that device, on a
//! branch of its own. No file is ever changed after it is written and no two
//! devices write one folder, so nothing can conflict. Each device puts the
//! other devices' entries into its own spool, and its own server writes them
//! into its own vault.
//!
//! On the branch: `roster/<n>`, `joins/<device>` and
//! `entries/<device>/<name>`. Beside the vault, in `<vault>.share`:
//! `device` (its secret keys), `first` (the first device's name), `roster`
//! (the newest list it has read), `removed` (when it is no longer in),
//! `taken` (the entries already put in the spool), `authors` (which device
//! and client each record came from), `codes.json` and `last.json` (for the
//! setup and the tools), `lock`, and `repo`, the clone.
//!
//! No command here opens the vault, and nothing else runs git. A hook
//! starts `sync` when a reply is done or a chat ends, and a running server
//! starts it twice a minute, each as a process of its own, so the process
//! that holds the vault makes no connection.

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsString;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use pneuma_capture::Client;
use pneuma_evidence::canon::sha256_hex;
use serde_json::{json, Value};

use crate::held::outside_repository;
use crate::hook::{put, MAX_INPUT};
use crate::roster::{agent_of, code_of, is_code_of, is_hex, Device, Me, Reading, Removed, Roster};
use crate::spool::{client_spool, Entry, CAPTURING};

/// The branch the entries are on, so a repository's other branches are
/// never touched.
pub const BRANCH: &str = "pneuma-memory";

/// The usage lines.
pub const USAGE: &str = "usage: pneuma-mcp-thin share --vault DIR --url URL [--join CODE]\n       pneuma-mcp-thin sync|devices --vault DIR\n       pneuma-mcp-thin approve|remove --vault DIR --code CODE";

/// The commands of this module.
pub const COMMANDS: [&str; 5] = ["share", "sync", "devices", "approve", "remove"];

const ENTRIES: &str = "entries";
const JOINS: &str = "joins";
const ROSTER: &str = "roster";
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
    me: Me,
    first: String,
    // None while this device waits to be let in, and after it is removed.
    roster: Option<Roster>,
}

/// An entry's name as the hook gives it: 20 digits, `-`, 10 digits.
fn is_name(s: &str) -> bool {
    s.len() == 31
        && s.bytes().enumerate().all(|(i, b)| match i {
            20 => b == b'-',
            _ => b.is_ascii_digit(),
        })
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
    /// Files that no device now in the memory signed as its own entry.
    pub refused: usize,
    /// Why the repository was not reached or not written, or why this device
    /// takes no part, if so.
    pub why_not: Option<&'static str>,
}

/// What a sync says of a device that waits, and of one that was removed.
const WAITING: &str = "waiting-for-approval";
const REMOVED: &str = "removed-from-memory";

/// Hold the sharing folder's lock until the file is dropped.
fn lock(root: &Path) -> Result<File, String> {
    let lock = File::create(root.join("lock")).map_err(|e| e.kind().to_string())?;
    let since = Instant::now();
    while lock.try_lock().is_err() {
        if since.elapsed() > LOCK_WAIT {
            return Err("another sync of this memory is still running".into());
        }
        thread::sleep(Duration::from_millis(100));
    }
    Ok(lock)
}

fn said(what: &str) -> impl Fn(io::Error) -> String + '_ {
    move |e| format!("{what}: {}", e.kind())
}

/// The numbers of the lists in a clone, the newest first.
fn rosters(repo: &Path) -> Vec<u64> {
    let mut out: Vec<u64> = names(&repo.join(ROSTER))
        .iter()
        .filter(|n| n.len() == 10)
        .filter_map(|n| n.parse().ok())
        .collect();
    out.reverse();
    out
}

fn roster_file(repo: &Path, n: u64) -> PathBuf {
    repo.join(ROSTER).join(format!("{n:010}"))
}

impl Share {
    /// The sharing of a vault, or none when it is not shared.
    pub fn of(vault: &Path) -> Result<Option<Share>, String> {
        let Some(root) = share_of(vault).filter(|r| r.is_dir()) else {
            return Ok(None);
        };
        Share::at(root).map(Some)
    }

    fn at(root: PathBuf) -> Result<Share, String> {
        let me = fs::read(root.join("device")).ok();
        let first = fs::read_to_string(root.join("first")).ok();
        let (Some(me), Some(first)) = (me.as_deref().and_then(Me::from_bytes), first) else {
            return Err("this memory was shared by an earlier build of the trial. Uninstall it with --erase-records and share it again through a new repository".into());
        };
        let mut share = Share {
            root,
            me,
            first,
            roster: None,
        };
        if !share.is_removed() {
            share.roster = fs::read(share.root.join(ROSTER))
                .ok()
                .and_then(|b| share.read_roster(&b))
                .and_then(|r| match r {
                    Reading::In(r) => Some(*r),
                    Reading::Out(_) => None,
                });
        }
        Ok(share)
    }

    /// A list this device kept: its number and its file.
    fn read_roster(&self, kept: &[u8]) -> Option<Reading> {
        let (n, bytes) = kept.split_at_checked(10)?;
        let n = std::str::from_utf8(n).ok()?.parse().ok()?;
        Roster::read(bytes, n, &self.first, &self.me)
    }

    fn is_removed(&self) -> bool {
        self.root.join("removed").exists()
    }

    fn repo(&self) -> PathBuf {
        self.root.join("repo")
    }

    fn state(&self) -> &'static str {
        match &self.roster {
            _ if self.is_removed() => "removed",
            None => "waiting",
            Some(_) if self.me.name == self.first => "first",
            Some(_) => "approved",
        }
    }

    /// The codes a person needs, for the setup command to show.
    fn keep_codes(&self) -> Result<(), String> {
        let codes = json!({
            "this": code_of(&self.me.name), "first": code_of(&self.first), "state": self.state(),
        });
        keep(&self.root.join("codes.json"), codes.to_string().as_bytes())
            .map_err(said("codes.json"))
    }

    /// Sign and seal one entry into this device's folder of the clone, for
    /// the next sync to send. A device that is not in sends nothing.
    pub fn send(&self, client: Client, name: &str, entry: &Entry) -> Result<(), String> {
        let Some(roster) = &self.roster else {
            return Ok(());
        };
        let sealed = roster.seal_entry(&self.me, client, name, entry)?;
        let to = self.repo().join(ENTRIES).join(&self.me.name).join(name);
        keep(&to, &sealed).map_err(said("share"))
    }

    /// Take the newest list in the clone that the first device signed. An
    /// older one is never taken back, whatever the repository now holds.
    fn refresh(&mut self) -> Result<(), String> {
        if self.is_removed() {
            return Ok(());
        }
        let repo = self.repo();
        let held = self.roster.as_ref().map(|r| r.n);
        for n in rosters(&repo) {
            if held.is_some_and(|h| n <= h) {
                break;
            }
            let Some(bytes) = plain_file(&roster_file(&repo, n)) else {
                continue;
            };
            match Roster::read(&bytes, n, &self.first, &self.me) {
                Some(Reading::In(r)) => {
                    let kept = [format!("{n:010}").as_bytes(), &bytes].concat();
                    keep(&self.root.join(ROSTER), &kept).map_err(said("the list of devices"))?;
                    self.roster = Some(*r);
                    break;
                }
                Some(Reading::Out(_)) => {
                    if self.roster.take().is_some() {
                        keep(&self.root.join("removed"), b"")
                            .map_err(said("the list of devices"))?;
                    }
                    break;
                }
                None => {}
            }
        }
        self.keep_codes()
    }

    /// Put the other devices' entries that are not yet taken into the
    /// spools beside the vault, oldest first. An entry's name in the spool
    /// is its name and its device, so a second taking changes nothing, and
    /// its session is its device's own, so no device writes into another's
    /// chat.
    fn take(&self, vault: &Path, out: &mut Synced) -> Result<(), String> {
        let Some(roster) = &self.roster else {
            return Ok(());
        };
        let list = self.root.join("taken");
        let held = fs::read_to_string(&list).unwrap_or_default();
        let held: BTreeSet<&str> = held.lines().collect();
        let mut found = Vec::new();
        let all = self.repo().join(ENTRIES);
        for device in names(&all) {
            if device == self.me.name || !is_hex(&device, 32) {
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
        let mut list = options.open(&list).map_err(said("taken"))?;
        for (name, device) in found {
            let read = plain_file(&all.join(&device).join(&name))
                .and_then(|b| roster.open_entry(&device, &name, &b))
                .filter(|(client, _)| CAPTURING.contains(client));
            let Some((client, entry)) = read else {
                out.refused += 1;
                continue;
            };
            let mut body = entry.to_json();
            body["session_id"] = json!(format!("{device}/{}", entry.session()));
            let spool = client_spool(vault, client).ok_or("--vault names no folder")?;
            put(
                &spool,
                &format!("{name}-{device}.json"),
                body.to_string().as_bytes(),
            )
            .and_then(|_| writeln!(list, "{device}/{name}"))
            .map_err(said("spool"))?;
            out.taken += 1;
        }
        Ok(())
    }

    /// Send this device's entries and take the others'. What was sealed
    /// stays in the clone when the repository is not reached, and goes with
    /// the next sync.
    fn sync(&mut self, vault: &Path) -> Result<Synced, String> {
        let mut out = Synced::default();
        if !self.is_removed() {
            out.why_not = self.exchange(&mut out.sent).err();
        }
        self.refresh()?;
        self.take(vault, &mut out)?;
        out.why_not = match self.state() {
            "removed" => Some(REMOVED),
            "waiting" => out.why_not.or(Some(WAITING)),
            _ => out.why_not,
        };
        let last = json!({
            "sent": out.sent.to_string(), "taken": out.taken.to_string(),
            "refused": out.refused.to_string(), "why_not": out.why_not,
        });
        keep(&self.root.join("last.json"), last.to_string().as_bytes())
            .map_err(said("last.json"))?;
        Ok(out)
    }

    /// Write the next list and send it: the first device's alone.
    fn change(&mut self, next: &Roster) -> Result<(), String> {
        let bytes = next.to_bytes(&self.me)?;
        keep(&roster_file(&self.repo(), next.n), &bytes).map_err(said("the list of devices"))?;
        self.refresh()?;
        self.exchange(&mut 0).map_err(|w| {
            format!("{w}: it is done here, and the other devices learn of it at the next sync")
        })
    }

    /// The list, for a change by the first device, after a fetch.
    fn begin_change(&mut self) -> Result<Roster, String> {
        if self.me.name != self.first {
            return Err(format!(
                "only the first device ({}) can do this",
                code_of(&self.first)
            ));
        }
        self.exchange(&mut 0)
            .map_err(|w| format!("{w}: nothing was changed"))?;
        self.refresh()?;
        self.roster.clone().ok_or("this memory has no list".into())
    }

    /// The devices that ask to join: those whose keys give their names.
    fn asking(&self) -> Vec<Device> {
        let dir = self.repo().join(JOINS);
        names(&dir)
            .iter()
            .filter_map(|n| Device::from_request(&plain_file(&dir.join(n))?, n))
            .collect()
    }

    /// Let in the device whose code the person read on it.
    fn approve(&mut self, code: &str) -> Result<String, String> {
        let roster = self.begin_change()?;
        let is = |d: &Device| is_code_of(code, &d.name());
        if roster.members.iter().any(is) {
            return Ok("That device is already in.".into());
        }
        if roster.removed.iter().any(|r| is(&r.device)) {
            return Err("that device was removed. It can join again only as a new one".into());
        }
        let asking: Vec<Device> = self.asking().into_iter().filter(is).collect();
        let [device] = asking.as_slice() else {
            return Err(
                "no device with that code asks to join. Check the code on the new device".into(),
            );
        };
        self.change(&roster.with(device.clone()))?;
        Ok(format!("{} is in.", code_of(&device.name())))
    }

    /// Put a device out: what it sent until now stays, nothing later is
    /// taken, and it is not given the new key.
    fn remove(&mut self, code: &str) -> Result<String, String> {
        let roster = self.begin_change()?;
        let Some(device) = roster.members.iter().find(|d| is_code_of(code, &d.name())) else {
            return Err("no device in this memory has that code".into());
        };
        let name = device.name();
        if name == self.first {
            return Err("the first device cannot be removed".into());
        }
        let dir = self.repo().join(ENTRIES).join(&name);
        let kept: BTreeMap<String, String> = names(&dir)
            .into_iter()
            .filter(|n| is_name(n))
            .filter_map(|n| {
                let bytes = plain_file(&dir.join(&n))?;
                roster.open_entry(&name, &n, &bytes)?;
                Some((n, sha256_hex(&bytes)))
            })
            .collect();
        let gone = Removed {
            device: device.clone(),
            kept,
        };
        self.change(&roster.without(gone)?)?;
        Ok(format!("{} is out.", code_of(&name)))
    }

    /// The devices, a line each.
    fn devices(&self) -> String {
        let mut rows: Vec<(String, &str)> = Vec::new();
        match &self.roster {
            Some(r) => {
                rows.extend(r.members.iter().map(|d| (d.name(), "in")));
                rows.extend(r.removed.iter().map(|d| (d.device.name(), "removed")));
                for d in self.asking() {
                    if !rows.iter().any(|(n, _)| *n == d.name()) {
                        rows.push((d.name(), "asks to join"));
                    }
                }
            }
            None => rows.push((self.me.name.clone(), self.state())),
        }
        rows.iter()
            .map(|(name, what)| {
                let first = if *name == self.first {
                    ", the first device"
                } else {
                    ""
                };
                let this = if *name == self.me.name {
                    ", this device"
                } else {
                    ""
                };
                format!("{}  {what}{first}{this}", code_of(name))
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn exchange(&self, sent: &mut usize) -> Result<(), &'static str> {
        let repo = self.repo();
        let git = Git::quiet(&repo);
        let mut mine = vec![
            format!("{ENTRIES}/{}", self.me.name),
            format!("{JOINS}/{}", self.me.name),
        ];
        if self.me.name == self.first {
            mine.push(ROSTER.into());
        }
        for path in mine.iter().filter(|p| repo.join(p).exists()) {
            git.run(&["add", "--", path]).ok_or("git-add")?;
        }
        let staged = git
            .run(&["diff", "--cached", "--name-only"])
            .ok_or("git-diff")?;
        if !staged.trim().is_empty() {
            git.run(&["commit", "-q", "-m", "Entries"])
                .ok_or("git-commit")?;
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
            if ahead.trim().is_empty() {
                return Ok(());
            }
            let to = format!("HEAD:refs/heads/{BRANCH}");
            if git.run(&["push", "-q", "origin", &to]).is_some() {
                *sent = ahead.lines().filter(|l| l.starts_with(ENTRIES)).count();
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

/// Share a memory through a repository. The first device to name a
/// repository starts the memory. Any other gives the first device's code, so
/// that nobody who can write the repository can pass off a memory of their
/// own, and asks to join. All or nothing.
pub fn share(vault: &Path, url: &str, join: Option<&str>) -> Result<(), String> {
    outside_repository(vault).map_err(|r| format!("refused: {}: {}", r.code, r.detail))?;
    let root = share_of(vault).ok_or("--vault names no folder")?;
    if root.exists() {
        Share::at(root.clone())?;
        let now = Git::quiet(&root.join("repo")).run(&["remote", "get-url", "origin"]);
        return match now {
            Some(u) if u.trim() == url => Ok(()),
            _ => Err("this memory is already shared through another repository".into()),
        };
    }
    if url.is_empty() || url.starts_with('-') {
        return Err("--url is not a repository's address".into());
    }
    let me = Me::draw()?;
    let mut new = root.clone().into_os_string();
    new.push(format!(".{}", &me.name[..8]));
    let new = PathBuf::from(new);
    let made = fill(&new, url, join, me).and_then(|()| {
        fs::rename(&new, &root).map_err(|e| format!("the sharing folder: {}", e.kind()))
    });
    if made.is_err() {
        let _ = fs::remove_dir_all(&new); // DELETE-OK(a sharing folder made by this call and not finished)
    }
    made
}

fn fill(root: &Path, url: &str, join: Option<&str>, me: Me) -> Result<(), String> {
    let repo = root.join("repo");
    keep(&root.join("device"), &me.to_bytes()).map_err(|e| e.kind().to_string())?;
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
    let mut share = Share {
        root: root.to_path_buf(),
        first: me.name.clone(),
        me,
        roster: None,
    };
    if there.trim().is_empty() {
        if join.is_some() {
            return Err("this repository holds no shared memory to join. Set up the first device before this one".into());
        }
        run(&["symbolic-ref", "HEAD", &head], "git made no branch")?;
        let first = Roster::first(&share.me)?.to_bytes(&share.me)?;
        keep(&roster_file(&repo, 0), &first).map_err(|e| e.kind().to_string())?;
        run(&["add", "--", ROSTER], "git took no file")?;
        run(
            &["commit", "-q", "-m", "Start a shared memory"],
            "git made no commit",
        )?;
        run(
            &["push", "-q", "origin", &format!("HEAD:{head}")],
            "the repository took no push",
        )?;
    } else {
        let code = join.ok_or(
            "this repository already holds a shared memory: give the first device's code, which setup.py devices shows there",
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
        share.first = rosters(&repo)
            .into_iter()
            .filter_map(|n| Roster::first_of(&plain_file(&roster_file(&repo, n))?, n))
            .map(|d| d.name())
            .find(|first| is_code_of(code, first))
            .ok_or("the first device of this repository's memory has another code")?;
        let ask = repo.join(JOINS).join(&share.me.name);
        keep(&ask, &share.me.request()).map_err(|e| e.kind().to_string())?;
        share
            .exchange(&mut 0)
            .map_err(|w| format!("the repository took no request to join: {w}"))?;
    }
    keep(&root.join("first"), share.first.as_bytes()).map_err(|e| e.kind().to_string())?;
    share.refresh()
}

/// Which device and client each record came from, and the person's id: what
/// a tool's result says of who wrote a record. It is kept beside the vault,
/// since a record's own format has no place for it.
pub struct Authors {
    list: PathBuf,
    me: String,
    person: String,
    of: BTreeMap<String, (String, Client)>,
}

impl Authors {
    /// The authors of a shared vault's records; none when it is not shared
    /// or this device is not in.
    pub fn of(vault: &Path) -> Option<Authors> {
        let share = Share::of(vault).ok()??;
        let list = share.root.join("authors");
        let held = fs::read_to_string(&list).unwrap_or_default();
        let of = held
            .lines()
            .filter_map(|l| {
                let mut it = l.split(' ');
                let (record, device) = (it.next()?, it.next()?);
                let client = Client::from_name(it.next()?)?;
                Some((record.to_string(), (device.to_string(), client)))
            })
            .collect();
        Some(Authors {
            list,
            me: share.me.name,
            person: share.roster?.person,
            of,
        })
    }

    /// Note that a chat's entry, by its name in the spool, gave a record.
    pub fn note(&mut self, record: &str, entry: &str, client: Client) {
        let device = entry
            .strip_suffix(".json")
            .and_then(|n| n.rsplit_once('-'))
            .map(|(_, device)| device)
            .filter(|d| is_hex(d, 32))
            .unwrap_or(&self.me)
            .to_string();
        let mut options = OpenOptions::new();
        options.create(true).append(true);
        let line = format!("{record} {device} {}\n", client.name());
        let kept = options
            .open(&self.list)
            .and_then(|mut f| f.write_all(line.as_bytes()));
        if let Err(e) = kept {
            tracing::warn!(kind = %e.kind(), "an author was not kept");
        }
        self.of.insert(record.to_string(), (device, client));
    }

    /// Who wrote a record: the client's id on its device, for the person.
    pub fn who(&self, record: &str) -> Option<Value> {
        let (device, client) = self.of.get(record)?;
        Some(json!({
            "author": agent_of(device, *client),
            "on_behalf_of": self.person,
            "device": code_of(device),
            "this_device": device == &self.me,
        }))
    }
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

/// One of [`COMMANDS`], with the arguments after its name: exit 0 when done,
/// 1 when not, 2 on a usage error. Nothing on standard output.
pub fn main(command: &str, args: &[OsString]) -> ExitCode {
    let (mut vault, mut url, mut code) = (None, None, None);
    let mut it = args.iter();
    while let Some(flag) = it.next() {
        let slot = match flag.to_str() {
            Some("--vault") => &mut vault,
            Some("--url") if command == "share" => &mut url,
            Some("--join") if command == "share" => &mut code,
            Some("--code") if ["approve", "remove"].contains(&command) => &mut code,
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
    let (url, code) = (
        url.as_ref().and_then(|u| u.to_str()),
        code.as_ref().and_then(|c| c.to_str()),
    );
    let done = match (command, url, code) {
        ("share", Some(url), join) => share(&vault, url, join).map(|()| String::new()),
        ("sync" | "devices", None, None) | ("approve" | "remove", None, Some(_)) => {
            with_share(&vault, |s| match (command, code) {
                ("sync", _) => sync(s, &vault),
                ("approve", Some(c)) => s.approve(c),
                ("remove", Some(c)) => s.remove(c),
                _ => Ok(s.devices()),
            })
        }
        _ => return usage(),
    };
    match done {
        Ok(said) => {
            if !said.is_empty() {
                eprintln!("{said}");
            }
            ExitCode::SUCCESS
        }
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

/// Do one thing with a vault's sharing, read under its lock.
fn with_share(
    vault: &Path,
    f: impl FnOnce(&mut Share) -> Result<String, String>,
) -> Result<String, String> {
    let root = share_of(vault)
        .filter(|r| r.is_dir())
        .ok_or("this memory is not shared through a repository")?;
    let _held = lock(&root)?;
    f(&mut Share::at(root)?)
}

fn sync(share: &mut Share, vault: &Path) -> Result<String, String> {
    let did = share.sync(vault)?;
    let counts = format!(
        "sent {}, received {}, not opened {}",
        did.sent, did.taken, did.refused
    );
    match did.why_not {
        None => Ok(counts),
        Some(w @ WAITING) => Err(format!(
            "{w}: on the first device, approve the code {}",
            code_of(&share.me.name)
        )),
        Some(w @ REMOVED) => Err(format!("{w}: this device sends and receives nothing more")),
        Some(w) => Err(format!(
            "{w}: this device's entries wait for the next sync ({counts})"
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
