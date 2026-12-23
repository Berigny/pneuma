//! One memory for several open chats, clients and devices (E24-T09): the
//! binary driven as each client drives it, and git over a throwaway
//! repository in a folder. Every text is scripted and synthetic.

mod common;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::thread;

use common::{hook_with, scratch, waiting, Server, ToolResult, Transcript, REVISIONS};
use pneuma_mcp_thin::share::{share_of, BRANCH};
use serde_json::{json, Value};

const ASKED: &str = "What should the synthetic bakery be called?";
const NAMED: &str = "Call the synthetic bakery Saffron Kiln, with a purple awning.";

fn shared(vault: &Path, client: &str) -> Server {
    let mut s = Server::start_with(vault, "warn", &["--client", client, "--shared"]);
    s.connect(REVISIONS[3]);
    s
}

/// One scripted chat in a client's own form.
struct Chat {
    dir: PathBuf,
    vault: PathBuf,
    codex: bool,
    session: String,
}

impl Chat {
    fn new(dir: &Path, vault: &Path, client: &str, session: &str) -> Chat {
        Chat {
            dir: dir.to_path_buf(),
            vault: vault.to_path_buf(),
            codex: client == "codex-cli",
            session: session.into(),
        }
    }

    fn hook(&self, mut input: Value, turn: &str) {
        input["session_id"] = json!(self.session);
        input[if self.codex { "turn_id" } else { "prompt_id" }] = json!(turn);
        let vault = self.vault.to_str().expect("a path");
        let codex = ["--client", "codex-cli", "--vault", vault];
        let args = if self.codex { &codex[..] } else { &codex[2..] };
        let (status, stdout, stderr) = hook_with(args, input.to_string().as_bytes());
        assert_eq!(status.code(), Some(0), "{stderr}");
        assert!(stdout.is_empty(), "{stdout}");
    }

    fn prompt(&self, turn: &str, text: &str) {
        self.hook(
            json!({"hook_event_name": "UserPromptSubmit", "prompt": text}),
            turn,
        );
    }

    fn reply(&self, turn: &str, text: &str) {
        let dir = self.dir.join(format!("{}-{turn}", self.session));
        fs::create_dir_all(&dir).expect("a folder");
        let path = if self.codex {
            let rows = [
                json!({"type": "session_meta", "payload": {"id": self.session}}),
                json!({"type": "turn_context", "payload": {"turn_id": turn}}),
                json!({"type": "response_item", "payload": {"type": "message",
                    "role": "assistant", "phase": "final_answer",
                    "content": [{"type": "output_text", "text": text}]}}),
            ];
            let path = dir.join("rollout.jsonl");
            fs::write(&path, rows.map(|r| format!("{r}\n")).concat()).expect("a transcript");
            path
        } else {
            let t = Transcript::new(&dir);
            t.prompt(turn, "synthetic");
            t.reply(&format!("msg-{turn}"), text);
            t.path
        };
        self.hook(
            json!({"hook_event_name": "Stop", "stop_hook_active": false,
                "last_assistant_message": text, "transcript_path": path}),
            turn,
        );
    }

    fn end(&self) {
        self.hook(json!({"hook_event_name": "SessionEnd"}), "");
    }
}

fn hits(s: &mut Server, query: &str) -> Vec<Value> {
    let r = s.call("recall", json!({"query": query}));
    assert!(!r.refused, "{:?}", r.body);
    r.body["hits"].as_array().expect("hits").clone()
}

fn read(s: &mut Server, hit: &Value) -> ToolResult {
    let g = s.call("get", json!({"record": hit["record"]}));
    assert!(!g.refused, "{:?}", g.body);
    g
}

/// The one hit of a query: its text and grade.
fn only(s: &mut Server, query: &str) -> (String, String) {
    let found = hits(s, query);
    assert_eq!(found.len(), 1, "{found:?}");
    let g = read(s, &found[0]);
    let text = g.body["parts"][0]["text"].as_str().expect("text");
    let grade = g.body["grade"].as_str().expect("a grade");
    (text.into(), grade.into())
}

