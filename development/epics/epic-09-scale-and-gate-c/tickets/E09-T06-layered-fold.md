# E09-T06 · The layered fold

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). Unpinned until the ticket closes. At close: pin at the commit CI passed with `plan_walk.py --at <commit> --pin`, and cite the run under `captured`.

```record
trace = "ticket-walk/0"
subject = "task:layered-fold"
context = "epic-09"
goal = "The fold one item at a time derives only what an item can change, so an item's work follows what the person is doing now and not the length of the log, with every answer as it was. Origin: gate C's entry of 2026-12-17, where the recount's cost per item grew from 6.3 ms over 3,734 items to 95.6 ms over 12,027, and the owner's decision of 2026-12-18, 'Yes, build it this way'."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-09-09-settled-and-scheduled"
says = "A settled record (Durable, Collapsed, rolled off or expired) is left as it is until an item names it or reads it, and every other record carries the period at which its view next changes by itself, in a schedule by period, in order; when the head's period moves on, the fold builds again the view of each record whose period has come, and only those."
artifacts = [{ path = "crates/pneuma-state/src/layers.rs" },
             { path = "docs/contracts/state.md", section = "Readings" }]
checks = [{ command = "cargo test --locked -p pneuma-state --test layered", by = "local" }]
captured = []

[[claim]]
id = "rule-09-09-what-an-item-derives"
says = "An item derives the records it names, those whose period has come and those whose items, place, links in force or standing read what it changed, by the dependencies reading 61 lists; the standing run runs again only when its input changes; and which records have an event due is kept as it changes, so due_events gives what it gave before."
artifacts = [{ path = "crates/pneuma-state/src/layers.rs" },
             { path = "crates/pneuma-state/src/log.rs" },
             { path = "crates/pneuma-state/src/fold.rs" },
             { path = "crates/pneuma-state/src/due.rs" },
             { path = "crates/pneuma-state/src/state.rs" },
             { path = "docs/contracts/state.md", section = "Readings" }]
checks = [{ command = "cargo test --locked -p pneuma-state", by = "local" },
          { command = "cargo test --locked --release -p pneuma-state", by = "local" }]
captured = []

[[claim]]
id = "rule-09-09-no-outcome-changes"
says = "No outcome changes: every vector, every generator's --check and the Python reference are as they were, and T13 to T26 pass unchanged, T17's fold one item at a time equal to the scratch fold at every seq of every vector log, due events byte for byte and refused items taken back."
artifacts = [{ path = "crates/pneuma-state/tests/props.rs" },
             { path = "crates/pneuma-state/tests/vectors.rs" },
             { path = "tools/ref/state.py" },
             { path = "spikes/vectors/state/sessions.json" }]
checks = [{ command = "python3 tools/check_vectors.py", by = "local" },
          { command = "git diff --exit-code origin/main -- tools/ref spikes/vectors crates/pneuma-state/tests/props.rs crates/pneuma-state/tests/vectors.rs", by = "local" }]
captured = []

[[claim]]
id = "rule-09-09-work-counted"
says = "A count test, T27, shows each item's work (records derived, views built, evidence and place batches built, standing runs) bounded by what it touches and not growing over sixty periods of scripted sessions, while a scratch fold's grows with the log; the views built because a period came are each one that changed."
artifacts = [{ path = "crates/pneuma-state/tests/layered.rs" },
             { path = "docs/contracts/state.md", section = "Readings" }]
checks = [{ command = "cargo test --locked -p pneuma-state --test layered", by = "local" }]
captured = []

[[claim]]
id = "rule-09-09-mac-timings"
says = "The recount and the capture wait are measured on the owner's Mac in release builds at 2,000, 4,000 and 8,000 records with seed 193, before and after the change, with the machine's load, and recorded in this ticket's Result."
artifacts = [{ path = "development/epics/epic-09-scale-and-gate-c/tickets/E09-T06-layered-fold.md", section = "Result" }]
checks = [{ command = "target/release/pneuma-time-recount and pneuma-time-capture-wait --records <n> --seed 193 on copies of one vault, before and after", by = "local" }]
captured = []

[[claim]]
id = "rule-09-01-ci-mutants-readings"
says = "CI is green, cargo mutants over the change and the hand list's state entries find no unexplained mutant, the state contract records the layered fold as its reading 61, and the owner's decision is in docs/decisions.md."
artifacts = [{ path = "docs/decisions.md", section = "Owner's decision: gate C's amendment, a layered fold" },
             { path = "tools/hand_mutants.toml" },
             { path = "docs/contracts/state.md", section = "Hand list" }]
checks = [{ command = "cargo mutants -p pneuma-state --in-diff <diff of the change>", by = "local" },
          { command = "python3 tools/hand_mutants.py state:", by = "local" }]
captured = []
```

## Summary

**Role** engineer. **Target** `pneuma-state`'s fold one item at a time made layered: each item derives only what it can change, and nothing about the answers changes. **Depends on** [E09-T02](E09-T02-record-generator.md) for the generator the measures read, and [E08-T99](../../epic-08-erasure-and-recovery/tickets/E08-T99-finalise.md). [E09-T03](E09-T03-timings-and-gate-c.md) waits for it: gate C is measured again at 50,000 records once it lands. Verification's own change is E09-T07's.

**Origin.** Gate C's entry ([decisions](../../../../docs/decisions.md), 2026-12-17) found the full recount and the capture wait beyond 3 times their limits, because each item the fold applies derives every record's view again from the whole log ([state contract](../../../../docs/contracts/state.md), reading 52). The owner decided on 2026-12-18 that records settle into layers by grade ([decisions](../../../../docs/decisions.md), "Owner's decision: gate C's amendment, a layered fold").

## Tasks

1. Keep in the log, as items are pushed and taken out, the indexes the fold reads for one record: acts by the record they name, turns by key with their prompts, each session's first chat setting with capture on, the links in force by pair and by record, the proposed pairs, the copy groups, and age events by record and period.
2. Split the fold's derivation into what one record or one write batch reads, shared by the scratch fold and the layered fold.
3. Keep a schedule of the period at which each unsettled record next changes by itself, and for each item derive only the records reading 61 lists; run the standing set again only when its input changes; keep which records have an event due and the pairs the links set decides.
4. Take a refused item back by folding the log without it again.
5. Add T27, a count of each item's work over a long log of scripted sessions laid end to end, and reading 61; update reading 52 and the hand list.
6. Measure the recount and the capture wait on the Mac before and after.

## Acceptance criteria

- [ ] RULE-09-09. A settled record is left as it is until an item names it, and every other record carries the period at which it next changes by itself.
- [ ] RULE-09-09. An item derives only the records it names, those whose period has come and those that read what it changed; the standing run runs again only when its input changes; due events are as before.
- [ ] RULE-09-09. No outcome changes: vectors, generator checks and the reference are unchanged, and T13 to T26 pass unchanged.
- [ ] RULE-09-09. T27 counts each item's work and shows it bounded by what the item touches, not growing with the log, while a scratch fold's grows.
- [ ] RULE-09-09. The recount and the capture wait are measured on the Mac before and after.
- [ ] RULE-09-01. CI is green, mutants over the change are all explained, and the readings are recorded.

## Verification

```sh
cargo test --locked -p pneuma-state
cargo test --locked --release -p pneuma-state
python3 tools/check_vectors.py
python3 tools/hand_mutants.py state:
HENCE_AGENT=engineer hence task complete layered-fold development/epics/epic-09-scale-and-gate-c/epic-09-scale-and-gate-c.spl --agent engineer
```

## Result

Not started.
