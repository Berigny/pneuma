# E62-T01 · Rust capture bridge

## Summary

**Role** engineer. **Target** a Rust binary and library in `spikes/chat-bridge/` that opens a throwaway Pneuma vault outside the repository and writes prompt/reply pairs through `pneuma-capture` as linked hook events. **Depends on** nothing.

## Tasks

1. Create `spikes/chat-bridge/` as its own Cargo workspace depending on `pneuma-capture`, `pneuma-vault`, `pneuma-decide`, `pneuma-store`, `pneuma-profile` by path.
2. Implement a `CaptureBridge` library struct that opens or creates a vault in a caller-supplied folder outside the repository and a `Capturer` with `client: Other`, `origin: Person` for prompts, `origin: Automated` for replies.
3. Provide `record_turn(session_id, turn_id, model, prompt, reply)` that sends `PromptSubmitted`, `ReplyStopped` and a closing `Tick` (so the turn is written to the log at once), and returns record ids and fold grades.
4. Provide `end_session(session_id)` to close any remaining open turn.
5. Expose the bridge over a small HTTP server on `127.0.0.1:0` with `POST /record-turn` and `POST /end-session`, and `GET /health`.
6. Refuse vault paths inside the repository.
7. Write tests using temporary vault folders that assert prompt and reply records are written, linked, and graded, and that a second identical turn returns `already`.

## Acceptance criteria

- [ ] RULE-62-01. The bridge writes prompt and reply through pneuma-capture HookEvents into a vault outside the repository and refuses vault paths inside the repository.

## Verification

```sh
cd spikes/chat-bridge
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
cargo fmt -- --check
```

Use [the ticket procedure](../../../INITIATION.md). Open the record before implementation. Pin only after a passing CI run.

## Result

Not started.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). At close: pin at the commit CI passed with `plan_walk.py --at <commit> --pin`, and cite the run under `captured`.

```record
trace = "ticket-walk/0"
subject = "task:capture-bridge"
context = "epic-62"
goal = "A Rust capture bridge that writes prompt and reply as linked hook events into a throwaway Pneuma vault outside the repository."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-62-01-capture-bridge"
says = "The bridge writes prompt and reply through pneuma-capture HookEvents into a vault outside the repository and refuses vault paths inside the repository."
artifacts = [{ path = "spikes/chat-bridge/Cargo.toml" },
             { path = "spikes/chat-bridge/src/lib.rs" },
             { path = "spikes/chat-bridge/src/main.rs" },
             { path = "spikes/chat-bridge/tests/capture_bridge.rs" }]
checks = [{ command = "cd spikes/chat-bridge && cargo test --locked", by = "local" }, { command = "cargo run --locked -p pneuma-scan -- leak", by = "local" }]
captured = []
```