fn passes(s: &mut Server) {
    let r = s.call("verify", json!({}));
    assert_eq!(r.body["report"]["passed"], json!(true), "{:?}", r.body);
}

#[test]
fn a_second_chat_recalls_what_an_open_first_chat_was_told() {
    let (dir, vault) = scratch();
    let mut first = shared(&vault, "claude-code");
    passes(&mut first);
    let a = Chat::new(dir.path(), &vault, "claude-code", "chat-a");
    a.prompt("t1", ASKED);
    a.reply("t1", NAMED);
    // The first chat stays open, at its finished reply.
    let mut second = shared(&vault, "claude-code");
    let b = Chat::new(dir.path(), &vault, "claude-code", "chat-b");
    b.prompt("t1", "Which synthetic bakery name was recommended?");
    assert_eq!(
        only(&mut second, "saffron awning"),
        (NAMED.into(), "thin".into())
    );
    // Then each in turn, from the server that did not just have the vault.
    assert_eq!(hits(&mut first, "saffron awning").len(), 1);
    passes(&mut second);
    passes(&mut first);
    assert!(first.finish().status.success());
    assert!(second.finish().status.success());
}

#[test]
fn turns_split_between_servers_are_written_once_and_linked() {
    let (dir, vault) = scratch();
    // The same chat, drained by two servers in turn at every step, and by
    // one server that holds the vault throughout.
    let (alone_dir, alone) = scratch();
    let mut grades = Vec::new();
    for (dir, vault, split) in [
        (dir.path(), &vault, true),
        (alone_dir.path(), &alone, false),
    ] {
        let mut servers = Vec::new();
        if split {
            servers.push(shared(vault, "claude-code"));
            servers.push(shared(vault, "claude-code"));
        }
        let chat = Chat::new(dir, vault, "claude-code", "chat-a");
        for (n, word) in ["alder", "birch", "cedar"].iter().enumerate() {
            let turn = format!("t{n}");
            chat.prompt(&turn, &format!("Name synthetic tree {n}."));
            // Drained with the turn open, by one server, and its reply by
            // the other: the prompt must not be lost between them.
            if let Some(s) = servers.get_mut(0) {
                hits(s, "tree");
            }
            chat.reply(&turn, &format!("The synthetic tree is the {word}."));
        }
        chat.end();
        let mut last = if split {
            servers.pop().expect("a server")
        } else {
            let mut s = Server::code(vault);
            s.connect(REVISIONS[3]);
            s
        };
        assert_eq!(hits(&mut last, "synthetic tree").len(), 3, "{split}");
        let of = ["alder", "birch", "cedar"].map(|w| {
            let found = hits(&mut last, w);
            assert_eq!(found.len(), 1, "{split} {w}");
            let body = read(&mut last, &found[0]).body;
            (body["grade"].clone(), body["score"].clone())
        });
        passes(&mut last);
        grades.push(of);
    }
    assert_eq!(grades[0], grades[1]);
    // The chat ended, so nothing of it waits in the spool.
    assert!(waiting(&vault).is_empty());
}

#[test]
fn an_ended_chat_leaves_the_spool_and_an_open_one_stays() {
    let (dir, vault) = scratch();
    let ended = Chat::new(dir.path(), &vault, "claude-code", "ended");
    ended.prompt("t1", ASKED);
    ended.reply("t1", NAMED);
    ended.end();
    let open = Chat::new(dir.path(), &vault, "claude-code", "open");
    open.prompt("t1", "A synthetic question.");
    let mut s = shared(&vault, "claude-code");
    let r = s.call("recall", json!({"query": "saffron"}));
    assert_eq!(r.body["spool"]["fed"], json!("3"), "{:?}", r.body);
    assert_eq!(waiting(&vault).len(), 1);
    // A chat silent for more than half a day is let go, prompt and all.
    let old = "00000000000000000001-0000000001.json";
    fs::rename(&waiting(&vault)[0], common::spool(&vault).join(old)).expect("aged");
    let r = s.call("recall", json!({"query": "saffron"}));
    assert_eq!(r.body["spool"]["fed"], json!("1"), "{:?}", r.body);
    assert!(waiting(&vault).is_empty());
    passes(&mut s);
}

