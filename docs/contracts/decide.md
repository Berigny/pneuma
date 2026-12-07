# Decide: contract

This contract fixes the first slice's decisions as runs of the shipped rule sets under `rules/` over facts that plain code builds: the shared fact builders, what a set's run gives, and what plain code reads back from it. It implements design 9's table ("What it decides") through the rule engine of [reason.md](reason.md), with design 3's placement and design 6's place states. Foundation step F3.3a wrote sections 1 to 3, the place set, and F3.3b section 4, the evidence set; F3.3c to F3.3e add a section each for the standing, recall and links sets (section 5). The crate built on it is `pneuma-decide` (F3.4); until it lands, `pneuma-rules` runs the facts these builders write. It changes nothing in the design; where the two disagree, the design wins and this contract is wrong.

**Sources.** Design sections 2 (the plain aliases), 3 ("Who picks the place", "What a record carries", the weights of a verified citation), 5 ("What each factor counts", "Capture cards", "Model-written records", and the regrading of a turn's verified use at turn close), 6 (the `place` tool and its states, the write tools), 7 ("Taint", "Use facts"), 8 (which "also" entries count) and 9 ("What it decides", "Inference proposes, determinism confirms", "Lesson from DSS"); foundation sections 2.2 (vectors), 2.5 (removal and shuffle), 3.3 (`pneuma-decide`, its draft table and its "Avoids" line), 5 (the crate's row of the test table), 5.4 (P1-P9 and V1-V9), 7.1 (F3.3a and F3.3b), 9 ("Only the first problem reported") and 12 (question 17); [reason.md](reason.md), section 9 and readings 1, 32, 36 to 46, 57 to 59, 62 and 64 to 66; [place.md](place.md), sections 2 and 7 (the default place and open sets); [profile.md](profile.md), sections 2.1 and 2.2 (the `place-claim`, `turn` and `taint` kinds, capture paths and session keys). DSS `packages/code-state/dss_code_state/resolver.py` (the latest claim per source by log position) is a source of the case shapes P3 and P6, never of code.

**Files.**

| Path | What it holds |
|---|---|
| `tools/make_decide_vectors.py` | The generator. Before it writes anything it asserts, for every case of sections 3 and 4, the decision the case table claims: for the place set, each record's place in force with its source and claim, the "also" entries in force with their act and source, and each claim's state with the ids that decided it; for the evidence set, each use's and copy's outcome with the ids that decided it, and the items each record gains; for both, every atom the run holds, nothing undecided, and every why-not answer. It asserts that the stored defaults come from the place set's type list; that P6 decides as P3 does and V9 as V1 does; that the evidence builder's tool kinds and capture paths are the profile's; that every order of each list of a batch, seeded orders of every list at once, a reversal and seeded orders of every list of the set give the same facts, run, answers, decision and hash; that removing any one of each set's 17 parts changes some case; that each refusal gives exactly its problems and every code is some case's; and that each changed `taint_sources` list changes the evidence set's hash and the taint events capture writes. Through `contract_checks`, `--check` also fails when the Code, State, Fact, Part, Evidence code, Evidence fact, Outcome or Evidence part table differs from the reference. It runs in about three seconds. |
| `tools/ref/decide.py` | The reference: the shipped sets read and compiled by `tools/ref/reason.py`, the removal and repair of section 1.3, the shared builders of section 2, the place set's facts, run and decision of section 3, and the evidence set's facts, taint events, run and decision of section 4. Standard library only. |
| `tools/ref/tests/test_decide.py` | Its unit tests, and the generator's contract checks against planted mistakes. |
| `spikes/vectors/decide/place.json` | P1-P11: a batch and its why-not queries; the facts, the run with its trace, the why-not answers and the decision, or the batch's refusal; P10, each part's removal. |
| `spikes/vectors/decide/evidence.json` | V1-V12: a batch and its why-not queries, V3-tool-kinds with the tool uses its taint events come from; the facts, the run with its trace, the why-not answers and the decision, or the batch's refusal; V10, each part's removal; V12, the set's hash under each `taint_sources` list and the taint events capture writes under some. |
| `crates/pneuma-rules/tests/decide.rs` | Every case of `place.json` and `evidence.json` through `pneuma-rules`: the set's id and hash, the run and its trace, the why-not answers; the place and "also" entries the decision names as held atoms, and each claim's state from its candidate's fate; each use's and copy's outcome from its candidate's fate, and the items from the held atoms; P10's and V10's lints and changed cases; the taint events and hashes of V3-tool-kinds and V12. |
| `crates/pneuma-rules/tests/shipped.rs` | Reads the place cases from `place.json` (reading 1) and the evidence cases from `evidence.json` (reading 13) for its checks of every shipped set: removal, every order of every list, and the claims and acts each case names. |
| `rules/place.toml` | The place set, final for the first slice (section 3.5). |
| `rules/evidence.toml` | The evidence set, final for the first slice (section 4.5). |

Every seq and record id in these files is a JSON string.

## 1. The sets and their runs

### 1.1 The sets

Each shipped set is `rules/<name>.toml`, read by `reason.parse_toml` in Python and `pneuma_rules::parse_toml` in Rust, checked, and compiled to its id and hash ([reason.md](reason.md), sections 1, 2 and 6). Every decision names the set it came from, `{id, hash}`, so an event can be reproduced from the log seq and the rule version (design 9).

### 1.2 A case's record

For a batch, a builder writes the facts the set reads, sorted, and the engine runs them. A case's `expect` holds the facts, the run (held atoms, undecided records and trace, as [reason.md](reason.md)'s vectors write a run), the answer to each why-not query of its `input`, and the decision plain code reads from the run (sections 3.3 and 4.3). Nothing of the decision is built apart from the run: plain code reads held atoms and candidates' fates, and never decides beside the set.

### 1.3 Removal

Every rule, overturn condition, conflict and outranking pair of a set must change some case (design 9, "Lesson from DSS"; foundation 2.5). For each part in `reason.parts` order, P10 and V10 give the lints of its plain removal and the names of the cases whose held atoms, undecided records or error the set without it changes. A removal the checker refuses runs on its repair, as `shipped.rs` makes it ([reason.md](reason.md), reading 62): a rule's removal keeps the outranking the set completed to among the rules left; a conflict whose rivals no outranking then decides may stay undecided; a derived predicate no rule concludes any longer is given; and a conflict naming such a predicate goes. No part changes no case.

### 1.4 Order

