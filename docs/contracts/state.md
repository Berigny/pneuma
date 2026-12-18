# State: contract

This contract fixes the log folded as of a seq (foundation section 3.3, `pneuma-state`): which log items the fold takes and which it refuses, the items it counts for each record from logged facts, the batches it builds for the shipped sets and runs through the decide builders, each record's view (counts, levels, grades, standing, grade history, fade ticks, recall state, place in force and links), each supersession's and contradiction's state, and the events it lists as due, with their bytes. It implements design 5 ("What each factor counts", "Change over time" and its regrading section), design 6 ("Writing", "Write tools") and design 9 ("How a decision is recorded and replayed") over the `pneuma/0` profile. Foundation step F3.5a writes it, with the Python reference and three vector files; F3.5b builds the crate's fold against them, and F3.6 adds replay, `verify_written` and the fold's properties. It changes nothing in the design; where the two disagree, the design wins and this contract is wrong.

**Sources.** Design sections 2, 5, 6, 7 and 9; foundation sections 2.4, 2.5, 3.3 (`pneuma-state` and `pneuma-verify`), 5.5, 6.1 and 12 (questions 4, 5 and 28); `docs/decisions.md`, 2026-12-06 to 2026-12-08; [profile.md](profile.md) (records, the run stamp, periods, the deterministic `at`), [grades.md](grades.md) (levels, the final grade, history and ticks), [decide.md](decide.md) (the five builders and their decisions). DSS's `packages/code-state/dss_code_state/resolver.py:88-150` is the shape of log position as time, taken as an idea only. No file of the evidence store is read: the fold reads a log the store wrote. Since Epic 43 the evidence store is the app's own, copied from CER at commit `015d60cd` (design 1; `NOTICE`): CER's `evidence-core`, `evidence-coordinate`, `evidence-log` and `evidence-store`, and their `evidence_*` paths, are this repository's `pneuma-evidence`, `pneuma-coordinate`, `pneuma-log` and `pneuma-store`, and CER is named only as where they came from.

**Files.**

| Path | What it holds |
|---|---|
| `tools/make_state_vectors.py` | The generator. It writes each vector log as the app's one writer would: capture batches, the person's and a model's acts, and after each batch the events the fold lists as due, in a write batch of their own, after which none is due. Before it writes anything it asserts, for each scripted session, the counts, grades, places, standing and due events at the seqs this contract's Cases table names; for every log, scripted or random, at every seq, section 8.2's invariants; that a fold from scratch at the last seq equals the fold one item at a time; that each refusal leaves the fold as it was; the removal of every item (section 10); and section 9's table. `--check` fails if the committed vectors differ from a fresh run, a case id below has no vector case, or a table of section 3.2, 4.2, 9 or 10 differs from what the reference gives. |
| `tools/ref/state.py` | The reference: `Shipped`, `State` with `apply`, `as_of`, `record`, `made` and `due_events`, and `StateError`. Standard library only, no floating point, no clock or network access. The only files it reads are the six shipped sets under `rules/`, which `Shipped` loads through `tools/ref/decide.py`, and the 23 schema files under `schemas/pneuma/`, which `tools/ref/profile.py` reads each time the fold checks or seals a record: an item it takes or an event it lists. `tools/ref/tests/test_state.py` folds H1 with every file it opens noted, and checks that these are those files and that this row and the docstring name each folder. |
| `spikes/vectors/state/sessions.json` | H1-H61: the scripted sessions, each a log with its per-seq views, states and due events and its final state. |
| `spikes/vectors/state/random.json` | R1-R10: seeded random logs, likewise. |
| `spikes/vectors/state/refused.json` | Q1-Q6: logs whose last item the fold refuses, and a call it refuses. |
| `crates/pneuma-state/` | The crate (F3.5b): section 11's fold, a pure crate over `pneuma-profile`, `pneuma-grade` and `pneuma-decide`; F3.6 adds `src/replay.rs` and `src/order.rs` (section 12), and E09-T06 `src/layers.rs`, the layered fold (reading 61). |
| `crates/pneuma-state/tests/vectors.rs` | Every case of the three files through the crate, seq by seq (11.3). |
| `crates/pneuma-state/tests/contract.rs` | Sections 3.2's, 4.2's and 12.2's tables against the crate's, and section 10's removal through `State::without` (11.3, 12.4). |
| `crates/pneuma-state/tests/props.rs` | The fold's properties over every vector log: incremental equals scratch, a second `due_events`, shuffle (12.4). |
| `crates/pneuma-state/tests/generated.rs` | T26: proptest properties over generated inputs, beyond the plan's matrix (reading 51): a vector log cut at a generated seq and folded in a seeded order, a generated write batch after the cut and its due events, and the next item with a generated change (12.4). |
| `crates/pneuma-state/tests/written.rs` | `replay` and `verify_written` over every vector log and over copies with planted errors (12.4). |
| `crates/pneuma-state/tests/layered.rs` | T27: the work each item of the layered fold does, counted over sixty periods of scripted sessions laid end to end (reading 61). |
| `crates/pneuma-state/tests/due_bytes.rs` | The test binary with no harness that encodes the due events of every vector log and compares them across processes (12.4). |

Every code, seq, period, count and record id in these files is a JSON string.

## 1. The log

### 1.1 Log items and write batches

A log item is `{seq, received_at, id, record}`: CER's seq and `received_at`, the record as [profile.md](profile.md) carries it (`{kind, subject, actor, at, prev, content, data}`), and its id from `seal`. It is F2.2's `LogItem`. A **write batch** is a run of consecutive items with one `received_at`: CER gives one `received_at` to every item of a batch, and the writer never gives two batches one (reading 1). Only the copy of the fold that `due_events` folds a list over opens a write batch otherwise, at an item with the head's `received_at` (7.4).

### 1.2 Tests

- **T1.** Every vector log folds item by item; each item's id is its record's `seal`.

## 2. The fold

`State::new(shipped)` is an empty fold. `apply(item)` folds the next item in seq order; `as_of(log, at)` folds a log's items up to seq `at`, one at a time. `Shipped` holds the six shipped sets compiled, the decay set's windows, question 5's sixth reading (section 9) and the removal seam (section 10). The fold keeps, besides the items, what a fold one item at a time needs of earlier seqs: each record's final grade at each seq where it changed, with that seq's period, and each move (section 5.3). Every other part of the view is recomputed from the items as of the head, so a fold from scratch equals the fold one item at a time at every seq (F3.6 checks it at every seq; the generator at each log's last).

### 2.1 Tests

- **T2.** For every vector log, `as_of(log, last)` gives the final views and states the case's `final` holds.

## 3. What the fold refuses

### 3.1 The checks

Before it folds an item the fold checks, in this order: its members; its seq, after the head (reading 54); its `received_at`, a CER time from 1970 on (reading 53) and no earlier than the item before; its record, which `to_object` builds and the profile check passes; its id, the record's `seal` and not already logged; every record its fields name (below), logged already and of the kinds the field takes, and for a claim by the person or a model its record's stored default; and the two events it reads only in their write batch. A refused item leaves the fold exactly as it was (reading 3).

| Kind | Fields that name logged records |
|---|---|
| `next-prompt` | subject, a graded record; `prompt`, a prompt |
| `witness` | subject and `copy`, turns |
| `check` | subject and `record`, graded records |
| `act` | subject and `with`, graded records |
| `place-claim` | subject, a graded record; for a claim by the person or a model, one whose stored default is logged |
| `retraction` | subject, a place claim, supersession or contradiction |
| `contradiction` | subject, a graded record; `note`, a note |
| `supersession` | `target`, a graded record |
| `grade` | subject, a graded record |
| `erasure` | subject, a graded record or a prompt (reading 56) |
| `erasure-reapplied` | subject, an erasure (reading 60) |
| `link` | both records of its pair, graded records |
| `fold` | subject, `versions` and `carried`, graded records |
| `taint` | `record`, a graded record |

A turn's `prompt` and `previous` may name records the log does not hold: the item is not refused, and the link item is not counted (4.2).

### 3.2 Refusals

| Refusal | Meaning | Cases |
|---|---|---|
| `seq-order` | The seq is not after the head, or `received_at` is before the item before's | `Q1-seq-repeat`, `Q1-received-earlier` |
| `bad-record` | The item is not `{seq, received_at, id, record}`, `received_at` is no CER time or is before 1970 (reading 53), the record fails `to_object` or the profile check, or the id is not its `seal` or is logged already | `Q2-id`, `Q2-profile`, `Q2-before-1970`, `Q2-repeated` |
| `unknown-record` | A field names no logged record of the kinds it takes (3.1), a use names no used record, or a claim by the person or a model names a record whose stored default is not logged | `Q3-unknown`, `Q3-kind`, `Q3-claim-before-default` |
| `outside-batch` | A use (`quote-match` or `id-match` check) whose reply is not a record of the use's write batch, or a witness neither of whose two turns is | `Q4-use`, `Q4-witness` |
| `refused-batch` | A decide builder refuses the batch the item makes: a model's claim without a place, a claim or a stored default whose "also" repeats its place, a contradiction of a pair already contradicted, a stored default without one place, or any of [decide.md](decide.md)'s section 2.3 | `Q5-contradiction`, `Q5-model-claim`, `Q5-claim-also`, `Q5-default-also` |
| `run-failed` | A shipped set's run fails, at a limit or a fixed conflict; the shipped sets' limits are far above any vector log, so no case reaches it | none |
| `bad-period` | `due_events(now)` with a `now` other than the head's period, or on an empty fold | `Q6-period` |

### 3.3 Tests

- **T3.** Each Q case's last item, or its call, is refused with its code, and the views and states are those of the log without it.

## 4. Counting

### 4.1 Graded records

A turn, note, decision or supersession is a graded record. Its own fields: its seq, its write batch, its write period (the period of its `received_at`), its session (a turn's `session`; a model's record, its agent's id, reading 6), scope, client, turn, capture path (a turn's), labels, prompt, previous, and a supersession's target. A prompt carries no grade; it is linked through its turn.

**Intact** is `intact_count` of [grades.md](grades.md) with the four checks passed, the provenance item when a turn's labels hold all five of `actor`, `client`, `model`, `prompt-origin` and `turn-id`, and the capture path item for every turn (reading 5). So a hook's turn is 6, a paste, import or card 5, and a model's record 4.

### 4.2 Items

Each item has a name, a factor, and the seq of the fact that gives it. A view lists each factor's items in this table's order.

| Item | Factor | One per | Counted when |
|---|---|---|---|
| `prompt` | linked | turn | the turn names a prompt logged before it |
| `previous-turn` | linked | turn | the turn names a turn logged before it; a card's only once its session resolves (reading 15) |
| `turn-id` | linked | turn | the turn has the `turn-id` label, or is a card whose session resolves, and no turn with its client, session and turn names another prompt (reading 16) |
| `citation` | linked | use the evidence set admits | the run holds `citation(reply, record, how)` for the record as reply |
| `later-citation` | linked | citing session | the run holds `later_citation(record, reply, how)` |
| `link` | linked | pair | the pair's latest link event is `confirmed` (4.4) |
| `display-witness` | constraint | turn | a witness event names the turn as its own copy (reading 7) |
| `witness` | constraint | capture path | the run holds `witness(reply, copy)` for the record as reply |
| `quoted-citation` | constraint | use the evidence set admits | a held `citation` by quote |
| `quote-constraint` | constraint | citing session | the run holds `quote_constraint(record, reply)` |
| `setting` | adaptation | record | the scope's latest project setting before the record has capture on; for a card, a chat setting with capture on names its session; a paste or import has none (reading 12) |
| `next-prompt` | adaptation | record | a next-prompt event names the record, and its prompt's origin is `person`; one at most |
| `copy` | adaptation | record per UTC day | the person's `copy` act names the record, or a paste or import of it is in its copy group (reading 11) |
| `open` | adaptation | record per UTC day | a `reuse` act names it, on a day with no `attach` of it (reading 14) |
| `attach` | adaptation | record per UTC day | an `attach` act names it |
| `quoted-later-citation` | adaptation | citing session | a held `later_citation` by quote |

A UTC day is the profile's `day_of`, 86,400 seconds, the evidence set's `day_secs`, which `pneuma-decide`'s `load` and the reference's `Shipped` refuse to read as any other ([decide.md](decide.md), reading 69). The four counts are intact and the number of items of each factor; `adaptation` is the sum of the six adaptation items, and the standing batch reads them one by one as [decide.md](decide.md)'s `COUNTS` (section 6). Levels, the counted grade and the score are [grades.md](grades.md)'s.