#[test]
fn many_chats_at_once_each_get_their_turn() {
    let (dir, vault) = scratch();
    let chat = Chat::new(dir.path(), &vault, "claude-code", "chat-a");
    chat.prompt("t1", ASKED);
    chat.reply("t1", NAMED);
    let all: Vec<_> = (0..4)
        .map(|n| {
            let vault = vault.clone();
            thread::spawn(move || {
                let mut s = shared(&vault, ["claude-code", "codex-cli"][n % 2]);
                for _ in 0..4 {
                    assert_eq!(hits(&mut s, "saffron awning").len(), 1);
                }
            })
        })
        .collect();
    for t in all {
        t.join().expect("every call had its turn");
    }
    passes(&mut shared(&vault, "claude-code"));
}

#[test]
fn both_clients_read_one_memory_and_each_hit_names_its_client() {
    let (dir, vault) = scratch();
    let claude = Chat::new(dir.path(), &vault, "claude-code", "chat-a");
    claude.prompt("t1", ASKED);
    claude.reply("t1", NAMED);
    let codex = Chat::new(dir.path(), &vault, "codex-cli", "chat-b");
    codex.prompt("t1", "And the synthetic ferry?");
    codex.reply(
        "t1",
        "Call the synthetic ferry Heron, with a yellow funnel.",
    );
    for client in ["claude-code", "codex-cli"] {
        let mut s = shared(&vault, client);
        let both = hits(&mut s, "synthetic call");
        let mut of: Vec<&str> = both.iter().filter_map(|h| h["client"].as_str()).collect();
        // The asking client's own come first.
        assert_eq!(of[0], client);
        of.sort_unstable();
        assert_eq!(of, ["claude-code", "codex-cli"]);
        assert_eq!(
            hits(&mut s, "synthetic call"),
            both,
            "the order does not change"
        );
        let limited = s.call("recall", json!({"query": "synthetic call", "limit": 1}));
        assert_eq!(limited.body["hits"].as_array().map(Vec::len), Some(1));
        assert_eq!(only(&mut s, "saffron awning").1, "thin");
        assert_eq!(only(&mut s, "heron funnel").1, "thin");
        // A word only the other client's records hold is not unknown.
        let none = s.call("recall", json!({"query": "zeppelin"}));
        assert_eq!(none.body["abstain"], json!("unknown-terms"));
        // A handover stays within the client that asks.
        for h in &both {
            let r = s.call("handover", json!({"record": h["record"]}));
            assert_eq!(r.refused, h["client"] != json!(client), "{:?}", r.body);
        }
        passes(&mut s);
    }
    // Without --shared a client still reads its own records only.
    let mut own = Server::code(&vault);
    own.connect(REVISIONS[3]);
    assert!(hits(&mut own, "heron funnel").is_empty());
}

#[test]
fn a_vault_in_use_is_refused_in_plain_words_without_shared() {
    let (_dir, vault) = scratch();
    let mut first = Server::code(&vault);
    first.connect(REVISIONS[3]);
    let second = Server::code(&vault).finish();
    assert!(!second.status.success());
    assert!(
        second
            .stderr
            .contains("Another open chat is using this memory"),
        "{}",
        second.stderr
    );
}

// --- Devices ---------------------------------------------------------------

fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .output()
        .expect("git runs");
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn command(args: &[&str]) -> (bool, String) {
    let (status, stdout, stderr) = common::run(args);
    assert!(stdout.is_empty(), "{stdout}");
    (status.success(), stderr)
}

struct Device {
    _dir: tempfile::TempDir,
    dir: PathBuf,
    vault: PathBuf,
}

impl Device {
    fn new() -> Device {
        let (dir, vault) = scratch();
        Device {
            dir: dir.path().to_path_buf(),
            _dir: dir,
            vault,
        }
    }