No order changes a decision. Every order of each list of a batch alone (every permutation up to 6 items, 24 seeded orders beyond), 24 seeded orders of every list at once, and a reversal and 4 seeded orders of every list of the set leave the facts, the run with its trace, the why-not answers, the decision and the set's hash as written. `shipped.rs` takes the same cases through its own orders of the set's lists and the facts ([reason.md](reason.md), reading 32).

### 1.5 Tests

- **D1.** `decide.rs`: each set has the id and hash every decision names, and each case's facts run through `pneuma-rules` to the run, trace included, and the why-not answers the reference engine gave.
- **D2.** `decide.rs`: P10's and V10's lints, and their changed cases, recomputed on each part's repair.
- **D3.** `shipped.rs`: every order of the rules, overturn conditions, conflicts, outranking pairs and facts, and every list at once, on the place and evidence cases.

## 2. The shared fact builders

### 2.1 Values

A record id, a claim's included, is `sha256:` and 64 lowercase hex. A seq is a decimal string without a leading zero, compared as a number. A session key is 32 lowercase hex ([profile.md](profile.md), section 2.2). A place is a category as [place.md](place.md) writes it (`b2`, `b7`, `b12-s3`), never the core.

### 2.2 Log order

`later(items)` gives every pair (earlier, later) of the items, each a seq and an id, in which the second has the greater seq, comparing seqs as numbers: seq 10 is later than seq 9 though its text sorts first (P3-three). Log position is time (design 9), so every set that reads "a later act" reads these pairs, never a clock.

### 2.3 Refusals

A builder refuses a batch whole, with every problem it finds, each a code and a JSON pointer into the batch, in reading order: the batch's members in the order section 3.1 or 4.1 lists them, each list in its order, and within each object its unknown members, then its missing ones, then each member's own problems in the order section 3.1 or 4.1 lists them, a problem that compares two members coming after both (reading 9). A refused batch gives no facts and no run. The Code table gives the place builder's meanings; the evidence builder gives five of its codes, with the meanings of section 4.1.

| Code | Meaning | Case |
|---|---|---|
| `bad-input` | A member unknown or missing, a value not of its form, a claim with two addresses or a model's with none, a person's claim with a session or a model's without one, or an open entry that is a mode or repeated | P11-bad-input-member |
| `repeated-id` | An id a record or claim of the batch already has | P11-repeated-id |
| `repeated-seq` | A seq a claim or retraction of the batch already has | P11-repeated-seq |
| `after-read` | A seq after the run's | P11-after-read |
| `unknown-record` | A claim of a record the batch does not hold | P11-unknown-record |
| `unknown-claim` | A retraction of a claim the batch does not hold | P11-unknown-claim |
| `retraction-before-claim` | A retraction at a seq before its claim's | P11-retraction-before-claim |
| `bad-also` | An "also" entry repeated, or the address beside it | P11-bad-also-repeated |

### 2.4 The stored default

`stored_default(set, parts, open)` gives the default place and "also" entries a capture stores for a record of these parts, under the open set then in force, by the place set's type list ([place.md](place.md), section 2; [reason.md](reason.md), reading 41). A batch carries each record's stored default; no run recomputes it (reading 7). The vectors build each from its parts with no pair or trio open, the first slice's state: a text gives `b1` and an image `b2`.

### 2.5 Tests

- **D4.** `test_decide.py`: `later` over seqs that sort otherwise as text; every refusal code, and a batch with every problem at once, in reading order; a refusal never gives facts; `stored_default` through the type list.

## 3. The place set

### 3.1 The batch

A place batch is `{read_seq, open, records, claims, retractions}`:

- `read_seq`: the run's seq. Every seq of the batch is at or before it.
- `open`: the pairs, trios and kinds open as of `read_seq`; modes are open from install and are never listed (reading 6).
- `records`: each `{id, session?, default: {place, also}}`, the record, the session that captured it if any, and its stored default.
- `claims`: each `{id, seq, source, record, address, also, session?}`, a claim of the person's or a model's (`source`), naming one record, with `address` a list of at most one place and `also` its entries. A model's claim has an address and a `session`; the person's has none, and with no address is their act that sets only "also" entries.
- `retractions`: each `{seq, of}`, the person's retraction of claim `of`, the person's or a model's ([reason.md](reason.md), reading 64; P4-model).

### 3.2 The facts

| Fact | Arguments | Written when |
|---|---|---|
| `default_place` | record, address | for each record, its stored default place |
| `person_claim` | record, claim, address | for each claim of the person's with an address |
| `person_also` | record, act | for each act of the person's with no address |
| `model_claim` | record, claim, address | for each claim of a model's |
| `later_claim` | claim, claim | for each pair of claims with an address, on one record by one source, earlier first (2.2) |
| `later_also` | act, claim or act | for each act of the person's with no address and each later claim or act of the person's on its record |
| `retracted` | claim | for each claim or act retracted |
| `closed` | claim | for each claim or act naming a category not open as of `read_seq`, as its address or as an "also" entry ([reason.md](reason.md), reading 57) |
| `other_session` | claim | for each model's claim whose session is not its record's, a record of no session included (readings 2 and 3) |

### 3.3 The decision

The decision is `{set, records, claims}`. For each record, by id: `place`, `source` and `claim`, from the one `place` atom the run holds for it, with `claim` the record itself for the default; `also_act` and `also_source`, from the one `also` atom; and `also`, the entries of `also_act`: the record's stored entries when it is the record, else that claim's or act's, in category order. For each claim and act, in log order: its `state` and `by`, the ids that decided it (3.4).

### 3.4 Claim states

A claim's state is its candidate's fate in the run's trace: the candidate of `by-person` or `by-model` with its address, or of `also-by-person` for an act. Design 6's `place` tool answers the first four; a claim can later be replaced or retracted too.

| State | Meaning | Case |
|---|---|---|
| `in_force` | Held: its address, or an act's entries, are in force | P1 |
| `same_as_default` | A model's claim of the default address, overturned by `same-as-default` alone | P8 |
| `outranked` | Outranked, `by` naming the rules that outranked it | P2 |
| `refused` | Overturned by `closed` or `other-session`, whatever else overturned it | P5 |
| `replaced` | Overturned by `replaced`, and by neither refusal nor `retracted` | P3 |
| `retracted` | Overturned by `retracted`, and by neither refusal | P4 |

`by` lists every overturn condition that overturned it, so a state never hides another reason (reading 8).

### 3.5 The set, final