**An erased record** (question 4's default, reading 30): items counted while it was logged stay counted; after its erasure's seq, no item of its own is counted, no use of it and no copy of it enters an evidence batch, and a link event naming it counts for neither record.

### 4.3 Evidence batches

Each write batch with a graded record of its own and a use or a copy to decide is one evidence batch ([decide.md](decide.md), 4.1), as of its last seq up to the head:

- `records`: the batch's graded records; `earlier`: the records its uses and copies name from earlier batches. `verifies` is true for a record a `verified` check of the batch names as its subject. A record with a session has its `family` too, when that is another session (reading 57).
- `uses`: each `quote-match` (`how` `quote`) or `id-match` (`id`) check of the batch, its subject the reply and its `record` the used record.
- `copies`: each copy group, from the witness events up to the batch's last seq (a display witness left out), that holds a turn of the batch and two turns at least, cut by `copy_group`.
- `counted`: each later citation an earlier batch's run admitted, with the reply's session's family as of that batch's last seq, that names a record of the batch.
- `taints`: every taint event up to the batch's last seq; a model's flag (`source` `flag`) with `from`, the seq of the turn it names (reading 55).
- `cleared`: each of the person's `taint-cleared` acts up to the batch's last seq that names a record of the batch, `{record, seq}` (reading 55).

Its run's decision gives the items above, each at the batch's last seq. Once a batch is whole its decision never changes (reading 9).

A session's family, as of a seq, is the oldest session its chain of parents reaches: each step is the parent the session's record names ([capture.md](capture.md), section 10), the first `session` record of each key up to that seq. The chain stops at a session whose record says `not-given` or names no parent, and at one whose parent has no record. When the chain comes back to a session it passed, the session's parent is treated as not given and the session is its own family; so is a session with no record (reading 57).

### 4.4 Links in force

A pair's latest link event, by seq, is its state. A pair whose latest event is `confirmed` gives each of its records one `link` item at that event's seq.

### 4.5 The cap

A model's record is capped while no item of it comes from a fact after its write batch (design 5: "once an item is counted for one after its write"); every other record is never capped (reading 18).

### 4.6 Tests

- **T4.** For every vector log at every seq, each changed view's counts, items and levels equal the case's.
- **T5.** H1's spine: A is Thin 60 (6, 2, 1 + 2), B Established 120 (6, 3, 1 + 2) with "also" `b6`, C Thin 48 (6, 3, 1 + 1). H2: an uncited turn is Thin 48, Established 120 after the next prompt, Durable 336 after three quoting turns of three sessions; H3: a first turn is Thin 60 and Established 192.

## 5. A record's view

### 5.1 The view

`record(id)` gives `{record, kind, seq, written, counts, items, levels, score, counted, capped, grade, standing, history, ticks, state, place, claims, links, tainted, matched, erased}`: the counts (intact, linked, constraint, adaptation) and items of section 4, each item `[name, seq]`, the seq of the fact it counts from, which decides whether it stays once its record is erased (reading 30); the levels, score and the three grades of [grades.md](grades.md) (`final_grade` of the counted grade with `{cap, demoted, disputed}`); `standing`, those three flags; `history`, the grade history's spans as `[age, grade]`; `ticks` and `state`, the fade ticks and recall state as of the head's period under the decay set's windows; `place`, `{place, also, source}` or null, and `claims`, each place claim's state (5.3); `links`, the other record of each pair in force; `tainted`, its session's taint reaches it, from a taint event before it or a model's flag of it or of an earlier turn of its session, and no `taint-cleared` act of the person names it (reading 55); `matched`, for a paste or import, whether its copy group holds a turn the app captured, else null; `erased`; `withdrawn`, the person's latest `withdraw` or `restore` act naming it, by seq, is a `withdraw` (reading 58).

### 5.2 History, ticks and recall state

The fold keeps each record's final grade at each seq where it changed, with that seq's period. Its history ([grades.md](grades.md), reading 2) starts with its grade at its own seq at age 0, and for each period p from its write period on, the last grade folded in p holds from age p + 1 − written, when it differs from the span before. Ticks are `ticks(history, now)`; the state is `recall_state(grade, now − written, ticks)`.

### 5.3 Place and moves

Each graded record with a stored default has one place-set run ([decide.md](decide.md), 3.1): the default is the first `place-claim` by the service; a claim by an agent is a model's, with the agent's session (reading 6); a claim by the person is the person's, an "also" act when it names no place; a retraction of a claim is the person's retraction; the open set is empty in the first slice. A record with no default logged yet has no place, and a claim of it by the person or a model is refused (reading 19). A record **moves** at a seq where its place in force differs from the seq before.

### 5.4 Tests

- **T6.** For every vector log at every seq, each changed view equals the case's, field by field.
- **T7.** H22-H24: the default, a model's claim of its own session, the person's claim and its retraction; another session's claim and a closed place refused, a model's claim of the default same as default; the person's "also" act.

## 6. Standing

When the log holds a supersession or a contradiction, each seq has one standing run ([decide.md](decide.md), 5.1) over every supersession and contradiction: its records are the supersessions, their targets, and each contradiction's note and target, each with its counts as of the seq, its cap (a model's record) and its session; its contradictions, its retractions of a supersession or contradiction, and every taint event. `thin(t)` is the decide builder's (`standing_facts` with the reading `Shipped` holds; section 9). The decision gives each record's `demoted` and `disputed` and each supersession's and contradiction's state; `made()` lists the states in log order.

### 6.1 Tests

- **T8.** For every vector log at every seq, the states that changed equal the case's `made`.
- **T9.** H15-H21: a maker's own count lets a supersession stand only after the person's copy, and its target drops a step; two supersessions drop one step, retracting both restores; a chain demotes B and C and retracting A restores B alone; a tainted maker's does not stand; a contradiction marks a Thin target Disputed and its retraction restores it; an Established target is unchanged; a capped note counted Established is marked (section 9).

## 7. Due events

### 7.1 Now and the read seq

`due_events(now)` lists the events due as of the head, each read at the head: `now` must be the period of the head's `received_at`, as the run stamp's `period` is its read seq's ([profile.md](profile.md), 3.4); any other is `bad-period`. An idle pass reads at its own `idle-run` started event, whose `received_at` is the pass's time (reading 23). The events come in log order of their records, each record's lineage event before its age event, then the link events by pair, then a relink's recount (7.4). Each has the service as actor, its `prev` the latest event of its subject and lane (the log's, or one listed before it), and the deterministic `at` of the head's `received_at` and its prev's `at`.

### 7.2 Grade events

A **lineage** event is due when a record has no grade event, or its counted, capped or final grade differs from its latest grade event's. Its `event` (reading 24): `written` for the first; else `demoted` when the standing set now demotes it and did not at that event, `marked-disputed` when it now marks it, `restored` when a demotion or mark it had has ended; else `promoted` when its capped or final grade rose, and `demoted` when it fell, which only a retired link or a lost turn id gives.

An **age** event is due, at most one per record per call: `rolled-off`, `expired` or `faded` when its recall state is that and no age event of that name follows its latest lineage event, and none else while its state is one of those three; otherwise `fade-tick` when its ticks passed the latest grade event's; and none while the log holds an age event of the record stamped with this period and the decay set's id and hash (reading 25).

Each carries `{event, counts, product, counted, capped, grade, ticks}`, the counts its four and the product [grades.md](grades.md)'s. A lineage event's stamp names the evidence, links, standing and decay sets, the engine, and the standing run's held `demoted` or `disputed` of the record with the rules that gave it; an age event's names the decay set alone and no engine (reading 27).

### 7.3 Link events

A pair is decided when its latest link event is `proposed`, or `confirmed` with a move of one of its records after it; both records must have a place. One links run decides them all ([decide.md](decide.md), 7.1): its records, the latest events of the pairs decided, the records' moves, the proposals, the verified uses between the records from every evidence batch, the person's attaches that name two of them or more as joint uses, each record once (reading 14), and every taint event. A link event is due for each pair the run confirms, `because` the rules that confirmed it by reading 62's names, and for each moved pair it retires, `because` `moved`; a proposal the run leaves proposed or refuses has none (reading 26). Its stamp names the links set, the engine, and the held atom with its rules.

### 7.4 A relink's recount

A link event confirms or retires its pair's link, which counts for its records (4.4), so once it is logged a record of its pair can have a lineage event due. `due_events` lists those too, after the link events and read at the head as the rest: the list so far, folded over a copy of the fold in one write batch of its own at the head's time, lists them as section 7.2 does, in log order of their records, each chained to the list's own events. The batch of its own is the writer's, after the head's. Its items carry the head's time, so by section 1.1's rule alone they would join the head's write batch; the copy opens their batch explicitly at its first item instead, as the writer's own batch at a later `received_at` would be opened (1.1). Folded into the head's batch, a link of a model's record whose write batch is the head's would be an item of it and keep the record capped (4.5), where the writer's batch lifts the cap and the recount holds the record's promotion (H49). A list that holds a link event again would be followed the same way; a link event takes its pair out of those a links run decides, so the list ends. The writer writes the whole list in one write batch, after which none is due, and no event reads inside its own write batch (reading 40).

### 7.5 Tests

- **T10.** For every vector log at every seq, `due_events(now)` at the head's period gives the case's ids, in order, and each event passes the profile check, reads at the head and has the deterministic `at`.
- **T11.** In every vector log, the events written after a batch leave none due at the end: a second call at the same seq, period and rule hashes after they are written lists nothing (foundation 5.5; F3.6 checks it at every seq), a relink's recount included (7.4, reading 40); and every event written reads at a seq before its own write batch.
- **T12.** H25-H32: a link confirmed by a verified quote and confirmed again after a move; a link with no confirming fact retired after a move, its records recounted in the same list; a joint use confirms a proposal; fade ticks at ages 7 and 14 and `faded` at 21; a Thin record rolled off at age 1, once; a Disputed one expired at age 2; a record lifted back into recall by an open; a demotion that takes an Established record out of recall at once.

## 8. The vectors

### 8.1 Each seq

Each case's `input` is `{log}`. Its `expect` is `{steps, final}`: one step per seq, `{seq, records, made, due}`, the views that changed at that seq (all of a record's view, its ticks and state included), the supersession and contradiction states that changed, and the ids of the events due at that seq; and `final`, `{records, made, due}`, every view and state at the last seq, and no due event.

### 8.2 Invariants

At every seq of every log the generator checks that each view's linked, constraint and adaptation counts are its items, its levels are [grades.md](grades.md)'s of its counts, its three grades are `final_grade`'s of its counted grade and standing, its score is its levels', and its history starts at age 0; and that every due event passes the profile check and reads at the head and its period.

### 8.3 Scripted sessions

H1-H61, in the Cases table: one log each, written through the generator's writer, with the expectations each row names asserted at the seqs where it names them.

### 8.4 Random logs

R1-R10: from the seed `pneuma-state-<n>`, 18 to 26 random steps over three sessions and two model sessions: exchanges with random closes, paths, places and uses; pastes and imports, matched or not; notes and supersessions with quoting citations; contradictions; the person's copies, attaches and opens; claims and retractions; taint; proposals; idle passes of one to eight periods; erasures and days passing. None makes a builder refuse.

## 9. Question 5's sixth reading

The fold's standing run takes `thin(t)` from `decide.standing_facts` under the reading `Shipped` holds, reading 6 unless a test names another, so the fold writes no `thin(t)` of its own ([grades.md](grades.md), 4.4). The generator folds every scripted session's log again under the two stricter readings and checks that this table lists exactly the records whose final grade changes:

| Vector case | Record | Reading 6 (chosen) | Lowest level before the cap | The cap wins |
|---|---|---|---|---|
| `H21-capped-marked` | `N2` | `disputed` | `thin` | `thin` |

No random log is folded again; their grades are under reading 6. The crate folds under reading 6 alone: its standing run reads the batch through `pneuma-decide`'s builder, whose `thin_fact` is the switch, so this table is the generator's to check (reading 37).

## 10. Removal

`Shipped(without=item)` is a fold that never counts one item. For each item the generator folds the first scripted session whose final views count it, without it, and checks that the final views change:

| Part | A case its removal changes |
|---|---|
| `linked: prompt` | `H1-spine` |
| `linked: previous-turn` | `H1-spine` |
| `linked: turn-id` | `H1-spine` |
| `linked: citation` | `H2-design-example` |
| `linked: later-citation` | `H2-design-example` |
| `linked: link` | `H25-link-moved` |
| `constraint: display-witness` | `H1-spine` |
| `constraint: witness` | `H5-paste-then-capture` |
| `constraint: quoted-citation` | `H2-design-example` |
| `constraint: quote-constraint` | `H2-design-example` |
| `adaptation: setting` | `H1-spine` |
| `adaptation: next-prompt` | `H1-spine` |
| `adaptation: copy` | `H5-paste-then-capture` |
| `adaptation: open` | `H31-lift-back` |
| `adaptation: attach` | `H27-joint-use` |
| `adaptation: quoted-later-citation` | `H2-design-example` |

## 11. The crate

F3.5b lands `pneuma-state`, a pure crate (foundation 1.2), the contract's second implementation beside `tools/ref/state.py`. Where the two disagree, this contract decides.

### 11.1 The fold

`State::new(shipped)` is an empty fold under `pneuma_decide::Shipped`, the six sets compiled in, and `State::without(shipped, item)` one that never counts the `Counted` item named, section 10's removal seam (reading 36). `apply(&item)` folds the next `LogItem` (F2.2's) or refuses it with a `Refusal`, `{error, seq, detail}`, its `error` one of `StateError::ALL`, section 3.2's table in its order, its `seq` the item's, and its `detail` codes, ids and field names only. The item is checked in section 3.1's order, its record through `seal`, which runs CER's object check and the profile check; then it is folded and the state derived as of the new head, and any refusal takes it out again, so the fold is the one before (reading 3). `as_of(log, at, shipped)` folds a `FactLog`'s items up to seq `at`, one at a time; `head()` and `head_period()` are the last seq and its period.

Each `apply` derives every view from the items alone, as the reference does (section 2): each write batch's evidence run, each record's place run and the standing run, each a batch built as sections 4.3, 5.3 and 6 say, read by the set's builder in `pneuma-decide` (`Shipped::evidence_facts`, `place_facts`, `standing_facts`) and decided there (`admit`, `place_in_force`, `standing`) at the period of the batch's read seq. A batch a builder refuses is `refused-batch`, and a run that fails `run-failed`, at the item's seq for an evidence or place run and at the head for the standing run, as the reference has them. Runs are kept by the canonical text of their batch (reading 35). `State::scratch(shipped)` keeps none, and `runs_kept()` counts the batches whose runs a fold keeps, by set, for T17 (reading 39). So the scratch fold derives each seq; the fold one item at a time is layered, and derives only what the item can change, to the same answers (reading 61). Besides the items, the fold keeps each record's final grade at each change, with its period, and each move (sections 5.2 and 5.3).

### 11.2 Views, states and due events

`record(&id)` is a graded record's `RecordView` as of the head, section 5.1's fields typed: `counts` (`pneuma_grade::Counts`); `items`, each `Counted` item with the seq of the fact that gives it, in section 4.2's order, then by seq; `levels` and `score`; `graded`, `Graded`'s counted, capped and final grades; `standing`, `Standing`'s cap, `demoted` and `disputed`; `history`, a `History`; `ticks` and `state`, a `RecallState`, as of the head's period (reading 34); `place`, a `PlaceView` `{place, also, source}`, and `claims`, each claim's `pneuma_decide::State`; `links`, `tainted`, `matched`, `erased` and `withdrawn`. `records()` lists every view in log order, and `made()` each supersession's and contradiction's `MadeState` `{id, state}` in log order.

`due_events(now)` lists the events due as section 7 says, each a `Record` the service writes, read at the head: the lineage event's stamp names the standing run's conclusion `demoted` or `disputed` of the record with the rules the run held it by; a link event's because maps the rules that decided it by reading 62's names; one links run, through `Shipped::link_facts` and `links`, decides the pairs. `now` other than the head's period, or an empty fold, is `bad-period`.