    fn at(&self) -> &str {
        self.vault.to_str().expect("a path")
    }

    fn file(&self, name: &str) -> PathBuf {
        share_of(&self.vault).expect("a folder").join(name)
    }

    fn join(&self, url: &str, first: Option<&str>) -> (bool, String) {
        let mut args = vec!["share", "--vault", self.at(), "--url", url];
        if let Some(code) = first {
            args.extend(["--join", code]);
        }
        command(&args)
    }

    /// What the setup command reads: `this`, `first` or `state`.
    fn code(&self, of: &str) -> String {
        let read = fs::read(self.file("codes.json")).expect("the codes");
        let v: Value = serde_json::from_slice(&read).expect("JSON");
        v[of].as_str().expect("a code").to_string()
    }

    fn change(&self, what: &str, code: &str) -> (bool, String) {
        command(&[what, "--vault", self.at(), "--code", code])
    }

    fn devices(&self) -> String {
        command(&["devices", "--vault", self.at()]).1
    }

    /// Join a memory and be let in by its first device.
    fn joined(url: &str, first: &Device) -> Device {
        let d = Device::new();
        let (ok, why) = d.join(url, Some(&first.code("this")));
        assert!(ok, "{why}");
        let (ok, why) = first.change("approve", &d.code("this"));
        assert!(ok, "{why}");
        assert!(d.sync().0);
        d
    }

    fn sync(&self) -> (bool, String) {
        command(&["sync", "--vault", self.at()])
    }

    fn say(&self, client: &str, session: &str, text: &str) {
        let c = Chat::new(&self.dir, &self.vault, client, session);
        c.prompt("t1", ASKED);
        c.reply("t1", text);
    }
}

/// A bare repository in a folder, which stands for the person's own.
fn origin() -> (tempfile::TempDir, String) {
    let dir = tempfile::tempdir().expect("a folder");
    git(dir.path(), &["init", "-q", "--bare"]);
    let url = dir.path().to_str().expect("a path").to_string();
    (dir, url)
}

/// Two devices that share one memory.
fn pair() -> (tempfile::TempDir, String, Device, Device) {
    let (dir, url) = origin();
    let mac = Device::new();
    let (ok, why) = mac.join(&url, None);
    assert!(ok, "{why}");
    let windows = Device::joined(&url, &mac);
    (dir, url, mac, windows)
}

/// A clone of the memory's branch, as someone who can write the repository
/// has it, and its push.
fn intruder(url: &str) -> tempfile::TempDir {
    let theirs = tempfile::tempdir().expect("a folder");
    git(theirs.path(), &["clone", "-q", "-b", BRANCH, url, "."]);
    theirs
}

fn push(theirs: &Path) {
    git(theirs, &["add", "-A"]);
    let who = ["-c", "user.name=x", "-c", "user.email=x@localhost"];
    git(
        theirs,
        &[&who[..], &["commit", "-q", "-m", "x"][..]].concat(),
    );
    git(theirs, &["push", "-q", "origin", BRANCH]);
}