`rules/place.toml` is final for the first slice with the rules F1.5 drafted and gate A's audits settled: 7 rules, 5 overturn conditions, 2 conflicts and 3 outranking pairs, in 3 stages. Its `record_session` is the builder's input, compared by plain code into `other_session`, which the overturn condition `other-session` reads (reading 2). F3.3a changes no rule: every case of section 3 holds on the set as gate A left it, and the set's hash is unchanged.

### 3.6 Tests

- **D5.** `decide.rs`: each record's place and "also" entries in the decision are the `place` and `also` atoms the run holds, one each; each claim's state and `by` are its candidate's fate in the Rust run's trace.
- **D6.** `shipped.rs`: each held place names a claim the facts hold at its address, or the record for the default; each placed record holds one `also`; each claim and act names one record.
- **D7.** `test_decide.py`: the builders write each fact of 3.2 and no other, and the decision reads the states of 3.4.

## 4. The evidence set

### 4.1 The batch

An evidence batch is `{read_seq, records, earlier, uses, copies, counted, taints}`, all as of `read_seq`:

- `read_seq`: the run's seq. Every seq of the batch is at or before it, and no two records or taint events share one.
- `records`: the batch's own records, the replies its uses start from and the copies it adds, each `{id, seq, kind, verifies, path?, session?}`. `kind` is `turn`, `note`, `decision` or `supersession`; `verifies` is whether the record verifies at the write of the replies that use it (design 3; [reason.md](reason.md), reading 59). A turn has its capture `path` ([profile.md](profile.md), section 2.1) and its `session`; a record a model writes has no path, and a `session` only where the capture path supplies one (reading 16).
- `earlier`: the records of the log the batch's uses and copies name, of the same form.
- `uses`: each `{reply, record, how}`, a record of the batch's own, `reply`, that quotes (`quote`) or cites by id (`id`) `record`, any record of the batch. Plain code finds each match by the set's quote rule and compare normalisation ([match.md](match.md)); a quote and an id of one record are two uses.
- `copies`: groups of turns equal in bytes after the set's witness normalisation, each of two or more, a turn in at most one group: the log's witness events and the batch's own matches.
- `counted`: each `{record, session}`, a later citation of `record` by a reply of `session` that this set admitted in the log.
- `taints`: the log's taint events, each `{session, seq, source}` (4.2).

The builder refuses a batch with every problem, in reading order (2.3), and gives five of the codes:

| Evidence code | Meaning | Case |
|---|---|---|
| `bad-input` | A member unknown or missing, a value not of its form, a turn without a path or session, a model-written record with a path, a use of the reply itself or repeated, a group of fewer than two or naming a record that is no turn or is in another group, a `counted` entry repeated | V11-bad-input-member |
| `repeated-id` | An id another record of the batch has | V11-repeated-id |
| `repeated-seq` | A seq another record or taint event of the batch has | V11-repeated-seq |
| `after-read` | A seq after the run's | V11-after-read |
| `unknown-record` | A use, copy or `counted` entry naming a record the batch does not hold, or a use whose reply is not the batch's own | V11-unknown-record |

### 4.2 The facts

| Evidence fact | Arguments | Written when |
|---|---|---|
| `quote_match` | reply, record | for each use by quote |
| `id_match` | reply, record | for each use by id |
| `verified` | record | for each record a use names that verifies |
| `copy_match` | reply, copy | for each ordered pair of two turns of a group, at least one of them the batch's own |
| `same_path` | reply, copy | for each such pair whose turns have one path |
| `repeat_path` | reply, copy | for each such pair where a third turn of the group has the copy's path and an earlier seq than the copy |
| `tainted` | record | for each record whose session has a taint event at an earlier seq |
| `not_captured` | record | for each turn by `paste` or `import`, the person's copy |
| `model_written` | record | for each note, decision and supersession |
| `already_counted` | record, reply | for each use whose reply's session `counted` holds with the record, or whose record a captured turn of that session uses at an earlier seq in the batch |
| `unmatched_paste` | record | for each turn by `paste` or `import` whose group holds no captured turn, or that is in no group |

A captured turn is one the app captured itself: by a hook, a transcript or a card, never by the person's paste or import (design 5, "the app's own capture is not one" and "Capture cards"). `copy_match` leaves out the pairs of the log's turns alone, which an earlier run decided.

**Taint.** Capture writes the taint events. `taint_events(set, tools)` gives those for a session's tool uses, each `{session, seq, kind}` with `kind` one of the set's enum `tool`: one event `{session, seq, source}`, `source` the kind, for each use whose kind the set's `taint_sources` lists, and none for any other kind, so the list is the one place that says which tools bring outside content; F8.1c's `ToolUsed` writes them in Rust. The shipped list is `web-fetch`, `web-search` and `outside-tool`; `shell`, `file-read` and `file-edit` are left out (reading 19). A `received` event is recall's, for a session that receives a tainted record in `hits[]` or from `get` (design 7, "Taint"). A record is tainted when its session has a taint event at an earlier seq: taint lasts to the session's end, and nothing clears it (reading 17).

### 4.3 The decision

The decision is `{set, uses, copies, items}`:

- `uses`: for each use, in log order of its reply, then by record, a quote before an id: `{reply, record, how, citation, later_citation, quote_truth?}`, each the outcome of the conclusion the use gives, `citation(reply, record, how)` by `cite-by-<how>`, `later_citation(record, reply, how)` by `used-by-<how>` and, for a quote, `quote_truth(record, reply)` by `quote-adds-truth`.
- `copies`: for each pair `copy_match` names, in log order of the reply and then the copy: `{reply, copy, witness}`, the outcome of `witness(reply, copy)` by `copy-witnesses`.
- `items`: for each record that gains any, by id, `{record, gains}`, `gains` the items the held conclusions give it, one name per item, its links first, then its truth items, then its care (reading 28):

| Conclusion | Items | Case |
|---|---|---|
| `citation(x, y, quote)` | a link and a truth item to x | V1 |
| `citation(x, y, id)` | a link item to x | V2 |
| `later_citation(y, x, quote)` | a link and a care item to y | V1 |
| `later_citation(y, x, id)` | a link item to y | V2 |
| `quote_truth(y, x)` | a truth item to y | V1 |
| `witness(r, w)` | a truth item to r | V7 |

So a verified quote gives link and truth to both records and care to the used one, and an id alone a link to each (design 5). The person's copy, the care half of a paste, is no conclusion here: plain code counts it with the person's other acts ([reason.md](reason.md), reading 58). F8.2 adds the items to each record's factors at turn close (reading 28).

### 4.4 Outcomes

A conclusion's outcome is its candidate's fate in the run's trace. Every use gives its match, so a conclusion with no candidate lacks only the used record's verify result.