`Counted::ALL` is section 4.2's Items table in its order, each with its name and factor; `Counted::CARE` the six adaptation items, in the order of `pneuma-decide`'s `COUNTS` after intact, linked and constraint.

### 11.3 Tests

- **T13.** `vectors.rs`: every scripted session and random log folds item by item, each item's id its record's `seal` (T1); at every seq the views that changed and the states that changed, written as the vectors write them, equal the step's (T4, T6, T8), and the ids of the events due equal its `due`, each event sealing, so passing the profile check, and its stamp reading at the head and its period (T10); at the last seq every view and state equals the case's `final`, nothing is due (T11 at the end), and `as_of` the last seq gives the same (T2).
- **T14.** `vectors.rs`: each Q case's last item is refused with its code at its seq, and the views, states and due events after it are those of the log without it, the grades and moves kept for later seqs included (T3); Q6's call and one on an empty fold are `bad-period`; `as_of` stops at its seq.
- **T15.** `contract.rs`: `StateError::ALL` is section 3.2's table; `Counted::ALL` is section 4.2's, each with its factor, and its adaptation items are `COUNTS`'; and each row of section 10's table, its case folded through `State::without`, changes that case's final views while the whole fold keeps them, and no view counts the item left out.
- **T16.** Unit tests, for what no vector log reaches: section 3.1's table field by field against `log.rs`'s, whose rows name the contract's kinds and members; a time whose nanoseconds pass a second read as the instant it adds up to; an item taken out again leaves the write batches as they were; a copy group past 128 cut as reading 32 says, and refused past it with its own turns; every lineage event name against the reference's `_lineage_name` over each pair of grades and flags; and the pairs one links run decides, moved after their event or proposed, with the quotes and verified uses its batch lists.

## 12. Replay and properties

F3.6 adds the replay of the events the fold writes, the check of a log's written events, the order seam, and the fold's properties over every vector log and over generated cuts, orders and changed items (T26). Design 5: "A verifier recomputes every grade, decay and demotion as of any seq, re-running the rule set each event names (section 9); a mismatch is a finding naming the factor or rule"; design 9: "A re-run writes nothing new." The crate stays pure: a replay is a fold of the log it is given.

### 12.1 Replay

`replay(log, event, shipped)` replays one logged event against a `FactLog`. The fold writes grade events, and link events whose stamps name a rule set (reading 41); any other record replays to none. It folds the log as of the seq the event's stamp reads at, lists the events due there in that seq's period (question 5's fifth reading, taken on 2026-12-07: the verifier uses the period of the seq it checks), and takes the one of the event's kind and subject at the event's place among the log's earlier events of that kind and subject read at that seq (reading 42). The result, `Replayed` `{seq, read, event, finding}`, holds the event's seq, its stamp's read seq (0 with no stamp), the fold's event in its place or none, and the finding, none when the two are equal. An event that does not seal to its id is refused `bad-record`; a refusal of the fold up to the read seq is the fold's.

### 12.2 Written events

`verify_written(log, at, shipped)` replays every event the fold writes, up to seq `at`, in log order, and gives the findings. It folds the log once; where an event differs from its replay it folds the replay in its place, and every later `prev` that names the event names the replay, so one wrong event is one finding (reading 44). A finding, `WrittenFinding` `{finding, seq, subject, field, rules}`, holds its code, the event's seq, its subject's key, and the first field that differs (reading 46), or `nothing-due` when the fold lists none in its place, or the field that keeps the event from being replayed, `data` or `data.read` (reading 43); and the rules the conclusions of both events name for a demotion or a link, or the sets for an unshipped set. Ids, seqs, codes and field names only.

The first four codes are foundation 3.3's (`pneuma-verify`), and the fifth the crate's own; `Mismatch::ALL` lists them in this table's order (reading 45):

| Code | A written event that | Plant (T21) |
|---|---|---|
| `grade-mismatch` | is a lineage event that differs from its replay, or has none due in its place | H1 seq 12: `written` with grade Established |
| `decay-mismatch` | is an age event that differs from its replay, or has none due in its place | H28 seq 22: a fade tick with ticks 2 |
| `demotion-mismatch` | is a lineage event whose standing conclusions differ from its replay's | H15 seq 44: `demoted` with no conclusion |
| `rule-replay-mismatch` | is a link event that differs from its replay, or has none due in its place | H25 seq 16: `confirmed` because `joint-use` |
| `rule-set-unshipped` | names a set by an id and hash, as one pair, that no shipped set has (reading 45) | H1 seq 18: the standing set's hash |

`verify_written_without(log, at, shipped, check)` is the removal seam: with one check left out, the event is compared as if the check did not exist (reading 47).

### 12.3 The order seam

`State::arranged(shipped, order)` is a fold that hands the shipped sets every batch it builds (the evidence, place and standing batches, and the links batch of `due_events`), each arranged at its own set's call site, with every list and every object's members, at every depth, in another `Order`: `Reversed`, or `Seeded(seed)`, a Fisher-Yates shuffle by the splitmix64 stream of the seed, integers only. Each item keeps its members, its seq among them, so the batch holds the same items at the same seqs: foundation 2.5's "items of a batch at fixed seqs". Runs are still kept by the batch's text in log order (reading 35). The fold it gives is the one `State::new` gives (reading 48). A third order, `Order::Every`, hands each set its batch as built, then runs the set again on the batch in every other combination of its lists' orders, at every depth, while there are at most as many as 8 items have (`EVERY_UP_TO`, 8! or 40,320); past that, with each list alone in every order up to 8 items and in 2,000 seeded orders beyond (`SEEDED_BEYOND`), then in 2,000 seeded combinations of all its lists. In each run, every object's members, at every depth, are in an order seeded by the run's number. Where the batch as built is decided, a run that decides any of them otherwise, or refuses one, is `run-failed`, naming the paths of the lists it moved; where the batch as built is refused, `refused-batch` or `run-failed`, every other order must be refused with the same code, and the refusal is the batch's as built, since its detail may name a place in the batch, such as a list's index, that moves with the order; one decided or refused with another code is `run-failed`. So the fold under it is the fold in log order, or its refusal, or `run-failed`.

`State` is `PartialEq`: two folds are equal when they hold the same items under the same sets and seams, and keep the same grades and moves of earlier seqs, views and states (reading 39).

### 12.4 Tests

- **T17.** `props.rs`: for every vector log at every seq, the fold one item at a time, which keeps its runs, listed its due events and refused the item again at each seq, equals the scratch fold (`State::scratch`), which derives each seq from the log alone and keeps no run, and both list the same due events byte for byte; the scratch fold keeps no run of any set, and the fold one item at a time keeps runs of each, place, evidence and standing (`runs_kept`); each item builds at most one evidence batch and one place batch in the fold one item at a time, and over a log of more than 20 items the scratch fold builds more (`runs_built`, reading 52); at the seq halfway and the last it equals `as_of` too (reading 39); so does each scripted session without its grade events, each item at the next seq, where 131 write batches with a graded record follow another with no batch of grade events between them, as the vectors' writer never logs them; each Q case's fold, after its last item is refused, equals the fold of its log without that item; H2's write batch at seqs 20 to 25, with a model's place claim that names no place refused at seq 24 and the check logged there then folded, equals the scratch fold at each seq after, so nothing kept from a refused item is read again; folds at two seqs, or under two seams, differ. `fold.rs`'s unit test: a refused item's seq takes each kept batch that ends at or after it and each kept place that read it or a later item.
- **T18.** `props.rs`: for every vector log at every seq with events due (1,537 seqs), `due_events` twice gives the same bytes, every event read at the head and its period; written as one write batch a second later, in the same period, each is refused when written again (`bad-record`: the log holds its id), and a second `due_events` lists nothing; the lists that hold a relink's recount, a lineage event after the link events of a record they name, are exactly H26 seq 20's, H27 seq 13's, H46 seq 14's and H49 seq 29's and 30's; H49's log as far as the proposal, with N's `written`, due before it, logged in N's own write batch ahead of the proposal, as the writer never logs it, lists at the proposal the link, U1's promotion and N's, and once they are written nothing is due, so the list is folded after N's write batch even when N's own events are in it; `due_events` in the period before or after the head's is `bad-period` (reading 40). `vectors.rs`: no event of any vector log reads inside its own write batch (T11). `generated.rs`: after a generated write batch that attaches two records of a generated cut of any vector log and proposes their pair, the events due, written in one write batch, leave none due (T26). `written.rs`: an age event the log holds in the period holds back another of its record's only under the decay set's id and hash together: H47's `expired` at seq 48, its stamp naming the decay set by another id or with another set's hash, leaves the one at seq 63 due (reading 25).
- **T19.** `props.rs`: every vector log, folded under `Order::Reversed`, under six seeded orders and under `Order::Every`, gives at every seq the views, states and due events of the fold in log order, byte for byte. Under `Order::Every` each run the fold asks for, of each of the four sets, is run again in every combination of its batch's lists' orders, at every depth, up to 8! of them (past that, each list alone in every order up to 8 items and 2,000 seeded beyond, then 2,000 seeded combinations), every object's members in a seeded order in each, and must decide alike, or the fold refuses `run-failed` (reading 48). Each Q case's last item, or its call, is refused under `Order::Every` with the refusal of the fold in log order, detail and all, and under the reversed order and two seeded ones with its code at its seq.
- **T20.** `written.rs`: `verify_written` finds nothing in any vector log, as of its last seq and as of the seq halfway; each of the scripted sessions' 317 grade events and 7 link events the fold wrote replays to itself, and their 7 other link events (proposals, and the confirmations H26 and H42 log with no set) and every other record replay to none.
- **T21.** `written.rs`: each plant of section 12.2's table is exactly one finding, with its code, seq, subject, field and rules, none as of the seq before it, and `replay` gives the same finding; a plant whose later events the writer chained to it is one finding; a link stamped with another version's id is `rule-set-unshipped`, and one stamped with another shipped set's pair `rule-replay-mismatch`, each one finding with the later link chained to it; a renamed id with the shipped hash, and a shipped id with another shipped set's hash, are each `rule-set-unshipped`; nine more plants each name their field (a count, an event's name, `prev`, `at`, `data.period`, `data.read` at 0 and at its own seq, `data.engine`, an age event's name); an event appended where none is due is `nothing-due`, with its kind's code, for a lineage, an age and a link event; three plants in one log are three findings; a stamp read at another seq where the fold lists the same event is no finding; a plant whose replay the log holds again later is not refused: a changed period is one finding and the event logged again another, `nothing-due`, and a changed grade adds the promotion read from it; nor is a log whose promotion, chained to a changed period, is logged again as the writer wrote it: one finding, and the promotion logged again `nothing-due`.
- **T22.** `written.rs`: for each plant of the table, `verify_written_without` with any other check left out gives its finding, and with its own check left out loses it: a demotion is then a grade's difference, an unshipped set a grade's difference at `data.rules`, and the other three find nothing.
- **T23.** `written.rs`: `replay` refuses an event that is not its id; an event read past the log given is a `data.read` finding; `verify_written` refuses as the fold refuses, for each Q case whose log a `MemFactLog` takes.
- **T24.** `due_bytes.rs`, a test binary with no harness. Run with `--encode`, it folds every vector log and writes each event due at each seq, as `seal` encodes it, one line each. As a test it runs itself twice, in processes under other time zones, locales and working folders, one folding the logs in reverse order, and checks that both write what it encodes itself, byte for byte: 1,813 events, each with the id the vectors carry at its seq (reading 49).
- **T25.** `contract.rs`: section 12.2's table lists `Mismatch::ALL`'s codes in order. Unit tests: `order.rs`, the splitmix64 stream of seed 0, every order of four items among 200 seeds, one seed's order of ten, every list and object arranged at every depth, the lists of two items or more the every-order seam tries, every combination of their orders it tries and how many past 8!, the members of the batch's objects moving with them, an object's in a list too, and the next order wrapping to the first after the last; `fold.rs`, only `Order::Every` runs a batch again in other orders, and gives the batch's refusal as built where every other order is refused with its code, detail aside, and `run-failed` where one is refused with another code or decided; `replay.rs`, the field a difference names, a read seq before its event, and the codes.
- **T26.** `generated.rs`, proptest properties over generated inputs (reading 51): at a generated seq of any vector log, the fold equals the scratch fold, and a generated seeded order gives the same views, states and due events; cut there, or at the end of that seq's write batch, or at the end of the next write batch from it that holds a model's record, so before any event of that record is logged, a write batch after the cut, at the head's time, so joining the head's write batch, or a second later, holds, if generated so, the events due at the cut, then the person's attach of the cut's latest graded record with another generated one and plain code's proposal of their pair, which the links set confirms as a joint use once both have a place, and the events due then, a relink's recount among them, written in one write batch a generated number of seconds later in the same period, leave none due: where T18 reads the five lists of the vectors that hold a recount, about half of these cases make one, after write batches of every kind, a model's record's own among them; over runs of 48 cases, each with proptest's file of failed cases removed first, taking the recount out failed it in 100 runs of 100, the list folded in the head's write batch (`false` for the flag that opens its own) in 97, only its first event in it (`opens && i != 0`) in 58, and the fold as it is in none of 300, so a run reaches what the vectors' five lists and H49's own-batch test check, but not every time; the next item with a generated change (its seq or time moved, its id another item's, its subject another record's or a made-up key, its `prev` dropped, the record sealed again) is taken or refused, with the same code, as the scratch fold takes or refuses it, and a refusal leaves the fold as it was, which then takes the item the log holds at that seq as the scratch fold does.

## Cases

Every named case, one row each. A vector case covers an id when its name is the id or begins with the id and `-`. Every scripted session starts with the project setting, capture on; a turn is captured by hook with all five labels, its display witness and its stored default `b1`, unless a row says otherwise; `s1` to `s4` are sessions and `m1`, `m2` model sessions; a maker is a model's record with three verified quoting citations, Established by its own count once the person copies it.

| Case | Log | Asserted |
|---|---|---|
| H1 | Foundation 6.1's spine: A, B with "also" `b6`, C in one session, each closing the one before | A Thin 24 then 60; B Established 120; C Thin 48; events `written`, `written`, then `promoted` and `written` |
| H2 | Design 5's example: an uncited turn U, then its next prompt, then three quoting turns of three sessions | U Thin 48, Established 120, Durable 336 with six links, four constraint and five adaptation items; a quoting turn's citation and quoted citation |
| H3 | A session's first turn, its next prompt, three quoting turns | Thin 60, then Established 192 |
| H4 | The next prompt in the turn's own batch | written Established 120 at once |
| H5 | A paste, later a hook capture of it with the witness | the paste Collapsed and unmatched, then matched with one constraint item; the capture's witness and copy |
| H6 | A capture, a paste matched in its batch, a second paste a day later | the second's witness to the reply refused as a repeat path; the reply's copy adaptation on two days |
| H7 | Two hook Stops of one reply, then a turn reusing its turn id with another prompt | the sibling's witness refused as same path; both keep the turn id; the third takes it from all |
| H8 | Capture cards before and after the chat's setting | Collapsed, then Thin once the session resolves; a second card's previous turn; its witness arriving later |
| H9 | An automated next prompt | no adaptation from it |
| H10 | A reply of a session tainted by a web fetch quotes U | neither gains anything: the reply's own citation is refused with U's items |
| H11 | A `received` taint, and an untainted session's quote | only the untainted quote counts for U |
| H12 | A quote, a verified id and an unverified id of U | link and constraint from the quote; a link from the verified id; nothing from the unverified one |
| H13 | Two replies of one session quote U | U's later citation counted once |
| H14 | A note with three quoting citations, later the person's copy | counted Established, capped Thin; the copy lifts the cap: `promoted` |
| H15 | A supersession of an Established turn, later the person's copy | `not-established`, then `stands`; the target Disputed; `demoted` and `promoted` |
| H16 | Two supersessions of one target, retracted one by one | one step; still one; `restored` |
| H17 | B supersedes C, A supersedes B; A retracted | B and C a step lower; B `restored`, C not |
| H18 | A supersession by a tainted model session, whose own quotes are refused, quoted by three other sessions and copied by the person; the quoting sessions carry no `received` taint, which capture would write (design 7), so the log is one capture would not write, built to reach the taint refusal at the state level | refused; no demotion |
| H19 | A contradiction of a Thin turn, the maker copied, then retracted | `marked-disputed`, then `restored` |
| H20 | A contradiction of an Established turn | stands; no change |
| H21 | A contradiction of a note counted Established and capped | Disputed under reading 6 (section 9) |
| H22 | The default, a model's claim of its session, the person's claim, its retraction | `b1`, `b2` by the model, `b3` by the person, `b2` again |
| H23 | Another session's claim, a model's claim of the default, the person's claim of `b7` | refused, same as default, refused; the default holds |
| H24 | The default's "also" `b6`, then the person's "also" act `b2` | "also" `b2` |
| H25 | A verified quote, a proposal, then a move | confirmed `verified-quote`; confirmed again after the move |
| H26 | A link an earlier pass confirmed with no fact the log keeps, then a move | retired; A falls to Thin: `demoted` |
| H27 | The person attaches A with B, then a proposal | attach adaptation to both; confirmed `joint-use` |
| H28 | An Established turn, idle passes seven periods apart | `fade-tick` at 7 and 14, `faded` at 21, nothing at 28 |
| H29 | A Thin turn, idle passes one period apart | `rolled-off` once |
| H30 | A Disputed turn, idle passes one period apart | in at age 1, `expired` at 2 |
| H31 | A Thin turn rolled off, then opened a day later | Established, back in recall: `promoted` |
| H32 | An Established turn at age 2, then a supersession that stands | `demoted` and `expired` in one call |
| H33 | An erasure | erased; grade unchanged; no event |
| H34 | A transcript capture, an import matched to it, an unmatched import | witness both ways and copy adaptation; the unmatched import Collapsed |
| H35 | A quote of an unmatched paste | the reply's citation and quoted citation; the paste's later citation and adaptation, no constraint |
| H36 | A turn quoted, erased, then quoted and copied | the first quote's items stay; the later quote and copy count nothing |
| H37 | A paste P and a capture Y, later a turn D whose witnesses join it to both | Y's batch decides the group it had as of its last seq: no copy; D's witness; Y's copy adaptation from P; P matched |
| H38 | A turn closed by two next prompts, with two display witnesses | one `next-prompt` and one `display-witness` |
| H39 | A capture and a paste of it in one batch | one copy group of the batch's two turns: the capture's witness and copy, the paste's witness |
| H40 | A capture erased, then a paste of it | the paste's group without the erased capture decides no copy; the paste still matched |
| H41 | An erasure first in a batch whose reply quotes the erased U; another last in a batch quoting V | the first reply's citation counts, U gains nothing; V's later citation, read at its erasure's seq, counts |
| H42 | A confirmed link, then an erasure of one of its turns | the link counts for both, the erased turn included |
| H43 | A card, its chat's setting with capture off, then on | the card's session resolves only at the setting with capture on |
| H44 | A turn whose `prompt` names a turn and `previous` a prompt, with every label but `turn-id` | no `prompt`, `previous-turn` or `turn-id`; intact 5 |
| H45 | Another project's settings with capture off, before and after a turn | the turn's own project's setting counts |
| H46 | The person attaches A with A itself, then a proposal of A and B, then attaches A with B | attach adaptation to A; the first attach is no joint use, so the proposal stays proposed and nothing is due; then confirmed `joint-use` |
| H47 | H32's demotion out of recall, the supersession retracted and another standing within the period, then an idle pass a period on | `demoted` and `expired`; `restored`; `demoted` alone, the period's age event logged already; `expired` in the next period |
| H48 | A contradiction marks a Thin turn Disputed; then one quoting turn alone makes it Established | `marked-disputed`; with only its counts changed in the standing batch, `restored` |
| H49 | A note with three quoting citations, and in its own write batch the person's attach of it with U1 and a proposal of the pair | counted Established, capped Thin; the pair confirmed `joint-use`, logged after the batch, lifts the cap: `written`, `confirmed`, U1's `promoted` and N's `promoted` in one list; with N's `written` logged in its write batch before the proposal, as the writer never logs it, the list due at the proposal still holds N's `promoted`, and once it is written nothing is due |
| H50 | Two cards in chat `c1`, the second naming the first as its previous turn; the second erased; then `c1`'s chat setting | nothing due at the erasure; the erased card gains no `previous-turn`, `turn-id` or `setting`, counting from the setting's seq after its erasure, so it stays Collapsed (5, 0, 1, 0) and nothing is due for it; the first card gains `turn-id` and `setting` and is `promoted` |
| H51 | Turns T and U; the person copies T, T is erased, and the person copies T again the same UTC day | T keeps adaptation `copy`, at the first copy's seq, before the erasure (design 5's first seq of each day; reading 30) |
| H52 | H25's confirmed pair, then the person's "also" `b2` on U, its place `b1` unchanged | U's link stays and nothing is due: an "also" change is no move (reading 20) |
| H53 | Turns T and U; T erased; a day later the person copies T, and T is erased again | the copy never counts: erasure counts from T's first erasure; nothing is due |
| H54 | Turns A, B and C of one session; a model flags B; then D of that session and E of another | B, C and D are tainted, A and E are not: a flag taints from the flagged turn on (reading 55) |
| H55 | U of one session; A of another, a web fetch, then B quoting U and C; the person clears B; then D | B is untainted and C and D stay tainted; B's quote, refused at its batch while B was tainted, stays refused (reading 55) |
| H56 | U of s0; X of s1 quotes U; F of s2, a fork whose record names s1, quotes U again | U counts one later citation: the use counted in the parent counts once; F still cites U (reading 57) |
| H57 | H56's log, s2's record `not-given` | U counts two later citations: the fork counts alone, and its record says its parent was not given (reading 57) |
| H58 | H56's log, s2 resumed from s1; then G of s3, continued from s2, cites U by id | U counts one later citation across the three sessions' family; G cites U (reading 57) |
| H59 | H56's log, s2's parent `never-captured` as capture writes it; then G of s3, whose record names s9, a session of no record | U counts three later citations: a parent never captured is not given (reading 57) |
| H60 | U of s0; s3's record names s2 and s2's names s3; X of s2, F of s3 and G of s4, whose record names s2, each quote U | U counts three later citations: a looping chain is not given, and s4, whose chain loops, counts alone (reading 57) |
| H61 | U of s0, A of s1 quoting U; the person withdraws U, restores it and withdraws it again | U is withdrawn, then not, then withdrawn; A never is; neither view changes in any other field, and nothing is due at any of the three acts (reading 58) |
| R1 | Seeded random log 1 (8.4) | the invariants of 8.2 at every seq |
| R2 | Seeded random log 2 | likewise |
| R3 | Seeded random log 3 | likewise |
| R4 | Seeded random log 4 | likewise |
| R5 | Seeded random log 5 | likewise |
| R6 | Seeded random log 6 | likewise |
| R7 | Seeded random log 7 | likewise |
| R8 | Seeded random log 8 | likewise |
| R9 | Seeded random log 9 | likewise |
| R10 | Seeded random log 10 | likewise |
| Q1 | The head's seq again; a `received_at` before the item before's | `seq-order` |
| Q2 | An id not the record's; a record the profile check refuses; a `received_at` before 1970, refused before it is compared with the item before's; a record logged twice | `bad-record` |
| Q3 | A claim of an unlogged record; a next prompt naming a turn; the person's claim of a record whose stored default is not logged | `unknown-record` |
| Q4 | A use in a batch after its reply's; a witness of two earlier turns | `outside-batch` |
| Q5 | A second contradiction of one pair; a model's claim with no place; the person's claim whose "also" repeats its place; a stored default logged after its record whose "also" repeats its place, refused at its own seq | `refused-batch` |
| Q6 | `due_events` one period past the head's | `bad-period` |