#[test]
fn a_chat_on_one_device_is_recalled_on_another_in_the_other_client() {
    let (repo, _, mac, windows) = pair();
    mac.say("claude-code", "chat-a", NAMED);
    // The hook sends in the background too, so only this sync's end counts.
    assert!(mac.sync().0);
    assert!(windows.sync().1.contains("sent 0, received 2"));
    let mut s = shared(&windows.vault, "codex-cli");
    assert_eq!(
        only(&mut s, "saffron awning"),
        (NAMED.into(), "thin".into())
    );
    let r = s.call("recall", json!({"query": "saffron"}));
    assert_eq!(r.body["sync"]["why_not"], Value::Null, "{:?}", r.body);
    passes(&mut s);
    // It says which client on which device wrote it, and for whom.
    let there = r.body["hits"][0]["by"].clone();
    assert_eq!(there["device"], json!(mac.code("this")));
    assert_eq!(there["this_device"], json!(false));
    assert_eq!(read(&mut s, &r.body["hits"][0]).body["by"], there);
    let mut at_home = shared(&mac.vault, "claude-code");
    let here = hits(&mut at_home, "saffron")[0]["by"].clone();
    assert_eq!(here["this_device"], json!(true));
    for id in ["author", "on_behalf_of", "device"] {
        assert_eq!(here[id], there[id], "{id}");
    }
    let id = |v: &Value| v.as_str().expect("an id").to_string();
    assert!(id(&here["author"]).starts_with("agent:"));
    assert!(id(&here["on_behalf_of"]).starts_with("human:"));
    drop(at_home);

    // And back, both having written since the last sync.
    windows.say("codex-cli", "chat-b", "Call the synthetic ferry Heron.");
    mac.say("claude-code", "chat-c", "Call the synthetic kite Merlin.");
    assert!(windows.sync().0 && mac.sync().0 && windows.sync().0);
    for d in [&mac, &windows] {
        let mut s = shared(&d.vault, "claude-code");
        for word in ["saffron", "heron", "merlin"] {
            assert_eq!(hits(&mut s, word).len(), 1, "{word}");
        }
        passes(&mut s);
    }
    // One person, and an agent of its own for each client on each device.
    let mut s = shared(&mac.vault, "claude-code");
    let ferry = hits(&mut s, "heron")[0]["by"].clone();
    assert_eq!(ferry["on_behalf_of"], here["on_behalf_of"]);
    assert_ne!(ferry["author"], here["author"]);
    assert_eq!(ferry["device"], json!(windows.code("this")));
    drop(s);
    // A sync with nothing new writes nothing.
    let head = git(repo.path(), &["rev-parse", BRANCH]);
    assert!(mac.sync().1.contains("sent 0, received 0"));
    assert_eq!(git(repo.path(), &["rev-parse", BRANCH]), head);
}

#[test]
fn the_repository_holds_no_text_no_key_and_nothing_of_the_person() {
    let (repo, _, mac, _) = pair();
    mac.say("claude-code", "chat-a-synthetic", NAMED);
    assert!(mac.sync().0);
    let mut s = shared(&mac.vault, "claude-code");
    let by = hits(&mut s, "saffron")[0]["by"].clone();
    drop(s);
    let device = fs::read(mac.file("device")).expect("the keys");
    let device: Value = serde_json::from_slice(&device).expect("JSON");
    let mut all = git(repo.path(), &["log", BRANCH, "--format=%an %ae %cn %ce %B"]);
    assert!(all.contains("pneuma trial pneuma@localhost"), "{all}");
    let me = Command::new("git")
        .args(["config", "--global", "user.email"])
        .output();
    let me = me.map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string());
    if let Ok(me) = me.as_deref().map(str::trim).map_err(drop) {
        assert!(me.is_empty() || !all.contains(me));
    }
    let files = git(repo.path(), &["ls-tree", "-r", "--name-only", BRANCH]);
    // Two lists of devices, one request to join and two entries.
    assert_eq!(files.lines().count(), 5, "{files}");
    all.push_str(&files);
    for f in files.lines() {
        let out = Command::new("git")
            .arg("-C")
            .arg(repo.path())
            .args(["cat-file", "blob", &format!("{BRANCH}:{f}")])
            .output()
            .expect("git runs");
        all.push_str(&String::from_utf8_lossy(&out.stdout));
    }
    for secret in [
        "Saffron",
        "bakery",
        "claude",
        "chat-a",
        "UserPrompt",
        device["sign"].as_str().expect("a key"),
        device["seal"].as_str().expect("a key"),
        by["author"].as_str().expect("an id"),
        by["on_behalf_of"].as_str().expect("an id"),
        "human:",
        "agent:",
    ] {
        assert!(!all.contains(secret), "{secret}");
    }
}