| Outcome | Meaning | Case |
|---|---|---|
| `admitted` | Held: its items count | V1 |
| `outranked` | Outranked, `by` naming the rules that outranked it: an id beside a quote of the same record | V1-and-id |
| `refused` | Overturned, `by` naming every overturn condition that matched | V3 |
| `not-verified` | No candidate: the used record does not verify at the reply's write | V2-unverified |

### 4.5 The set, final

`rules/evidence.toml` is final for the first slice with the rules F1.5 drafted and gate A's audits settled: 6 rules, 7 overturn conditions, 2 conflicts and 2 outranking pairs, in one stage. F3.3b changes only its comments, so every case of this section holds on the set as gate A left it and its hash is unchanged. Its parameter `taint_sources` is an enum list over its enum `tool`, the tool kinds a hook reports; the set's hash covers it, so a changed list is a new version of the set (V12), and two orders of one list are one set. No rule reads a parameter: plain code reads `taint_sources` when it writes taint, and `min_words`, `max_other`, `day_secs`, `compare_norm` and `witness_norm` when it finds matches and counts repeats. The set reads no grade, so no rule of it reads `Graded::capped` ([grades.md](grades.md), section 4.4).

### 4.6 Tests

- **D8.** `decide.rs`: each evidence case's facts run through `pneuma-rules` to its run, trace included, and its why-not answers; each use's and copy's outcome is its candidate's fate in the Rust run's trace (4.4); the items are those the held atoms give (4.3); V10's lints and changed cases; each V11 code is the Evidence code table's.
- **D9.** `decide.rs`: V3-tool-kinds' taint events and V12's are the tool uses whose kind the set's `taint_sources` lists; each V12 list, written into the set's text, gives the set its hash, the shipped list and its reordering the shipped hash and every other list another.
- **D10.** `shipped.rs`: every order of the set's lists and the facts, and removal, on the evidence cases.
- **D11.** `test_decide.py`: the builder writes each fact of 4.2 and no other; `taint_events` and a tool kind outside the enum; each refusal code and a batch with several problems.

## 5. What later steps add

F3.3c to F3.3e add the standing, recall and links sets, each with its builders, its section here, its file under `spikes/vectors/decide/` and its cases (W, L and N), and move that set's fixtures out of `crates/pneuma-rules/tests/cases/` as readings 1 and 13 do for the place and evidence sets. They share `later`, the refusals of 2.3, removal and order (1.3 and 1.4). The decay set holds parameters only and has no cases.

## Cases

Every named case, one row each. A vector case covers an id when its name is the id or begins with the id and `-`. In the P cases, `r` and `r2` are records of this session, `b1` Text, `b2` Images, `b3` Sound, `b6` Actions and `b7` the pair of Images and Sound, closed in the first slice. In the V cases, `x` is a reply of this session captured by a hook at seq 10, unless a row says otherwise, and `y` a turn of another session in the log that verifies.