## Claims

| Claim | Recomputed | Verdict |
|---|---|---|
| Foundation 6.1: A Thin 60 (6, 2, 1 + 2), B Established 120 (6, 3, 1 + 2), C Thin 48 (6, 3, 1 + 1) | H1 | Confirmed |
| Design 5's example: Thin 48, Established 120 after the next prompt, Durable with full score after three quoting turns | H2: 48, 120, 336 | Confirmed |
| Design 5: a session's first turn is Thin (60) after the next prompt and Established (192) after the three quoting turns | H3 | Confirmed |
| Design 5: "When the next prompt closes the turn, both share one batch, so the record is written established" | H4: `written`, Established | Confirmed |
| Design 6: a card reaches Thin once its witness arrives and its session resolves | H8 | Confirmed |
| Design 5: a Thin record rolls off at age 1, a Disputed one expires at age 2, an Established one gains a tick at each multiple of 7 and leaves recall after three | H28-H30 | Confirmed |
| Foundation 5.5: 25 or more scripted sessions | 55 | Confirmed |

## Conformance

- **Files and envelope.** Each file follows the envelope in [README.md](README.md). `sessions.json` and `random.json`: `input` `{log}`, `expect` `{steps, final}` (8.1). `refused.json`: `input` `{log}`, whose last item the fold refuses, or `{log, now}` for `Q6`, and `error` the refusal's code.
- **Error codes.** `state.ERRORS`, in section 3.2's order: `seq-order`, `bad-record`, `unknown-record`, `outside-batch`, `refused-batch`, `run-failed`, `bad-period`. The crate's `StateError::ALL` lists the same.
- **Decimal members.** `ticks`, `written`, `score`, `levels`, `age` and `read`, beside the envelope's.
- **Byte for byte.** Every log item's record seals to its id; every due event's id is its `seal`, so the crate compares ids, and an equal id is an equal object. Views and states are compared as parsed values.
- **Carried as text or hex.** Nothing: every record is printable ASCII.

## Ablation

Section 10's table: each item, with the scripted session its removal changes. The sets' own parts are [decide.md](decide.md)'s.

## Mutants

### Hand list

F3.5a's reference is Python, and its checks that each counting rule and the reading's switch change some case are the generator's removal (section 10) and stricter readings (section 9). F3.5b adds ten entries to `tools/hand_mutants.toml`, each a table, a reading or a stamp of the crate that cargo-mutants does not change, and each fails `vectors::every_scripted_session_folds_to_its_steps`:

| File | Change | Case that fails first |
|---|---|---|
| `src/fold.rs` | every turn has the provenance item, labels or none | H5-paste-then-capture |
| `src/fold.rs` | the provenance item needs four of the five labels | H44-misnamed-links |
| `src/log.rs` | an `id-match` is read as a quote | H12-quote-and-id |
| `src/fold.rs` | the cap ends at its write batch's first seq | H14-note-cap |
| `src/log.rs` | a card's session resolves on a project setting | H8-card |
| `src/fold.rs` | a next prompt counts whatever its origin | H9-automated-next-prompt |
| `src/due.rs` | a joint use is written as a shared kind | H27-joint-use |
| `src/due.rs` | a lineage event's stamp names no engine | H1-spine |
| `src/due.rs` | an age event's stamp names the engine | H28-fade |
| `src/due.rs` | a link event's conclusion names no rule | H25-link-moved |

The four-label entry survived the first run, when every turn of the vectors carried all five labels or none; H44's turn, with every label but `turn-id`, now tells it apart.

F3.6 adds one entry. The order seam changes no answer by design, so no test of the fold's answers can tell it from a seam that does nothing; an entry that drops each list's first item shows that the reordered batches reach the sets, and fails `props::t19_every_batch_reversed_gives_the_same_fold`:

| File | Change | Case that fails first |
|---|---|---|
| `src/order.rs` | the order seam drops each list's first item | H1-spine |

The fixes after F3's review add three entries for the replay's checks of a stamp's sets, each failing a T21 test of `written.rs`:

| File | Change | Test that fails |
|---|---|---|
| `src/replay.rs` | a rule set is known by its hash alone | `t21_a_set_is_known_by_its_id_and_hash_together` |
| `src/replay.rs` | a rule set's id and hash are known apart | `t21_a_set_is_known_by_its_id_and_hash_together` |
| `src/replay.rs` | a link is replayed only when its stamp names the links set | `t21_a_link_stamped_with_another_set_is_found` |

And seven for the runs the fold keeps and the batches the order seam hands each set. The first two change the memo's key, so the fold one item at a time reads a stale run, which the scratch fold of T17 never keeps; the next four hand one set, under the order seam only, no batch at its own call site, so each shows its kind of batch reaches its set through the seam; and the last makes the every-order seam find a difference wherever it tries another order:

| File | Change | Test that fails |
|---|---|---|
| `src/fold.rs` | every run is kept under one key | `props::t17_incremental_equals_scratch_at_every_seq_of_every_session` |
| `src/fold.rs` | a run is kept by its batch without the records' counts | `props::t17_incremental_equals_scratch_at_every_seq_of_every_session` |
| `src/fold.rs` | the order seam hands the evidence set no batch | `props::t19_every_batch_reversed_gives_the_same_fold` |
| `src/fold.rs` | the order seam hands the place set no batch | `props::t19_every_batch_reversed_gives_the_same_fold` |
| `src/fold.rs` | the order seam hands the standing set no batch | `props::t19_every_batch_reversed_gives_the_same_fold` |
| `src/due.rs` | the order seam hands the links set no batch | `props::t19_every_batch_reversed_gives_the_same_fold` |
| `src/fold.rs` | the every-order seam takes no batch in another order | `props::t19_every_batch_in_every_order_of_its_lists_gives_the_same_fold` |

The fixes after F3's recheck add ten. The first four make one set's run, at its own call site, depend on the order of its batch's lists, which only the every-order seam's runs of that set find, so each fails if the seam is taken out of that call site. The next six were for what the fold one item at a time kept whole (reading 52); E09-T06's layered fold keeps none of it, so they went with it, and the entries for the layered fold follow below:

| File | Change | Test that fails |
|---|---|---|
| `src/fold.rs` | the evidence set's run depends on its lists' order | `props::t19_every_batch_in_every_order_of_its_lists_gives_the_same_fold` |
| `src/fold.rs` | the place set's run depends on its lists' order | `props::t19_every_batch_in_every_order_of_its_lists_gives_the_same_fold` |
| `src/fold.rs` | the standing set's run depends on its lists' order | `props::t19_every_batch_in_every_order_of_its_lists_gives_the_same_fold` |
| `src/due.rs` | the links set's run depends on its lists' order | `props::t19_every_batch_in_every_order_of_its_lists_gives_the_same_fold` |

The fixes after F3's second recheck add one, for the write batch `due_events` folds a list in: folded into the head's, a link of H49's note, written in that batch, keeps the note capped, and its promotion, missing from the list, is due once the list is written. cargo-mutants changes the condition's operators, not the condition to `false`:

| File | Change | Test that fails |
|---|---|---|
| `src/due.rs` | `due_events` folds its list in the head's write batch | `props::t18_events_due_at_a_seq_once_written_are_not_due_again` |

F3's milestone review (2026-12-08) adds six, each changing a seq the fold counts from, or what is a move, that no vector told apart. The views now carry each item's seq (5.1), at which the first, third and fourth fail H8's card and H46's attach; H50, H52 and H53 fail the others, and H51 fails the fourth too. Each fails `vectors::every_scripted_session_folds_to_its_steps`:

| File | Change | Case that fails first |
|---|---|---|
| `src/fold.rs` | a card's setting counts from the card's seq | H8-card |
| `src/fold.rs` | a card's previous turn counts from the card's seq | H50-card-erased-before-chat |
| `src/fold.rs` | a card's turn id counts from the card's seq | H8-card |
| `src/fold.rs` | an act counts from the last seq of its day | H46-self-attach |
| `src/fold.rs` | an "also" change is a move | H52-also-of-a-linked-record |
| `src/fold.rs` | a record's erasure counts from its last erasure | H53-erased-twice |

And two for the bounds of reading 53, which cargo-mutants does not change:

| File | Change | Test that fails |
|---|---|---|
| `src/log.rs` | the fold takes a time a second before 1970 | `vectors::each_refused_item_or_call_is_refused_and_changes_nothing` (Q2-before-1970) |
| `src/log.rs` | the fold takes a time a nanosecond past 9999 | `log::tests::a_time_before_1970_or_past_9999_is_refused` |

E09-T06 adds nine for the layered fold (reading 61), each leaving out one thing an item must derive again or one record it must ask again. The first leaves a refused item's changes in place, which T27 shows on H29, where the refused item opens the period in which the Thin turn rolls off; the last leaves a record among those `due_events` asks once its events are written, which changes no answer, only the records asked, and so fails only T27's count of them; the others each fail T17's comparison at every seq of every scripted session. A tenth was tried and dropped: an item that leaves out the records its write batch's evidence decision named before it, rather than after, changes no answer, since as items join a write batch the decision's uses and copies change outcome but are never taken away; the fold derives them again all the same.

| File | Change | Test that fails |
|---|---|---|
| `src/state.rs` | a refused item leaves what the layered fold changed as it went | `layered::t27_a_refused_item_that_opens_a_period_leaves_the_schedule_as_it_was` |
| `src/layers.rs` | a place claim leaves its record's place as it was | `props::t17_incremental_equals_scratch_at_every_seq_of_every_session` |
| `src/layers.rs` | a record's period of change comes a period late | `props::t17_incremental_equals_scratch_at_every_seq_of_every_session` |
| `src/layers.rs` | an Established record is scheduled for its first fade tick only | `props::t17_incremental_equals_scratch_at_every_seq_of_every_session` |
| `src/layers.rs` | the standing run does not run again when a listed record's counts change | `props::t17_incremental_equals_scratch_at_every_seq_of_every_session` |
| `src/layers.rs` | a taint flag leaves its own turn as it was | `props::t17_incremental_equals_scratch_at_every_seq_of_every_session` |
| `src/layers.rs` | an age event held back is not asked again in the next period | `props::t17_incremental_equals_scratch_at_every_seq_of_every_session` |
| `src/layers.rs` | a pair whose record moved is not decided again | `props::t17_incremental_equals_scratch_at_every_seq_of_every_session` |
| `src/layers.rs` | a record stays due once its events are written | `layered::t27_an_item_s_work_does_not_grow_with_the_log` |

### cargo-mutants