#[test]
fn a_device_joins_with_the_first_ones_code_and_a_refusal_leaves_nothing() {
    let (_repo, url, mac, windows) = pair();
    let late = Device::new();
    for (code, why) in [
        (None, "give the first device's code"),
        (Some("0000-0000-0000".to_string()), "has another code"),
        // Only the first device's code will do.
        (Some(windows.code("this")), "has another code"),
    ] {
        let (ok, said) = late.join(&url, code.as_deref());
        assert!(!ok && said.contains(why), "{said}");
        assert_eq!(fs::read_dir(&late.dir).expect("the folder").count(), 0);
    }
    assert!(!late.join("/no/such/repository", None).0);
    assert!(!late.join("--upload-pack=touch", None).0);
    let (_empty, empty) = origin();
    assert!(!late.join(&empty, Some(&mac.code("this"))).0);
    // Joining again changes nothing, and another repository is refused.
    let device = fs::read(mac.file("device")).expect("the keys");
    assert!(mac.join(&url, None).0);
    assert_eq!(fs::read(mac.file("device")).expect("the keys"), device);
    assert!(!mac.join("/another/repository", None).0);
}

#[test]
fn a_device_sends_and_reads_nothing_until_the_first_device_lets_it_in() {
    let (repo, url, mac, windows) = pair();
    mac.say("claude-code", "chat-a", NAMED);
    assert!(mac.sync().0);
    let late = Device::new();
    assert!(late.join(&url, Some(&mac.code("this").to_lowercase())).0);
    assert_eq!(late.code("state"), "waiting");
    late.say("claude-code", "early", "Call the synthetic barge Osprey.");
    let (ok, said) = late.sync();
    assert!(!ok && said.contains(&late.code("this")), "{said}");
    assert!(late.devices().contains("waiting"));
    let mut s = shared(&late.vault, "claude-code");
    assert!(hits(&mut s, "saffron").is_empty());
    // Its own chat is its own, all the same.
    let r = s.call("recall", json!({"query": "osprey"}));
    assert_eq!(r.body["hits"].as_array().map(Vec::len), Some(1));
    assert_eq!(r.body["sync"]["why_not"], json!("waiting-for-approval"));
    drop(s);
    let files = git(repo.path(), &["ls-tree", "-r", "--name-only", BRANCH]);
    assert_eq!(files.matches("entries/").count(), 2, "{files}");

    // Another device cannot let it in, nor the first by another code.
    let code = late.code("this");
    let (ok, said) = windows.change("approve", &code);
    assert!(!ok && said.contains("only the first device"), "{said}");
    assert!(!mac.change("approve", "0000-0000-0000").0);
    assert!(mac.sync().0);
    assert!(mac.devices().contains(&format!("{code}  asks to join")));
    assert!(mac.change("approve", &code).0);
    assert!(mac.change("approve", &code).1.contains("already in"));
    assert!(late.sync().1.contains("received 2"));
    assert_eq!(late.code("state"), "approved");
    let mut s = shared(&late.vault, "claude-code");
    assert_eq!(hits(&mut s, "saffron").len(), 1);
}

