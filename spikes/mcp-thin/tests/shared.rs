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

    fn join(&self, url: &str, key: Option<&Path>) -> (bool, String) {
        let mut args = vec!["share", "--vault", self.at(), "--url", url];
        if let Some(k) = key {
            args.extend(["--key", k.to_str().expect("a path")]);
        }
        command(&args)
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
    let (mac, windows) = (Device::new(), Device::new());
    let (ok, why) = mac.join(&url, None);
    assert!(ok, "{why}");
    let (ok, why) = windows.join(&url, Some(&mac.file("key")));
    assert!(ok, "{why}");
    (dir, url, mac, windows)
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
    let key = fs::read_to_string(mac.file("key")).expect("the key");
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
    assert_eq!(files.lines().count(), 3, "{files}");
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
        key.trim(),
    ] {
        assert!(!all.contains(secret), "{secret}");
    }
}

#[test]
fn a_second_device_needs_the_right_key_and_a_refusal_leaves_nothing() {
    let (_repo, url, mac, _) = pair();
    let late = Device::new();
    let other = late.dir.join("other-key");
    fs::write(&other, "ab".repeat(32)).expect("a key");
    for (key, why) in [
        (None, "give the key file"),
        (Some(other.as_path()), "does not open"),
    ] {
        let (ok, said) = late.join(&url, key);
        assert!(!ok && said.contains(why), "{said}");
        let left: Vec<_> = fs::read_dir(&late.dir)
            .expect("the folder")
            .filter_map(|e| e.ok()?.file_name().into_string().ok())
            .collect();
        assert_eq!(left, ["other-key"]);
    }
    assert!(!late.join("/no/such/repository", None).0);
    assert!(!late.join("--upload-pack=touch", None).0);
    // Joining again changes nothing, and another repository is refused.
    let device = fs::read(mac.file("device")).expect("the name");
    assert!(mac.join(&url, None).0);
    assert_eq!(fs::read(mac.file("device")).expect("the name"), device);
    assert!(!mac.join("/another/repository", None).0);
}

#[test]
fn what_another_wrote_into_the_repository_is_not_taken() {
    let (repo, url, mac, windows) = pair();
    mac.say("claude-code", "chat-a", NAMED);
    assert!(mac.sync().0);
    // Someone who can write the repository but has no key: a made-up
    // entry, a true one under another name and device, and a changed one.
    let theirs = tempfile::tempdir().expect("a folder");
    git(theirs.path(), &["clone", "-q", "-b", BRANCH, &url, "."]);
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
    git(theirs.path(), &["add", "-A"]);
    let who = ["-c", "user.name=x", "-c", "user.email=x@localhost"];
    let commit = ["commit", "-q", "-m", "x"];
    git(theirs.path(), &[&who[..], &commit[..]].concat());
    git(theirs.path(), &["push", "-q", "origin", BRANCH]);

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