| Case | Claims, in seq order | Expected |
|---|---|---|
| P1 | Default Text; a model claims Images. P1-two-records: two records, a model's claim on one naming the other's default | Images, placed by a model; each record its own place |
| P2 | Default Text; a model claims Images; the person claims Sound. P2-also: a model's claim, an act of the person's setting entries, the model's later claim; P2-also-default: the act alone | Sound, placed by the person, the model's claim `outranked`; P2-also: the model's later claim places beside the person's entries; P2-also-default: Text, placed by default, with the person's entries |
| P3 | The person claims Sound at seq 5 and Images at seq 9. P3-three: three claims at seqs 8, 9 and 10, the last retracted; P3-model: a model's two claims; P3-retracted: the later claim retracted; P3-also-then-claim, P3-claim-then-also, P3-also-twice, P3-also-cleared, P3-also-claim-retracted, P3-also-two-records: the person's acts and claims replacing each other's entries | Images, the earlier claim `replaced`; P3-three: Images, seq 10 after seq 9; P3-model: the model's later claim; P3-retracted: the earlier claim in force again; the later act or claim sets the entries, a retracted claim replaces nothing, and an act on one record never touches another's |
| P4 | The person claims Sound and retracts it; a model claims Images. P4-alone: no other claim; P4-model, P4-model-later: a model's claim retracted, alone and after its earlier one; P4-also, P4-also-later-claim: an act retracted, and a later claim retracted | Images; P4-alone and P4-model: the default; P4-model-later: the earlier claim; P4-also: the model's claim and entries; P4-also-later-claim: the act's entries stay |
| P5 | A model claims a pair while pairs are closed. P5-open: the pair open; P5-after-claim, P5-person: a closed claim after a claim in force, a model's and the person's; P5-also, P5-also-later-claim: a closed entry set by an act, and a closed claim after an act; P5-also-entry, P5-person-also-entry: a claim of an open mode with a closed entry | `refused` with `closed`; the default stays; P5-open: placed by a model; otherwise the claim or act in force stays |
| P6 | P3's claims in another batch order at the same seqs | P3's facts, run and decision |
| P7 | A model of another session claims Images. P7-after-claim: after this session's model's claim; P7-no-session: a record of no session; P7-person: after the person's claim | `refused` with `other-session`; the default, or the claim in force, stays; the person's claim belongs to no session and places |
| P8 | A model claims the place the default gives. P8-person, P8-person-alone: the person claims it, after a model's claim and alone; P8-after-claim: a model's later claim of it | `same_as_default`, placed by default; P8-person and P8-person-alone: placed by the person; P8-after-claim: the earlier claim `replaced`, back at the default |
| P9 | The person claims Sound, then a model claims Images. P9-default: the model claims the default place; P9-also-default, P9-also-same-address: an act of the person's, then a model's claim, of another place and of the act's entry | `outranked`; Sound stays; P9-default: `same_as_default`; the act names no address, so the model's claim places beside the person's entries, the one category twice in P9-also-same-address |
| P10 | Each of the place set's 17 parts removed, on its repair when the checker refuses the removal | Its lints, and the cases it changes: at least one each (the Part table) |
| P11 | A batch of P2's with one problem: an unknown member, a bad seq, id or source, the core as an address, two addresses, a model's claim with no address or no session, a person's claim with one, a mode listed open, a record's session not lowercase, a repeated id or seq, a seq after the run's, an unknown record or claim, a retraction before its claim, a repeated entry or one equal to the address; P11-every, eleven problems at once | Refused with exactly its problems, each code and pointer, in reading order |
| V1 | x quotes y. V1-and-id: x quotes y and cites its id; V1-several: x quotes two records, and a reply of another session quotes one of them | Every conclusion `admitted`: a link and a truth item to x, and a link, a truth and a care item to y; V1-and-id: the id's citation and later citation `outranked` by the quote's rules, the same items; V1-several: each use counts |
| V2 | x cites y by id. V2-two: beside another reply's quote of a second record; V2-unverified, V2-unverified-beside, V2-unverified-quote: y fails to verify, alone, beside a verified quote, and quoted | A link item to each, nothing more; V2-unverified and the rest: `not-verified`, nothing to either record, and the other reply's quote counts |
| V3 | x's session fetched a web page at seq 8, and x quotes y. V3-id: a web search, and an id; V3-after: the taint event after x; V3-received: a `received` event; V3-other-session: another session's event; V3-tool-kinds: six sessions, one tool use of each kind, each reply quoting y | The later citation and truth item `refused` by `tainted`, x's own citation `admitted`; V3-after and V3-other-session: `admitted`; V3-tool-kinds: the replies after a web fetch, a web search and an outside tool refused, the others admitted |
| V4 | x was pasted and quotes y. V4-id: cites y; V4-import: imported; V4-card: captured by a card; V4-paste-of-capture: the paste equals a hook capture in the log | `refused` by `not-captured`, x's own citation `admitted`; V4-card: `admitted`; V4-paste-of-capture: refused, and the paste and the capture witness each other |
| V5 | A model-written note cites y. V5-quote: quotes y; V5-kinds: a decision and a supersession quote y; V5-session: a note of this session quotes y before x does | `refused` by `model-written`, the note's own citation `admitted`; V5-session: x's use is the session's first and counts |
| V6 | The log counted this session's use of y, and x quotes y. V6-id: cites y; V6-two-records: x quotes y and another record; V6-same-batch: two versions of x quote y; V6-other-session: the log counted another session's use; V6-own-session: y is this session's; V6-after-paste: a paste of this session quoted y first | `refused` by `already-counted`, x's own citation `admitted`; V6-two-records: the other record's use counts; V6-same-batch: the earlier version counts; V6-other-session, V6-own-session and V6-after-paste: `admitted` |
| V7 | A reply cr in the log; its copies w1 by its own path and w2 by another. V7-second-paste: cr and two pastes in one batch; V7-later-paste: the second paste in a later batch; V7-beside-uses: uses and copies in one batch, one use with every refusal that applies to it | The witnesses by the same path `refused` by `same-path`, a repeat of a witness's path by `repeat-path`, the others `admitted`; V7-later-paste: the log's copies not decided again; V7-beside-uses: each refusal refuses only its own use or copy |
| V8 | x quotes y, a paste in no group. V8-id: cites it; V8-import: an import; V8-matched, V8-matched-in-batch: its group holds a hook capture, in the log and beside it in the batch; V8-pasted-twice, V8-paste-and-import: its group holds only another paste or an import of it | The truth item to y `refused` by `unmatched-paste`, the link and care `admitted`; V8-id: a link each; V8-matched and V8-matched-in-batch: `admitted` |
| V9 | A record returned only in `inferred[]`, quoted: V1's batch, since a batch names no list | V1's facts, run and decision |
| V10 | Each of the evidence set's 17 parts removed, on its repair when the checker refuses the removal | Its lints, and the cases it changes: at least one each (the Evidence part table) |
| V11 | A batch with every list in use and one problem: an unknown member, a use naming the list it came from, a bad id, seq, kind, verify result, path or source, a turn with no session, a note with a path, a bad use, a use of the reply itself or repeated, a group naming a note, a turn twice or one turn, a `counted` entry repeated, a session not lowercase, a repeated id or seq, a seq after the run's, an unknown record, reply, copy or `counted` record; V11-every, seven problems at once | Refused with exactly its problems, each code and pointer, in reading order |
| V12 | The set's `taint_sources` as shipped, reordered, with `shell`, `file-read` or `file-edit` added, with each kind dropped, and every kind; V12-events: the taint events six tool uses give under three lists | The shipped list and its reordering give the set's hash, every other list another; one event for each use of a listed kind |

## Claims

Foundation 5.4's placement and evidence tables, recomputed by the generator through the reference engine and by `decide.rs` through `pneuma-rules`.

| Claim (foundation 5.4) | Recomputed | Verdict |
|---|---|---|
| P1: default Text; model Images: Images, placed by a model | `b2`, `model`, the model's claim `in_force` | Confirmed |
| P2: default Text; model Images; person Sound: Sound, placed by the person | `b3`, `person`; the model's claim `outranked` by `by-person` | Confirmed |
| P3: person Sound at seq 5; person Images at seq 9: Images | `b2`, `person`; the earlier claim `replaced` | Confirmed |
| P4: person Sound; its retraction; model Images: Images | `b2`, `model`; the person's claim `retracted` | Confirmed |
| P5: a model claims a pair while pairs are closed: refused with `closed`; the default stays | `refused` by `closed`; `b1`, `default` | Confirmed |
| P6: the same claims in another batch order at the same seqs: the same answer | P3's facts, run and decision, equal as values | Confirmed |
| P7: a model claims a record of another session: refused with `other-session`; the default stays | `refused` by `other-session`; `b1`, `default` | Confirmed |
| P8: a model claims the place the default already gives: `same_as_default`; nothing else changes | `same_as_default` by `same-as-default`; `b1`, `default`, as with no claim | Confirmed |
| P9: person Sound; then a model claims Images: `outranked`; Sound stays | `outranked` by `by-person`; `b3`, `person` | Confirmed |
| V1: a verified quote admitted: link and truth to both records, care to the used one | Every conclusion `admitted`; x (1, 1, 0) and y (1, 1, 1) as (link, truth, care) | Confirmed |
| V2: an id alone gives a link only | `citation` and `later_citation` by id `admitted`; x and y (1, 0, 0) | Confirmed |
| V3: refused, `tainted` | The later citation and truth item `refused` by `tainted` | Confirmed |
| V4: refused, `not-captured` | `refused` by `not-captured` | Confirmed |
| V5: refused, `model-written` | `refused` by `model-written` | Confirmed |
| V6: refused, `already-counted` | `refused` by `already-counted` | Confirmed |
| V7: refused, `same-path` | The witness by the reply's own path `refused` by `same-path`; a repeat of a witness's path by `repeat-path` | Confirmed |
| V8: refused, `unmatched-paste` | The truth item to the paste `refused` by `unmatched-paste`; its link and care `admitted` | Confirmed |
| V9: a record only in `inferred[]` admitted when quoted | V1's facts, run and decision, equal as values | Confirmed |

