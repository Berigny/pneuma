# E24-T10 · Set a second, different prompt in one turn aside and name it

## Record

```record
trace = "ticket-walk/0"
subject = "task:second-prompt"
context = "epic-24"
goal = "A review of the thin trial's retry keys on 2026-12-24, and the owner's answer to it. A prompt the capturer will not write is kept as a file and named, never consumed unreported."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-24-10"
says = "When a prompt's text differs from the session's latest prompt under the same client turn id, the drain moves the entry aside as `second-prompt-in-turn`, counts it and names it in the result, and writes no record of it. The same text again passes as a retry, and a retry of the whole delivery adds no record."
artifacts = [
  { path = "spikes/mcp-thin/src/spool.rs" },
  { path = "spikes/mcp-thin/tests/second_prompt.rs" },
  { path = "docs/spikes/mcp-thin.md", section = "Delivery keys" }
]
checks = [
  { command = "cargo test --locked --manifest-path spikes/mcp-thin/Cargo.toml", by = "local" }
]
```

## Summary

**Role** engineer. **Target** the spool drain of the [thin MCP trial](../../../../docs/spikes/mcp-thin.md#delivery-keys). **Depends on** [E24-T06](E24-T06-code-tab-hooks.md), whose hook entries it reads.

**Origin** On 2026-12-24 a review of the trial's retry keys sent two different prompts under one turn id to the `codex-cli` hook on main at `4032746`. The drain fed all four entries, set none aside and gave no code, and the log ended where it does with one prompt. Told of it, the owner said "Fix please", and later "Yes merge when green" to giving the change this ticket.

The cause is not the trial's delivery keys. The capturer keeps one prompt for a turn: a prompt that names the open turn's id "is kept if the turn had none, and otherwise is a second delivery that changes nothing" ([capture contract, section 4.1](../../../../docs/contracts/capture.md#41-open-turns)). That holds for either kind of delivery key. This ticket changes no crate, no contract and no record format. Whether such a prompt should become a record is the owner's to decide, as a change to that section.

[Epic 58](../../epic-58-memory-checks/README.md) closed its retry cases without this one: its review says its pins "give no result for two different prompts under the same turn id".

## Tasks

1. Keep, for each session, the latest prompt under a turn id its client gave. Refuse a prompt under that id whose text differs, before anything is fed.
2. Let the drain move the refused entry aside and count it, as it does any entry it refuses.
3. Test it through the server over stdio, with a retry of the whole delivery, and test that the same text again is taken as a retry.

## Acceptance criteria

- [ ] RULE-24-10. When a prompt's text differs from the session's latest prompt under the same client turn id, the drain moves the entry aside as `second-prompt-in-turn`, counts it and names it in the result, and writes no record of it. The same text again passes as a retry, and a retry of the whole delivery adds no record.

## Verification

```sh
hence query explain ready-second-prompt development/epics/epic-24-mcp-server/epic-24-mcp-server.spl
cargo test --locked --manifest-path spikes/mcp-thin/Cargo.toml --test second_prompt
cargo test --locked --manifest-path spikes/mcp-thin/Cargo.toml --lib a_second_different_prompt
```

The spike's Rust tests run in CI's `macos` job only. At closure, pin the record and cite the three named cases from that job's report.

## Result

Not closed: it waits for a CI run that passed. Built on 2026-12-24.

Run by hand that day on macOS: the spike's whole test run passed, with `second_prompt`'s two cases and the library's `a_second_different_prompt_under_one_turn_id_is_refused`. Before the change, the same two prompts gave `fed` 4, `rejected` 0 and no code.

What it does not do:

- The prompt set aside is a plain-text file in the spool's `rejected` folder. It is in no record and recall cannot find it.
- The drain holds only the prompts one server has drained since it started, or in a shared memory the chat's waiting entries. A different prompt that arrives after a restart is still taken as a second delivery, unreported.
- A retry of the whole delivery sets the prompt aside again, so the folder gains a file each time.
- Whether a host ever sends two prompts under one turn id is not measured. The count in `spool` shows it when it happens.

A second, different prompt consumed with no code, the same text refused, or a record written for the prompt set aside would overturn this.