#[test]
fn a_removed_device_can_neither_send_nor_read_what_comes_after() {
    let (repo, url, mac, windows) = pair();
    let third = Device::joined(&url, &mac);
    windows.say("codex-cli", "chat-b", "Call the synthetic ferry Heron.");
    assert!(windows.sync().0);
    // It has a build that would go on as before: its files of today.
    let before = fs::read(windows.file("roster")).expect("the list");

    let code = windows.code("this");
    assert!(!third.change("remove", &code).0);
    assert!(!mac.change("remove", &mac.code("this")).0);
    let (ok, said) = mac.change("remove", &code);
    assert!(ok, "{said}");
    assert!(mac.devices().contains(&format!("{code}  removed")));
    assert!(third.sync().0);
    third.say("claude-code", "chat-c", "Call the synthetic kite Merlin.");
    assert!(third.sync().0);

    // It writes on as if it had not heard, straight to the repository.
    windows.say("codex-cli", "chat-d", "Call the synthetic barge Osprey.");
    let theirs = intruder(&url);
    let name = pneuma_mcp_thin::roster::Me::from_bytes(
        &fs::read(windows.file("device")).expect("the keys"),
    )
    .expect("a device")
    .name;
    let mine = format!("repo/entries/{name}");
    for e in fs::read_dir(windows.file(&mine)).expect("entries") {
        let e = e.expect("an entry");
        let to = theirs.path().join("entries").join(&name);
        fs::copy(e.path(), to.join(e.file_name())).expect("copied");
    }
    push(theirs.path());
    for d in [&mac, &third] {
        let (ok, said) = d.sync();
        assert!(ok && said.contains("not opened 2"), "{said}");
        let mut s = shared(&d.vault, "claude-code");
        // What it sent before stays.
        assert_eq!(hits(&mut s, "heron").len(), 1);
        assert!(hits(&mut s, "osprey").is_empty());
        assert_eq!(hits(&mut s, "merlin").len(), 1);
    }

    // It hears of it, and takes nothing more; nor does its old list open
    // what came after.
    let (ok, said) = windows.sync();
    assert!(!ok && said.contains("removed-from-memory"), "{said}");
    assert_eq!(windows.code("state"), "removed");
    let mut s = shared(&windows.vault, "codex-cli");
    assert_eq!(hits(&mut s, "heron").len(), 1);
    assert!(hits(&mut s, "merlin").is_empty());
    drop(s);
    fs::remove_file(windows.file("removed")).expect("the mark");
    fs::write(windows.file("roster"), before).expect("the old list");
    // The new list is hidden from it, so it reads with the old key.
    let theirs = intruder(&url);
    for n in fs::read_dir(theirs.path().join("roster")).expect("lists") {
        let n = n.expect("a list");
        if n.file_name().to_string_lossy().ends_with('3') {
            fs::remove_file(n.path()).expect("hidden");
        }
    }
    push(theirs.path());
    let (_, said) = windows.sync();
    assert!(said.contains("received 0"), "{said}");
    assert!(hits(&mut shared(&windows.vault, "codex-cli"), "merlin").is_empty());
    // The others do not go back to the list before.
    assert!(mac.sync().0 && third.sync().0);
    assert!(third.devices().contains(&format!("{code}  removed")));
    // Neither can it join again, but a new device can.
    assert!(!mac.change("approve", &code).0);
    Device::joined(&url, &mac);
    drop(repo);
}

#[test]
fn nobody_who_can_write_the_repository_can_let_themselves_in() {
    use pneuma_mcp_thin::roster::{Me, Roster};
    let (_repo, url, mac, windows) = pair();
    let evil = Me::draw().expect("a device");
    // A list of their own, as the next one.
    let theirs = intruder(&url);
    let list = Roster::first(&evil).expect("a list");
    let mut list = list.with(device_of(&windows));
    list.n = 2;
    let bytes = list.to_bytes(&evil).expect("signed");
    fs::write(theirs.path().join("roster/0000000002"), bytes).expect("a list");
    push(theirs.path());
    for d in [&mac, &windows] {
        assert!(d.sync().0);
        assert_eq!(d.devices().lines().count(), 2, "{}", d.devices());
    }
    // A new device with the first one's code does not take theirs either.
    let late = Device::new();
    assert!(late.join(&url, Some(&mac.code("this"))).0);
    assert_eq!(late.code("first"), mac.code("this"));
}

fn device_of(d: &Device) -> pneuma_mcp_thin::roster::Device {
    let bytes = fs::read(d.file("device")).expect("the keys");
    pneuma_mcp_thin::roster::Me::from_bytes(&bytes)
        .expect("a device")
        .device
}

