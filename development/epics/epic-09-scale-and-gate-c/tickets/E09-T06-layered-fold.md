# E09-T06 · The layered fold

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). Unpinned until the ticket closes. At close: pin at the commit CI passed with `plan_walk.py --at <commit> --pin`, and cite the run under `captured`.

```record
trace = "ticket-walk/0"
subject = "task:layered-fold"
context = "epic-09"
goal = "The fold one item at a time derives only what an item can change, so an item's work follows what the person is doing now and not the length of the log, with every answer as it was. Origin: gate C's entry of 2026-12-17, where the recount's cost per item grew from 6.3 ms over 3,734 items to 95.6 ms over 12,027, and the owner's decision of 2026-12-18, 'Yes, build it this way'."
commit = "d7120aed767cfba15d70e784c130345c3fa84ab6"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-09-09-settled-and-scheduled"
says = "A settled record (Durable, Collapsed, rolled off or expired) is left as it is until an item names it or reads it, and every other record carries the period at which its view next changes by itself, in a schedule by period, in order; when the head's period moves on, the fold builds again the view of each record whose period has come, and only those."
artifacts = [{ path = "crates/pneuma-state/src/layers.rs", sha256 = "05ff7cd7678dd0a54f14fd8b114d7e127d6180491d208aa15765d98126cf4c65" },
             { path = "docs/contracts/state.md", section = "Readings", sha256 = "5b7ef868df4e93790d585f3ea979a25297b15a22d446e9d3987afa2570fc293e" }]
checks = [{ command = "cargo test --locked -p pneuma-state --test layered", by = "local" }]
captured = [{ run = "50232176271", job = "rust" }, { run = "50232176271", job = "no-network" }]

[[claim]]
id = "rule-09-09-what-an-item-derives"
says = "An item derives the records it names, those whose period has come and those whose items, place, links in force or standing read what it changed, by the dependencies reading 61 lists; the standing run runs again only when its input changes; and which records have an event due is kept as it changes, so due_events gives what it gave before."
artifacts = [{ path = "crates/pneuma-state/src/layers.rs", sha256 = "05ff7cd7678dd0a54f14fd8b114d7e127d6180491d208aa15765d98126cf4c65" },
             { path = "crates/pneuma-state/src/log.rs", sha256 = "3e1f00c1ef0174140efcd8970463f280a7f6d039c5859165559460312a234858" },
             { path = "crates/pneuma-state/src/fold.rs", sha256 = "e32d070f775ddd2dac1f7a3f9585b5425a4bdeb8e9adb8cb3cb8e9b3693cedae" },
             { path = "crates/pneuma-state/src/due.rs", sha256 = "29edb60798a08f8e9b662475801df10002d9c9e4622b1c2ffba9a00a83ec49ce" },
             { path = "crates/pneuma-state/src/state.rs", sha256 = "f867d39a8799196903bd2278d09b0fb702169f59656488017a3dd14b1b41e08a" },
             { path = "docs/contracts/state.md", section = "Readings", sha256 = "5b7ef868df4e93790d585f3ea979a25297b15a22d446e9d3987afa2570fc293e" }]
checks = [{ command = "cargo test --locked -p pneuma-state", by = "local" },
          { command = "cargo test --locked --release -p pneuma-state", by = "local" }]
captured = [{ run = "50232176271", job = "rust" }, { run = "50232176271", job = "no-network" }]

[[claim]]
id = "rule-09-09-no-outcome-changes"
says = "No outcome changes: every vector, every generator's --check and the Python reference are as they were, and T13 to T26 pass unchanged, T17's fold one item at a time equal to the scratch fold at every seq of every vector log, due events byte for byte and refused items taken back."
artifacts = [{ path = "crates/pneuma-state/tests/props.rs", sha256 = "4bd5b533ac69b3e2026f00bc5b9f74e59c843084820c7fe75b55e570a7117c90" },
             { path = "crates/pneuma-state/tests/vectors.rs", sha256 = "94934c7e335aa3dd487c18988e33f2e775ccc8295e4c3ea0caa502ddc2ca3c58" },
             { path = "tools/ref/state.py", sha256 = "0740c429456fa9c4ef7bdd597c86776c78e5169ada833fed210ac338ae53e1d1" },
             { path = "spikes/vectors/state/sessions.json", sha256 = "7eb30549c2a2963aca1921d701df2c6efe67a2b5d7c7bdba7220fb86e2508628" }]
checks = [{ command = "python3 tools/check_vectors.py", by = "local" },
          { command = "git diff --exit-code origin/main -- tools/ref spikes/vectors crates/pneuma-state/tests/props.rs crates/pneuma-state/tests/vectors.rs", by = "local" }]
captured = [{ run = "50232176271", job = "rust" }, { run = "50232176271", job = "vectors" }]

[[claim]]
id = "rule-09-09-work-counted"
says = "A count test, T27, shows each item's work (records derived, views built, evidence and place batches built, standing runs) bounded by what it touches and not growing over sixty periods of scripted sessions, while a scratch fold's grows with the log; the views built because a period came are each one that changed."
artifacts = [{ path = "crates/pneuma-state/tests/layered.rs", sha256 = "69a9349cc2af30cde3ec7731d9a769392fffdc8391a1ff4e2b2de40c3f899108" },
             { path = "docs/contracts/state.md", section = "Readings", sha256 = "5b7ef868df4e93790d585f3ea979a25297b15a22d446e9d3987afa2570fc293e" }]
checks = [{ command = "cargo test --locked -p pneuma-state --test layered", by = "local" }]
captured = [{ run = "50232176271", job = "rust" }, { run = "50232176271", job = "no-network" }]

[[claim]]
id = "rule-09-09-mac-timings"
says = "The recount and the capture wait are measured on the owner's Mac in release builds at 2,000, 4,000 and 8,000 records with seed 193, before and after the change, with the machine's load, and recorded in this ticket's Result."
artifacts = [{ path = "development/epics/epic-09-scale-and-gate-c/tickets/E09-T06-layered-fold.md", section = "Result", sha256 = "d29f4df3d0c3ac0dad0457531969d353948a5252e55cbc1b3b299530b4a56a74" }]
checks = [{ command = "target/release/pneuma-time-recount and pneuma-time-capture-wait --records <n> --seed 193 on copies of one vault, before and after", by = "local" }]
captured = [{ run = "50232176271", job = "rust" }]

[[claim]]
id = "rule-09-01-ci-mutants-readings"
says = "CI is green, cargo mutants over the change and the hand list's state entries find no unexplained mutant, the state contract records the layered fold as its reading 61, and the owner's decision is in docs/decisions.md."
artifacts = [{ path = "docs/decisions.md", section = "Owner's decision: gate C's amendment, a layered fold", sha256 = "4b6f665104b6e1c09689ed801100c277cded480750d9bdea199259f8621645e5" },
             { path = "tools/hand_mutants.toml", sha256 = "12b5342c619db6ad3a1ac28fad779348996f7d061acf07e253cd92edaaea5ea2" },
             { path = "docs/contracts/state.md", section = "Hand list", sha256 = "dcfb9cea189d07f61d3dff39a8a02cbf3df61ac502ec73d056ecb192be4c0667" }]
checks = [{ command = "cargo mutants -p pneuma-state --in-diff <diff of the change>", by = "local" },
          { command = "python3 tools/hand_mutants.py state:", by = "local" }]
captured = [{ run = "50232176271", job = "rust" }, { run = "50232176271", job = "scan" }, { run = "50232176271", job = "purity" }, { run = "50232176271", job = "deny" }, { run = "50232176271", job = "msrv" }, { run = "50232176271", job = "vectors" }]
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

- [x] RULE-09-09. A settled record is left as it is until an item names it, and every other record carries the period at which it next changes by itself.
- [x] RULE-09-09. An item derives only the records it names, those whose period has come and those that read what it changed; the standing run runs again only when its input changes; due events are as before.
- [x] RULE-09-09. No outcome changes: vectors, generator checks and the reference are unchanged, and T13 to T26 pass unchanged.
- [x] RULE-09-09. T27 counts each item's work and shows it bounded by what the item touches, not growing with the log, while a scratch fold's grows.
- [x] RULE-09-09. The recount and the capture wait are measured on the Mac before and after.
- [x] RULE-09-01. CI is green, mutants over the change are all explained, and the readings are recorded.

## Verification

```sh
cargo test --locked -p pneuma-state
cargo test --locked --release -p pneuma-state
python3 tools/check_vectors.py
python3 tools/hand_mutants.py state:
HENCE_AGENT=engineer hence task complete layered-fold development/epics/epic-09-scale-and-gate-c/epic-09-scale-and-gate-c.spl --agent engineer
```

## Result

Built; not closed. It closes on a CI run that passes, and E09-T03's scale run at 50,000 records follows it.

**The layered fold.** `pneuma-state`'s fold one item at a time keeps, beside the views, a schedule of the period at which each unsettled record next changes by itself, and derives for each item only what reading 61 of the [state contract](../../../../docs/contracts/state.md) lists: the records the item names, those whose items, place, links in force or standing read what it changed, and, as the period moves on, those whose period has come. The standing run runs again only when its batch's input changes, and which records have an event due, and which pairs a links run decides, are kept as they change, so `due_events` asks those alone. The log keeps the indexes these read, each taken out again when a refused item comes off it; a refused item folds the log without it again. The scratch fold derives every seq from the log, as before, and shares each per-record and per-batch function with the layered fold, so the hand list's texts each occur once.

**Unchanged.** `python3 tools/check_vectors.py` passes, every generator matching a fresh run; `tools/ref/`, `spikes/vectors/` and `tests/props.rs`, `vectors.rs`, `contract.rs`, `generated.rs`, `written.rs` and `due_bytes.rs` are as they were, and T13 to T26 pass, debug and release. T17's fold one item at a time equals the scratch fold at every seq of every vector log, due events byte for byte.

**Counted work (T27).** Over sixty periods of ten scripted sessions laid end to end (1,746 items), the most any one item derives is 4 records, builds 4 views besides those of records whose period came, and runs one evidence batch, one place batch and one standing run, in the last thirty periods as in the first thirty, of the log's 234 records, and asks no more records again for their due events; the scratch fold derives every record at every item. The views built because a period came are each one that changed: an Established record's ticks only grow, faded or not, so a seventh of the Established records the log holds change at each period's first item, which T27 counts apart and checks change. Five more T27 tests pin what the layered fold leaves alone and what it must not: a refused item that opens a period leaves the fold as it was under each seam, its runs memo kept; the standing set runs again exactly when its batch changes, over every scripted session and the long log; a later project setting derives no record; a turn of a key that already clashes derives itself alone; and a session citing a record again, twice in one write batch, counts it once. Unit tests check `next_change` against the period-by-period ticks and recall state of every history of up to three spans, and that the log's indexes come back as they were when an act, a turn, an age event, a link or a witness is taken out.

**Timings on the owner's Mac** (Intel Core i9-9880H, 8 cores, 16 GB, macOS 26.5.2), release builds, seed 193, each measure run once on a copy of one vault per size written by `pneuma-time-write`, before at `8d978c1` and after at `b2bc592`. Other builders shared the Mac: the one-minute load was 1.5 to 4.5 during the runs before and 2.0 to 8.8 during those after.

| Records | Recount before | Recount after | Its fold before | Its fold after | Fold per item after |
|---|---|---|---|---|---|
| 2,000 | 8.59 s | 0.77 s | 8.15 s | 0.26 s | 132 µs |
| 4,000 | 56.39 s | 1.53 s | 55.45 s | 0.57 s | 142 µs |
| 8,000 | 440.46 s | 3.36 s | 437.77 s | 1.09 s | 136 µs |
| 16,000 | not run | 7.48 s | not run | 2.03 s | 127 µs |

The recount after its fold writes the events due, 200 to a batch; that writing is the vault's, about 1 ms an event (502, 1,018, 2,443 and 5,115 events; the first three the same before and after). The fold before took 4.1, 13.8 and 54.7 ms an item at 2,000, 4,000 and 8,000 records; at 16,000, growing as it did, it would have taken about half an hour for the recount alone and longer for the capture wait's setup, so the measures before were not run there.

| Records | Capture wait before, median / p95 | After, median / p95 | Its fold's p95 before | After |
|---|---|---|---|---|
| 2,000 | 215 / 271 ms | 88 / 104 ms | 32.6 ms | 0.4 ms |
| 4,000 | 412 / 2,253 ms | 90 / 138 ms | 1,876 ms | 5.2 ms |
| 8,000 | 1,224 / 31,496 ms | 94 / 237 ms | 30,400 ms | 27.8 ms |
| 16,000 | not run | 117 / 303 ms | not run | 37.2 ms |

At 16,000 records the capture wait's p95 is past 250 ms, and the fold is not why: of its parts, the idle batch the capture waits for, written by the vault, is 185 ms at p95, the fold of what the log gained 37 ms, and the capture's own batch 102 ms. Twenty-five of the two hundred samples wait for a full idle batch of 200 events, so the p95 falls among them. Whether that holds on CI's runner at 50,000 records is E09-T03's scale run.

**Mutants.** `cargo mutants -p pneuma-state --in-diff` over the change, on the Mac: the first run, over `b2bc592`, found 339 mutants, caught 291, 16 did not build and 32 were missed. Each missed one is dealt with: the tests above kill most; the join's choice of which group's key stays, the turn-key check after a turn's own key and the link count's loop over a pair's two records were each written more simply, so their mutants are gone; and two are excluded in `.cargo/mutants.toml` as equivalent, with their reasons: the taint test's seq comparison, beside the like ones already excluded, since a taint and the record it taints never share a seq; and the evidence batch's check that a later citation is not counted twice, which the evidence set's own rule makes sure of first. The second run, over the change as pushed less the last unit test's strengthening, found 336, caught 319, 16 did not build and 1 was missed, the unjoin's `retain` test, which the strengthened witness test kills. `python3 tools/hand_mutants.py state:` kills all 43 of the hand list's state mutants.

## Closed

Closed on 2026-12-18 on CI run 50232176271 at `d7120ae`, the merge into main, where all ten jobs passed. The Mac timings and the cargo-mutants runs were made on the owner's Mac and are listed under their claims' `checks`; CI's scale run at 50,000 records follows in E09-T03.