F3.5b ran `cargo mutants -p pneuma-state` with `.cargo/mutants.toml` over the whole crate, as the mutants workflow runs every crate each night. The first run tested 394 mutants: 283 caught, 49 unviable, 61 missed and one timed out. The timeout was the copy groups' root search, which a mutant made endless; the groups are now joined by relabelling, with no loop to make endless. The missed ones the vectors never reached are killed now: by the scripted sessions H37-H45, each logging a shape no earlier session did (a later witness, a turn closed and witnessed twice, a capture and its paste in one batch, a paste of an erased capture, erasures first and last in a batch, a link before an erasure, a chat setting with capture off, a turn's `prompt` and `previous` of the wrong kinds with four labels, another project's settings); by T16's unit tests (section 3.1's table, instants, an item taken out again, the copy group's cut, the lineage names against the reference's table, the pairs a links run decides); and by `vectors.rs`'s checks of a refusal's text, a view by its id and the fold's debug text. Four are equivalent and excluded, each with its reason: three compare the seqs of two distinct items, which are never equal (a taint and the record it taints, a setting and the record after it, a turn and the record its `prompt` or `previous` names, never the turn, whose id is its own hash); and, with the standing flags as they were, a lineage event's capped and final grades rise together, which the second run, 393 mutants with one missed, found. The third run, over the crate as it lands, is the table's row; its unviable mutants do not compile.

| Crate | Mutants | Excluded | Caught | Unviable | Missed | Timed out |
|---|---|---|---|---|---|---|
| `pneuma-state` | 394 | 4 | 338 | 52 | 0 | 0 |

F3.6 asks for zero unexplained mutants, over the code it adds. It ran `cargo mutants -p pneuma-state --in-diff` over its diff of `src/`, as the mutants workflow runs a pull request's changed lines: `src/replay.rs` and `src/order.rs`, and the order seam's and `PartialEq`'s lines in `src/fold.rs`, `src/due.rs` and `src/state.rs`. The first run, before the last two changes to `verify_written`'s fold, tested 125 mutants: 104 caught, 19 unviable and two missed, both in its fold of an event whose replay the log holds later. One widened a check that the replay is logged after the event to one at or after it, and only the event itself is at its seq, which the check beside it ruled out. The other reached a path no test did, an event chained to a replay that is itself the record logged later, and the code there refused a log the fold takes. The fold now asks whether the record it would fold is among the ids logged after the event, and folds such an event as written, by its own id (reading 44), which T21 plants on H1's promotion; neither line is left. A second and a third run over `written`, after each change, tested its four mutants: three caught and one unviable. A fourth run, over the whole of F3.6's diff as it lands (`cargo mutants --workspace --in-diff`, as the workflow runs a pull request's changes), tested its 119 mutants at once, the table's row: 100 caught, 19 unviable, none missed or timed out. None is excluded; the unviable ones do not compile.

| Run | Mutants | Excluded | Caught | Unviable | Missed | Timed out |
|---|---|---|---|---|---|---|
| F3.6's diff | 119 | 0 | 100 | 19 | 0 | 0 |

The fixes after F3's review ran `cargo mutants --workspace --in-diff` over their diff from `cce1f56`, the last commit reviewed, as the workflow runs a pull request's changes. The first run tested 103 mutants: 71 caught, 21 unviable, 9 missed and two timed out. Seven of the missed ones are killed now. A logged age event stamped with the decay set's id and another hash, or another id with its hash, holds back none (T18 plants both on H47). `every_order` runs a batch again only under `Order::Every` (a unit test in `fold.rs`). The fold one item at a time keeps each set's runs and the scratch fold none (T17, through `runs_kept`), which each of the three call sites that keep runs, turned the other way, breaks, as does a scratch fold that keeps them. The every-order seam tries only lists of two items or more (a unit test in `order.rs`). The two timeouts were the seam's loop over every order, which a step that never reached the last order made endless; the loop now counts the n! - 1 orders after the batch's own, so no step can make it endless, and a wrong step tries one order again and again, which the unit test finds. Two are equivalent and excluded with their reason: next_order's two comparisons of indexes of one order, which are never equal. The second run, over the diff as it lands, tested its 104 mutants left after the two excluded, the table's row: 83 caught, 21 unviable, none missed or timed out; the unviable ones do not compile.

| Run | Mutants | Excluded | Caught | Unviable | Missed | Timed out |
|---|---|---|---|---|---|---|
| The review fixes' diff | 106 | 2 | 83 | 21 | 0 | 0 |

The fixes after F3's recheck ran the same over their diff from `0e0f2bc`, the last commit the recheck read. The first run tested 100 mutants: 80 caught, 16 unviable and four missed; one more, the next order always found, made the unit test's loop over the orders endless and was caught only when the run ran out of memory, so that loop is now bounded. Two of the missed ones are killed now. An evidence fold that skips the write batch right after the last one it kept passed because the vectors' writer writes the events due after each write batch, so a batch of grade events lay between any two with graded records; T17 now also folds each scripted session without its grade events, where 103 such batches follow another. An order seam that mixes no object's members inside a list passed because the unit test looked only at the batch's own members; it now looks at an object's in a list too. Two were excluded then as equivalent, both of where `due_events` folds the events of a list over its copy of the fold. One, `||` for `&&`, only moves where one write batch of the list's own events ends and the next begins, and is equivalent: those events are grade and link events, never a graded record, a check or a witness, so their batches' bounds change no evidence batch and no record's cap; it stays excluded with that reason. The other, `!=` for `==`, lets the list's first event join the head's write batch, and is not: a link of a model's record whose write batch is the head's, joined to it, keeps the record capped. No vector log has that shape, since the writer never logs a record's events in its own write batch, so H49's vector alone does not kill it either; the next fixes add a T18 test on H49's log with the note's `written` logged in the note's own write batch, which kills it, as T26 does in most runs, and its exclusion is gone (below). The second run, over the diff as it lands, tested the 98 mutants left after the two excluded, the table's row; the unviable ones do not compile.

| Run | Mutants | Excluded | Caught | Unviable | Missed | Timed out |
|---|---|---|---|---|---|---|
| The recheck fixes' diff | 100 | 2 | 82 | 16 | 0 | 0 |

The fixes after F3's second recheck ran `cargo mutants -p pneuma-state --in-diff` over their diff from `40d248f`, the last commit that recheck read. The only lines of the crate's code they change are `every_order`'s comparison in `src/fold.rs`, which now compares decided results whole and refusals by their code: its 6 mutants, 5 caught by `fold.rs`'s unit test and one unviable, a body of `Ok(Default::default())` for a type with no default, which does not compile. None is excluded. With the exclusion of `!=` for `==` in `State::written` gone, a second run over that function (`cargo mutants -p pneuma-state -f crates/pneuma-state/src/due.rs --re 'in State::written'`) tested the three of its four mutants left after the one excluded, all caught: `!=` failed T26 first, and T18's test on H49's log with the note's `written` in its own write batch fails on it too, though H49's vector does not; `||` for `&&` stays excluded, equivalent as above. The hand entry that folds the list in the head's write batch, which cargo-mutants does not make, fails T18 (the Hand list).

| Run | Mutants | Excluded | Caught | Unviable | Missed | Timed out |
|---|---|---|---|---|---|---|
| The second recheck fixes' diff | 6 | 0 | 5 | 1 | 0 | 0 |
| `State::written` | 4 | 1 | 3 | 0 | 0 | 0 |

The fixes after F3's milestone review of decide and state ran `cargo mutants --workspace --in-diff` over their diff from `6ba3d04`, where they started. Of this crate's code they change only `Log::read`, which refuses a `received_at` outside reading 53's bounds: 3 mutants, its range check's `!` deleted, caught by `log.rs`'s unit test, and two bodies of `Ok((Default::default(), _))` for an entry with no default, which do not compile. A first listing gave two more, on the last instant's nanoseconds written as `NANOS_PER_SEC - 1`: `+` and `/` for `-`, equivalent, since an instant's nanoseconds are below a second once it is added up, so any bound of a second's nanoseconds or more takes the same times; the bound is a literal now (commit f9ced23), so none is excluded. The bounds themselves are hand entries (the Hand list). `pneuma-decide`'s share of the run is in [decide.md](decide.md).

| Run | Mutants | Excluded | Caught | Unviable | Missed | Timed out |
|---|---|---|---|---|---|---|
| The milestone review fixes' diff | 3 | 0 | 1 | 2 | 0 | 0 |

## How this was checked

- **Run on 2026-12-07**: `python3 tools/make_state_vectors.py` writes the three files after every assertion above; `--check` then matches; the reference's unit tests (`tools/ref/tests/test_state.py`) pass. The scripted sessions' numbers were worked by hand from design 5's tables before the fold ran, and each disagreement was settled against the design and the sets, not by copying the fold's answer: the tainted reply keeps its own citation (H10), since the evidence set's `tainted` overturns only the used record's items; a sibling Stop keeps the turn id (H7).

- **F3.5b, run on 2026-12-08**: `cargo test -p pneuma-state`, debug and release, passes T13-T16, the vectors' 45 sessions and 10 random logs at every seq included; the ten hand entries each fail the case the Hand list names (`python3 tools/hand_mutants.py state:`); cargo-mutants as above; the scans (leak, primes, deps, purity, deletes, rules) find nothing in the crate. H37-H45 were added for the first mutants run, through the generator's writer, so the reference asserts them before it writes them, and the crate then matched them with no change to its fold.

- **F3.6, run on 2026-12-08**: `cargo test -p pneuma-state`, debug and release, passes T17-T25: the fold one item at a time equals `as_of` at every seq of the 45 scripted sessions and 10 random logs; at the 1,237 seqs with events due, the events once written are not due again but at the two seqs reading 40 names; the reversed order and six seeded ones give every seq's views, states and due events; three processes encode the same 1,455 events; and `verify_written` finds exactly the planted errors. The eleven hand entries each fail the test the Hand list names (`python3 tools/hand_mutants.py state:`); cargo-mutants over F3.6's diff as above; the scans (leak, primes, deps, purity, deletes, rules) find nothing in the crate. After two restarts the step was checked again the same day: T24 now holds the count of 1,455 events rather than a floor; the workspace's tests, debug and release, every generator's `--check`, the Node round trip, cargo-deny, the hand entries and the scans pass as before; and the fourth mutants run gave the table's row.

- **Fixes after F3's review, run on 2026-12-08**: the workspace's tests, debug and release, pass, T17-T26 included: the fold one item at a time equals the scratch fold at every seq of the 48 scripted sessions and 10 random logs; at the 1,325 seqs with events due, the events once written are not due again but at the three seqs reading 40 names; every order of each list alone, the reversed order and six seeded ones give every seq's views, states and due events; three processes encode the same 1,564 events; `verify_written` finds exactly the planted errors; and T26's generated cases hold. `python3 tools/make_state_vectors.py --check` and every other generator's `--check`, the Node round trip, the reference's unit tests, the tools' tests, cargo-deny, the build at the lowest Rust version the workspace names, the 21 hand entries of the state crate (`python3 tools/hand_mutants.py state:`), the scans and the commit scan pass; cargo-mutants over the fixes' diff as above.

- **Fixes after F3's recheck, run on 2026-12-08**: the workspace's tests, debug and release, pass, T17-T26 included: the fold one item at a time equals the scratch fold at every seq of the 48 scripted sessions and 10 random logs, and of each session without its grade events, building at most one evidence batch and one place batch an item; H2's refused claim leaves nothing the check logged at its seq reads; at the 1,325 seqs with events due, the events once written leave none due; every combination of each batch's lists' orders, the reversed order and six seeded ones give every seq's views, states and due events; three processes encode the same 1,569 events; `verify_written` finds exactly the planted errors, a set the fold does not ship as `rule-set-unshipped`; and T26's and D39-D40's generated cases hold. Every generator's `--check` (`python3 tools/check_vectors.py`), the Node round trip, the reference's unit tests, the tools' tests, cargo-deny, the build at the lowest Rust version the workspace names, the 31 hand entries of the state crate and the 10 of the decide crate (`python3 tools/hand_mutants.py state:` and `decide:`), the scans and the commit scan pass; cargo-mutants over the fixes' diff as above. The fold's times in reading 52 were measured on a synthetic log the reference's random-log writer wrote, outside the repository.

- **Fixes after F3's second recheck, run on 2026-12-08**: `cargo test -p pneuma-state -p pneuma-decide`, debug and release, passes, T17-T26 included: the fold one item at a time equals the scratch fold at every seq of the 49 scripted sessions and 10 random logs; at the 1,349 seqs with events due, the events once written leave none due, and the lists that hold a relink's recount are exactly H26's, H27's, H46's and H49's two; H49's log with N's `written` in N's own write batch lists the link and both promotions at the proposal, and none once they are written; three processes encode the same 1,602 events; each Q case under the every-order seam is refused as in log order, detail and all; and T26's generated cases hold. Over runs of T26's 48 cases, each with proptest's file of failed cases removed first, the recount taken out failed it in 100 runs of 100, the list folded in the head's write batch in 97, only its first event in it in 58, and the fold as it is in none of 300. Every generator's `--check` (`python3 -B tools/check_vectors.py`), the reference's unit tests (`python3 -B -m unittest discover -s tools/ref/tests -t tools`, whose H49 test fails when the reference folds the list in the head's write batch), clippy and rustfmt over the workspace, cargo-deny, the 32 hand entries of the state crate (`python3 tools/hand_mutants.py state:`), the scans and the commit scan pass; cargo-mutants over the fixes' diff and `State::written` as above.

- **F3's milestone review, run on 2026-12-08**: the evidence set refuses a tainted or pasted reply's own citation too ([decide.md](decide.md), reading 23; commit ce73d2f). H10's tainted reply keeps no citation of its own, linked or quoted, only its prompt, turn id and display witness; H18's tainted maker holds no citation of its own either, so three other sessions quote it before the person's copy, and it is still refused. `make_state_vectors.py --check` matches after them, and the counts the tests pin follow: T17's 109 write batches, T18's 1,365 seqs with events due, T20's 271 grade events and T24's 1,622 events. `cargo test -p pneuma-state`, debug and release, passes.
- **F3's milestone review of decide and state, run on 2026-12-08**, each fix checked by undoing it or by the mutant the review found every test passed. The fold takes a `received_at` from 1970 to 9999 only (reading 53; commits a57a79a and f9ced23): `log.rs`'s unit test fails with the range check off, and so does Q2-before-1970, which the vector test then finds refused `seq-order` and the generator, its reference's check off, likewise; the two hand entries that move the bounds are killed. The views carry each item's seq (5.1; commit 51e97de), and H50-H53 (commit 25fb61c) erase a card before its chat setting, copy a record both sides of its erasure on one day, give a linked record an "also" entry, and erase a record twice: the review's mutants of the seq a card's setting, previous turn and turn id count from, of a day's first act, of an "also" change as a move and of a record's first erasure, each of which every test passed, are hand entries and each fails `vectors::every_scripted_session_folds_to_its_steps`; with the reference changed alike, the generator fails H51 on a day's last act. Section 4.2 names the evidence set's day as the profile's ([decide.md](decide.md), reading 69; commit 5c1e5cc), the reference's Files row and docstring name the files it reads (commit 02e860f), and 7.2 lists a fade tick only outside the three end states (commit 4afa723). `make_state_vectors.py --check` matches after them, and the counts the tests pin follow: 53 sessions, T17's 113 write batches, T18's 1,394 seqs with events due, T20's 281 grade events and 7 link events, and T24's 1,653 events. The workspace's tests, debug and release, and the reference's tests pass; the 40 hand entries of the state crate and the 14 of the decide crate are killed (`python3 tools/hand_mutants.py state: decide:`); cargo-mutants over the fixes' diff as above.
- **F3's milestone review, its fixes across the epics, run on 2026-12-08**: question 28's default, which reading 1 takes, is listed as one line under 2026-12-08's "Defaults taken" in `docs/decisions.md`, as every other default F3 takes is (commit fdad773), and the reference's `Shipped` calls question 5's sixth reading the owner's decision, not the default (commit 02bdead; [decide.md](decide.md)). Neither changes behaviour: `make_state_vectors.py --check` matches, and cargo-mutants over their diff finds no mutant.
- **The recheck of the fixes for decide and state, run on 2026-12-09**: the reference's Files row and docstring, as commit 02e860f left them, still named the shipped sets under `rules/` as the only files it reads, but each time the fold checks or seals a record `tools/ref/profile.py` reads the 22 schema files under `schemas/pneuma/`. Both now name them (commit d4b041b), and `test_state.py`'s `FilesTest` folds H1, listing its due events at every seq, with every file opened noted: it fails with either the docstring or the Files row as it was, and with a read of another file planted in `Shipped`. The fold is unchanged: the reference's tests pass and `make_state_vectors.py --check` matches; cargo-mutants over the diff finds no mutant, since it changes no Rust.

## Readings

1. **Write batches from `received_at`.** CER gives each item of a batch the same `received_at` and the writer opens each batch at a new millisecond or later, so a run of consecutive items with one `received_at` is one write batch. Reading: the fold finds batches from the log alone; a batch's own events (uses, witnesses, the cap) need no other marker. That puts an obligation on the writer, which CER does not meet for it: CER's `next_received` truncates its clock's reading to the millisecond and never gives a batch a time before the last one's (CER `crates/evidence-log/src/clock.rs:74-79`), so when its clock repeats, steps back or moves less than a millisecond, two appends can get one time, and the fold would then read two batches as one. The writer must open each batch at a `received_at` past the last batch's, waiting for its clock or refusing to write, the default of foundation 12's question 28, which the plan takes. The plan asks it of F4: foundation 7.1's F4.2a accepts the vault only when, under a clock that repeats, steps back or moves less than a millisecond, no two batches share a `received_at`, and F4.4 the capture only when two captures under a `ScriptClock` that repeats a reading (and one within the same millisecond) are two write batches to this crate ([decisions.md](../decisions.md), 2026-12-08). A batch marker in the profile, a field or kind at gate D, is the question's alternative, which the owner may still choose before the profile freezes (Open questions, below). It needs no batch's own `received_at` before CER commits it: every event the fold lists reads at the head before the batch it is written in, a relink's recount too (reading 40).
2. **Seq order.** Reading: the next item's seq is after the head, one above it where CER's log has no line of its own between (reading 54), and its `received_at` is never before the item before's.
3. **A refused item changes nothing.** Reading: the fold checks an item and builds the state with it; on any refusal the state is the one before, so `apply` is all or nothing, as a batch is.
4. **Graded records.** Reading: turns and the three kinds a model writes carry grades; a prompt is linked through its turn.
5. **Intact.** Design 5's four checks are the verifier's (F5): the fold reads a log CER and the profile check accepted, so it counts them passed. The provenance item needs all five labels; the capture path item is a turn's `path`. A model's record has neither, so it is intact 4, level 2, and "reaches established at most", as design 5 says.
6. **A model's session is its agent.** [decide.md](decide.md)'s open question asks where a model's claim and record carry their session. Reading: the agent's id is `agent:<session key>`, the session the model writes in, as the profile's example has it, so the fold reads a model's session from its actor with no new profile member; F8.3's capture writes the id so.
7. **The display witness.** Design 6 stores the display text "only as the witness": no record of its own. Reading: a witness event whose `copy` is its own subject is the display witness, one constraint item for the display hook's path, counted by plain code once; the evidence set decides copies between two records, and its `copy-witnesses` would hold for this one, whose paths always differ.
8. **Uses from check events.** Reading: a `quote-match` or `id-match` check names the reply as subject and the used record in `record`, in the reply's write batch; a `verified` check names the used record as subject in the same batch, one verify result per record per batch ([decide.md](decide.md), reading 24).
9. **One evidence batch per write batch.** Reading: each write batch with a graded record of its own and a use or a copy is one batch, read at its last seq as of the head, with the copy groups of the witness events up to then and the later citations earlier batches admitted. Once the batch is whole its decision is fixed, so a later witness or erasure never changes it.
10. **Where a witness is decided.** Design 6 writes the witness in the capture's batch. Reading: a witness event joins a turn of its own batch; one joining two turns of earlier batches would be decided by no batch, so the fold refuses it (`outside-batch`), as it refuses a use outside its reply's batch.
11. **A copy's adaptation.** [reason.md](reason.md), reading 58 leaves the adaptation half of a paste to plain code. Reading: each paste or import in a record's copy group is the person's copy of it, on the paste's UTC day, so a capture gains adaptation from its pastes and each paste from the others; the app's own captures are not copies.
12. **The setting.** Reading: the scope's latest project setting before the record, if capture is on, is adaptation for a capture or a model's record; a card's is the chat setting naming its session; a paste or import, the person's own copy, has none.
13. **The next prompt.** Reading: one item at most, from a next-prompt event whose prompt's `origin` is `person`.
14. **Opening and attaching.** [decide.md](decide.md), reading 30 splits reuse into opening and attaching. Reading: a reuse act counts as `open` on a day with no attach of the record, so one day's open and attach are one reuse; an act's `with` names records acted on together, each gaining the adaptation, and an attach naming two records or more is a joint use. An act names each record once, its subject and `with` together: an attach whose `with` names its own subject, which the profile allows, attaches that record alone and is no joint use, since the links set's builder refuses a joint use that names a record twice ([decide.md](decide.md), reading 59), and every links run of the log would refuse with it (H46).
15. **A card's session resolves** when the log holds a chat setting with capture on naming it, at any seq up to the head; its previous turn, turn id and setting count from the later of the card's seq and that setting's, so a card erased before the setting gains none of them (H50).
16. **A unique turn id.** Siblings are versions of one reply: one client, session and turn, one prompt. Reading: a turn id is unique while no turn with its client, session and turn names another prompt; a later such turn takes the item from all of them.
17. **Links in force.** Reading: a pair's latest link event, whatever wrote it, is its state; `confirmed` gives each record one link item.
18. **The cap.** Reading: "an item counted after its write" is an item whose fact's seq is after the record's write batch: its own citations in that batch keep the cap.
19. **Place batches.** Reading: one place-set run per record, the first service claim its stored default, every other claim passed as written; the open set is empty in the first slice. [decide.md](decide.md)'s question on the person's claims past those checked (reading 73) stays open: the fold passes them all. The place set checks a claim beside its record's stored default, and a record with no default logged has no run, so a claim by the person or a model before the default would be folded unchecked; the fold refuses it `unknown-record` instead (Q3-claim-before-default), and a default logged after its record is checked when it comes. The default is an item of its record's batch, so a refusal it causes names its seq (Q5-default-also).
20. **Moves.** Reading: a record moves at a seq where its place in force differs from the seq before; "also" changes are no move, so a linked record's "also" change makes no link event due (H52).
21. **One standing run per seq**, over every supersession and contradiction with counts as of that seq, before any demotion (design 5: "as of the previous seq" for an event read at it).
22. **History from the fold.** Reading: the grade as a period starts is the last grade folded in the period before it, so the fold keeps each change with its period and never reads a clock.
23. **`now` is the head's period.** The run stamp's period is its read seq's ([profile.md](profile.md), 3.4 and the log rules), so `due_events` refuses any other; an idle pass first writes its `idle-run` started event at its own time and reads at it.
24. **Lineage events.** Reading: one is due when the counted, capped or final grade differs from the latest grade event's; a change of counts within one grade writes none. Its name follows the standing flags first, then the direction of the change; a fall with no standing change, which only a retired link or a lost turn id gives, is `demoted`, since the profile names no other fall.
25. **Age events.** Age events are keyed by record, period and the decay set's hash ([profile.md](profile.md), 4.1). Reading: at most one per record per call; an out-of-recall state is written once after the latest lineage event, and ticks past it write nothing more. The key holds across lineage events: an age event the log holds for the record, stamped with the current period and the decay set's id and hash, holds back any other until the next period. So a record demoted out of recall, restored and demoted again within one period writes its `expired` once, and again only in the next period (H47); and a fade tick written in a period holds back an expiry the same period gives until the next. One stamped with another version of the decay set, by its id or its hash, holds back none (T18).
26. **Link events.** Reading: the fold decides only pairs the log has proposed and links in force whose records moved after their latest event; proposing is F10's idle pass. A moved link is written again either way, so it is decided once per move.
27. **Stamps.** Reading: a lineage event names the four sets its grade reads (evidence, links, standing, and decay for its ticks) and the engine, with the standing run's conclusions about the record; an age event reads only the decay windows, so it names the decay set and no engine.
28. **Order and prev.** Reading: events come in log order of their records, lineage before age, then link events by pair, each chained to the latest of its subject and lane.
29. **No place events.** The profile has no kind for a place decision, and the stored default is written by the capture in its batch; the fold lists none. Design 9 has a run write its outcome as events, and design 1 names which place is in force among the decisions kept on record; with no kind for it, the place run's outcome is derived at each read and never written, so `verify_written` has no place event to replay, and a place in force is checked only by folding the log again. Whether that is kept is an open question for the owner (below).
30. **An erased record** (question 4's default, `docs/decisions.md`, 2026-12-07): items counted while it was logged stay; after the erasure no item of its own counts, and no use, copy or link of it enters a batch or a count. Each item counts from the seq of its fact, an act or copy from the first of its day (H51); a record erased twice is erased from the first (H53). The verifier's listing of it is F5's.
31. **Kinds that change no view.** `use` (the unused count is recall's), `fold` (folding siblings is F10's), `rules`, `idle-run` and `error` are folded and checked but change no view.
32. **A copy group past 128 in the crate.** [decide.md](decide.md), reading 74 has plain code cut a group past 128 turns as the reference's `copy_group` does, and reading 80 leaves that cut out of `pneuma-decide` until F8.1a. Reading: the crate cuts a group the same way, in its own private function, for the evidence batches it builds; a batch's own turns and the two earliest of each capture path past 128, which the reference raises as a plain error, is `refused-batch` at the batch's last seq. No vector log comes near it.
33. **Write batches by instant.** The reference compares `received_at` texts; a `LogItem` holds a CER time. Reading: the crate compares the instants two times add up to, as `MemFactLog` and `period_of` do, which agree with the texts on every log CER writes, since it writes one text for one instant.
34. **Views at the head's period.** The reference's `record(id, now)` can read ticks and the recall state at another period. Reading: the crate's views are made once per `apply`, at the head's period, the only one `due_events` reads at (reading 23), so `record` takes no period; a read at a later period is F10's idle pass, whose started event is then the head.
35. **Runs kept by batch.** Reading: the crate keeps each run by the CER canonical text of its batch, the reference by its sorted JSON text; a run is a pure function of its batch and the period of its read seq, which the batch names, so the memo changes no answer, and a refusal is kept with its batch so a second ask refuses alike.
36. **The removal seam.** The reference holds it in its `Shipped`; `pneuma-decide`'s `Shipped` is the shipped sets alone. Reading: the crate's seam is `State::without`, a fold that never counts the item, with the sets unchanged.
37. **Question 5's sixth reading in the crate.** Reading: `Fold::standing` in `crates/pneuma-state/src/fold.rs` reads its batch through `Shipped::standing_facts`, whose builder writes `thin(t)` through `thin_fact` alone, so the crate writes no `thin(t)` of its own and folds under reading 6; a stricter reading changes `thin_fact` and nothing here ([grades.md](grades.md), section 4.4).
38. **What the crate never reaches.** A grade `final_grade` refuses, a history `History::new` refuses, a run with no decision for a record, a moved link the links set leaves proposed or refused, a due event that does not seal or that the fold refuses when it folds a list for a relink's recount (7.4), a latest grade event whose grades or ticks do not read, a link change naming a rule with no `because`: none happens over a log the fold accepted and the shipped sets. Reading: each is `run-failed` at the head, never a panic; the reference raises a plain error for the moved link.
39. **Equal folds.** "Incremental equals scratch" compares whole folds. Reading: `State` is `PartialEq` over its items, its sets (the same `Shipped`) and seams, the grades and moves it keeps of earlier seqs, its views and its states; the runs it keeps by batch are not compared, since they change no answer (reading 35). T17 compares the due events too, byte for byte. The scratch side shares no memo with the fold it checks: `State::scratch` keeps no run between seqs or within one, so a run kept under a wrong key, a key that leaves out the records' counts (H48 changes standing by counts alone), or any other stale run differs at the first seq it is read. Its other carried values are the grades and moves of earlier seqs, which T17 compares at every seq, so the first seq at which the two differ is the one the fold derived wrong. Whether a fold keeps runs is not compared.
40. **A second `due_events`.** Foundation 5.5: due events "at the same (seq, period, rule hash) are empty the second time"; design 9 keys a run by subject, rule set hash and seq, so that a re-run writes nothing new. Reading: at one seq, period and set hashes, `due_events` gives the same events byte for byte, so the same ids, which the log refuses a second time (`bad-record`); and once they are written, in one write batch, a second `due_events` at the new head, in the same period under the same sets, lists nothing. A link event regrades its pair's records only once it is logged, since a record's items are counted from logged facts, so `due_events` lists that recount itself (7.4): it folds the list over a copy of the fold, in a write batch of its own, as the writer writes it after the head's at a later `received_at`, which the copy opens explicitly since its items carry the head's time, and lists what is due then, read at the head as the rest; folded into the head's batch, a link of a model's record written in that batch would keep the record capped and its promotion off the list (H49). A relink and its recount are so one list, read at one seq and written in one write batch, as question 19's default recounts both records of a relink in one batch ([decisions.md](../decisions.md), 2026-12-06): 5 of the vectors' 1,426 seqs with events due hold one (H26 seq 20, H27 seq 13, H46 seq 14, H49 seqs 29 and 30). Each lineage event of the recount records the grade its record has once the list is logged; a pass that stops after the link event leaves the recount due at the new head, where the next pass lists it. Reading the recount at the link event instead, a second list, would read inside the list's own write batch, at a `received_at` the writer cannot know before CER commits the batch (reading 1); no written event of the vectors does (T11), and the generator checks it of every log. [decisions.md](../decisions.md), 2026-12-08, records this as a check of the plan: foundation 5.5 holds as written.
41. **What the fold writes.** Reading: every grade event, and every link event whose stamp names a rule set, whichever id and hash it names, so a link stamped with another version's id or another set's pair is checked, never passed over: `rule-set-unshipped` for a pair no shipped set has, `rule-replay-mismatch` for another shipped set's (T21). A link proposal is the idle pass's (F10), and the confirmations H26 and H42 log with no set stand for an earlier pass's; `replay` gives none for either and `verify_written` passes over them. A grade event with no stamp, or one that does not read, is a finding at `data`, never passed over.
42. **An event's place.** The writer writes the events due at a read seq in the order the fold lists them. Reading: a written event's replay is the fold's event of its kind and subject at the written event's place among the log's earlier events of that kind and subject read at that seq; by kind and subject, not by name, so a lineage event written with an age event's name still meets its lineage replay. Past the end of the list, the finding's field is `nothing-due`.
43. **The read seq.** A stamp reads at a seq before its event's ([profile.md](profile.md), reading 5). Reading: a read of 0, or at or after the event's seq, or past the log given, cannot be replayed, and the finding's field is `data.read`; with no stamp, `data`. A stamp that reads at another earlier seq is replayed there, so an event the fold lists at the seq its stamp names is right (T21: H1's promotion read at seq 16, in one write batch with seq 17).
44. **One wrong event, one finding.** Foundation 5.5 asks for exactly one finding per planted error. Reading: `verify_written` folds each event that differs from its replay as its replay, and reads each later `prev` that names it as naming the replay, so the events written after it, from the right state and chained to what was logged, give none. A fold holds a record once, so where the log holds later the record an event would be folded as, its replay or itself chained to replays, the event is folded as written, by its own id, which no item before it was folded as, and a `prev` that names that record before it is logged names the event: the event logged again is then `nothing-due`, and an event read from a wrong grade folded so can differ too, but a log the fold takes is not refused for holding a record twice. `replay` alone reads the log as it is, so an event after a wrong one can differ there too (T21).
45. **The codes.** Four of foundation 3.3's codes are a written event's, and a fifth is the crate's own. Reading: `rule-set-unshipped` comes first, for a stamp naming a set by an id and hash no shipped set has; then the replay's kind and name decide, or the written event's when none is due: a link event `rule-replay-mismatch`, an age event `decay-mismatch`, a lineage event `demotion-mismatch` when the standing conclusions of the two differ and `grade-mismatch` otherwise. The check takes a set's id and hash as one pair, so a renamed id with a shipped hash, and a shipped id with another shipped set's hash, are both unshipped (T21). It checks against the sets the fold ships with, where foundation 3.3's `rule-set-unknown` is an event naming a set the log does not hold, which only the log's own rule-set records can answer; the vector logs hold none, since the vault writes them (F4.2a). So the crate's question has a code of its own, and `rule-set-unknown` keeps the plan's meaning for `pneuma-verify`, which reads those records (F4, F10); `Mismatch::Unshipped`'s doc says so.
46. **The field named.** Design 5: "a mismatch is a finding naming the factor or rule"; foundation 6.1's tenth step names "the linked factor". Reading: the first field that differs, in the inline content, then the profile data, then `prev`, `at` and the actor; within an object, a grade event's inputs (`counts`, `product`) before what they give (`counted`, `capped`, `grade`, `ticks`, `event`), then a link's `state` and `because`, then any other member by name, so a moved count names its factor (`inline.counts.linked`). The rules: for a demotion or a link, those the conclusions of both events name; for an unshipped set, the sets.
47. **A check left out.** Foundation 2.5's removal pattern. Reading: `verify_written_without` compares an event as if the check left out did not exist: an unshipped set is then a difference at `data.rules`, a standing conclusion a grade's difference, and the other three find nothing.
48. **Shuffle at the fold.** Foundation 2.5 permutes every input whose order carries no meaning, "the items of a batch at fixed seqs" among them: every permutation up to 8 items, 2,000 seeded orders beyond. Reading: the count is read for a batch's lists together, every combination of their orders at once, so a batch whose combinations number at most 8! (40,320) is run in every one; past that, each list alone in every order up to 8 items and 2,000 seeded orders beyond, then 2,000 seeded combinations of all its lists. In each run every object's members, at every depth, are in an order seeded by the run's number, so each run moves the members too; every order of every object's members would multiply past any test's time, some 17 million runs over the vector logs' batches for each object alone in every order, where every combination of their lists' orders is some 66,000. [decide.md](decide.md)'s D3 runs each set's rules, overturn conditions, conflicts, outranking pairs and facts in every order, and every list at once, on its cases; D27 runs each decided batch reversed and in the orders the seam tries. At the fold, the order seam reorders every list and object of each batch the fold builds, at every depth, each item at its own seq, and T19 folds every vector log at every seq under the reversed order and six seeded ones, and under `Order::Every`, which runs each batch the vector logs give each of the four sets in the orders above. A hand mutant that drops each list's first item fails T19, so the seam reaches the sets; one per set hands that set no batch under the seam alone, so each kind of batch reaches its set; one that takes no other order fails the `Order::Every` test, so its runs are compared; and one per set makes that set's run depend on its lists' order, which only the `Order::Every` runs at that set's own call site find, so the seam taken out of any one call site leaves its entry alive.
49. **Across processes.** Reading: the test binary is a test target of the crate with no harness, so `cargo test` runs it wherever CI tests; its two child processes differ from it in time zone, locale, working folder and the order they fold the logs in, and all three must write the same 1,813 events. Their ids equal the vectors', which the Python reference wrote, so its bytes are the reference's too. It reads the test harness's arguments as the harness does, so a filter, `--skip`, `--exact`, `--ignored` and `--list` select it or not, and the value of an option such as `--test-threads` is no filter.
50. **Signatures.** Foundation 3.3 sketches `replay(log, event) -> Result<Replayed, StateError>` and `verify_written(log, at) -> Vec<WrittenFinding>`. Reading: both take the shipped sets, as `as_of` does; `replay` gives `Option<Replayed>`, none for a record the fold does not write (reading 41); `verify_written` gives a `Result`, since a log the fold refuses has no replay, and its refusal is the fold's `Refusal`, as `apply`'s is (T23).
51. **Generated inputs.** Foundation 2.5 names the tool for properties, "`proptest` 1.12, with regression files committed", and 5.1's matrix gives this crate four, those of 5.5; 5.5 compares the fold with Python's over seeded random logs, so a generated log would be the fold's natural input. Reading: T26's properties are added beyond the matrix. A log the fold takes is one a writer wrote, its ids sealed, its `prev` chained and its due events written as the fold lists them, and only the Python reference's writer writes so; the vectors' ten random logs (R1-R10) are its generated logs, seeded. T26 generates what a Rust test can without a writer: which vector log, where it is cut, the seed of an order, a later second for the due events' write batch, a write batch after the cut that attaches two of its records and proposes their pair, and a change to the next item. Whole logs generated in Rust wait for a Rust writer, F4's capture writer and F10's idle pass, and T26 takes their logs when they land; [decisions.md](../decisions.md), 2026-12-08, records them as properties beyond the plan's matrix.
52. **The fold's cost.** Design 9 and gate C (foundation 5.11) bound a full recount at 50,000 records to 60 s. Reading: the fold folds item by item, and each item derives the state as of the new head; what does not change with an item is kept whole between seqs rather than derived again. The log indexes its items by kind, by kind and subject, and by write batch, so no run reads the whole log for one record or one batch. The fold one item at a time keeps each write batch's evidence, its decision and the counted uses it added, while the batch holds the items it held, and each record's place with the items its place batch read, each by seq and id; so one item builds at most one evidence batch, its own write batch's, and one place batch, of the record it names, and T17 checks that bound at every seq of every vector log, a count that a slower machine cannot fail as a timing test could. The log only grows, but a refused item comes off it, so a refused item's seq takes what was kept from its fold: each kept batch that ends at or after it, and each kept place that read it or a later item. The views are built from one pass over the links in force, and each record's grade line and the moves grow in place, taken back if a view cannot be built. Measured on one machine, release build, on a synthetic log of 1,442 items from the reference's random-log writer: 4.06 s item by item before these, 7.3 ms for each of the last hundred items; 2.26 s and 2.9 ms after. Each item still costs time in proportion to the log: every record's entry is rebuilt, every record's place inputs are gathered and compared with what is kept, the standing batch is built and written as canonical text whole, and every record's counts, standing, final grade and view are derived again. Linear per item, a 50,000-record log folded item by item would take about three quarters of an hour, still far past gate C. What stayed for F6.3, which times the full recount and decides gate C: running the standing set again only when its input changes, deriving counts and views only for the records an item touches, and keeping the records' entries and the items read between seqs. Reading 61's layered fold (E09-T06) does each, and T17's scratch fold checks it.
53. **Times the fold takes.** A `LogItem` holds a CER `Timestamp`, whose seconds and nanoseconds are public, so it can hold an instant no CER time names: before 0000, past 9999, or past it by nanoseconds that carry. And a CER time before 1970 has a period below 0, which no profile datum holds ([profile.md](profile.md), section 7.1 and reading 16), so every event due at such a head would fail to seal. Reading: the fold takes a `received_at` from 1970-01-01T00:00:00Z to 9999-12-31T23:59:59.999999999Z, as the instant it adds up to (reading 33), and refuses any other as `bad-record` before it compares the time with the item before's; the reference refuses a text CER does not parse, and a time before 1970, alike (Q2-before-1970; `log.rs`'s unit test of both ends, and of nanoseconds that carry). So no log the fold accepts makes a due event that does not seal (reading 38). The profile's `MemFactLog` takes any time in order; the fold's check is its own.