## Conformance

What a second implementation must reproduce, and how it is compared.

- **Files and envelope.** `spikes/vectors/decide/place.json` and `evidence.json` follow the envelope in [README.md](README.md). A place or evidence case's `input` is `{batch, why_not?}`, each why-not query `{rule, head}`, and V3-tool-kinds' also has `tools`, each `{session, seq, kind}`; its `expect` is `{facts, run, why_not?, decision}`. P10's and V10's `input` is `{set}` and their `expect` `{parts: [{part, lints, changes}]}`. A P11 or V11 case's `expect` is `{refused: [{code, where}]}`. A V12 case's `input` is `{set, taint_sources, tools?}` and its `expect` `{hash}`, or `{taints}` when it has `tools`.
- **Error codes.** The builders' codes are the Code table's, in its order: `BuildError::ALL` in `pneuma-decide` (F3.4). They appear in `refused`, never as a case's `error`, since a refusal lists every problem.
- **Decimal members.** `read_seq` and `seq` are seqs, decimal strings; every id is a string. A record's `verifies` is a JSON boolean. The items carry no count: a record's `gains` names each item once per gain.
- **Byte for byte.** The set's hash, V12's hashes, every fact, held atom and trace entry, and every pointer. Runs, answers and decisions are compared as parsed values.
- **Carried as text or hex.** Nothing: every value is printable ASCII.

## Ablation

Every part of the place set, with a case its removal changes and the lints its plain removal gives; P10 lists every case each changes.

| Part | A case its removal changes | Lints of its plain removal |
|---|---|---|
| `conflict:one-also` | P2-also | none |
| `conflict:one-place` | P1 | none |
| `outranks:also-by-person>also-of-place` | P2-also | `unranked-conflict` |
| `outranks:by-model>by-default` | P1 | `unranked-conflict` |
| `outranks:by-person>by-model` | P2 | `unranked-conflict` |
| `overturn:closed` | P5 | none |
| `overturn:other-session` | P7 | none |
| `overturn:replaced` | P3 | none |
| `overturn:retracted` | P4 | none |
| `overturn:same-as-default` | P8 | none |
| `rule:also-by-person` | P2-also | none |
| `rule:also-of-place` | P1 | none |
| `rule:by-default` | P4-alone | none |
| `rule:by-model` | P1 | `unranked-conflict` |
| `rule:by-person` | P2 | none |
| `rule:later-also-replaces` | P3-also-then-claim | none |
| `rule:later-replaces` | P3 | none |

Every part of the evidence set, likewise; V10 lists every case each changes.

| Evidence part | A case its removal changes | Lints of its plain removal |
|---|---|---|
| `conflict:one-citation` | V1-and-id | none |
| `conflict:one-later-citation` | V1-and-id | none |
| `outranks:cite-by-quote>cite-by-id` | V1-and-id | `unranked-conflict` |
| `outranks:used-by-quote>used-by-id` | V1-and-id | `unranked-conflict` |
| `overturn:already-counted` | V6 | none |
| `overturn:model-written` | V5 | none |
| `overturn:not-captured` | V4 | none |
| `overturn:repeat-path` | V7 | none |
| `overturn:same-path` | V7 | none |
| `overturn:tainted` | V3 | none |
| `overturn:unmatched-paste` | V8 | none |
| `rule:cite-by-id` | V2 | none |
| `rule:cite-by-quote` | V1 | none |
| `rule:copy-witnesses` | V7 | none |
| `rule:quote-adds-truth` | V1 | none |
| `rule:used-by-id` | V2 | none |
| `rule:used-by-quote` | V1 | none |

The builders' refusal codes are an enum without a removal seam: no code is a rule, and each is some P11 or V11 case's. The `taint_sources` list is a parameter, not a part: V12 shows that each change of it changes the set's hash and V3-tool-kinds that the shipped list decides which replies are tainted.

## Mutants

### Hand list

`tools/hand_mutants.toml` holds the place set's mutants, changes that removal cannot make: a default rule made fixed, conflict keys widened and narrowed, outranking reversed, an overturn condition's targets cut or widened, and a variable rebound. Each names the test that must fail: for a change to what the set decides, `shipped::each_case_holds_what_the_design_says`, which now reads the place cases from `place.json`, or `decide::each_place_case_runs_as_its_vector_says`; for the type list, `pneuma-place`'s pin of it. [reason.md](reason.md), "Mutants", lists them with the cases each fails. F3.3a adds two for the other-session test, and points the repair's mutant at `tests/common/mod.rs`, where `shipped.rs` and `decide.rs` now share it:

| File | Text | Replacement | Case that must fail |
|---|---|---|---|
| `rules/place.toml` | `targets = ["by-model", "later-replaces"]` under `other-session` | `targets = ["by-model"]` | P7-after-claim |
| `rules/place.toml` | `body = [["other_session", "?c"]]` | `body = [["other_session", "?e"]]` | P7-after-claim |

The evidence set's mutants of gate A (an outranking pair reversed, the verify result dropped from a quote's rules, an id citing every verified record, a refusal's variable rebound or its targets widened) name `shipped::each_case_holds_what_the_design_says`, which now reads the evidence cases from `evidence.json`, and each fails a V case there: [reason.md](reason.md), "Mutants", names it. F3.3b adds one for each refusal that a change of variable leaves well-formed, and one for the taint sources:

| File | Text | Replacement | Case that must fail |
|---|---|---|---|
| `rules/evidence.toml` | `body = [["tainted", "?x"]]` | `body = [["tainted", "?y"]]` | V3 |
| `rules/evidence.toml` | `body = [["not_captured", "?x"]]` | `body = [["not_captured", "?y"]]` | V4 |
| `rules/evidence.toml` | `body = [["model_written", "?x"]]` | `body = [["model_written", "?y"]]` | V5 |
| `rules/evidence.toml` | `body = [["unmatched_paste", "?y"]]` | `body = [["unmatched_paste", "?x"]]` | V8 |
| `rules/evidence.toml` | `body = [["repeat_path", "?r", "?w"]]` | `body = [["repeat_path", "?w", "?r"]]` | V7-second-paste |
| `rules/evidence.toml` | `taint_sources`'s values `["web-fetch", "web-search", "outside-tool"]` | `["web-fetch", "web-search"]` | V3-tool-kinds, in `decide::taint_events_are_the_tool_uses_of_the_listed_kinds` |

### cargo-mutants