#[test]
fn what_another_wrote_into_the_repository_is_not_taken() {
    let (repo, url, mac, windows) = pair();
    mac.say("claude-code", "chat-a", NAMED);
    assert!(mac.sync().0);
    // Someone who can write the repository but has no key: a made-up
    // entry, a true one under another name and device, and a changed one.
    let theirs = intruder(&url);
    let entries = theirs.path().join("entries");
    let device = fs::read_dir(&entries).expect("devices").next();
    let device = device.expect("one").expect("one").path();
    let mut names: Vec<_> = fs::read_dir(&device)
        .expect("entries")
        .map(|e| e.expect("an entry").path())
        .collect();
    names.sort();
    let forged = entries.join("0".repeat(32));
    fs::create_dir_all(&forged).expect("a device");
    let name = "01798016735729913000-0000000001";
    fs::write(forged.join(name), br#"{"client":"claude-code"}"#).expect("made up");
    fs::copy(
        &names[1],
        forged.join(names[1].file_name().expect("a name")),
    )
    .expect("moved");
    fs::copy(&names[1], device.join(name)).expect("renamed");
    let mut bytes = fs::read(&names[0]).expect("an entry");
    bytes[30] ^= 1;
    fs::write(&names[0], bytes).expect("changed");
    push(theirs.path());

    let (ok, said) = windows.sync();
    assert!(ok, "{said}");
    assert!(said.contains("received 1, not opened 4"), "{said}");
    let mut s = shared(&windows.vault, "claude-code");
    // The one true entry is the reply, whose prompt was changed on the way.
    assert_eq!(hits(&mut s, "saffron").len(), 1);
    passes(&mut s);
    drop(repo);
}

#[test]
fn a_repository_out_of_reach_loses_nothing() {
    let (repo, _, mac, windows) = pair();
    let away = repo.path().join("away");
    let head = repo.path().join("HEAD");
    fs::rename(&head, &away).expect("out of reach");
    mac.say("claude-code", "chat-a", NAMED);
    let (ok, said) = mac.sync();
    assert!(!ok && said.contains("not-reached"), "{said}");
    // The chat's own device recalls it all the same, and says why the
    // others cannot.
    let mut s = shared(&mac.vault, "claude-code");
    let r = s.call("recall", json!({"query": "saffron"}));
    assert_eq!(r.body["hits"].as_array().map(Vec::len), Some(1));
    assert_eq!(r.body["sync"]["why_not"], json!("not-reached"));
    drop(s);
    fs::rename(&away, &head).expect("in reach");
    assert!(mac.sync().0 && windows.sync().0);
    assert_eq!(
        hits(&mut shared(&windows.vault, "codex-cli"), "saffron").len(),
        1
    );
}

#[test]
fn a_reply_is_sent_with_no_server_and_received_by_a_running_one() {
    let (_repo, _, mac, windows) = pair();
    let mut there = shared(&windows.vault, "codex-cli");
    assert!(hits(&mut there, "saffron").is_empty());
    // The sending chat's server is gone before its reply is done.
    mac.say("claude-code", "chat-a", NAMED);
    let since = std::time::Instant::now();
    while hits(&mut there, "saffron").is_empty() {
        assert!(since.elapsed().as_secs() < 100, "not received");
        thread::sleep(std::time::Duration::from_secs(1));
    }
}

#[test]
fn a_reply_written_early_lacks_only_the_next_prompt() {
    let (dir, vault) = scratch();
    let mut s = shared(&vault, "claude-code");
    let chat = Chat::new(dir.path(), &vault, "claude-code", "chat-a");
    chat.prompt("t0", "Name a synthetic tree.");
    chat.reply("t0", "The synthetic tree is the alder.");
    let early = hits(&mut s, "alder");
    chat.prompt("t1", "And another synthetic tree?");
    chat.reply("t1", "The synthetic tree is the birch.");
    chat.end();
    assert_eq!(hits(&mut s, "alder"), early);
    let facts = |s: &mut Server, word: &str| {
        let id = hits(s, word)[0]["record"].clone();
        let r = s.call("why", json!({"record": id}));
        let seen = r.body["records"][id.as_str().expect("an id")].clone();
        let items = seen["items"].as_array().expect("items").clone();
        items
            .iter()
            .filter_map(|i| i["fact"].as_str().map(str::to_owned))
            .collect::<Vec<_>>()
    };
    let first = facts(&mut s, "alder");
    assert!(!first.contains(&"next-prompt".to_string()), "{first:?}");
    let second = facts(&mut s, "birch");
    assert!(second.contains(&"previous-turn".to_string()), "{second:?}");
    passes(&mut s);
}