54. **Seqs a vault's log skips** (F4.6). A vault's log is CER's: its genesis at seq 1, then the rule-set records, captures and events, with a checkpoint's lines among them wherever one is written. Its fact log holds only pneuma's records ([profile.md](profile.md), section 11; [vault.md](vault.md), section 10.1), so its seqs skip CER's own, and every stamp's read seq is a CER seq (profile, section 3.4). The fold took only the seq one above its head, so it refused a vault's first record. Reading, a change made with step F4.6, when the verifier first folded a vault's log: the fold takes any seq after its head, the gaps being CER's own lines, finds a write batch's items and a seq's item by their seqs, and refuses a seq at or before the head `seq-order`. `Q1-seq-gap` becomes `Q1-seq-repeat`, the head's seq again; the reference and the crate change alike, and `log.rs`'s unit test folds a log with gaps. A gap never joins two write batches, since CER gives each of its own lines a `received_at` of its own.

55. **A flag and a clearing in the fold** (F8.1c). Capture writes a model's flag of a turn as a taint event of `source` `flag` naming the turn, and the person's clearing as an act of kind `taint-cleared` ([capture.md](capture.md), section 9). Reading: a batch lists a flag with `from`, the flagged turn's seq, and the decide contract's builder taints from it, the turn included ([decide.md](decide.md), reading 88); a batch lists each clearing that names one of its records, and the evidence set overturns that record's taint (reading 89). A record's `tainted` follows the same rule as of the head. A `taint-cleared` act counts no adaptation item and is no joint use: it is no copy, reuse or attach. A batch's decision is whole once the batch is (reading 9), so a flag or a clearing written after a batch changes no use that batch decided; deciding again the uses of earlier batches when a later flag or clearing reaches them is F8.2's, which writes verified use, and until then `tainted` as of the head is what a later flag or clearing changes.
56. **An erasure of a prompt** (E08-T05). Section 3.1 gave an erasure's subject as a graded record, but the vault erases any blob record the person names, a prompt among them, whose text is the person's own ([vault.md](vault.md), section 15.1). Gate B, writing the scripted sessions through a vault with seeded erasures ([synth.md](synth.md), section 8), found that a vault holding a prompt's tombstone could not be folded: the fold refused the tombstone `unknown-record`, and with it the verifier's replay. Reading, a change made at E08-T05: an erasure's subject is a graded record or a prompt. A prompt is not graded, so its erasure counts nothing and changes no view; it is listed among the erased records, which no evidence batch reads for a prompt. The reference changes alike; `log.rs`'s table test and `test_state.py`'s `test_an_erasure_names_a_graded_record_or_a_prompt` check it, the latter with an erasure of a witness still refused. No vector changes, since no session erased a prompt.