None: F3.3a and F3.3b add no crate code, only tests over `pneuma-rules`, whose run is in [reason.md](reason.md). `pneuma-decide`'s row lands with F3.4.

## How this was checked

- The generator asserts every claim of the case table and section 1, in about three seconds.
- The 37 cases F1.5 wrote by hand in `crates/pneuma-rules/tests/cases/place.toml` were rebuilt from batches through the builders, and gave the same facts, held atoms and why-not queries, before that file was removed; five cases were added (P3-also-cleared, P5-open, P7-no-session, P7-person, P9-also-same-address).
- The 28 evidence cases F1.5 and gate A wrote by hand in `crates/pneuma-rules/tests/cases/evidence.toml` were rebuilt from batches through the builder, each under its name, before that file was removed. Each holds the atoms its fixture held, but where the builder writes facts the fixture left out: V7, V7-second-paste and V7-later-paste decide every ordered pair of their groups (reading 20), so the capture also witnesses each paste and V7 also shows a repeat of a witness's path; V7-second-paste-both-ways, which wrote every pair by hand, is V7-second-paste now; and V7-beside-uses's one record with every refusal is two, a paste and a note, since a record is the person's copy or a model's, not both (reading 15). A paste reply's facts also hold `unmatched_paste` for the reply, which no rule reads for a reply. Fifteen cases were added (V3-after, V3-received, V3-other-session, V3-tool-kinds, V4-import, V4-card, V4-paste-of-capture, V5-kinds, V5-session, V6-after-paste, V8-import, V8-matched, V8-matched-in-batch, V8-pasted-twice, V8-paste-and-import), and V9 is V1's batch (reading 26).
- `decide.rs` runs every case through `pneuma-rules` and compares the run, trace included, the why-not answers, the decision's atoms and states, P10 and V10, and V12's hashes and taint events, with the vectors; `shipped.rs` runs its order and removal checks over the same cases.

## Readings

Where the design is unclear or silent, and the reading taken.