57. **A session's family** (E14-T06). Design 6 counts a later citation once per citing session, "keyed by the oldest known ancestor of the session's reported parents", so a fork's copied history cannot count a use twice, and a session with no parent given counts alone; a parent never captured, or a chain that loops, is treated as not given. Reading: the fold reads each session's family from the `session` records up to a batch's last seq, the first of each key, as section 4.3 says, and walks it again, so a hand-made log that names a parent of no record, or a loop, is read as capture would have written it. An evidence batch gives each record's `family` beside its `session` when they differ, and a `counted` entry's session is the reply's family as of the batch that admitted it; the decide contract's builder keys `already_counted` by the family ([decide.md](decide.md), reading 90). Taint stays per session: a fork's taint does not reach its parent's later turns, nor its parent's taint the fork's (design 7 keys taint by session). A family is read as of each batch, so a session record written later changes no batch already whole (reading 9). H56 to H60.
58. **A withdrawal** (E08-T08). Design 6 gives the person a withdrawal of a record, undone by a later restore, that changes what is served and not what was written (owner's decision, 2026-12-16). Capture writes each as an act of kind `withdraw` or `restore` by the person, naming the record alone ([capture.md](capture.md), section 8.4; [profile.md](profile.md), reading 38). Reading: a record's view gives `withdrawn`, true when the latest of those acts naming it, by seq, is a `withdraw`; recall skips it as `withdrawn` ([decide.md](decide.md), reading 91). Neither act is a copy, reuse or attach, so neither counts an adaptation item or a joint use, and no grade, item, count, standing, place or link changes with either, nor anything become due. A withdrawal of an erased record changes nothing more: `erased` already keeps it from recall. Uses of a withdrawn record are counted as before: the withdrawal is the person's choice of what is served, not evidence against the record. H61.
59. **Capture switched off, and a recorded gap** (E14-T07). Design 6 writes turning capture on or off as an event and a missed turn as a `not-captured` record, and has nothing inferred from a gap. Reading: a switch is a `setting` record ([capture.md](capture.md), section 11), read as reading 12 reads every setting, so a turn written while the project's capture is off has no `setting` item, as before; a chat's off has capture off and names no card's session. The fold reads no `not-captured` record for any item, count, link or grade, and no recall reads it, so a gap changes no grade, count or recall result and is never an abstention. The capture tests `capture::a_gap_changes_no_grade_or_count` and the synth test `gaps` check it; no state vector is added.
60. **The event of an erasure re-applied** (E08-T99, the F5 milestone review's L04, decided by the owner on 2026-12-16). Vault reading 77 gives the `erasure-reapplied` event a tombstone as its subject, but section 3.1 gave the kind no row, so the fold took one naming any record or none. Reading: its subject must be a logged `erasure` record, else `unknown-record`, in the crate and the reference. That it follows its tombstone in one write batch is a log rule the verifier checks ([verify.md](verify.md), reading 21). No vector changes, since no vector log holds the kind. `log.rs`'s table test and `test_state.py`'s `test_an_erasure_reapplied_event_names_an_erasure` check it.

61. **The layered fold** (E09-T06; [decisions.md](../decisions.md), 2026-12-18). Reading 52's fold still derived every record at every item, and gate C's scale run measured it growing faster than the square of the log. Reading: the fold one item at a time is layered, and derives again only what the item can change; the scratch fold derives every seq as section 11.1 says, and T17 holds the two equal. A record's grade decides how its view changes with no item naming it (design 5): a Durable record holds, a Collapsed one is never recalled, and one already rolled off or expired stays so, so each of these is settled. Each other record carries the next period at which its ticks or recall state change by themselves, a Thin record's roll-off, a Disputed record's expiry or an Established record's next fade tick, read from its grade line as `pneuma-grade`'s `ticks` and `recall_state` count them, and a schedule keeps the records by that period, in order. A record's view reads its own items (section 4.2), the evidence decisions of the write batches that name it (4.3), its links in force (4.4), its cap (4.5), its place (5.3), its standing flags (6), and its grade line and the head's period (5.2). So an item derives again:
    - **Its own items**, for each record whose items read what the item changed: a new graded record; every turn of a key that the new turn gives a second prompt (reading 16); a next prompt's turn; a display witness's turn, and both copy groups another witness joins; an act's subject and each record it is `with`; an erased record and both records of each pair a link names it in (reading 30); a link's two records; a session's cards, at the first chat setting with capture on that names the session (reading 15); a session's records from the seq a taint event taints from (reading 55); and the records the item's own write batch's evidence decision named before the item and names after it, with that batch's model records, whose cap ends at the batch (4.5). The item's write batch is decided again, as of the item, and every other batch's decision is kept.
    - **A place**, for a place claim's record and a retracted claim's.
    - **The standing run**, when a supersession, contradiction or taint is logged, a supersession or contradiction is retracted, or the counts or cap of a record the standing batch lists change; each record whose standing flags it changes gets its final grade again.
    - **A view**, for each record above, each whose final grade changed, and, when the head's period moves on, each whose scheduled period has come.
    - **Its due events**, for each record whose view was built, each a grade event names, and, when the period moves on, each whose age event the last period's held back (reading 25). Which records have an event due is kept, and `due_events` asks only those, in log order; the pairs it decides, proposed or moved after their latest link event, are kept as links are logged and places move, and its links batch gathers its uses, acts and moves from the records' own.

  The log keeps what these read, each index put in as an item is pushed and taken out when a refused item comes off: acts by each record they name, turns by key with their prompts, each session's first chat setting with capture on, the links in force by pair and by record, the proposed pairs, the copy groups, and age events by record and period. A refused item: the layered fold changed what it keeps as it went, so it folds the log without the item again, keeping the runs memo, and is as it was before. Nothing about the answers changes: every vector, generator and the reference are as they were.

  `State::work()` counts the last item's work, never its time: the records whose items it derived, the views it built, the evidence and place batches it built, the standing runs it asked for, and of the views, those of records whose period came. **T27** (`tests/layered.rs`) lays ten scripted sessions end to end over sixty periods, each tile with its own ids, keys and hashes, stamps read at its own seqs: the most any one item derives, builds or runs in the last thirty periods is no more than in the thirty before, a handful of records against the log's hundreds; only the item that opens a period builds the views of records whose period came, and each of them changed; the scratch fold derives every record at every item; and the two folds are equal at the end of twenty-five periods, past three fade ticks, with the same due events, `due_events` asking only the records with a grade event due (`State::due_asked()`), where the scratch fold asks every record. A second T27 test refuses, on H29, the item that opens the period in which the Thin turn rolls off, and the fold after it is the scratch fold's at every later seq. An Established record's ticks only grow, faded or not ([grades.md](grades.md), readings 3 and 16), so its view changes every seventh period while it is Established: the views a period's first item builds are a seventh of the Established records the log holds, each a change its view shows. The evidence and standing batches still list every taint event, the standing batch every supersession and contradiction, and `due_events` copies the fold to count a relink again; the synthetic vaults of gate C log none of the first three.

### Open questions

- **The person's claims past those checked** ([decide.md](decide.md), reading 73) stays with F8.3 and the limits gate C measures: the fold passes every claim to the place set.
- **Who writes the agent's id** (reading 6): F8.3's capture must write `agent:<session key>`; until then the fold reads it so.
- **A fall named `demoted`** (reading 24): the profile names no event for a count that falls with no supersession; if the verifier or the viewer needs to tell them apart, a new event name is a profile change at gate D.
- **Place events** (reading 29): design 9 writes the outcome of each run as events, and design 1 counts which place is in force among the decisions on record, but the profile has no kind for a place decision, so the place run's outcome is derived and never written or replayed. Whether a place decision becomes an event, a new kind at gate D with its replay in `pneuma-verify`, or stays derived, is the owner's.
- **One time for two batches** (reading 1; foundation 12, question 28): CER can give two appends one `received_at` when its clock repeats, steps back or moves less than a millisecond, and the fold reads write batches from equal times. The plan takes question 28's default: F4.2a's and F4.4's acceptance hold the writer to opening each batch past the last one's time, shown under a `ScriptClock` that repeats a reading, steps back or reads within the same millisecond. A batch marker in the profile at gate D (F11.1), the question's alternative, would remove those criteria; the owner may still choose it before the profile freezes.
- **The fold's cost against gate C** (reading 52): each write batch's evidence and each record's place are kept whole, but each item still costs time in proportion to the log; F6.3 times the full recount, and the rest of the incremental fold, or gate C's amendment, follows from it.
- **An event due that the log lacks** (reading 45): none of foundation 3.3's codes names one, so `verify_written` checks only what was written, and the next pass writes what is still due. Whether `pneuma-verify` should report a due event a pass left unwritten is F10's.

## Done when

- [x] `tools/ref/state.py` folds every vector log, standard library only, with no floating point.
- [x] `python3 tools/make_state_vectors.py --check` passes, with 61 scripted sessions, 10 random logs and every refusal but `run-failed` a case's.
- [x] F3.5b: `pneuma-state`'s per-seq counts, grades, places, standing and due events equal these for every vector log.
- [x] F3.6: incremental equals scratch at every seq, a second `due_events` is empty, events byte-identical across processes, shuffle, `verify_written` (section 12).