1. **Where the place cases live.** [reason.md](reason.md), reading 37, wrote foundation 5.4's cases as hand-made fact fixtures until F3.3 made them vectors. Reading: `place.json` replaces `crates/pneuma-rules/tests/cases/place.toml`, which is removed, and `shipped.rs` reads the place cases from it, so the set's removal, order and naming checks run on facts the builders wrote. The other four sets keep their fixtures until F3.3b to F3.3e.
2. **`record_session` is the builder's.** Foundation 3.3's draft lists `record_session` among the place set's facts, but the engine compares no two values ([reason.md](reason.md), readings 1 and 39). Reading: reading 39 stands. The batch carries each record's session and each model's claim's, plain code compares the two, an id check, and writes `other_session(c)` when they differ; the overturn condition `other-session` reads it, on `by-model` and `later-replaces`, so a refused claim replaces nothing (P7-after-claim).
3. **A record of no session.** Design 3 lets a model claim "its own session's records", and design 6's `place` tool targets "current" or an "own-session record". A note, a decision or a supersession is captured with no session ([profile.md](profile.md), section 2.1). Reading: a record of no session is no session's own, so a model's claim of it is refused with `other-session` (P7-no-session). Should such a record gain a session (see "Open questions"), the builder compares it as any other.
4. **A model's claim carries its session.** The profile's `place-claim` kind holds an address and "also" entries, and its actor; it names no session. Reading: the builder takes a model's claim's session as an input member, and refuses a model's claim without one, so a claim of unknown session is never placed. Where `pneuma-state` reads it from is open (see "Open questions" below).
5. **The person's claims belong to no session.** Reading: the builder refuses a person's claim with a `session` member (P11-bad-input-person-session), so `other_session` is never written for the person, as [reason.md](reason.md), reading 39, says.
6. **Open as of the run's seq.** [reason.md](reason.md), reading 57, makes `closed` a test as of the run's seq. Reading: the batch's `open` is the open set as of `read_seq`, listing pairs, trios and kinds; modes are open from install (design 3; [place.md](place.md), section 7), so a mode listed is refused (P11-bad-input-open-mode). The first slice opens nothing, so every first-slice claim of a pair or trio is refused. Whether a claim refused while its category was closed places once the category opens, as this reading gives, is phase 2's to confirm when categories first open.
7. **The stored default.** Design 3 stores the default place with the capture. Reading: a batch carries each record's stored default, place and entries, and the builder never recomputes it, since the open set and the type list may have moved since the capture; `stored_default` is what capture calls.
8. **States and their order.** Design 6 gives the `place` tool four states. Reading: a claim's state is its candidate's fate, with the overturn conditions read in the order of the State table: a refusal first, since the tool must answer `refused` for a claim it refuses whatever else applies; then `retracted`, the person's own act on that claim; then `replaced`; then `same_as_default`. `by` lists every condition, so the order hides none.
9. **Every problem, never the first.** Foundation 3.3 has `pneuma-decide` avoid "only the first problem reported" (foundation 9). Reading: a builder reads the whole batch and refuses it with every problem in reading order (2.3), each check reading only the input; a later check that needs an earlier value the batch got wrong is skipped, so a bad seq gives no `after-read` beside it (P11-every).
10. **Seqs compare as numbers.** Reading: `later` compares seqs as integers (P3-three), never as text, and a seq after `read_seq` is refused, since a run decides as of its seq.
11. **An act's entry equal to the place in force.** Design 3 keeps "also" entries beside the place, and the builder refuses an entry equal to its own claim's address. Reading: the person's act names no address, so its entries may hold the address a later claim places (P9-also-same-address); the decision reports them as set, since design 8's counts read a place's modes as a set ([place.md](place.md), P16 and P32).
12. **P10's form.** Reading: P10 gives, as V10 does, each part's lints and the names of the cases it changes, not each changed outcome, which `decide.rs` recomputes; that keeps the file small and every change named.
13. **Where the evidence cases live.** As reading 1 for the place set: `evidence.json` replaces `crates/pneuma-rules/tests/cases/evidence.toml`, which is removed, and `shipped.rs` reads the evidence cases from it. The standing, recall and links sets keep their fixtures until F3.3c to F3.3e.
14. **The batch's own records and the log's.** Design 5 regrades at turn close, in the reply's write batch, and [reason.md](reason.md), reading 45, has plain code read the log's events and never decide them again. Reading: a batch splits its own records from the log's (`earlier`); a use's reply is the batch's own; and a run decides only the copies that include one of its own turns, so a copy the log already holds a witness for is never decided twice (V7-later-paste, V8-matched).
15. **Not captured and model-written, apart.** Design 9 lists "not captured" and "model-written" as two refusals, and the set's draft comment read `not_captured` as "not a captured turn", which every model-written record also is, so `model-written` would refuse nothing `not-captured` did not and its removal would change no case. Reading: `not_captured` holds for a turn by `paste` or `import`, the person's copy, which design 5's list of care names and from which it excludes the app's own capture; `model_written` for a note, a decision and a supersession. Each refusal then has its own records (V4, V5), and a card, a capture though no hook saw it, is captured (V4-card).
16. **Sessions of model-written records.** Taint and `already_counted` read a record's session. A note, a decision or a supersession carries one only where the capture path supplies it (reading 3 and "Open questions"). Reading: such a record of no session is tainted by no event and writes no `already_counted`; `model-written` refuses its uses whatever its session (V5, V5-session). Once those kinds carry a session, design 7's "every record the model then writes" is tainted by its session's events through this builder as it stands.
17. **Taint lasts to the session's end.** Design 7 taints the turns made after reading outside content, and leaves clearing taint to decide (design 12, item 7); foundation 12's question 17 defaults to "not in the foundation". Reading: a record is tainted when its session has a taint event at an earlier seq, whatever comes after it; a later event taints no earlier turn (V3-after), and nothing clears taint, the plan's default for question 17 (`docs/decisions.md`, 2026-12-07). Should the person's act clear it later, that act is an overturn condition on the taint, as the default says, in a new version of the set.
18. **Received taint.** Design 7 taints a turn that receives a tainted record in `hits[]` or from `get`, and the profile's taint event names its source, `received` among them. Reading: the builder reads a `received` event as any other (V3-received); recall writes it (F8.3, F9.1b), and capture the tool kinds' (F8.1c).
19. **The shipped taint sources.** [reason.md](reason.md), reading 46, left the list provisional. Reading: final for the first slice, `web-fetch`, `web-search` and `outside-tool`, the tools whose output is outside content (design 7); `shell`, `file-read` and `file-edit` stay out, since a command or a file in the project reads the person's own content, which design 7 does not call outside. Capture writes one event per use of a listed kind and none for another (V3-tool-kinds, V12-events), so F8.1c's client tests can add a kind by a new version of the set, which a changed hash names (V12).
20. **Both ways round.** Design 5 counts "each witness, one per capture path", and a copy of a reply is the same bytes the reply is. Reading: a group names every turn equal in bytes, and the run decides each ordered pair (r, w), r the reply and w its copy, so a capture and a paste of it witness each other (V4-paste-of-capture, V7-second-paste), as [reason.md](reason.md), reading 58's cases had it. `repeat_path(r, w)` holds when a third turn of the group has w's path and an earlier seq; r itself having w's path is `same_path`.
21. **An unmatched paste.** [reason.md](reason.md), reading 45, reads a paste as unmatched "while no witness event in the log matches it to a capture by another path". Reading: the builder reads the groups, which hold the log's witness events and the batch's own matches, so a paste or an import is unmatched when no turn of its group is captured: a match in the same batch counts (V8-matched-in-batch), and another paste or an import of it does not (V8-pasted-twice, V8-paste-and-import).
22. **Already counted in one batch.** [reason.md](reason.md), reading 45, writes `already_counted(y, x)` when a reply of x's session earlier in the batch quotes or cites y. Reading: only a captured turn's use counts there, since a paste's or a model-written record's use of y is refused and gives y nothing (V6-after-paste, V5-session); x's own quote and id of y are one use, which the conflicts keep one of (V1-and-id).
23. **What a refusal refuses, settled.** [reason.md](reason.md), reading 43, left it to F3.3b. Reading: as reading 43 has it, a refusal refuses what the used record gains, and the reply keeps its own verified citation: design 6 counts a note's citation for the note and gives the cited record nothing, and design 7's tainted turns "add nothing to other records" (V3, V5, V7-beside-uses).
24. **One verify result per record.** Reading: a batch carries one `verifies` per record, the result at the write of the batch's replies, which share one write batch at turn close (design 5, "During a turn"); every use of a record in the batch reads it.
25. **Not verified.** Reading: a conclusion with no candidate is `not-verified`, since every use writes its match and only `verified(y)` can be missing (V2-unverified); the decision never reads absence otherwise.
26. **V9 and `inferred[]`.** Design 7 admits a verified use of a record returned only in `inferred[]`: "the verified quote, not similarity, is the evidence". Reading: the batch names no list a record was returned in, and the builder refuses a use that does (V11-bad-input-list), so V9's batch is V1's and decides as V1 does; that nothing in the facts tells the lists apart is the property.
27. **No new refusal code.** Reading: the evidence builder gives five of 2.3's codes and no new one; a use whose reply is a record of the log rather than the batch's own is `unknown-record` (V11-unknown-reply), since the batch holds no such reply.
28. **Items per batch.** Reading: the decision gives each record's items in this batch from the held conclusions, as a list with one name per item rather than a count per kind; F8.2 counts them into the record's factors, where the counts' caps and per-day limits apply (design 5). The run never reads a grade. A count per kind would put the three item names beside counts, and where all three are prime the word-to-prime check reads that as a table ([scan.md](scan.md), section 11); a list of names holds no integer.

### Open questions

- **Where a model's place claim records its session** (readings 3, 4 and 16). The profile's `place-claim` kind carries no session, so `pneuma-state` cannot yet read a model's claim's session from the log; nor do `note`, `decision` and `supersession` carry the session that wrote them, so a model's claim of its own note is refused as another session's. Either those kinds gain a session member, or the capture path supplies the session of the `place` call and of each record a session writes. This is for F3.5a (the facts `pneuma-state` builds) and F8.3 (model-written records and place claims) to settle, before gate D; until then the builders' inputs are the sessions as given. The evidence builder reads the same session for taint and `already_counted` (reading 16).
- **Which hook tool names are which kind.** The set's enum `tool` has six kinds, and its `taint_sources` lists three (reading 19). Which client tool, by its hook's name, is a web fetch, a web search or an outside tool, and which is a shell, a file read or a file edit, is F8.1c's `ToolUsed` to map from each client's hook events; a tool of no kind is refused there, so the list is never read for a kind it does not know.

## Done when

- `python3 tools/make_decide_vectors.py --check` passes, so the vectors match this contract and every case id above has a vector case.
- `decide.rs` and `shipped.rs` pass against the vectors.
- Every part in "Ablation" changes a case when removed, and every hand mutant fails its test.
- Every reading has a default, or is listed under "Open questions".
