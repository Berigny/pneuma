# Decide: contract

This contract fixes the first slice's decisions as runs of the shipped rule sets under `rules/` over facts that plain code builds: the shared fact builders, what a set's run gives, and what plain code reads back from it. It implements design 9's table ("What it decides") through the rule engine of [reason.md](reason.md), with design 3's placement and design 6's place states. Foundation step F3.3a wrote sections 1 to 3, the place set, F3.3b section 4, the evidence set, F3.3c section 5, the standing set, F3.3d section 6, the recall set, F3.3e section 7, the links set, and F3.3f section 8, the decay set and the six sets together. F3.4 builds `pneuma-decide` on it (section 9), the second implementation, which agrees with every case here; `pneuma-rules`'s own tests still run the facts the vectors hold. It changes nothing in the design; where the two disagree, the design wins and this contract is wrong.

**Sources.** Design sections 2 (the plain aliases), 3 ("Who picks the place", "What a record carries", the weights of a verified citation), 5 ("What each factor counts", "Capture cards", "Model-written records", the adaptation it counts, "Change over time", "When a supersession or contradiction stands", the regrading of a turn's verified use at turn close, and the idle pass's proposals, "Confirming links", "Relinking" and "Budgets and safety"), 6 (the `place` tool and its states, the write tools, a note's citation marked `contradicts`), 7 ("The query", its steps 1 to 9, "Taint", "Use facts", the shared-category depth), 8 (which "also" entries count), 9 ("What it decides", "Inference proposes, determinism confirms", "Lesson from DSS", "What stays plain code") and 10 (the viewer's retraction of a supersession or contradiction; the first slice's links from shared use, and kinds in phase 3); foundation sections 2.2 (vectors), 2.4 (periods and ages), 2.5 (removal and shuffle), 3.3 (`pneuma-decide`, its draft table, "The abstain order is data" and its "Avoids" line; `pneuma-recall`, `get` of an id out of scope; the pastes not yet in recall), 5 (the crate's row of the test table), 5.4 (P1-P9, V1-V9, W1-W8, L1-L8 and N1-N7), 7.1 (F3.3a to F3.3f), 9 ("Only the first problem reported") and 12 (questions 5, 15, 17 and 19); [reason.md](reason.md), section 9 and readings 1, 32, 36 to 48, 51, 57 to 67; [grades.md](grades.md), sections 3 to 5 (the counted grade, the final grade and its `Standing`, question 5's sixth reading, and the recall state under the decay windows); [place.md](place.md), sections 2 and 7 (the default place, categories and open sets); [profile.md](profile.md), sections 2.1 and 2.2 (the `place-claim`, `turn`, `taint`, `act`, `supersession`, `contradiction`, `retraction` and `link` kinds, capture paths, session keys and pairs); [codes-and-walks.md](../spikes/codes-and-walks.md) (the shared depth by leading slots). DSS `packages/code-state/dss_code_state/resolver.py` (the latest claim per source by log position) is a source of the case shapes P3 and P6, never of code. Since Epic 43 the evidence store is the app's own, copied from CER at commit `015d60cd` (design 1; `NOTICE`): CER's `evidence-core`, `evidence-coordinate`, `evidence-log` and `evidence-store`, and their `evidence_*` paths, are this repository's `pneuma-evidence`, `pneuma-coordinate`, `pneuma-log` and `pneuma-store`, and CER is named only as where they came from.

**Files.**

| Path | What it holds |
|---|---|
| `tools/make_decide_vectors.py` | The generator. Before it writes anything it asserts, for every case of sections 3 to 7, the decision the case table claims: for the place set, each record's place in force with its source and claim, the "also" entries in force with their act and source, and each claim's state with the ids that decided it; for the evidence set, each use's and copy's outcome with the ids that decided it, and the items each record gains; for the standing set, each supersession's and contradiction's state with the ids that decided it, each record's standing, and the final grade the grades reference gives each record the case names; for the recall set, each record's result with the skip reasons that decided it, the abstain reason and every reason that applied, in the set's order; for the links set, each pair's state with the ids that decided it, and every pair written lower id first; for all five, every atom the run holds, nothing undecided, and every why-not answer. It asserts that the stored defaults come from the place set's type list; that P6 decides as P3 does and V9 as V1 does; that the evidence builder's tool kinds and capture paths are the profile's; that the standing builder's `thin_fact` is the grades generator's under each reading of question 5's sixth; that each list of a batch alone in every order up to 8 items and 2,000 seeded orders beyond, 64 seeded orders of every list at once, a reversal and seeded orders of every list of the set give the same facts, run, answers, decision and hash; that removing any one part of a set, 17 of the place set, 17 of the evidence set, 7 of the standing set, 19 of the recall set and 11 of the links set, changes some case; that each refusal gives exactly its problems and every code is some case's; that each changed `taint_sources` list changes the evidence set's hash and the taint events capture writes; that no recall decision reads the match or verify result of a record that is not an eligible match; that the recall cases give each abstain reason alone and each pair; that each abstain order written as the recall set's outranking pairs gives its own hash, first reason and order of reasons; that the links builder's shared depth is the codes-and-walks spike's; that no two first-slice places share a kind, and no links case with its places cut to their blocks writes `shared_kind` or forms a candidate of `confirm-by-shared-kind`; that `rules/` holds the six sets, every part of each changing some named case of its file, and the decay set parameters only; and that each decay window the recall builder reads, moved by one each way, gives its own hash and changes only the `state` facts of the recall cases U2 names, while `fade_every` and `period_secs` change none. Through `contract_checks`, `--check` also fails when the Code, State, Fact, Part, Evidence code, Evidence fact, Outcome, Evidence part, Standing code, Standing fact, Standing state, Standing case, Standing part, Recall code, Recall fact, Recall result, Abstain reason, Recall part, Links code, Links fact, Link state, Links part, Set or Decay window table differs from the reference. It runs in about a minute, most of it on the 40,320 orders of V7-beside-uses's eight records. |
| `tools/ref/decide.py` | The reference: the shipped sets read and compiled by `tools/ref/reason.py`, the removal and repair of section 1.3, the shared builders of section 2, the place set's facts, run and decision of section 3, the evidence set's facts, taint events, run and decision of section 4, the standing set's facts, `thin_fact`, run and decision of section 5, its grades from `tools/ref/grades.py`, the recall set's facts, run and decision of section 6, its skip states from `tools/ref/grades.py` under the decay set's windows, and the links set's facts, shared depth, run and decision of section 7. Standard library only. |
| `tools/ref/tests/test_decide.py` | Its unit tests, and the generator's contract checks against planted mistakes. |
| `spikes/vectors/decide/place.json` | P1-P11: a batch and its why-not queries; the facts, the run with its trace, the why-not answers and the decision, or the batch's refusal; P10, each part's removal. |
| `spikes/vectors/decide/evidence.json` | V1-V12: a batch and its why-not queries, V3-tool-kinds with the tool uses its taint events come from, V3-flag and V3-cleared with their variants; the facts, the run with its trace, the why-not answers and the decision, or the batch's refusal; V10, each part's removal; V12, the set's hash under each `taint_sources` list and the taint events capture writes under some. |
| `spikes/vectors/decide/standing.json` | W1-W10: a batch and its why-not queries; the facts, the run with its trace, the why-not answers and the decision, or the batch's refusal; W9, each part's removal. |
| `spikes/vectors/decide/recall.json` | L1-L12: a batch and its why-not queries; the facts, the run with its trace, the why-not answers and the decision, or the batch's refusal; L9, each part's removal; L11, the set's hash under each abstain order, with the abstain reason and reasons it gives over L8-all-five's facts. |
| `spikes/vectors/decide/links.json` | N1-N9: a batch and its why-not queries; the facts, the run with its trace, the why-not answers and the decision, or the batch's refusal; N8, each part's removal. |
| `spikes/vectors/decide/sets.json` | U1, the six shipped sets with each one's id, hash, parts by id, stages, parameters and removal case; U2, each decay window the recall builder reads moved by one either way, with the decay set's hash and the `state` facts of each recall case that changes. |
| `crates/pneuma-rules/tests/decide.rs` | Every case of `place.json`, `evidence.json`, `standing.json`, `recall.json` and `links.json` through `pneuma-rules`: the set's id and hash, the run and its trace, the why-not answers; the place and "also" entries the decision names as held atoms, and each claim's state from its candidate's fate; each use's and copy's outcome from its candidate's fate, and the items from the held atoms; each supersession's and contradiction's state from its candidate's fate, and each record's standing from the held atoms and the batch; each recall record's result from its candidate's fate and the held atoms, and the abstain reason and reasons from the held atom and the abstain candidates' fates; each pair's state from the held atoms and its confirming candidates' fates; P10's, V10's, W9's, L9's and N8's lints and changed cases; the taint events and hashes of V3-tool-kinds and V12; L11's hashes and abstain reasons; U1's sets, every part of each listed in its removal case; U2's hashes, and its changed facts run through the recall set. |
| `crates/pneuma-rules/tests/shipped.rs` | Reads the place cases from `place.json` (reading 1), the evidence cases from `evidence.json` (reading 13), the standing cases from `standing.json` (reading 35), the recall cases from `recall.json` (reading 39) and the links cases from `links.json` (reading 52) for its checks of every shipped set: removal, every order of every list, the claims and acts each case names, and the order of every pair a links case names; and that the hand list gives each set each change of section 8.4 its text allows. |
| `crates/pneuma-decide/src/` | The crate (section 9): `shipped.rs`, the six sets compiled in with their ids and hashes, the decay windows, the type list and the rule-set records; `read.rs`, the shared reading of section 2; `place.rs`, `evidence.rs`, `standing.rs`, `recall.rs` and `links.rs`, each set's builder, run and decision; `decision.rs`, the decision and its run stamp; `error.rs`, the refusal and error codes. |
| `crates/pneuma-decide/tests/vectors.rs` | D26 to D31: every case of the five files through the crate, a batch reversed and in the orders the every-order seam tries, the codes, the taint events and V12, L11, U1 and U2 recomputed; and X19's other half ([reason.md](reason.md), reading 55). |
| `crates/pneuma-decide/tests/shipped.rs` | D32 to D38: each hash against CER's `canon::digest`, a changed rule file refused, the decay windows, the type list, the rule-set records, the error codes, and the grades vectors' standing facts through the standing set. |
| `crates/pneuma-decide/tests/generated.rs` | D39 and D40: proptest properties over generated inputs, each decided batch in a seeded order and any batch with a part cut (reading 87); `generated.proptest-regressions` beside it keeps the cases proptest found. |
| `crates/pneuma-decide/tests/common/mod.rs` | The tests' shared readers: each vector file read twice, as values to compare and as CER values whose members keep their order to build from, and each decision written as the vectors write it. |
| `rules/place.toml` | The place set, final for the first slice (section 3.5). |
| `rules/evidence.toml` | The evidence set, final for the first slice (section 4.5). |
| `rules/standing.toml` | The standing set, final for the first slice (section 5.5). |
| `rules/recall.toml` | The recall set, final for the first slice, its abstain order as outranking data (sections 6.5 and 6.6). |
| `rules/links.toml` | The links set, final for the first slice, the shared-kind rule dormant (sections 7.2 and 7.5). |
| `rules/decay.toml` | The decay windows and the period, parameters only, final for the first slice (section 8.1). |
| `tools/hand_mutants.toml` | The hand list: section 8.4's entries, beside those of sections 3 to 7 and [reason.md](reason.md), "Mutants". |

Every seq and record id in these files is a JSON string.

## 1. The sets and their runs

### 1.1 The sets

Each shipped set is `rules/<name>.toml`, read by `reason.parse_toml` in Python and `pneuma_rules::parse_toml` in Rust, checked, and compiled to its id and hash ([reason.md](reason.md), sections 1, 2 and 6). Every decision names the set it came from, `{id, hash}`, so an event can be reproduced from the log seq and the rule version (design 9).

### 1.2 A case's record

For a batch, a builder writes the facts the set reads, sorted, and the engine runs them. A case's `expect` holds the facts, the run (held atoms, undecided records and trace, as [reason.md](reason.md)'s vectors write a run), the answer to each why-not query of its `input`, and the decision plain code reads from the run (sections 3.3, 4.3, 5.3, 6.3 and 7.3). Nothing of the decision is built apart from the run: plain code reads held atoms and candidates' fates, and never decides beside the set.

### 1.3 Removal

Every rule, overturn condition, conflict and outranking pair of a set must change some case (design 9, "Lesson from DSS"; foundation 2.5). For each part in `reason.parts` order, P10, V10, W9, L9 and N8 give the lints of its plain removal and the names of the cases whose held atoms, undecided records or error the set without it changes. A removal the checker refuses runs on its repair, as `shipped.rs` makes it ([reason.md](reason.md), reading 62): a rule's removal keeps the outranking the set completed to among the rules left; a conflict whose rivals no outranking then decides may stay undecided; a derived predicate no rule concludes any longer is given; and a conflict naming such a predicate goes. No part changes no case.

### 1.4 Order

No order changes a decision. Each list of a batch alone, the items of a batch at their fixed seqs included, in every order when it has up to 8 items and in 2,000 seeded orders otherwise (foundation 2.5), 64 seeded orders of every list at once, as [reason.md](reason.md), reading 32, takes for a set's lists, and a reversal and 4 seeded orders of every list of the set leave the facts, the run with its trace, the why-not answers, the decision and the set's hash as written. The longest lists the cases hold are V7-beside-uses's 8 records and L7-none-verified-every-skip's 7, so every list of every case is tried in every order alone. `shipped.rs` takes the same cases through its own orders of the set's lists and the facts ([reason.md](reason.md), reading 32).

### 1.5 Tests

- **D1.** `decide.rs`: each set has the id and hash every decision names, and each case's facts run through `pneuma-rules` to the run, trace included, and the why-not answers the reference engine gave. The hash is checked apart from the runs, and each set with its limits raised by one, another hash, still runs every case as written, so a set's run test compares only what the set decides and a hand mutant naming it is killed by a case's run.
- **D2.** `decide.rs`: P10's, V10's, W9's, L9's and N8's lints, and their changed cases, recomputed on each part's repair.
- **D3.** `shipped.rs`: every order of the rules, overturn conditions, conflicts, outranking pairs and facts, and every list at once, on the place, evidence, standing, recall and links cases.

## 2. The shared fact builders

### 2.1 Values

A record id, a claim's included, is `sha256:` and 64 lowercase hex. A seq is a decimal string without a leading zero, compared as a number, of at most 2^53 − 1, as every number of the profile is ([profile.md](profile.md), section 3.1); a longer or larger one is `bad-input` at its member, and so is a count, period or tick count past its own bound, however many digits it has (reading 72). A session key is 32 lowercase hex ([profile.md](profile.md), section 2.2). A place is a category as [place.md](place.md) writes it (`b2`, `b7`, `b12-s3`), never the core.

### 2.2 Log order

`later(items)` gives every pair (earlier, later) of the items, each a seq and an id, in which the second has the greater seq, comparing seqs as numbers: seq 10 is later than seq 9 though its text sorts first (P3-three). Log position is time (design 9), so every set that reads "a later act" reads these pairs, never a clock.

### 2.3 Refusals

A builder refuses a batch whole, with every problem it finds, each a code and a JSON pointer into the batch, in reading order: the batch's members in the order section 3.1, 4.1, 5.1, 6.1 or 7.1 lists them, each list in its order, and within each object its unknown members, then its missing ones, then each member's own problems in the order that section lists them, a problem that compares two members coming after both (reading 9). A refused batch gives no facts and no run. The Code table gives the place builder's meanings; the evidence builder gives five of its codes, with the meanings of section 4.1, the standing builder seven, with those of section 5.1, the recall builder four, with those of section 6.1, and the links builder five, with those of section 7.1.

| Code | Meaning | Case |
|---|---|---|
| `bad-input` | A member unknown or missing, a value not of its form, a seq above 2^53 − 1, a claim with two addresses or a model's with none, a person's claim with a session or a model's without one, a model's claim past its record's 256th, or an open entry that is a mode or repeated | P11-bad-input-member |
| `repeated-id` | An id a record or claim of the batch already has | P11-repeated-id |
| `repeated-seq` | A seq a claim or retraction of the batch already has | P11-repeated-seq |
| `after-read` | A seq after the run's | P11-after-read |
| `unknown-record` | A claim of a record the batch does not hold | P11-unknown-record |
| `unknown-claim` | A retraction of a claim the batch does not hold | P11-unknown-claim |
| `retraction-before-claim` | A retraction at a seq before its claim's | P11-retraction-before-claim |
| `bad-also` | An "also" entry repeated, or the address beside it | P11-bad-also-repeated |

### 2.4 The stored default

`stored_default(set, parts, open)`, `Shipped::stored_default(parts, open)` in Rust, gives the default place and "also" entries a capture stores for a record of these parts, under the open set then in force, by the place set's type list ([place.md](place.md), section 2; [reason.md](reason.md), reading 41). A batch carries each record's stored default; no run recomputes it (reading 7). The vectors build each from its parts with no pair or trio open, the first slice's state: a text gives `b1` and an image `b2`.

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

A record holds at most 256 model claims, of any session and whatever their state; each one past its 256th, in list order, is `bad-input` at its `record`. A batch may name several records, and each decides as the batch of that record alone would, since plain code runs the place set once per record (reading 73).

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

An evidence batch is `{read_seq, records, earlier, uses, copies, counted, taints, cleared}`, all as of `read_seq`:

- `read_seq`: the run's seq. Every seq of the batch is at or before it, and no two records, taint events or clearings share one.
- `records`: the batch's own records, the replies its uses start from and the copies it adds, each `{id, seq, kind, verifies, path?, session?, family?}`. `kind` is `turn`, `note`, `decision` or `supersession`; `verifies` is whether the record verifies at the write of the replies that use it (design 3; [reason.md](reason.md), reading 59). A turn has its capture `path` ([profile.md](profile.md), section 2.1) and its `session`; a record a model writes has no path, and a `session` only where the capture path supplies one (reading 16). `family` is the oldest known ancestor of the record's session's reported parents, given when it is another session ([state.md](state.md), reading 57).
- `earlier`: the records of the log the batch's uses and copies name, of the same form.
- `uses`: each `{reply, record, how}`, a record of the batch's own, `reply`, that quotes (`quote`) or cites by id (`id`) `record`, any record of the batch. Plain code finds each match by the set's quote rule and compare normalisation ([match.md](match.md)); a quote and an id of one record are two uses.
- `copies`: groups of turns equal in bytes after the set's witness normalisation, each of two to 128, a turn in at most one group: the log's witness events and the batch's own matches. Where more turns are equal, plain code lists every turn of the batch's own, the two earliest of the log's of each capture path, then the log's earliest others, 128 in all, as `copy_group` does, so each pair of two listed turns has the facts it has in the whole group (reading 74).
- `counted`: each `{record, session}`, a later citation of `record` by a reply of `session`'s family that this set admitted in the log (reading 90).
- `taints`: the log's taint events, each `{session, seq, source, from?}` (4.2). A model's flag, `source` `flag`, has `from`, the seq of the turn it flagged, at or before its own; no other source has one (reading 88).
- `cleared`: the person's clearings of a record's taint, each `{record, seq}`, the record one of the batch's (reading 89).

The builder refuses a batch with every problem, in reading order (2.3), and gives five of the codes:

| Evidence code | Meaning | Case |
|---|---|---|
| `bad-input` | A member unknown or missing, a value not of its form, a seq above 2^53 − 1, a turn without a path or session, a model-written record with a path, a use of the reply itself or repeated, a group of fewer than two turns or more than 128, or naming a record that is no turn or is in another group, a `counted` entry repeated, a flag without `from`, a `from` on another source or after its flag's seq | V11-bad-input-member |
| `repeated-id` | An id another record of the batch has | V11-repeated-id |
| `repeated-seq` | A seq another record, taint event or clearing of the batch has | V11-repeated-seq |
| `after-read` | A seq after the run's | V11-after-read |
| `unknown-record` | A use, copy, `counted` entry or clearing naming a record the batch does not hold, or a use whose reply is not the batch's own | V11-unknown-record |

### 4.2 The facts

| Evidence fact | Arguments | Written when |
|---|---|---|
| `quote_match` | reply, record | for each use by quote |
| `id_match` | reply, record | for each use by id |
| `verified` | record | for each record a use names that verifies |
| `copy_match` | reply, copy | for each ordered pair of two turns of a group, at least one of them the batch's own |
| `same_path` | reply, copy | for each such pair whose turns have one path |
| `repeat_path` | reply, copy | for each such pair where a third turn of the group has the copy's path and an earlier seq than the copy |
| `session_tainted` | record | for each record whose session has a taint event at an earlier seq, or a flag whose `from` is at or before the record's seq |
| `taint_cleared` | record | for each record `cleared` names |
| `not_captured` | record | for each turn by `paste` or `import`, the person's copy |
| `model_written` | record | for each note, decision and supersession |
| `already_counted` | record, reply | for each use whose reply's family, or session when it has none, `counted` holds with the record, or whose record a captured turn of that family uses at an earlier seq in the batch (reading 90) |
| `unmatched_paste` | record | for each turn by `paste` or `import` whose group holds no captured turn, or that is in no group |

`session_tainted` gives `tainted(record)` by the default rule `taint-of-session`, which the overturn condition `cleared` overturns on `taint_cleared`; the overturn condition `tainted` reads that conclusion, in the second stage (reading 89). A captured turn is one the app captured itself: by a hook, a transcript or a card, never by the person's paste or import (design 5, "the app's own capture is not one" and "Capture cards"). `copy_match` leaves out the pairs of the log's turns alone, which an earlier run decided.

**Taint.** Capture writes the taint events. `taint_events(set, tools)` gives those for a session's tool uses, each `{session, seq, kind}` with `kind` one of the set's enum `tool`: one event `{session, seq, source}`, `source` the kind, for each use whose kind the set's `taint_sources` lists, and none for any other kind, so the list is the one place that says which tools bring outside content; F8.1c's `ToolUsed` writes them in Rust ([capture.md](capture.md), section 9). The shipped list is `web-fetch`, `web-search` and `outside-tool`; `shell`, `file-read` and `file-edit` are left out (reading 19). A `received` event is recall's, for a session that receives a tainted record in `hits[]` or from `get` (design 7, "Taint"). A `flag` event is a model's `flag_turn` on a turn of its own session, and taints from that turn on, the turn included (reading 88). A record is tainted when its session has a taint event at an earlier seq, or a flag of it or of an earlier turn: taint lasts to the session's end, and only the person's clearing of that record lifts it (readings 17 and 89).

### 4.3 The decision

The decision is `{set, uses, copies, items}`:

- `uses`: for each use, in log order of its reply, then by record, a quote before an id: `{reply, record, how, citation, later_citation, quote_constraint?}`, each the outcome of the conclusion the use gives, `citation(reply, record, how)` by `cite-by-<how>`, `later_citation(record, reply, how)` by `used-by-<how>` and, for a quote, `quote_constraint(record, reply)` by `quote-adds-constraint`.
- `copies`: for each pair `copy_match` names, in log order of the reply and then the copy: `{reply, copy, witness}`, the outcome of `witness(reply, copy)` by `copy-witnesses`.
- `items`: for each record that gains any, by id, `{record, gains}`, `gains` the items the held conclusions give it, one name per item, its links first, then its constraint items, then its adaptation (reading 28):

| Conclusion | Items | Case |
|---|---|---|
| `citation(x, y, quote)` | a link and a constraint item to x | V1 |
| `citation(x, y, id)` | a link item to x | V2 |
| `later_citation(y, x, quote)` | a link and a adaptation item to y | V1 |
| `later_citation(y, x, id)` | a link item to y | V2 |
| `quote_constraint(y, x)` | a constraint item to y | V1 |
| `witness(r, w)` | a constraint item to r | V7 |

So a verified quote gives link and constraint to both records and adaptation to the used one, and an id alone a link to each (design 5). The person's copy, the adaptation half of a paste, is no conclusion here: plain code counts it with the person's other acts ([reason.md](reason.md), reading 58). F8.2 adds the items to each record's factors at turn close (reading 28).

### 4.4 Outcomes

A conclusion's outcome is its candidate's fate in the run's trace. Every use gives its match, so a conclusion with no candidate lacks only the used record's verify result.

| Outcome | Meaning | Case |
|---|---|---|
| `admitted` | Held: its items count | V1 |
| `outranked` | Outranked, `by` naming the rules that outranked it: an id beside a quote of the same record | V1-and-id |
| `refused` | Overturned, `by` naming every overturn condition that matched | V3 |
| `not-verified` | No candidate: the used record does not verify at the reply's write | V2-unverified |

### 4.5 The set, final

`rules/evidence.toml` is final for the first slice with the rules F1.5 drafted and gate A's audits settled: 6 rules, 7 overturn conditions, 2 conflicts and 2 outranking pairs, in one stage. F8.1c made taint a conclusion, `tainted` by the default rule `taint-of-session`, and added the overturn condition `cleared`, the person's clearing of a record's taint: 7 rules, 8 overturn conditions, 2 conflicts and 2 outranking pairs, in two stages, a new version of the set under its id with a new hash (reading 89). F3.3b changed only its comments, so every case of this section held on the set as gate A left it, with its hash; F3's milestone review then added the reply's own citation, `cite-by-quote` and `cite-by-id`, to the targets of `tainted` and `not-captured` (reading 23), which gave the set a new hash and changed V3, V4 and their variants. Its parameter `taint_sources` is an enum list over its enum `tool`, the tool kinds a hook reports; the set's hash covers it, so a changed list is a new version of the set (V12), and two orders of one list are one set. No rule reads a parameter: plain code reads `taint_sources` when it writes taint, and `min_words`, `max_other`, `compare_norm` and `witness_norm` when it finds matches; the state fold counts repeats once per record per day by the profile's `day_of`, and `load` refuses a set whose `day_secs` is not that day's 86,400 seconds (reading 69). The set reads no grade, so no rule of it reads `Graded::capped` ([grades.md](grades.md), section 4.4).

### 4.6 Tests

- **D8.** `decide.rs`: each evidence case's facts run through `pneuma-rules` to its run, trace included, and its why-not answers; each use's and copy's outcome is its candidate's fate in the Rust run's trace (4.4); the items are those the held atoms give (4.3); V10's lints and changed cases; each V11 code is the Evidence code table's.
- **D9.** `decide.rs`: V3-tool-kinds' taint events and V12's are the tool uses whose kind the set's `taint_sources` lists; each V12 list, written into the set's text, gives the set its hash, the shipped list and its reordering the shipped hash and every other list another.
- **D10.** `shipped.rs`: every order of the set's lists and the facts, and removal, on the evidence cases.
- **D11.** `test_decide.py`: the builder writes each fact of 4.2 and no other; `taint_events` and a tool kind outside the enum; each refusal code and a batch with several problems; a copy group's bound and `copy_group`'s cut (reading 74).
- **D11a.** `decide.rs` and `shipped.rs` on V3-flag and V3-cleared and their variants: a flag taints its own session from the flagged turn, the turn included, and no other session; a clearing lifts the record's own taint by `cleared` and leaves another record's (readings 88 and 89).

## 5. The standing set

### 5.1 The batch

A standing batch is `{read_seq, records, contradictions, retractions, taints}`, all as of `read_seq`, for one recount:

- `read_seq`: the run's seq. Every seq of the batch is at or before it, and no two records, contradictions, retractions or taint events share one.
- `records`: each `{id, seq, kind, target?, session?, cap?, counts}`: the supersessions, the notes that contradict, the records they name, and any other record the recount grades. `kind` is `turn`, `note`, `decision` or `supersession`. A turn has its `session` and no `target` or `cap`; a record a model writes has its `cap`, and a `session` only where the capture path supplies one (reading 16); a supersession has its `target`, another record of the batch, and no other kind has one (reading 38). `cap` is whether the model-written cap still holds, no item having been counted for the record since its write (design 5; reading 33). `counts` holds the record's counts as of `read_seq` (reading 36), each a decimal of at most 2^32 − 1, and the adaptation members together at most that, since adaptation is one count ([grades.md](grades.md), section 1.2): `intact`, `linked` and `constraint`, then adaptation by the act or fact that gives it, `setting`, `next-prompt`, `copy`, `open`, `attach` and `quoted-later-citation` (reading 30).
- `contradictions`: each `{id, seq, note, target}`, the profile's `contradiction` event: a note's citation of `target` marked `contradicts` (design 6), `note` a note of the batch and `target` another of its records. A note contradicts a record at most once (reading 34).
- `retractions`: each `{seq, of}`, the person's retraction of the supersession record or the contradiction `of` (design 10).
- `taints`: the log's taint events, each `{session, seq, source, from?}`, `source` one of the evidence set's tool kinds, `received` or `flag`, and a flag's `from` as in 4.1 (4.2; reading 88).

The builder refuses a batch with every problem, in reading order (2.3), and gives seven of the codes:

| Standing code | Meaning | Case |
|---|---|---|
| `bad-input` | A member unknown or missing, a value not of its form, a seq above 2^53 − 1, a count above 2^32 − 1 or adaptation counts that sum above it, a turn with a cap or a target or without a session, a model-written record without a cap, a target on a record that is no supersession or naming the supersession itself, a contradiction whose note is no note or whose target is its note, a note contradicting one record twice | W10-bad-input-member |
| `repeated-id` | An id another record or contradiction of the batch has | W10-repeated-id |
| `repeated-seq` | A seq another record, contradiction, retraction or taint event of the batch has | W10-repeated-seq |
| `after-read` | A seq after the run's | W10-after-read |
| `unknown-record` | A supersession's target, or a contradiction's note or target, that the batch does not hold | W10-unknown-record |
| `unknown-claim` | A retraction of no supersession record or contradiction of the batch | W10-unknown-claim |
| `retraction-before-claim` | A retraction at a seq before its supersession's or contradiction's | W10-retraction-before-claim |

### 5.2 The facts

The maker of a supersession is its own record, which `record_supersession` writes with its target, and of a contradiction its note (reading 38).

| Standing fact | Arguments | Written when |
|---|---|---|
| `supersedes` | supersession, target | for each supersession record |
| `contradicts` | note, target | for each contradiction |
| `maker_established` | maker | for each maker whose own count gives Established or better: its counted grade with adaptation from its `copy` and `attach` counts alone (reading 29) |
| `tainted` | record | for each record whose session has a taint event at an earlier seq, as in 4.2 |
| `retracted` | maker, target | for each retraction, the pair of the supersession or contradiction it names ([reason.md](reason.md), reading 63) |
| `thin` | record | for each record whose grade, counted and capped, is Thin (5.5; reading 37) |

**The maker's own count.** Design 5 tests a maker's own count "as of the previous seq, before any demotion": the builder reads it from the counts the batch carries, as of `read_seq`, and never from a grade a recount gave, so a maker that is itself superseded still stands on its own count (W3-chain; [reason.md](reason.md), reading 48). Every maker is a model's in the first slice, so its adaptation counts only the person's copies and attaches of it (reading 29). One copy beside one constraint item gives constraint-and-adaptation 2, level 1, and does not lift it (W7-copy-only); a copy and an attach, or copies on two days, do (W7-after, W7-copies-two-days); the project setting, the next prompt, an opening and a later quoted citation count toward its grade but not its standing (W7-before). It also needs three link items, as every Established count does.

### 5.3 The decision

The decision is `{set, supersessions, contradictions, records}`:

- `supersessions`: for each supersession record, in log order, `{supersession, target, state, by}`, from the candidate of `supersession-stands` for its pair (5.4).
- `contradictions`: for each contradiction, in log order, `{contradiction, note, target, state, by}`, from the candidate of `contradiction-stands` for its pair.
- `records`: for each record, by id, `{record, cap, demoted, disputed}`, the `Standing` that `pneuma-grade`'s final grade takes ([grades.md](grades.md), section 4.1): `cap` the batch's, and `demoted` and `disputed` whether the run holds `demoted(r)` and `disputed(r)`.

The decision names no grade (reading 31). The generator gives each record's counted grade and standing to the grades reference's `final_grade` and asserts the final grade the case table names: a standing supersession takes an Established target to Disputed (W1) and a Thin one to Collapsed (W5-superseded), one step in all however many stand (W4), and a standing contradiction marks a Thin target Disputed (W5).

### 5.4 Standing states

A supersession's or contradiction's state is its candidate's fate in the run's trace. Every supersession and contradiction gives its fact, so a pair with no candidate lacks only its maker's own count (reading 32).

| Standing state | Meaning | Case |
|---|---|---|
| `stands` | Held: a supersession demotes its target, and a contradiction marks a Thin target that no standing supersession demotes | W1 |
| `refused` | Overturned, `by` naming every overturn condition that matched, `tainted` and `retracted` | W8 |
| `not-established` | No candidate: the maker's own count is below Established | W2 |

### 5.5 The set, final

`rules/standing.toml` is final for the first slice with the rules F1.5 drafted and gate A's audits settled: 4 rules, 2 overturn conditions, 1 conflict and no outranking pair, in 2 stages. F3.3c changes only its comments, so every case of this section holds on the set as gate A left it and its hash is unchanged. No rule reads a parameter, and the set has none.

The set reads one grade, through `thin(t)`, and that fact is the one switch of question 5's sixth reading ([grades.md](grades.md), section 4.4). The builder's `thin_fact` writes it from the grade counted and capped, `Graded::capped`, under reading 6, the owner's choice (`docs/decisions.md`, 2026-12-07), so a capped record counted Established or Thin is marked (W5-capped, W5-capped-thin). The generator checks `thin_fact` against the grades generator's under all three readings and reruns every standing case under each; the Standing case table lists the cases whose final grade a stricter reading changes, each with that grade under the three:

| Standing case | Reading 6 (chosen) | Lowest level before the cap | The cap wins |
|---|---|---|---|
| `W5-capped` | `disputed` | `thin` | `thin` |
| `W5-capped-thin` | `disputed` | `disputed` | `thin` |

Where its grade changes, a case also loses `thin(t)` from its facts and `disputed(t)` from its run, and its contradiction still stands. No other case changes: every other record a contradiction names is a turn, which has no cap.

### 5.6 Tests

- **D12.** `decide.rs`: each standing case's facts run through `pneuma-rules` to its run, trace included, and its why-not answers; each supersession's and contradiction's state is its candidate's fate in the Rust run's trace (5.4); each record's `demoted` and `disputed` are the held atoms, and its `cap` the batch's (5.3); W9's lints and changed cases; each W10 code is the Standing code table's.
- **D13.** `shipped.rs`: every order of the set's lists and the facts, and removal, on the standing cases.
- **D14.** `test_decide.py`: the builder writes each fact of 5.2 and no other; the maker's own count from its copies and attaches alone; `thin_fact` under the three readings; each refusal code and a batch with several problems.

## 6. The recall set

### 6.1 The batch

A recall batch is `{read_seq, now, open, query, records}`, for one query, all as of `read_seq`:

- `read_seq`: the run's seq. Every record's seq is at or before it, and no two records share one.
- `now`: the run's period, that of the clock the caller passes (foundation 2.4), a decimal of at most 2^53 − 1 (reading 41).
- `open`: the pairs, trios and kinds open as of `read_seq`, as in 3.1: no mode, and none twice (reading 6).
- `query`: `{place?, includes?, out_of_scope, unknown_terms}`: the query's `place` and `includes` as the caller gave them, strings, and two results of plain code's checks, `out_of_scope`, whether the query names a scope the caller cannot read, and `unknown_terms`, whether step 2's lookup met a term the index does not know (design 7, steps 1 and 2; reading 40).
- `records`: each `{id, seq, kind, path?, matched?, written, grade, ticks, erased, withdrawn, in_scope, matches, verifies}`, a record the search reached. `kind` and `path` are as in 4.1: a turn has its capture path and a record a model writes has none. `matched` is on a turn by `paste` or `import` alone: whether the log matched it to a capture by another path (reading 43). `written` is its write period, at or before `now`; `grade` its final grade as of `read_seq`, `collapsed`, `thin`, `disputed`, `established` or `durable`; `ticks` its fade ticks as of `now`, a decimal of at most 2^53 − 1 ([grades.md](grades.md), section 5); `erased` whether an erasure names it; `withdrawn` whether the person's withdrawal of it is in force (reading 91). The last three are plain code's checks of it: `in_scope`, within the caller's read scope; `matches`, the query's place, mode and known terms match it; `verifies`, it verifies against the newest checkpoint or by the hash chain from it (design 7, steps 1, 3 and 6; reading 40).

The builder refuses a batch with every problem, in reading order (2.3), and gives four of the codes:

| Recall code | Meaning | Case |
|---|---|---|
| `bad-input` | A member unknown or missing, a value not of its form, a seq, period or tick count above 2^53 − 1, an open entry that is a mode or repeated, `matched` on a record that is no paste or import or missing from one, a path on a record a model writes | L10-bad-input-member |
| `repeated-id` | An id another record of the batch has | L10-repeated-id |
| `repeated-seq` | A seq another record of the batch has | L10-repeated-seq |
| `after-read` | A seq after the run's, or a write period after `now` | L10-after-read |

### 6.2 The facts

| Recall fact | Arguments | Written when |
|---|---|---|
| `in_scope` | record | for each record within the caller's read scope |
| `state` | record, state | for each state recall skips the record for, every one that holds (reading 44): `collapsed`, `rolled-off`, `expired` or `faded`, `pneuma-grade`'s recall state of its grade at age `now` − `written` with its ticks, under the decay set's windows (reading 41); `unmatched-paste` for a paste or an import not matched (reading 43); `erased`; `withdrawn` (reading 91) |
| `matches` | record | for each record the query matches |
| `verified` | record | for each record that verifies |
| `out_of_scope` | none | when the query names a scope the caller cannot read |
| `unknown_place` | none | when the query's place is no category, the core, or a category not open as of `read_seq`, or its `includes` is no mode (reading 42) |
| `unknown_terms` | none | when the query holds a term the index does not know |

**The windows' edges.** Under the decay set's windows, Thin is in recall at age 0 and rolled off at 1 (L2-age-0, L2), Disputed in at 1 and expired at 2 (L3-age-1, L3), Established in with 2 ticks and faded with 3 (L4-two-ticks, L4), Durable in at every age and tick count (L4-durable), and Collapsed never (L1), as [grades.md](grades.md)'s T10 has them.

### 6.3 The decision

The decision is `{set, records, abstain, reasons}`:

- `records`: for each record, by id, `{record, result, by}`, from the candidate of `eligible` for it (6.4).
- `abstain`: the reason of the one `abstain` atom the run holds, or null when a hit survives.
- `reasons`: every abstain reason that applied, each one the run formed a candidate for and did not overturn: the held one first, then the rest by how many reasons outrank each, as the trace's `outranked_by` gives it, so the list follows the set's outranking data and nothing in the decision holds an order (6.5; reading 46). Empty when a hit survives.

`pneuma-recall` (F4.5) answers a query with `abstain` and, as its `why_not`, `reasons` (design 7, step 8).

### 6.4 Record results

A record's result is its `eligible` candidate's fate in the run's trace, and whether the run holds `hit(r)`.

| Recall result | Meaning | Case |
|---|---|---|
| `hit` | Held eligible, and the run holds `hit(r)`: it matches and verifies | L1 |
| `eligible` | Held eligible, and no hit: it does not match, or does not verify | L7-none-verified |
| `skipped` | Overturned, `by` naming every skip reason that matched | L1 |
| `out-of-scope` | No candidate: the record is outside the caller's read scope, `in_scope` being the one fact `eligible` reads (reading 45) | L7-record-out-of-scope |

The decision never reads a record's match or verify result where the record is not an eligible match: the generator flips `matches` and `verifies` of every skipped or out-of-scope record, and `verifies` of every eligible record that does not match, and the decision stays as written (reading 47).

### 6.5 The abstain order

The first slice's order is design 7's proposed one, question 15's default (`docs/decisions.md`, 2026-12-06), and the set holds it as data: the conflict `abstain-first` keeps one `abstain` per query, and four outranking pairs, which the engine completes transitively, rank the five rules under it (reading 48). Each reason alone gives itself, beside no-match where it is another; each pair of the first four gives the earlier (L8); all five give the first and list every one in order (L8-all-five).

| Abstain reason | Applies when | Case |
|---|---|---|
| `out-of-scope` | The query names a scope the caller cannot read | L7-out-of-scope |
| `unknown-place` | The query's place or mode is unknown (6.2) | L7-unknown-place |
| `unknown-terms` | The query holds a term the index does not know | L7-unknown-terms |
| `none-verified` | An eligible record matches, and no hit survives | L7-none-verified |
| `no-match` | No hit survives: it has no condition, so it applies to every query that abstains ([reason.md](reason.md), reading 50) | L7-no-match |

L11 writes six orders as the set's outranking pairs: as shipped, reversed, and each one swap of neighbours away. Every order but the shipped one gives the set another hash, and over L8-all-five's facts, where every reason applies, each gives its own first reason and lists the reasons in its own order. So a changed order is a new version of the set, which every decision names by its hash, and never a code change (foundation 3.3).

### 6.6 The set, final

`rules/recall.toml` is final for the first slice with the rules F1.5 drafted and gate A's audits settled: 7 rules, 7 overturn conditions, 1 conflict and 4 outranking pairs, in 3 stages. F3.3d changes only its comments, so every case of this section holds on the set as gate A left it and its hash is unchanged. No rule reads a parameter, and the set has none; the windows the builder reads are the decay set's.

The set reads no grade: the builder takes each record's final grade as given and turns it into a state. Question 5's sixth reading reaches recall only through that final grade, which the standing set's `thin(t)` decides, so the switch stays that one fact ([grades.md](grades.md), section 4.4; reading 51).

### 6.7 Tests

- **D15.** `decide.rs`: each recall case's facts run through `pneuma-rules` to its run, trace included, and its why-not answers; each record's result and `by` are its `eligible` candidate's fate in the Rust run's trace and the held `hit` atoms, and `abstain` and `reasons` the held `abstain` atom and the abstain candidates' fates (6.3, 6.4); L9's lints and changed cases; each L10 code is the Recall code table's.
- **D16.** `decide.rs`: each L11 order, written into the recall set as its outranking pairs and rendered as a set's text, which the crate loads, checks and compiles, gives the case's hash, and over L8-all-five's facts its abstain reason and reasons; the shipped order is `rules/recall.toml`'s own pairs.
- **D17.** `shipped.rs`: every order of the set's lists and the facts, and removal, on the recall cases.
- **D18.** `test_decide.py`: the builder writes each fact of 6.2 and no other; each skip state at the windows' edges and every state that holds; `unknown_place` for each form of place and mode; the decision's results and reasons read from the trace; each refusal code and a batch with several problems.

## 7. The links set

### 7.1 The batch

A links batch is `{read_seq, records, links, moves, proposed, uses, joint_uses, taints}`, the pairs of one idle pass and what the log holds of their records, all as of `read_seq` (reading 53):

- `read_seq`: the run's seq. Every seq of the batch is at or before it, and no two records, link events, moves, joint uses or taint events share one.
- `records`: each `{id, seq, kind, place, session?}`, a record the batch's pairs, uses or joint uses name. `kind` is as in 4.1; a turn has its `session`, and a record a model writes one only where the capture path supplies it (reading 16). `place` is the record's place in force as of `read_seq`, the place set's decision read from the log: a category, never the core (2.1).
- `links`: the log's latest link event of each pair it holds one for, `{records, seq, state}`: `records` the pair's two records, in either order, and `state` the profile's `confirmed`, `proposed` or `retired` ([profile.md](profile.md), section 2.2). A pair whose latest event is `confirmed` is a link in force ([reason.md](reason.md), reading 51).
- `moves`: each `{record, seq}`, a change of the record's place in force in the log (reading 56).
- `proposed`: the pairs plain code proposes in this pass, each two records in either order, never a link in force (reading 54).
- `uses`: each `{reply, record}`, a verified use the log holds between two records of the batch: `reply` quotes `record` or cites it by id, and `record` verifies (reading 58).
- `joint_uses`: each `{seq, records}`, an act of the person's that uses two or more records of the batch together, such as attaching them to one prompt, with those records (reading 59).
- `taints`: the log's taint events, each `{session, seq, source}`, as in 5.1.

The builder takes every pair in either order and writes it with the lower record id first, by the bytes of the ids ([reason.md](reason.md), reading 67), so the order of a pair's two records, like that of any list, changes nothing (1.4). It refuses a batch with every problem, in reading order (2.3), and gives five of the codes:

| Links code | Meaning | Case |
|---|---|---|
| `bad-input` | A member unknown or missing, a value not of its form, a seq above 2^53 − 1, a turn without a session, a pair that is not two records or names one twice, a link event of a pair another one names, a pair proposed twice or a proposal of a link in force, a use of the reply itself or repeated, a joint use of fewer than two records or naming one twice | N9-bad-input-member |
| `repeated-id` | An id another record of the batch has | N9-repeated-id |
| `repeated-seq` | A seq another record, link event, move, joint use or taint event of the batch has | N9-repeated-seq |
| `after-read` | A seq after the run's | N9-after-read |
| `unknown-record` | A link event, move, proposal, use or joint use naming a record the batch does not hold | N9-unknown-record |

### 7.2 The facts

Every pair is written with the lower record id first ([reason.md](reason.md), reading 67).

| Links fact | Arguments | Written when |
|---|---|---|
| `proposed` | record, record | for each pair `proposed` lists, and for each link in force one of whose records moved since its confirmation, proposed again with its current facts (reading 55) |
| `verified_between` | record, record, record | for each use, the pair of its reply and its record, and third the reply, the one of the two that quotes or cites the other ([reason.md](reason.md), reading 60) |
| `joint_use` | record, record | for each pair `proposed` names whose two records a joint use names (reading 59) |
| `shared_kind` | record, record | for each pair `proposed` names whose places in force share a depth of 2 or more (reading 60) |
| `in_force` | record, record | for each pair whose latest link event is `confirmed` |
| `moved` | record, record | for each pair the log holds a link event for, whatever its state, one of whose records moved at a later seq than that event (reading 56) |
| `tainted` | record | for each record whose session has a taint event at an earlier seq, as in 4.2 |
| `model_written` | record | for each note, decision and supersession |

**The shared depth.** `shared_depth(a, b)` gives design 7's shared-category depth of two places from their paths, each a block and up to two kind slots: two different paths share their leading slots, 0, 1 or 2, and one path shares all the slots it has. Design 9 keeps it in plain code, so the set reads only its result, `shared_kind`, and never a path. Two places share a kind at a depth of 2 or more: their block and their first kind slot (N7-kind), or one kind path itself (N7-same-kind). Two kinds of one block share 1 (N7-kind-apart), and a mode with itself 1, so a shared mode alone confirms nothing (N7-modes; design 5). The generator checks `shared_depth` against the codes-and-walks spike's depth by leading slots over every pair of 62 paths, the 26 blocks among them. In Rust, `shared_depth::both_shared_depths_agree_on_every_ordered_pair_of_paths` (`pneuma-synth`) asks the crate's `shared_depth` and `pneuma-depth`'s for the depth of every ordered pair of the 18,278 paths, a path with itself included, and fails at the first pair they give different depths for. It lists the paths itself, slot by slot, and checks that it listed 18,278 of them and compared 334,085,284 pairs. It runs in release builds, and a debug run skips it.

**Dormant.** No first-slice place has a kind (design 7): every one is a block, a mode, pair or trio, and no two blocks share a depth of 2, so the builder writes no `shared_kind` from first-slice places and the rule `confirm-by-shared-kind` never fires on them (reading 61). The generator checks every pair of the 26 blocks, and reruns every case with each record's place cut to its block: none writes `shared_kind`, and none forms a candidate of `confirm-by-shared-kind`. The cases that confirm by a shared kind use synthetic kind paths, `b12-s3`, `b12-s3-s5` and `b14-s2-s1` among them.

### 7.3 The decision

The decision is `{set, links}`: for each pair the run decides, by pair, `{pair, state, by}`, from the run's `confirmed` and `retired` atoms and the candidates of the three confirming rules (7.4). The pairs a run decides are those its `proposed` facts name: the pairs plain code proposed, and the links in force that moved. A link in force that did not move, a pair whose latest event is `retired` or `proposed` with no proposal in the batch, and a pair nobody proposed, are not decided (N5-unmoved, N5-retired, N4-unproposed). The missing facts of a pair that stays proposed are the why-not answers of its confirming rules (N4; reading 62).

### 7.4 Link states

A pair's state is the held atom the run gives it, or else its confirming candidates' fates in the run's trace.

| Link state | Meaning | Case |
|---|---|---|
| `confirmed` | The run holds `confirmed(a, b)`, `by` naming each rule with a candidate that held: a new link, or a moved link in force that a checked fact still confirms, which stays | N1 |
| `refused` | Every candidate of a confirming rule overturned, `by` naming every overturn condition that matched | N3-first |
| `proposed` | No candidate: no confirming fact holds, so the pair stays proposed | N4 |
| `retired` | The run holds `retired(a, b)`: a link in force that moved and that no checked fact confirms any longer, `by` naming `retire-after-move` | N5 |

A moved link in force is either `confirmed` or `retired`, never `refused` or `proposed`: `retire-after-move` reads it, and only a held confirmation outranks that rule ([reason.md](reason.md), reading 51).

### 7.5 The set, final

`rules/links.toml` is final for the first slice with the rules F1.5 drafted and gate A's audits settled: 4 rules, 3 overturn conditions, 1 conflict and 3 outranking pairs, in one stage. F3.3e changes only its comments, so every case of this section holds on the set as gate A left it and its hash is unchanged. No rule reads a parameter, and the set has none.

The shared-kind rule ships dormant, as question 19's default has it (`docs/decisions.md`, 2026-12-06): it is part of the set, runs and passes removal on synthetic kind paths (N7-kind, N6-kind), and no first-slice input fires it (7.2). When kinds arrive (design 10, phase 3), places gain kinds and the set stays as it is.

The set reads no grade, so no rule of it reads `Graded::capped` and question 5's sixth reading changes no links case ([grades.md](grades.md), section 4.4).

### 7.6 Tests

- **D19.** `decide.rs`: each links case's facts run through `pneuma-rules` to its run, trace included, and its why-not answers; each pair's state and `by` are the held atoms and its confirming candidates' fates in the Rust run's trace (7.4); N8's lints and changed cases; each N9 code is the Links code table's.
- **D20.** `shipped.rs`: every order of the set's lists and the facts, and removal, on the links cases; every pair a case writes, holds or asks why not of has the lower record id first.
- **D21.** `test_decide.py`: the builder writes each fact of 7.2 and no other; `shared_depth` for one path, two kinds of a block and a mode; a moved link in force proposed again, and a move before the link event no move; the decision's states read from the trace; each refusal code and a batch with several problems.
- `shared_depth::both_shared_depths_agree_on_every_ordered_pair_of_paths` (`pneuma-synth`): `pneuma-decide`'s `shared_depth` gives `pneuma-depth`'s depth for every ordered pair of the 18,278 paths, in release builds (7.2).

## 8. The six sets together

F3.3f finalises the decay set, which holds parameters only, and checks the six sets together: every part of every set changes some named case, each decay window the recall cases read changes some of them when moved by one, and the hand list gives each set each change of foundation 2.5 that removal cannot make and its text allows.

### 8.1 The decay set, final

`rules/decay.toml` is final for the first slice as F1.5 drafted it: parameters only, with no enum, predicate, rule, overturn condition, conflict or outranking pair, and limits of 0, so no run of it holds anything. F3.3f changes only its comments, so its hash is unchanged. Its parameters are design 5's windows ("Change over time") and foundation 2.4's period: Thin rolls off at age 1 or more, Disputed expires at age 2 or more, an Established record gains a fade tick at each age that is a multiple of 7 and fades at 3 ticks, and a period is 345,600 seconds of the store's `received_at`. `pneuma-grade` reads the four windows for a record's recall state and its fade ticks ([grades.md](grades.md), section 5), and the recall builder takes the state from it (reading 41). Plain code writes the age events outside rule runs, each keyed by its record, its period and this set's hash (design 9, "How a decision is recorded and replayed").

The set reads no grade, counted, capped or final, so no rule reads `Graded::capped` and question 5's sixth reading changes nothing of it: the switch stays the standing set's `thin(t)` ([grades.md](grades.md), section 4.4).

### 8.2 The six sets (U1)

U1 names each shipped set, in the order of this contract's sections, with its id, hash, parts by id in `reason.parts` order, stages, parameter names and removal case; the Set table counts the parts of each kind. Before writing it the generator asserts that `rules/` holds these six files and nothing else, that each set passes the checker with the id `pneuma-rules-<name>/0`, that each removal case lists every part of its set in `reason.parts` order and each part changes at least one case, every one a named case of that set's file (1.3), and that the decay set holds parameters only. 74 parts in all, every one changing some case:

| Set | Id | Rules | Overturn conditions | Conflicts | Outranking pairs | Stages | Parameters | Removal case |
|---|---|---|---|---|---|---|---|---|
| place | `pneuma-rules-place/0` | 7 | 5 | 2 | 3 | 3 | `actions_parts`, `images_parts`, `sound_parts`, `text_parts` | P10 |
| evidence | `pneuma-rules-evidence/0` | 7 | 8 | 2 | 2 | 2 | `compare_norm`, `day_secs`, `max_other`, `min_words`, `taint_sources`, `witness_norm` | V10 |
| standing | `pneuma-rules-standing/0` | 4 | 2 | 1 | 0 | 2 | none | W9 |
| recall | `pneuma-rules-recall/0` | 7 | 8 | 1 | 4 | 3 | none | L9 |
| links | `pneuma-rules-links/0` | 4 | 3 | 1 | 3 | 1 | none | N8 |
| decay | `pneuma-rules-decay/0` | 0 | 0 | 0 | 0 | 0 | `disputed_expiry`, `fade_every`, `fade_out`, `period_secs`, `thin_rolloff` | none |

### 8.3 The decay windows (U2)

A set of parameters only has no part to remove, so removal says nothing of it (reading 66). The recall builder reads three of its windows through `pneuma-grade`'s recall state: `thin_rolloff`, `disputed_expiry` and `fade_out`. Each U2 case moves one of them by one, either way, and gives the decay set's hash with that value and each recall case whose facts change, with the `state` facts it loses and gains. The generator asserts that only `state` facts change, that each case named then runs otherwise, its trace included, that the case the table names for the move, the recall case at that window's edge, is among them, and that the six hashes differ from each other and from the shipped one:

| Decay window | Shipped | Moved to | A case the move changes | What changes |
|---|---|---|---|---|
| `thin_rolloff` | 1 | 2 | L2 | Thin at age 1 no longer rolls off: L2, L5-rolled-off, L7-all-skipped-rolled-off and the four L7 every-skip cases |
| `thin_rolloff` | 1 | 0 | L2-age-0 | Thin at age 0 rolls off |
| `disputed_expiry` | 2 | 3 | L3 | Disputed at age 2 no longer expires: L3, L7-all-skipped-expired and the four L7 every-skip cases |
| `disputed_expiry` | 2 | 1 | L3-age-1 | Disputed at age 1 expires |
| `fade_out` | 3 | 4 | L4 | 3 fade ticks no longer fade: L4, L7-all-skipped, L7-skipped-beside-eligible and the four L7 every-skip cases |
| `fade_out` | 3 | 2 | L4-two-ticks | 2 fade ticks fade |

`fade_every` and `period_secs` reach no recall case: a batch carries each record's fade ticks as counted and its write period as a number (reading 41), so the generator asserts that either moved by one, either way, changes no recall case's facts. `pneuma-grade`'s claims hold them, with the other three: each window and the period moved by one fails `every_claim_holds` ([grades.md](grades.md), "Mutants"; reading 67).

### 8.4 The hand list

Removal covers every part; the hand list covers the changes removal cannot make, of foundation 2.5's kinds: a default rule made fixed, an outranking pair reversed, a conflict key widened and a parameter moved by one. Reading 68: each set gets each kind its text allows, a default rule made fixed if it has one, an outranking pair reversed if it has one, a conflict key widened if some key leaves out an argument, and each parameter changed, an integer moved by one and a list given a value or a value fewer. So all five sets with rules get a rule made fixed; place, evidence, recall and links a pair reversed; place, evidence and recall a key widened, since every key of the standing and links sets already names every argument of its predicates; and each of the fifteen parameters a change. `shipped.rs` applies each `rules/` entry of `tools/hand_mutants.toml` to its set's text, compares the two sets, and fails if a set lacks one of these (D24). The entries [reason.md](reason.md), "Mutants", and sections 3 to 7 list gave most; F3.3f adds the rest, each against the test named, and the reference, run on each change of a rule, fails the same cases:

| File | Text | Replacement | Case that must fail |
|---|---|---|---|
| `rules/evidence.toml` | `kind = "default"` of `cite-by-id` | `kind = "fixed"` | V1-and-id, where the id's citation blocks the quote's |
| `rules/evidence.toml` | `key = [0, 1]` of `one-citation` | `key = [0, 1, 2]` | V1-and-id, where both citations hold |
| `rules/evidence.toml` | `max_other = 3` | `max_other = 4` | The parameters' pin, `the_evidence_and_place_parameters_are_the_design_s` (reading 69) |
| `rules/evidence.toml` | `day_secs = 86400` | `day_secs = 86401` | The parameters' pin (reading 69) |
| `rules/standing.toml` | `kind = "default"` of `mark-disputed` | `kind = "fixed"` | W5-superseded, whose run fails with `fixed-conflict`, since `demote` is fixed too |
| `rules/recall.toml` | `kind = "default"` of `eligible` | `kind = "fixed"` | Every recall case: the checker refuses the set with `overturn-on-fixed`, since each skip reason overturns `eligible` (reading 70) |
| `rules/links.toml` | `kind = "default"` of `retire-after-move` | `kind = "fixed"` | N5-quote, N5-joint-use and N5-kind, where the retirement blocks the confirmation |
| `rules/place.toml` | `text_parts`'s values `["text"]` | `["text", "tool-use"]` | `pneuma-place`'s pin of the type list, `the_draft_is_the_place_sets_list` |
| `rules/place.toml` | `images_parts`'s values `["image/*"]` | `["image/*", "audio/*"]` | The same |
| `rules/place.toml` | `sound_parts`'s values `["audio/*"]` | `["audio/*", "image/*"]` | The same |

### 8.5 Tests

- **D22.** `decide.rs`: U1. `rules/` holds the six sets and nothing else; each set's id, hash, parts, stages and parameter names are its entry's, and its parts of each kind its rules, overturn conditions, conflicts and outranking pairs; its removal case lists every part, each changing some named case of its file; the decay set has no part, predicate or enum and limits of 0; 74 parts in all.
- **D23.** `decide.rs`: each U2 case's value, written into the decay set's text, which the crate loads, checks and compiles, gives the case's hash; each change applies to its recall case's facts, removing atoms it holds and adding ones it lacks, all `state` facts, and the facts after it run through the recall set otherwise than the case's run; the six hashes differ from each other and from the shipped one.
- **D24.** `shipped.rs`: every `rules/` entry of the hand list applied to its set's text and classed by what it changes; each set has each change of 8.4 its text allows, and the sets allow what 8.4 says.
- **D25.** `test_decide.py`: U1's sets, removal cases and decay entry; the generator fails when a removal case leaves out a part, when a part changes no case or one that is not named, when a set with rules has no removal case, when a move is by more than one or leaves its edge case as it was, when a window said to reach no recall case reaches one, and when a move changes a fact other than a state; `with_param`; and the Set and Decay window tables' checks against planted mistakes.

### 8.6 What later steps add

F3.4 brings the builders of sections 2 to 7 and the decision to Rust as `pneuma-decide` (section 9), which agrees with every case here; with the recall builder in Rust, U2's changes are recomputed from the batches under each moved window (D31), where D23 applies them as given. F3.4 also tests that each shipped hash equals CER's `canon::digest` of the same value (D32) and runs `pneuma-scan rules` in the `scan` job ([scan.md](scan.md), section 13).

## 9. The crate

F3.4 lands `pneuma-decide`, a pure crate (foundation 1.2), the contract's second implementation beside `tools/ref/decide.py`. Where the two disagree, this contract decides.

### 9.1 The shipped sets

`SHIPPED` names each set as `rules/` names its file, with its id and hash, in section 8.2's order, and `TEXTS` holds each file's text, compiled in with `include_str!`. `shipped()` loads them once, through `load(TEXTS)`, the seam a test calls with a changed text, and refuses the whole when any set refuses, in this order for each set in turn: a text that does not load is `not-loaded` with the engine's codes; an id that is not the one compiled in, `other-id`; a hash that is not, `other-hash`; and a set the checker refuses, `not-checked` with each finding. So a changed rule file is a new version of its set, never a silent change of a decision: it refuses to load until its new hash is the one compiled in (reading 82). A comment, a blank line or another TOML layout changes nothing the hash covers, so it loads. Then `load` reads the decay windows (`DecayParams`), the evidence set's tool kinds, taint sources and day (sections 4.1 and 8.1) and the place set's type list (2.4): a window missing, not an integer or past 2^32 − 1, a period other than the profile's 345,600 seconds, or a `day_secs` other than its 86,400 (reading 69), is `bad-param` naming it (reading 86).

Each set's hash is `pneuma-rules`'s SHA-256 of the canonical bytes of its normalised value ([reason.md](reason.md), section 6). D32 compares it with CER's `canon::digest` of the same value, built member for member as CER's JSON, for every shipped set and every set a vector names with a hash: H1 to the last of `hash.json`, every case of `conformance.json` and `random.json` that has one, and the changed sets of V12, L11 and U2. CER is a dependency of the crate (reading 75), so the test runs wherever the crate builds.

### 9.2 The builders and decisions

Each builder reads a batch as section 3.1, 4.1, 5.1, 6.1 or 7.1 gives it, a JSON value as CER reads it, so that its members keep their order and a repeated member is refused by the reader (reading 75), and gives the set's typed facts, `PlaceFacts`, `EvidenceFacts`, `StandingFacts`, `RecallFacts` or `LinkFacts`, or refuses the batch whole, `Refused` with every problem in reading order, each `{code, at}` with its code one of `BuildError::ALL`, the Code table's in its order (2.3). Each holds the batch's `read_seq` and the facts, sorted, and a decision reads the batch beside its run.

| Function | Decides | Section |
|---|---|---|
| `place_in_force(c, f, period)` | Each record's place in force with its source and claim, the "also" entries in force with their act and source, and each claim's state with the ids that decided it | 3.3, 3.4 |
| `admit(c, f, period)` | Each use's and copy's outcome with the ids that decided it, and the items each record gains | 4.3, 4.4 |
| `standing(c, f, period)` | Each supersession's and contradiction's state with the ids that decided it, and each record's standing | 5.3, 5.4 |
| `eligibility(c, f)`, `abstain(c, f)` | Each recall record's result with its skip reasons, and the abstain reason with every reason that applied, in the set's order | 6.3 to 6.5 |
| `links(c, f, period)` | Each pair's state with the ids that decided it, the lower id first | 7.3, 7.4 |

Each is the two halves a test can also call, `<set>_run`, the set's run over the facts, and `<set>_decision`, the decision read from the run, from its held atoms and its candidates' fates and from nothing beside them (1.2). `Shipped` has each with its own set: `shipped()?.place_in_force(&f, period)` and so on. `day_secs(rs)` is the evidence set's day, refused unless it is the profile's (reading 69). `taint_events(rs, tools)` gives the taint events capture writes for tool uses, under the set's `taint_sources`, and refuses a kind that is not one of its tool kinds as `unknown-tool` (4.1); `skip_states` and `shared_depth` are sections 6.2's and 7.2's. `copy_group`, the cut of a group past 128 turns (reading 74), is F8.1a's, and not in the crate yet (reading 80); `pneuma-state` cuts a group the same way for the evidence batches it folds ([state.md](state.md), reading 32).

### 9.3 The decision and its stamp

`Decision<T>` holds the value, the `RunStamp` an event that records it carries ([profile.md](profile.md), section 3.4), every rule whose candidate held and every overturn condition that overturned a candidate, both sorted. The stamp's `read` is the batch's `read_seq` (reading 76), its `period` the one the caller gives, or the recall batch's `now` (reading 77), its `rules` the set's `{id, hash}`, its `engine` true, its `model` none (reading 79), and one conclusion for each held atom, in the run's order, naming the set, the rules whose candidates held that atom and the overturn conditions that overturned a candidate of it (reading 78). A fact the set refuses is `bad-fact`, a run that concludes nothing `run`, and a run that holds what no decision reads, as no shipped set does, `not-read`.

`thin_fact(g)` is question 5's sixth reading, the standing builder's one writer of `thin(t)`: `g.capped` is Thin, reading 6, the owner's choice ([grades.md](grades.md), section 4.4).

### 9.4 The rule-set records

`rule_set_record(set, read, received)` is the `rules` record of a set (design 9; [profile.md](profile.md), section 3.4): subject the set's id, written by the service, its content the set's normalised value, whose digest is its hash, and its data the seq read, that seq's period, the set, its hash and the engine; its `at` is the deterministic time of the read seq's `received_at` with no earlier record (reading 83). `Shipped::records(read, received)` gives the six in section 8.2's order. The decay set's, read at seq 41 received at `2026-12-07T09:15:00.123Z`, seals to `spikes/vectors/profile/objects.json`'s O1-rules byte for byte.

### 9.5 Errors

`DecideError` is why the shipped sets do not load or a run gives no decision; `DecideError::CODES` is this table, in its order:

| Error | Meaning |
|---|---|
| `not-loaded` | A set's text does not load: the engine's load codes |
| `not-checked` | A set loads but the checker refuses it: each finding |
| `other-id` | A set's id is not the one compiled in |
| `other-hash` | A set's hash is not the one compiled in: its text changed |
| `bad-param` | A parameter plain code reads is missing or out of its form |
| `bad-fact` | A fact a builder wrote is one the set refuses |
| `unknown-tool` | A tool use of a kind that is not one of the evidence set's tool kinds |
| `run` | The run concluded nothing ([reason.md](reason.md), section 4.5) |
| `not-read` | The run holds what no decision reads |

### 9.6 Tests

- **D26.** `vectors.rs`: every case of the five files with a batch, 218 decided and 158 refused, through the crate's builders, runs and decisions: the facts, the run with its trace, the why-not answers and the decision its vector holds, or the refusal, every problem in reading order; each decision's stamp, its `read`, `period`, set and hash, engine and no model, one conclusion per held atom with exactly the rules and overturn conditions the trace gives it, and the stamp read back from its data. Recall's `eligibility` and `abstain` agree with its decision.
- **D27.** `vectors.rs`: each decided batch with every list and every object's members reversed decides alike: facts, run, answers, decision and stamp; and so does each decided batch in the orders the state crate's every-order seam tries ([state.md](state.md), reading 48): every combination of its lists' orders up to 8! of them, past that each list alone in every order up to 8 items and 2,000 seeded beyond, then 2,000 seeded combinations, every object's members in a seeded order in each. The 103,477 orders of the decided cases are shared among the test's threads.
- **D28.** `vectors.rs`: `BuildError::ALL` is the Code table; each builder gives exactly its section's codes over its cases; a batch that is no object is refused at its root; each refusal's pointer names a place in its batch; near misses, each a case's batch a step past or short of a bound its reader checks and held in no vector file, are decided or refused alike by the crate and by the reference, whose `NearMissTest` in `tools/ref/tests/test_decide.py` gives them the same inputs and answers: a record id a digit short or in capitals is refused, `bad-input` at the id and `unknown-record` at each claim of it (P3-three); a retraction at the seq of the claim or supersession it retracts is refused as `repeated-seq` alone, since it comes no earlier than what it retracts (P3-three, W3); a pair or trio under a mode may be listed open, and a mode, `b6`, or the core, `b0`, may not (P5-open); adaptation counts of 2^32 - 1 in all load, and one more is refused (W1); a turn with no path, or on no known path, is refused at its path alone, even when it says whether it was matched (L1); a flag whose `from` is its own seq is read, and taints no record of the batch, all before it (V3-flag; reading 88); a read seq and the last seq of 2^53 - 1 are read, and decide as the case does, in P1, V1, W1 and N1, and so are L4-durable's with its `now`, write period and ticks at that value too (reading 72).
- **D29.** `vectors.rs`: V3-tool-kinds' taints are `taint_events` of its tool uses; each V12 list gives its hash and taint events; an unknown kind is `unknown-tool`; a `taint_sources` list over another enum, no list, or a set with no enum `tool` is `bad-param`.
- **D30.** `vectors.rs`: each L11 order, written as the recall set's outranking pairs, gives its hash and, through the crate, L8-all-five's abstain reason and reasons.
- **D31.** `vectors.rs`: U1's sets are the ones compiled in, with their ids, hashes and stages; each U2 window, read through `DecayParams` from its changed set, changes exactly the `state` facts of the recall cases U2 names, recomputed by the recall builder from each batch.
- **D32.** `shipped.rs`: each hash equals CER's `canon::digest` (9.1).
- **D33.** `shipped.rs`: `TEXTS` are the files under `rules/`; each set with a limit moved, its id changed or its text broken is refused with `other-hash`, `other-id` or `not-loaded`, and with a comment loads; the evidence set with a taint source fewer is `other-hash`.
- **D34.** `shipped.rs`: the decay windows are the set's, and each window or the period out of its form is `bad-param` naming it; the evidence set's `day_secs` of 86,400 is read, and one a second either side of it, 0, a text or none is `bad-param` naming it (reading 69).
- **D35.** `shipped.rs`: `stored_default` gives `b1`, `b2`, `b3` and `b6` by the place set's type list, a text beside an image `b1` also `b2`; the tool kinds are the evidence set's enum `tool`.
- **D36.** `shipped.rs`: each rule-set record seals, its content's digest its hash; the decay set's is O1-rules byte for byte.
- **D37.** `shipped.rs`: `DecideError::CODES` is the Error table; a batch's refusal reads as its problems; a run whose fates the decision has no reading for is `not-read`: the place set with its same-as-default condition under another id, the recall set with eligible records in conflict, with its abstain order broken in two, or with four reasons sharing a rank.
- **D38.** `shipped.rs`: each case of the grades vectors' `final.json` that names its standing facts runs through the standing set compiled in to its standing's `demoted` and `disputed`, 39 cases ([grades.md](grades.md), "Conformance").
- **D39.** `generated.rs`: each decided case's batch, every list and every object's members, at every depth, in a generated seeded order, decides as the batch does: facts, run, answers, decision and stamp (256 generated cases a run).
- **D40.** `generated.rs`: any case's batch with one generated list item or object member taken out, at any depth, is decided or refused, the same twice; and in a generated seeded order it is decided alike, or refused too (256 generated cases a run; reading 87).
- **X19.** `vectors.rs`, `x19_two_callers_carry_one_rule_set`: each of the five decisions, called through `Shipped` on one batch and through its free function over a second `load` of the same texts on another, stamps one id and hash, the hash its rule-set record's content digests to ([reason.md](reason.md), reading 55).

## Cases

Every named case, one row each. A vector case covers an id when its name is the id or begins with the id and `-`. In the P cases, `r` and `r2` are records of this session, `b1` Text, `b2` Images, `b3` Sound, `b6` Actions and `b7` the pair of Images and Sound, closed in the first slice. In the V cases, `x` is a reply of this session captured by a hook at seq 10, unless a row says otherwise, and `y` a turn of another session in the log that verifies. In the W cases, `t` and `t2` are turns counted Established unless a row says Thin, `s` and `s2` supersession records and `n` a note, each written by a model, past its cap, and lifted by the person's copy and attach to an own count of Established, unless a row says otherwise; `v1` to `v3` are three versions, `v1` a turn and the others supersession records. In the L cases, `rc1` and `rc2` are records of the query, Established turns captured by a hook in the run's period, in scope, matching and verifying, unless a row says otherwise, and `rc3` to `rc8` matching records skipped one for each reason; `b7`, the pair of Images and Sound, is closed. In the N cases, `a` to `d` are records of one idle pass, turns of four sessions placed in Text, `b1`, unless a row says a model-written note or a kind path; the kind paths `b12-s3`, `b12-s3-s5`, `b12-s4`, `b14-s2` and `b14-s2-s1` are synthetic, since no first-slice place has a kind (7.2). A link in force was confirmed at seq 20 and a record moves at seq 30, unless a row says otherwise, and a joint use is the person's attaching records to one prompt.

| Case | Claims, in seq order | Expected |
|---|---|---|
| P1 | Default Text; a model claims Images. P1-two-records: two records, a model's claim on one naming the other's default | Images, placed by a model; each record its own place, as its batch alone gives it (reading 73) |
| P2 | Default Text; a model claims Images; the person claims Sound. P2-also: a model's claim, an act of the person's setting entries, the model's later claim; P2-also-default: the act alone | Sound, placed by the person, the model's claim `outranked`; P2-also: the model's later claim places beside the person's entries; P2-also-default: Text, placed by default, with the person's entries |
| P3 | The person claims Sound at seq 5 and Images at seq 9. P3-three: three claims at seqs 8, 9 and 10, the last retracted; P3-model: a model's two claims; P3-retracted: the later claim retracted; P3-also-then-claim, P3-claim-then-also, P3-also-twice, P3-also-cleared, P3-also-claim-retracted, P3-also-two-records: the person's acts and claims replacing each other's entries | Images, the earlier claim `replaced`; P3-three: Images, seq 10 after seq 9; P3-model: the model's later claim; P3-retracted: the earlier claim in force again; the later act or claim sets the entries, a retracted claim replaces nothing, and an act on one record never touches another's |
| P4 | The person claims Sound and retracts it; a model claims Images. P4-alone: no other claim; P4-model, P4-model-later: a model's claim retracted, alone and after its earlier one; P4-also, P4-also-later-claim: an act retracted, and a later claim retracted; P4-replaced-and-retracted: the person claims Sound, then Images, and retracts the earlier claim | Images; P4-alone and P4-model: the default; P4-model-later: the earlier claim; P4-also: the model's claim and entries; P4-also-later-claim: the act's entries stay; P4-replaced-and-retracted: Images, placed by the person, the earlier claim `retracted` by `replaced` and `retracted` both (reading 8) |
| P5 | A model claims a pair while pairs are closed. P5-open: the pair open; P5-after-claim, P5-person: a closed claim after a claim in force, a model's and the person's; P5-also, P5-also-later-claim: a closed entry set by an act, and a closed claim after an act; P5-also-entry, P5-person-also-entry: a claim of an open mode with a closed entry; P5-retracted-closed: the person retracts the closed claim | `refused` with `closed`; the default stays; P5-open: placed by a model; P5-retracted-closed: `refused` by `closed` and `retracted` both (reading 8); otherwise the claim or act in force stays |
| P6 | P3's claims in another batch order at the same seqs | P3's facts, run and decision |
| P7 | A model of another session claims Images. P7-after-claim: after this session's model's claim; P7-no-session: a record of no session; P7-person: after the person's claim | `refused` with `other-session`; the default, or the claim in force, stays; the person's claim belongs to no session and places |
| P8 | A model claims the place the default gives. P8-person, P8-person-alone: the person claims it, after a model's claim and alone; P8-after-claim: a model's later claim of it; P8-replaced: a model's later claim of Sound | `same_as_default`, placed by default; P8-person and P8-person-alone: placed by the person; P8-after-claim: the earlier claim `replaced`, back at the default; P8-replaced: Sound, placed by a model, the earlier claim `replaced` by `replaced` and `same-as-default` both (reading 8) |
| P9 | The person claims Sound, then a model claims Images. P9-default: the model claims the default place; P9-also-default, P9-also-same-address: an act of the person's, then a model's claim, of another place and of the act's entry | `outranked`; Sound stays; P9-default: `same_as_default`; the act names no address, so the model's claim places beside the person's entries, the one category twice in P9-also-same-address |
| P10 | Each of the place set's 17 parts removed, on its repair when the checker refuses the removal | Its lints, and the cases it changes: at least one each (the Part table) |
| P11 | A batch of P2's with one problem: an unknown member, a bad seq, id or source, the core as an address, two addresses, a model's claim with no address or no session, a person's claim with one, a mode listed open, a record's session not lowercase, a repeated id or seq, a seq after the run's, an unknown record or claim, a retraction before its claim, a repeated entry or one equal to the address; P11-bad-input-seq-out-of-range, a `read_seq` of 5,000 digits and a seq of 2^53; P11-bad-input-model-claims, 257 model claims on r, of both sessions, the first retracted; P11-every, eleven problems at once | Refused with exactly its problems, each code and pointer, in reading order |
| V1 | x quotes y. V1-and-id: x quotes y and cites its id; V1-several: x quotes two records, and a reply of another session quotes one of them | Every conclusion `admitted`: a link and a constraint item to x, and a link, a constraint and a adaptation item to y; V1-and-id: the id's citation and later citation `outranked` by the quote's rules, the same items; V1-several: each use counts |
| V2 | x cites y by id. V2-two: beside another reply's quote of a second record; V2-unverified, V2-unverified-beside, V2-unverified-quote: y fails to verify, alone, beside a verified quote, and quoted | A link item to each, nothing more; V2-unverified and the rest: `not-verified`, nothing to either record, and the other reply's quote counts |
| V3 | x's session fetched a web page at seq 8, and x quotes y. V3-id: a web search, and an id; V3-after: the taint event after x; V3-received: a `received` event; V3-other-session: another session's event; V3-tool-kinds: six sessions, one tool use of each kind, each reply quoting y. V3-flag: a model's flag of x; V3-flag-earlier: of x's prompt, before x; V3-flag-later: of a turn after x; V3-flag-other-session: of another session's turn. V3-cleared: x's taint cleared; V3-cleared-flag: a flag of x, then cleared; V3-cleared-one-turn: two tainted replies, one cleared; V3-cleared-passed-on: a cleared turn's later turn of its session | x's own citation, the later citation and the constraint item `refused` by `tainted`, nothing to either record; V3-after and V3-other-session: `admitted`; V3-tool-kinds: the replies after a web fetch, a web search and an outside tool refused, the others admitted; V3-flag and V3-flag-earlier refused, V3-flag-later and V3-flag-other-session admitted; V3-cleared and V3-cleared-flag admitted, `tainted` held by `taint-of-session` overturned by `cleared`; V3-cleared-one-turn and V3-cleared-passed-on: the cleared reply admitted, the other refused |
| V4 | x was pasted and quotes y. V4-id: cites y; V4-import: imported; V4-card: captured by a card; V4-paste-of-capture: the paste equals a hook capture in the log | `refused` by `not-captured`, x's own citation too, nothing to either record; V4-card: `admitted`; V4-paste-of-capture: refused, and the paste and the capture witness each other |
| V5 | A model-written note cites y. V5-quote: quotes y; V5-kinds: a decision and a supersession quote y; V5-session: a note of this session quotes y before x does | `refused` by `model-written`, the note's own citation `admitted`; V5-session: x's use is the session's first and counts |
| V6 | The log counted this session's use of y, and x quotes y. V6-id: cites y; V6-two-records: x quotes y and another record; V6-same-batch: two versions of x quote y; V6-other-session: the log counted another session's use; V6-own-session: y is this session's; V6-after-paste: a paste of this session quoted y first; V6-family: x is of a fork whose family is the counted session; V6-family-same-batch: a reply of s1 and a later one of its fork quote y; V6-family-other: x's family is another session | `refused` by `already-counted`, x's own citation `admitted`; V6-two-records: the other record's use counts; V6-same-batch and V6-family-same-batch: the earlier counts; V6-other-session, V6-own-session, V6-after-paste and V6-family-other: `admitted` |
| V7 | A reply cr in the log; its copies w1 by its own path and w2 by another. V7-second-paste: cr and two pastes in one batch; V7-later-paste: the second paste in a later batch; V7-beside-uses: uses and copies in one batch, one use with every refusal that applies to it | The witnesses by the same path `refused` by `same-path`, a repeat of a witness's path by `repeat-path`, the others `admitted`; V7-later-paste: the log's copies not decided again; V7-beside-uses: each refusal refuses only its own use or copy, and the tainted paste's and tainted note's uses give neither record anything |
| V8 | x quotes y, a paste in no group. V8-id: cites it; V8-import: an import; V8-matched, V8-matched-in-batch: its group holds a hook capture, in the log and beside it in the batch; V8-pasted-twice, V8-paste-and-import: its group holds only another paste or an import of it | The constraint item to y `refused` by `unmatched-paste`, the link and adaptation `admitted`; V8-id: a link each; V8-matched and V8-matched-in-batch: `admitted` |
| V9 | A record returned only in `inferred[]`, quoted: V1's batch, since a batch names no list | V1's facts, run and decision |
| V10 | Each of the evidence set's 17 parts removed, on its repair when the checker refuses the removal | Its lints, and the cases it changes: at least one each (the Evidence part table) |
| V11 | A batch with every list in use and one problem: an unknown member, a use naming the list it came from, a bad id, seq, kind, verify result, path or source, a turn with no session, a note with a path, a bad use, a use of the reply itself or repeated, a group naming a note, a turn twice, one turn or 129 turns (V11-bad-input-copy-many), a `counted` entry repeated, a session not lowercase, a flag without `from`, a `from` on another source or after its flag, a bad `cleared` entry, a repeated id or seq, a clearing's seq repeated, a seq after the run's, an unknown record, reply, copy, `counted` record or cleared record; V11-bad-input-seq-out-of-range, a `read_seq` of 5,000 digits and a seq of 2^53; V11-every, seven problems at once | Refused with exactly its problems, each code and pointer, in reading order |
| V12 | The set's `taint_sources` as shipped, reordered, with `shell`, `file-read` or `file-edit` added, with each kind dropped, and every kind; V12-events: the taint events six tool uses give under three lists | The shipped list and its reordering give the set's hash, every other list another; one event for each use of a listed kind |
| W1 | s supersedes t. W1-durable-maker: s's own count is Durable | `stands`; t one step lower, Established to Disputed; W1-durable-maker: the same, since the maker is Established or better |
| W2 | s's own count is Thin. W2-contradiction: n's own count is Thin, and n contradicts Thin t | `not-established`; t keeps its grade; W2-contradiction: t stays Thin, not Disputed |
| W3 | v2 supersedes v1, v3 supersedes v2, and the person retracts v3's supersession. W3-chain: none retracted | v2's `stands`, v3's `refused` by `retracted`: v1 one step lower, v2 keeps its grade; W3-chain: v1 and v2 each one step lower |
| W4 | s and s2 supersede t. W4-one-retracted: s2's retracted | Both `stands`; t one step lower in all; W4-one-retracted: s's stands and the step stays |
| W5 | n contradicts Thin t. W5-superseded: s2 supersedes t too; W5-two-targets: beside Thin t2, which nothing contradicts; W5-other-target: s supersedes Established t2; W5-capped, W5-capped-thin: t is a note still capped, counted Established and Thin | `stands`; t Disputed; W5-superseded: t one step lower, Thin to Collapsed, not Disputed; W5-two-targets: t2 stays Thin; W5-other-target: t2 one step lower and t Disputed; W5-capped and W5-capped-thin: Disputed (5.5) |
| W6 | n contradicts Established t. W6-two-targets: beside Thin t2, which nothing contradicts | `stands`; no grade changes |
| W7 | s counted Established by the project setting, the next prompt, an opening and a later quoted citation (W7-before); then lifted by the person's copy and attach (W7-after); by a copy alone (W7-copy-only); by copies on two days (W7-copies-two-days) | W7-before and W7-copy-only: `not-established`; W7-after and W7-copies-two-days: `stands`, t one step lower |
| W8 | s's session fetched a web page before s. W8-contradiction: a tainted note's contradiction of Thin t beside one the person retracted; W8-one-of-two: n contradicts Thin t and t2, and the person retracts the first; W8-after: the fetch after s; W8-received: a `received` event; W8-other-session: another session's fetch; W8-retracted: the person also retracts s | `refused` by `tainted`, t keeps its grade; W8-contradiction: `refused` by `tainted` and by `retracted`, t stays Thin; W8-retracted: `refused` by `retracted` and `tainted` both, t keeps its grade; W8-one-of-two: the other `stands` and t2 is Disputed; W8-after and W8-other-session: `stands` |
| W9 | Each of the standing set's 7 parts removed, on its repair when the checker refuses the removal | Its lints, and the cases it changes: at least one each (the Standing part table) |
| W10 | A batch with every list in use and one problem: an unknown member, a bad id, seq, kind or count, a count above 2^32 − 1, adaptation counts that sum above it, a `reuse` count, a count missing, a turn with a cap or a target or without a session, a model-written record without a cap or with a bad one, a note with a target, a supersession without one or of itself, a session not lowercase, an unknown member of a contradiction, a contradiction by a turn, of its own note or repeated, a bad taint source, a repeated id or seq, a seq after the run's, an unknown supersession target, note or contradiction target, a retraction of a turn or of an unknown record, a retraction before its claim; W10-bad-input-seq-out-of-range, a `read_seq` of 5,000 digits and a seq of 2^53; W10-bad-input-count-long, a count of 5,000 digits; W10-every, eight problems at once | Refused with exactly its problems, each code and pointer, in reading order |
| L1 | rc1 Collapsed, beside rc2 | rc1 `skipped` by `collapsed`; rc2 a `hit`; no abstain reason |
| L2 | rc1 Thin at age 1, beside rc2. L2-age-0: rc1 Thin at age 0, alone | rc1 `skipped` by `rolled-off`; L2-age-0: a `hit` |
| L3 | rc1 Disputed at age 2, beside rc2. L3-age-1: at age 1, alone | `skipped` by `expired`; L3-age-1: a `hit` |
| L4 | rc1 with 3 fade ticks, beside rc2. L4-two-ticks: with 2, alone; L4-durable: Durable at age 1,000 with 5 | `skipped` by `faded`; L4-two-ticks and L4-durable: a `hit` |
| L5 | rc1 an unmatched paste, beside rc2. L5-import: an unmatched import; L5-matched: a matched paste, alone; L5-rolled-off: an unmatched paste, Thin at age 1 | `skipped` by `unmatched-paste`; L5-matched: a `hit`; L5-rolled-off: `skipped` by `rolled-off` and `unmatched-paste` |
| L6 | rc1 erased, beside rc2 | `skipped` by `erased` |
| L7 | Each reason alone: L7-out-of-scope; L7-unknown-place, `b7` as the place, L7-unknown-place-core, L7-unknown-place-no-category, L7-unknown-place-includes and L7-unknown-place-includes-kind, `b1-s3` as the mode; L7-unknown-terms; L7-none-verified, rc1 failing to verify; L7-no-match and L7-no-match-verified, rc1 matching nothing. L7-record-out-of-scope: rc1 outside the read scope; L7-all-skipped, L7-all-skipped-collapsed and the other skips, and L7-skipped-beside-eligible: the only match skipped. L7-hit, L7-hit-unknown-terms, L7-hit-every-reason, L7-place-open with `b7` open and `b2` as the mode, and L7-hit-beside-unverified: a hit survives. L7-out-of-scope-every-skip and the other three: each reason beside rc3 to rc9 | That reason, listed with `no-match`, or `no-match` alone; L7-record-out-of-scope: rc1 `out-of-scope`; a skipped match refuses no reason and is no match; where a hit survives, no abstain reason and none listed |
| L8 | Each pair of the first four reasons; L8-every-reason: the first three; L8-all-five: every reason, the core as the place and rc1 failing to verify | The earlier, every reason that applied listed in order; L8-all-five: `out-of-scope`, and all five in order |
| L9 | Each of the recall set's 20 parts removed, on its repair when the checker refuses the removal | Its lints, and the cases it changes: at least one each (the Recall part table) |
| L10 | A batch with every member in use and one problem: an unknown member, `now` missing, bad or above 2^53 − 1, an open mode or entry repeated, an unknown or missing query member, a place or flag of the query not of its form, a bad id, seq, kind or path, `matched` missing from a paste, on a hook capture or not a boolean, a path on a note, a bad write period, grade or tick count, a tick count above 2^53 − 1, a flag not a boolean or missing, a repeated id or seq, a seq after the run's, a write period after `now`; L10-bad-input-seq-out-of-range, a `read_seq` of 5,000 digits and a seq of 2^53; L10-bad-input-long-decimals, `now`, a write period and a tick count of 5,000 digits; L10-every, eight problems at once | Refused with exactly its problems, each code and pointer, in reading order |
| L11 | The abstain order as shipped, reversed, and each one swap of neighbours away, written as the set's outranking pairs, over L8-all-five's facts | The shipped order gives the set's hash and every other another; each gives its own first reason and lists the reasons in its order |
| L12 | rc1 withdrawn, beside rc2. L12-erased: rc1 withdrawn and erased | `skipped` by `withdrawn`; L12-erased: `skipped` by `erased` and `withdrawn` |
| N1 | A verified quote between a and b, proposed. N1-second: b quotes a | `confirmed` by `confirm-by-quote`, the pair written a first either way |
| N2 | The person attaches a and b to one prompt. N2-beside-note: beside a model-written note c; N2-three: attaches c too, only a and b proposed | `confirmed` by `confirm-by-joint-use`; N2-three: a joint use of each pair, and only a and b decided |
| N3 | N3-first, N3-second: a's or b's session fetched a web page before it, with a quote or a joint use between them; N3-first-joint, N3-second-quote, N3-kind-first, N3-kind-second: with the other confirming facts; N3-both: both tainted, with a quote and a joint use; N3-after: the fetch after a; N3-other-session: another session's fetch; N3-received: a `received` event; N3-model-written: a model-written note a quotes b; N3-model-written-cited: and b quotes a; N3-model-written-beside-joint-use: and the person attaches a and b to one prompt; N3-model-written-kinds: a model-written decision a quotes b, and a model-written supersession c quotes d, both pairs proposed | `refused` by `first-tainted` or `second-tainted`, the tainted record's; N3-both: by both; N3-after and N3-other-session: `confirmed`; N3-model-written and N3-model-written-kinds: `refused` by `model-written-citation`; N3-model-written-cited: `confirmed` by b's quote; N3-model-written-beside-joint-use: `confirmed` by `confirm-by-joint-use` alone, the citation's candidate overturned beside it |
| N4 | a and b proposed, and nothing confirms them. N4-unproposed: a quote, a joint use and a shared kind of a pair nobody proposed; N4-other-proposed: of b and c, beside a and c, and b and d, proposed; N4-proposed-before: the log's latest event of a and b is `proposed`, a moved since, and plain code proposes the pair again | `proposed`; why not names each confirming rule's missing fact; N4-unproposed and N4-other-proposed: nothing decided of the pair, `proposed` missing, and its joint use and shared kind too, which the builder writes for proposed pairs only; N4-proposed-before: `proposed`, and no link in force to retire |
| N5 | The link of a and b in force, b at `b12-s3-s5`; a moves to Text. N5-second: b moves; N5-one-of-two: a moves at seq 22, between the confirmations of a and c, at 20, and of a and b, at 25; N5-unmoved: nothing moves; N5-moved-before: a moved at seq 15; N5-retired: the latest event `retired`; N5-quote, N5-joint-use, N5-kind: a quote, a joint use or a shared kind still between them; N5-tainted, N5-second-tainted: a's quote of b with a tainted, and their joint use with b tainted | `retired` by `retire-after-move`; N5-tainted and N5-second-tainted: the confirmation `overturned` by `first-tainted` or `second-tainted`, and the link still `retired`, since a taint refuses a confirmation and never a retirement; N5-one-of-two: only a and c retired; N5-unmoved, N5-moved-before and N5-retired: nothing decided; N5-quote, N5-joint-use and N5-kind: `confirmed` by that rule, the retirement `outranked` |
| N6 | A place correction: a moves, the link of a and b in force, and a and c proposed with a joint use. N6-kind: a moves from `b12-s3`, which b has, to `b14-s2`, which c's `b14-s2-s1` shares; N6-mixed: one batch, the person attaches model-written note a with b, a and d share a kind, and the link of c and d moved | a and b `retired`, a and c `confirmed`, in one run; N6-kind: by `confirm-by-shared-kind`; N6-mixed: a and b, and a and d, `confirmed`, c and d `retired` |
| N7 | N7-kind: a at `b12-s3` and b at `b12-s3-s5`, proposed; N7-kind-beside-note: beside a model-written note; N7-same-kind: both at `b12-s3`; N7-kind-apart: at `b12-s3` and `b12-s4`; N7-modes: both in Text | N7-kind, N7-kind-beside-note and N7-same-kind: `confirmed` by `confirm-by-shared-kind`; N7-kind-apart and N7-modes: `proposed`, `shared_kind` missing |
| N8 | Each of the links set's 11 parts removed | Its lints, none, and the cases it changes: at least one each (the Links part table) |
| N9 | A batch with every list in use and one problem: an unknown member or list, a list missing or not a list, a bad id, seq, kind, place or session, the core as a place, a turn with no session, a link event with an unknown member, of one record, of one record twice, of a bad state or of a pair another event names, a move with no seq, a proposal of three records, of one twice, repeated or of a link in force, a use of the reply itself or repeated, a joint use of one record or naming one twice, a bad taint source, a repeated id or seq, a seq after the run's, an unknown record of a use, link event, move, proposal or joint use; N9-bad-input-seq-out-of-range, a `read_seq` of 5,000 digits and a seq of 2^53; N9-every, eight problems at once | Refused with exactly its problems, each code and pointer, in reading order |
| U1 | The six shipped sets, in the order of sections 3 to 8 | Each set's id, hash, parts, stages, parameters and removal case, the decay set's none; each removal case lists every part, each changing some named case of its file; 74 parts in all |
| U2 | Each decay window the recall builder reads, `thin_rolloff`, `disputed_expiry` and `fade_out`, moved by one either way: U2-thin-rolloff-2, U2-thin-rolloff-0 and the others | The decay set's hash under the value, unlike the shipped one and each other; each recall case whose `state` facts change, with the facts it loses and gains, the case at the window's edge among them, each running otherwise |

## Claims

Foundation 5.4's placement, evidence and standing tables and its recall and links cases, recomputed by the generator through the reference engine and by `decide.rs` through `pneuma-rules`.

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
| V1: a verified quote admitted: link and constraint to both records, adaptation to the used one | Every conclusion `admitted`; x (1, 1, 0) and y (1, 1, 1) as (link, constraint, adaptation) | Confirmed |
| V2: an id alone gives a link only | `citation` and `later_citation` by id `admitted`; x and y (1, 0, 0) | Confirmed |
| V3: refused, `tainted` | The reply's own citation, the later citation and the constraint item `refused` by `tainted` | Confirmed |
| V4: refused, `not-captured` | The reply's own citation, the later citation and the constraint item `refused` by `not-captured` | Confirmed |
| V5: refused, `model-written` | `refused` by `model-written` | Confirmed |
| V6: refused, `already-counted` | `refused` by `already-counted` | Confirmed |
| V7: refused, `same-path` | The witness by the reply's own path `refused` by `same-path`; a repeat of a witness's path by `repeat-path` | Confirmed |
| V8: refused, `unmatched-paste` | The constraint item to the paste `refused` by `unmatched-paste`; its link and adaptation `admitted` | Confirmed |
| V9: a record only in `inferred[]` admitted when quoted | V1's facts, run and decision, equal as values | Confirmed |
| W1: a supersession by an Established maker stands and demotes one step | `stands`; `demoted(t)`, t counted `established`, final `disputed` | Confirmed |
| W2: a Thin maker's does not | `not-established`: `maker_established(s)` missing; t `established` | Confirmed |
| W3: a chain of three versions with the newest retracted | v3's `refused` by `retracted`, v2's `stands`: v1 `disputed`, v2 `established` | Confirmed |
| W4: two supersessions of one record give one step | Both `stands`, one `demoted(t)`: t `disputed`, not `thin` | Confirmed |
| W5: a contradiction of a Thin record marks it Disputed | `stands`; `disputed(t)`, t counted `thin`, final `disputed` | Confirmed |
| W6: a contradiction of an Established record changes nothing | `stands`; no `thin(t)`, so no `disputed(t)`; t `established` | Confirmed |
| W7: a model-written supersession stands only after the person's own copy or attach lifts the maker | W7-before, counted Established, `not-established`; W7-after `stands` | Confirmed |
| W8: a tainted maker's supersession never stands | `refused` by `tainted` | Confirmed |
| L1-L6 and L12: one case per skip reason (collapsed, rolled-off, expired, faded, unmatched-paste, erased, withdrawn) | Each `skipped` by its own reason alone, beside a `hit` | Confirmed |
| L7: each abstain reason alone | Each the held `abstain`, listed with `no-match` alone, and `no-match` alone for no match | Confirmed |
| L8: every pair of abstain reasons gives the earlier one in the order | Each of the ten pairs held the earlier and `outranked` the later: the six of the first four in L8, the four with `no-match` in L7 | Confirmed |
| N1: confirmed by a verified quote between the pair | `confirmed` by `confirm-by-quote`; `confirmed(a, b)` held | Confirmed |
| N2: confirmed by the person's joint use | `confirmed` by `confirm-by-joint-use` | Confirmed |
| N3: tainted, not confirmed | `refused` by `first-tainted` or `second-tainted`, under each confirming rule; nothing held | Confirmed |
| N4: a proposal with no confirming fact stays proposed, and why-not names the missing fact | `proposed`; why not gives `verified_between(a, b, ?c)`, `joint_use(a, b)` and `shared_kind(a, b)` missing | Confirmed |
| N5: a link retired after a move | `retired` by `retire-after-move`; `retired(a, b)` held | Confirmed |
| N6: a place correction that relinks | The moved link `retired` and the new pair `confirmed`, in one run | Confirmed |
| N7: the shared-kind rule fires on synthetic kind paths and stays inert on first-slice data | N7-kind `confirmed` by `confirm-by-shared-kind`; N7-modes `proposed`, `shared_kind` missing; no case with its places cut to their blocks writes `shared_kind` | Confirmed |

Foundation 7.1's acceptance of F3.3f, every part of every set changes some case, is U1's: each of the 74 parts changes at least one named case of its set's file, and the decay set has none (section 8.2).

## Conformance

What a second implementation must reproduce, and how it is compared.

- **Files and envelope.** `spikes/vectors/decide/place.json`, `evidence.json`, `standing.json`, `recall.json`, `links.json` and `sets.json` follow the envelope in [README.md](README.md). A place, evidence, standing, recall or links case's `input` is `{batch, why_not?}`, each why-not query `{rule, head}`, and V3-tool-kinds' also has `tools`, each `{session, seq, kind}`; its `expect` is `{facts, run, why_not?, decision}`. P10's, V10's, W9's, L9's and N8's `input` is `{set}` and their `expect` `{parts: [{part, lints, changes}]}`. A P11, V11, W10, L10 or N9 case's `expect` is `{refused: [{code, where}]}`. A V12 case's `input` is `{set, taint_sources, tools?}` and its `expect` `{hash}`, or `{taints}` when it has `tools`. An L11 case's `input` is `{set, order, case}`, the order as the five reasons and `case` the case whose facts it runs, and its `expect` `{hash, abstain, reasons}`. U1's `input` is `{sets}`, the six names, and its `expect` `{sets: [{set, id, hash, parts, stages, params, removal}], parts}`, each set's `parts` its part ids in `reason.parts` order, `params` its parameter names sorted, `removal` a case id or null, and the last `parts` the total. A U2 case's `input` is `{set, param, value}` and its `expect` `{hash, changes: [{case, removed, added}]}`, `removed` and `added` lists of `state` atoms, sorted.
- **Error codes.** The builders' codes are the Code table's, in its order: `BuildError::ALL` in `pneuma-decide` (F3.4). They appear in `refused`, never as a case's `error`, since a refusal lists every problem.
- **Decimal members.** `read_seq` and `seq` are seqs, decimal strings of at most 2^53 − 1 (2.1); every id is a string. A record's `verifies` and `cap` are JSON booleans, and each of its `counts` a decimal string, compared as a number. A recall batch's `now` and a record's `written` and `ticks` are decimal strings; `matched`, `erased`, `withdrawn`, `in_scope`, `matches`, `verifies` and the query's `out_of_scope` and `unknown_terms` are JSON booleans; a decision's `abstain` is a string or null. In a links batch every seq is a decimal string, and a pair, in a batch or a decision, is a list of two ids. U1's stages and total and U2's `value` are decimal strings. The items carry no count: a record's `gains` names each item once per gain.
- **Byte for byte.** The set's hash, V12's, L11's, U1's and U2's hashes, every fact, held atom and trace entry, and every pointer. Runs, answers and decisions are compared as parsed values.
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
| `overturn:cleared` | V3-cleared | none |
| `overturn:model-written` | V5 | none |
| `overturn:not-captured` | V4 | none |
| `overturn:repeat-path` | V7 | none |
| `overturn:same-path` | V7 | none |
| `overturn:tainted` | V3 | none |
| `overturn:unmatched-paste` | V8 | none |
| `rule:cite-by-id` | V2 | none |
| `rule:cite-by-quote` | V1 | none |
| `rule:copy-witnesses` | V7 | none |
| `rule:quote-adds-constraint` | V1 | none |
| `rule:taint-of-session` | V3 | none |
| `rule:used-by-id` | V2 | none |
| `rule:used-by-quote` | V1 | none |

Every part of the standing set, likewise; W9 lists every case each changes. Removing `supersession-stands` or `contradiction-stands` leaves `demote` or `mark-disputed` reading a predicate no rule concludes, so the checker refuses it and the repair gives that predicate (1.3).

| Standing part | A case its removal changes | Lints of its plain removal |
|---|---|---|
| `conflict:superseded` | W5-superseded | none |
| `overturn:retracted` | W3 | none |
| `overturn:tainted` | W8 | none |
| `rule:contradiction-stands` | W5 | `unknown-predicate` |
| `rule:demote` | W1 | none |
| `rule:mark-disputed` | W5 | none |
| `rule:supersession-stands` | W1 | `unknown-predicate` |

Every part of the recall set, likewise; L9 lists every case each changes. Removing `eligible` or `hit` leaves a rule reading a predicate no rule concludes, so the checker refuses it and the repair gives that predicate; removing an abstain rule inside the order, or an outranking pair, leaves two reasons unranked under `abstain-first`, and the repair keeps the order the set completed to among the rules left, or lets the conflict stay undecided (1.3).

| Recall part | A case its removal changes | Lints of its plain removal |
|---|---|---|
| `conflict:abstain-first` | L8-out-of-scope-unknown-place | none |
| `outranks:abstain-none-verified>abstain-no-match` | L7-none-verified | `unranked-conflict` |
| `outranks:abstain-out-of-scope>abstain-unknown-place` | L8-out-of-scope-unknown-place | `unranked-conflict` |
| `outranks:abstain-unknown-place>abstain-unknown-terms` | L8-unknown-place-unknown-terms | `unranked-conflict` |
| `outranks:abstain-unknown-terms>abstain-none-verified` | L8-unknown-terms-none-verified | `unranked-conflict` |
| `overturn:collapsed` | L1 | none |
| `overturn:erased` | L6 | none |
| `overturn:expired` | L3 | none |
| `overturn:faded` | L4 | none |
| `overturn:has-hit` | L7-hit | none |
| `overturn:rolled-off` | L2 | none |
| `overturn:unmatched-paste` | L5 | none |
| `overturn:withdrawn` | L12 | none |
| `rule:abstain-no-match` | L7-no-match | none |
| `rule:abstain-none-verified` | L7-none-verified | `unranked-conflict` |
| `rule:abstain-out-of-scope` | L7-out-of-scope | none |
| `rule:abstain-unknown-place` | L7-unknown-place | `unranked-conflict` |
| `rule:abstain-unknown-terms` | L7-unknown-terms | `unranked-conflict` |
| `rule:eligible` | L1 | `unknown-predicate` |
| `rule:hit` | L7-hit | `unknown-predicate` |

Every part of the links set, likewise; N8 lists every case each changes. Every plain removal passes the checker: no rule reads a predicate only another concludes, and removing one outranking pair leaves the other two confirming rules, which share its head, outranking `retire-after-move`, so their team still beats it ([reason.md](reason.md), 2.1); the case where that rule alone confirms a moved link changes.

| Links part | A case its removal changes | Lints of its plain removal |
|---|---|---|
| `conflict:confirmed-or-retired` | N5-quote | none |
| `outranks:confirm-by-joint-use>retire-after-move` | N5-joint-use | none |
| `outranks:confirm-by-quote>retire-after-move` | N5-quote | none |
| `outranks:confirm-by-shared-kind>retire-after-move` | N5-kind | none |
| `overturn:first-tainted` | N3-first | none |
| `overturn:model-written-citation` | N3-model-written | none |
| `overturn:second-tainted` | N3-second | none |
| `rule:confirm-by-joint-use` | N2 | none |
| `rule:confirm-by-quote` | N1 | none |
| `rule:confirm-by-shared-kind` | N7-kind | none |
| `rule:retire-after-move` | N5 | none |

The builders' refusal codes are an enum without a removal seam: no code is a rule, and each is some P11, V11, W10, L10 or N9 case's. The `taint_sources` list is a parameter, not a part: V12 shows that each change of it changes the set's hash and V3-tool-kinds that the shipped list decides which replies are tainted. The abstain order is the recall set's outranking pairs, each a part above; L11 shows that each other order changes the set's hash and the reason a query gives. The decay set has no part to remove: U2 moves each window the recall cases read by one and changes some of them, and `pneuma-grade`'s claims hold the other two (section 8.3).

## Mutants

### Hand list

`tools/hand_mutants.toml` holds the place set's mutants, changes that removal cannot make: a default rule made fixed, conflict keys widened and narrowed, outranking reversed, an overturn condition's targets cut or widened, and a variable rebound. Each names the test that must fail: for a change to what the set decides, `shipped::each_case_holds_what_the_design_says`, which now reads the place cases from `place.json`, or `decide::each_place_case_runs_as_its_vector_says`; for the type list, `pneuma-place`'s pin of it. [reason.md](reason.md), "Mutants", lists them with the cases each fails. F3.3a adds two for the other-session test, and points the repair's mutant at `tests/common/mod.rs`, where `shipped.rs` and `decide.rs` now share it. Each fails P7-after-claim's run in `decide::each_place_case_runs_as_its_vector_says`, which compares the run and why-not answers alone, the decisions' set hash being `decide::each_decision_names_its_sets_id_and_hash`'s:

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
| `rules/evidence.toml` | `kind = "default"` under `taint-of-session` | `kind = "fixed"` | every case, since the checker refuses an overturn condition on a fixed rule (F8.1c) |
| `rules/evidence.toml` | `cleared`'s targets, `["taint-of-session"]` | `["cite-by-quote"]` | V3-cleared, whose reply's own quote is then refused and its taint kept (F8.1c) |

The standing set's mutants of F1.5 and gate A (`maker_established` dropped from either rule, `retracted` reading `?z`, `mark-disputed` reading `?z`, `superseded`'s keys narrowed) name `shipped::each_case_holds_what_the_design_says`, which now reads the standing cases from `standing.json`, and each fails a W case there: [reason.md](reason.md), "Mutants", names it. F3.3c adds one for each variable a change leaves well-formed, for each overturn condition's targets cut, and for the fixed rule, each against the same test; the reference, run on each, fails the same cases:

| File | Text | Replacement | Case that must fail |
|---|---|---|---|
| `rules/standing.toml` | `body = [["supersedes", "?s", "?t"], ["maker_established", "?s"]]` | `body = [["supersedes", "?s", "?t"], ["maker_established", "?t"]]` | W1, since `maker_established` is written for makers only (reading 37) |
| `rules/standing.toml` | `body = [["tainted", "?s"]]` | `body = [["tainted", "?t"]]` | W8 |
| `rules/standing.toml` | `body = [["retracted", "?s", "?t"]]` | `body = [["retracted", "?t", "?s"]]` | W3 |
| `rules/standing.toml` | `body = [["contradiction_stands", "?s", "?t"], ["thin", "?t"]]` | `body = [["contradiction_stands", "?s", "?t"], ["thin", "?s"]]` | W5 |
| `rules/standing.toml` | `targets = ["supersession-stands", "contradiction-stands"]` under `tainted` | `targets = ["supersession-stands"]` | W8-contradiction |
| `rules/standing.toml` | `targets = ["supersession-stands", "contradiction-stands"]` under `retracted` | `targets = ["contradiction-stands"]` | W3 |
| `rules/standing.toml` | `kind = "fixed"` of `demote` | `kind = "default"` | Every case: the checker refuses the set, since `superseded` then joins two default rules no outranking pair ranks (`unranked-conflict`) |

The recall set's mutants of F1.5 and gate A (`matches` dropped from `hit`, `has-hit` binding the candidate's record, `abstain-none-verified` reading any eligible record, a skip reason's targets widened to an abstain rule, and `hit` made default) name `shipped::each_case_holds_what_the_design_says`, which now reads the recall cases from `recall.json`, or the rule kinds' pin, and each fails an L case there: [reason.md](reason.md), "Mutants", names it. F3.3d adds one for each skip reason's variable a change leaves well-formed, for `has-hit`'s targets cut, for the conflict's key widened, and for two reasons swapped in the order, each against the same test; the reference, run on each, fails the same cases:

| File | Text | Replacement | Case that must fail |
|---|---|---|---|
| `rules/recall.toml` | `body = [["state", "?r", "collapsed"]]` | `body = [["state", "?z", "collapsed"]]` | L1, its hit skipped |
| `rules/recall.toml` | `body = [["state", "?r", "rolled-off"]]` | `body = [["state", "?z", "rolled-off"]]` | L2 |
| `rules/recall.toml` | `body = [["state", "?r", "expired"]]` | `body = [["state", "?z", "expired"]]` | L3 |
| `rules/recall.toml` | `body = [["state", "?r", "faded"]]` | `body = [["state", "?z", "faded"]]` | L4 |
| `rules/recall.toml` | `body = [["state", "?r", "unmatched-paste"]]` | `body = [["state", "?z", "unmatched-paste"]]` | L5 |
| `rules/recall.toml` | `body = [["state", "?r", "erased"]]` | `body = [["state", "?z", "erased"]]` | L6 |
| `rules/recall.toml` | `body = [["state", "?r", "withdrawn"]]` | `body = [["state", "?z", "withdrawn"]]` | L12 |
| `rules/recall.toml` | `has-hit`'s targets, ending `"abstain-none-verified", "abstain-no-match"` | ending `"abstain-none-verified"` | L7-hit, which abstains `no-match` beside its hit |
| `rules/recall.toml` | `key = []` of `abstain-first` | `key = [0]` | L8-out-of-scope-unknown-place, which holds both reasons |
| `rules/recall.toml` | the pairs `abstain-unknown-terms` over `abstain-none-verified` and `abstain-none-verified` over `abstain-no-match` | `abstain-unknown-terms` over `abstain-no-match` and `abstain-no-match` over `abstain-none-verified` | L7-none-verified, which abstains `no-match` |

The links set's mutants of F1.5 and gate A (`proposed` dropped from each confirming rule, `moved` dropped from `retire-after-move`, `model-written-citation`'s targets widened, a confirming rule reading another pair's proposal, and the conflict's keys narrowed to the second record) name `shipped::each_case_holds_what_the_design_says`, which now reads the links cases from `links.json`, and each fails an N case there: [reason.md](reason.md), "Mutants", names it. F3.3e adds one for each overturn condition's variable a change leaves well-formed, for each taint condition's targets cut, for the quoting record bound to the first of the pair, for an outranking pair reversed, for the conflict's keys narrowed to the first record, and for a move of another pair retiring a link, each against the same test; the reference, run on each, fails the same cases:

| File | Text | Replacement | Case that must fail |
|---|---|---|---|
| `rules/links.toml` | `body = [["tainted", "?a"]]` | `body = [["tainted", "?b"]]` | N3-first |
| `rules/links.toml` | `body = [["tainted", "?b"]]` | `body = [["tainted", "?a"]]` | N3-second |
| `rules/links.toml` | `body = [["model_written", "?c"]]` | `body = [["model_written", "?a"]]` | N3-model-written-cited, where b quotes note a |
| `rules/links.toml` | `first-tainted`'s targets, the three confirming rules | without `confirm-by-shared-kind` | N3-kind-first |
| `rules/links.toml` | `second-tainted`'s targets, the three confirming rules | without `confirm-by-joint-use` | N3-second |
| `rules/links.toml` | `["verified_between", "?a", "?b", "?c"]` of `confirm-by-quote` | `["verified_between", "?a", "?b", "?a"]` | N1-second, where b quotes a |
| `rules/links.toml` | `confirm-by-quote` over `retire-after-move` | the pair reversed | N5-quote, which then retires |
| `rules/links.toml` | `key_a = [0, 1]` and `key_b = [0, 1]` | `[0]` each | N6 and N6-kind, whose retired and confirmed pairs share a |
| `rules/links.toml` | `["moved", "?a", "?b"]` of `retire-after-move` | `["moved", "?a", "?z"]` | N5-one-of-two, where a's move retires only the earlier link |

F3.3f adds the entries of section 8.4, so that each set has each of foundation 2.5's kinds its text allows, which `shipped.rs` checks of the whole list (D24). `tools/hand_mutants.py` killed every `rules/` entry of the list, 102 of them, on 2026-12-07.

F3's milestone review (2026-12-08) adds one entry for each target it gave an overturn condition, cut again, and one for each target it found no case for, added where it must not be, each against `shipped::each_case_holds_what_the_design_says`:

| File | Text | Replacement | Case that must fail |
|---|---|---|---|
| `rules/evidence.toml` | `tainted`'s targets, from `cite-by-quote` | without `cite-by-quote` | V3, whose reply then keeps its quote's citation |
| `rules/evidence.toml` | `tainted`'s targets, from `cite-by-quote` | without `cite-by-id` | V3-id |
| `rules/evidence.toml` | `not-captured`'s targets, from `cite-by-quote` | without `cite-by-quote` | V4 |
| `rules/evidence.toml` | `not-captured`'s targets, from `cite-by-quote` | without `cite-by-id` | V4-id |
| `rules/links.toml` | `first-tainted`'s targets | with `retire-after-move` | N5-tainted, whose moved link then keeps its place, retired by nothing and confirmed by nothing |
| `rules/links.toml` | `second-tainted`'s targets | with `retire-after-move` | N5-second-tainted |

It also adds one entry for each step of reading 8's order, the two arms of the place state's match swapped, against the test named:

| File | Text | Replacement | Test that must fail |
|---|---|---|---|
| `crates/pneuma-decide/src/place.rs` | the `retracted` arm, then `replaced` | swapped | `d26_each_place_case_agrees`: P4-replaced-and-retracted reads `replaced` |
| `crates/pneuma-decide/src/place.rs` | the refusal arm, then `retracted` | swapped | `d26_each_place_case_agrees`: P5-retracted-closed reads `retracted` |
| `crates/pneuma-decide/src/place.rs` | the `replaced` arm, then `same-as-default` | swapped | `d26_each_place_case_agrees`: P8-replaced reads `same_as_default` |
| `crates/pneuma-rules/tests/decide.rs` | `state_of`'s `retracted` arm, then `replaced` | swapped | `each_decision_is_read_from_the_run`: P4-replaced-and-retracted |

F3.4 adds the crate's entries, each a change to a builder or the shipped sets that cargo-mutants does not make, each against the test named in `crates/pneuma-decide/tests/`:

| File | Text | Replacement | Test that must fail |
|---|---|---|---|
| `src/place.rs` | `MODEL_CLAIMS` of 256 | 255 | `d26_each_place_case_agrees`: P11-bad-input-model-claims refuses the 256th claim too |
| `src/read.rs` | a mode is block 1 to 6 | 1 to 5 | `d26_each_place_case_agrees`: P3-three's claim of Actions, `b6`, is `closed` |
| `src/evidence.rs` | `COPY_GROUP` of 128 | 129 | `d26_each_evidence_case_agrees`: V11-bad-input-copy-many's group of 129 loads |
| `src/read.rs` | a taint's source a tool kind, `received` or `flag` | without `received` | `d26_each_evidence_case_agrees`: V3-received is refused |
| `src/read.rs` | a taint's source a tool kind, `received` or `flag` | without `flag` | `d26_each_evidence_case_agrees`: V3-flag is refused (F8.1c) |
| `src/standing.rs` | `thin_fact` reads `g.capped` | `g.counted`, the stricter reading | `d26_each_standing_case_agrees`: W5-capped loses its mark |
| `src/recall.rs` | `eligibility` stamped in the query's period | a period later | `d26_each_recall_case_agrees`: the stamp is not the batch's `now` |
| `src/links.rs` | `KIND_DEPTH` of 2 | 1 | `d26_each_links_case_agrees`: N1's two records in Text write `shared_kind` |
| `src/decision.rs` | `engine: true` | `false` | `d26_each_place_case_agrees`: the stamp names no engine |
| `src/shipped.rs` | the place set's hash | its last digit changed | `d32_each_shipped_hash_is_cers_digest`: `shipped()` refuses the set |
| `src/shipped.rs` | a record's `read` | the seq after | `d36_each_rule_set_record_seals_to_the_profiles_bytes`: O1-rules differs |

`tools/hand_mutants.py` killed all ten on 2026-12-07.

F3's milestone review (2026-12-08) adds one, for the reader's digit bound, which no decided case reached until D28's near misses at 2^53 − 1 (reading 72):

| File | Text | Replacement | Test that must fail |
|---|---|---|---|
| `src/read.rs` | `SAFE_DIGITS` of 16 | 15 | `d28_near_misses_are_decided_as_the_reference_decides_them`: P1's read seq of 2^53 − 1 is refused |

### cargo-mutants

F3.3a to F3.3f add no crate code, only tests over `pneuma-rules`, whose run is in [reason.md](reason.md).

F3.4 ran `cargo mutants -p pneuma-decide` with `.cargo/mutants.toml` over the whole crate, as the mutants workflow runs every crate each night. The first run tested 634 mutants: 471 caught, 143 unviable, none timed out, and 20 missed. Thirteen were dead code to the vectors and are killed now: the `taint_sources` list's enum (D29); a record id a digit short or in capitals, a retraction at its claim's seq in the place and standing builders, a mode or a pair under one listed open, the adaptation counts' bound, and a turn's path (D28); and the five places a decision meets a run it has no reading for, as a set's other overturn id, an undecided eligible record, or abstain reasons in no one order (D37). A rerun over the nine functions that held them caught all 91 of their mutants. The other seven are equivalent and are excluded in `.cargo/mutants.toml`, each with its reason: five compare two seqs of an accepted batch, which are never equal (`repeated-seq`), or keep a third-earliest turn of a path, which finds no repeat the two earliest do not; two order two record ids, and equal ids give one pair in either order. The second run, over the crate as it lands, is the table's row; its unviable mutants do not compile.

| Crate | Mutants | Excluded | Caught | Unviable | Missed | Timed out |
|---|---|---|---|---|---|---|
| `pneuma-decide` | 634 | 7 | 484 | 143 | 0 | 0 |

The fixes after F3's milestone review of decide and state ran `cargo mutants --workspace --in-diff` over their diff from `6ba3d04`, where they started. Of this crate's code they change `day_secs` and `load`'s call of it (reading 69): `day_secs`'s six mutants are caught, its body as `Ok(0)`, `Ok(1)` and `Ok(-1)` and its guard as `true` by D34, its guard as `false` and `!=` for `==` by every test that loads the shipped sets, D39 and D40 first, and `load`'s body of `Ok(Default::default())` for a `Shipped` with no default does not compile. None is excluded. `pneuma-state`'s share of the run is in [state.md](state.md).

| Run | Mutants | Excluded | Caught | Unviable | Missed | Timed out |
|---|---|---|---|---|---|---|
| The milestone review fixes' diff | 7 | 0 | 6 | 1 | 0 | 0 |

## How this was checked

- The generator asserts every claim of the case table and section 1, in about a minute.
- The 37 cases F1.5 wrote by hand in `crates/pneuma-rules/tests/cases/place.toml` were rebuilt from batches through the builders, and gave the same facts, held atoms and why-not queries, before that file was removed; five cases were added (P3-also-cleared, P5-open, P7-no-session, P7-person, P9-also-same-address).
- The 28 evidence cases F1.5 and gate A wrote by hand in `crates/pneuma-rules/tests/cases/evidence.toml` were rebuilt from batches through the builder, each under its name, before that file was removed. Each holds the atoms its fixture held, but where the builder writes facts the fixture left out: V7, V7-second-paste and V7-later-paste decide every ordered pair of their groups (reading 20), so the capture also witnesses each paste and V7 also shows a repeat of a witness's path; V7-second-paste-both-ways, which wrote every pair by hand, is V7-second-paste now; and V7-beside-uses's one record with every refusal is two, a paste and a note, since a record is the person's copy or a model's, not both (reading 15). A paste reply's facts also hold `unmatched_paste` for the reply, which no rule reads for a reply. Fifteen cases were added (V3-after, V3-received, V3-other-session, V3-tool-kinds, V4-import, V4-card, V4-paste-of-capture, V5-kinds, V5-session, V6-after-paste, V8-import, V8-matched, V8-matched-in-batch, V8-pasted-twice, V8-paste-and-import), and V9 is V1's batch (reading 26).
- The 16 standing cases F1.5 and gate A wrote by hand in `crates/pneuma-rules/tests/cases/standing.toml` were rebuilt from batches through the builder, each under its name, before that file was removed. Each holds the atoms and gives the why-not answers its fixture did. Their facts are the fixture's, but for `thin` of the Thin maker of W2 and W2-contradiction, which the builder writes for every Thin record (reading 37) and no rule reads for a maker; and W7-before and W7-after, which gave W2's and W1's facts, now come from counts, so the builder's own reading of the maker's adaptation decides them (reading 29). Nine cases were added (W3-chain, W4-one-retracted, W5-capped, W5-capped-thin, W7-copy-only, W7-copies-two-days, W8-after, W8-received, W8-other-session).
- The 34 recall cases F1.5 and gate A wrote by hand in `crates/pneuma-rules/tests/cases/recall.toml` were rebuilt from batches through the builder, each under its name, before that file was removed, and each gave the fixture's facts, held atoms and why-not queries. Thirteen cases were added (L2-age-0, L3-age-1, L4-two-ticks, L4-durable, L5-import, L5-matched, L5-rolled-off, L7-record-out-of-scope, L7-unknown-place-core, L7-unknown-place-no-category, L7-unknown-place-includes, L7-place-open, L8-all-five).
- The 25 links cases F1.5 and gate A wrote by hand in `crates/pneuma-rules/tests/cases/links.toml` were rebuilt from batches through the builder, each under its name, before that file and its folder were removed. Each holds the atoms its fixture held and asks its why-not queries, and its facts are the fixture's, but that N5, N6 and N6-mixed also hold `proposed` of their moved link in force, which the builder proposes again (reading 55), and N5 asks why not of `confirm-by-shared-kind` too. Thirteen cases were added (N1-second, N2-three, N3-both, N3-after, N3-other-session, N3-received, N4-proposed-before, N5-second, N5-one-of-two, N5-moved-before, N6-kind, N7-same-kind, N7-kind-apart).
- F3.3f: the generator asserts U1 and U2 before writing `sets.json`; `cargo run -p pneuma-scan -- rules` passed on the six sets; and `tools/hand_mutants.py`, run over the list's 102 `rules/` entries, killed each.
- `decide.rs` runs every case through `pneuma-rules` and compares the run, trace included, the why-not answers, the decision's atoms, states, standings, results, abstain reasons and link states, P10, V10, W9, L9 and N8, V12's hashes and taint events, L11's hashes and abstain reasons, and U1 and U2, with the vectors; `shipped.rs` runs its order and removal checks over the same cases.
- The review of F3.3a to F3.3f (2026-12-07), each fix checked by undoing it: the batch orders of 1.4 by `test_batch_orders_follow_foundation_2_5`; W1-durable-maker, L7-unknown-place-includes-kind, N3-model-written-beside-joint-use and N3-model-written-kinds each fail on a builder or decision that drops what they show; the seq bound (reading 72) by `SeqRangeTest` and the five out-of-range cases; D1's split, by the two another-session hand mutants, each now killed by P7-after-claim's run, and by `a_limit_raised_leaves_every_case_running_as_its_vector_says`, which fails if a run test compares the hash again; the model claims a record takes (reading 73) by `ModelClaimsTest` and P11-bad-input-model-claims; and the links facts of the proposed pairs only (readings 59 and 60) by three `LinksFactsTest` tests, with all 19 links hand mutants still killed.
- The recheck of those fixes (2026-12-07), a copy group's size (reading 74): `CopyGroupTest`'s refusal test and V11-bad-input-copy-many fail on a builder without the bound, and its two cut tests on a `copy_group` that keeps one turn of each path; `test_copy_facts_as_section_4_2_words_them` fails on a builder that finds a repeat among the earliest turn of each path alone, or pairs a batch's own turn one way only; the vectors were unchanged by the builder's new pair and repeat search.

- F3.4 (2026-12-07): `pneuma-decide`'s tests in debug and release, D26 to D38 and X19, agree with every case of the five files, 198 decided and 152 refused, and every hash, 2,158 of the engine's vectors and the 21 changed sets of V12, L11 and U2 beside the six shipped, equals CER's `canon::digest`; `tools/hand_mutants.py` killed the ten entries of "Mutants"; cargo-mutants as below; `cargo run -p pneuma-scan -- rules` and the rest of the `scan` and `purity` jobs' commands passed on the repository, and the release tests passed in the `no-network` job's namespace after its canary.
- Fixes after F3's recheck, run on 2026-12-08: `cargo test -p pneuma-decide`, debug and release, passes. D27 runs each of the 198 decided batches reversed and in the orders the state crate's every-order seam tries ([state.md](state.md), reading 48), 55,197 orders in all, the count the test pins, and every one decides alike, in 12 s in release over the test's threads; D39 and D40 (reading 87) pass their 256 generated cases each, after the case kept in `generated.proptest-regressions` (reading 87).
- F3's milestone review of the rule sets (2026-12-08), each fix checked by undoing it or by the change the review found unnoticed. A tainted or pasted reply's own citation refused (reading 23; commit ce73d2f): with `tainted` and `not-captured` as they were, `decide.rs`'s evidence tests and `shipped.rs`'s `each_case_holds_what_the_design_says` fail on V3, and `tools/hand_mutants.py` kills the four entries of "Mutants" that cut the new targets; the state vectors' H10 and H18 follow ([state.md](state.md)). Tainted moved links and claims two conditions overturn (commit 6be7d97): N5-tainted, N5-second-tainted, P4-replaced-and-retracted, P5-retracted-closed, P8-replaced and W8-retracted, and the six entries of "Mutants" that widen a taint condition to `retire-after-move` or swap two arms of the place state, each of which every test passed before, are killed. D28's near misses through the reference (commit b1c44a5): `NearMissTest` fails on five changes to `tools/ref/decide.py`'s readers of open entries, a retraction's seq and a turn's path that the reference's other tests passed. The order helpers (commits b5a9dc0 and 272a831): `shipped.rs`'s shuffle check kills the three hand entries that leave one list of the at-once shuffle in its order, and `OrderHelpersTest` fails on the generator with its at-once batch shuffle dropped, with a shuffled set's targets or rule bodies left in order, or with a reversed set's parameter values left in order, which the test first found and the generator now reverses. The decay set's guard (commit dd6c70e): both its tests fail with the guard off. [reason.md](reason.md), reading 54, corrected on the fate step's cost (commit c79c6d7). After them the workspace's tests pass in debug and release, D26 agreeing with 204 decided and 152 refused cases and D27 with 55,210 orders; `make_decide_vectors.py --check` and `make_state_vectors.py --check` match; the reference's tests pass; and `cargo mutants --workspace --in-diff` over the fixes' diff finds no mutant, since they change tests, vectors, rule text and docs, and of the crates' sources only the evidence set's hash.
- F3's milestone review of decide and state (2026-12-08), each fix checked by undoing it. The evidence set's day tied to the profile's (reading 69; commit 5c1e5cc): D34 fails with `day_secs`'s guard taken out, and the reference's `DayTest` with `Shipped`'s check taken out. D28's near misses at 2^53 − 1 (reading 72; commit 152b594): the new hand entry, `SAFE_DIGITS` of 15, which no test failed before, fails D28, and `NearMissTest`'s new test fails with the reference's digit bound one less. After them the workspace's tests pass in debug and release; `make_decide_vectors.py --check` matches; the reference's tests pass; the 14 hand entries of this crate are killed; and cargo-mutants over the fixes' diff as above. The state crate's fixes are in [state.md](state.md).
- F3's milestone review, its fixes across the epics (2026-12-08), none of which changes behaviour. Question 5's sixth reading is called the owner's decision (commit 02bdead): the comment on `thin` in `rules/standing.toml`, `standing::thin_fact`'s doc comment, the references' `READINGS`, `thin_fact` and `Shipped` and W5-capped's description called reading 6 the plan's default, though the owner chose it on 2026-12-07, as [grades.md](grades.md), section 4.4, and section 5.5 here say. They are comments only: `make_decide_vectors.py` rewrites its six files unchanged, so the standing set's hash and every vector are as they were. Question 28's default, which [state.md](state.md)'s reading 1 takes, is listed under 2026-12-08's "Defaults taken" in `docs/decisions.md` (commit fdad773). `cargo mutants --workspace --in-diff` over their diff from `6f8a333`, where they started, finds no mutant, since the only Rust they change is a doc comment.
- The shared depth in Rust (2026-12-20), `shared_depth::both_shared_depths_agree_on_every_ordered_pair_of_paths` (7.2), checked by changing each function and undoing the change: the test fails at the first pair that differs with `links.rs`'s `shared_depth` giving 0 for one path with itself, one more than its count, the slots it shares counted from the last, or 0 for the one pair `b26-s26-s26` and `b26-s26-s25`, and with `pneuma-depth`'s count capped at 1. It lists no pair with the core: a place is never the core (2.1), and `pneuma-depth` has no path for it.

## Readings

Where the design is unclear or silent, and the reading taken.

1. **Where the place cases live.** [reason.md](reason.md), reading 37, wrote foundation 5.4's cases as hand-made fact fixtures until F3.3 made them vectors. Reading: `place.json` replaces `crates/pneuma-rules/tests/cases/place.toml`, which is removed, and `shipped.rs` reads the place cases from it, so the set's removal, order and naming checks run on facts the builders wrote. The other four sets keep their fixtures until F3.3b to F3.3e.
2. **`record_session` is the builder's.** Foundation 3.3's draft lists `record_session` among the place set's facts, but the engine compares no two values ([reason.md](reason.md), readings 1 and 39). Reading: reading 39 stands. The batch carries each record's session and each model's claim's, plain code compares the two, an id check, and writes `other_session(c)` when they differ; the overturn condition `other-session` reads it, on `by-model` and `later-replaces`, so a refused claim replaces nothing (P7-after-claim).
3. **A record of no session.** Design 3 lets a model claim "its own session's records", and design 6's `place` tool targets "current" or an "own-session record". A note, a decision or a supersession is captured with no session ([profile.md](profile.md), section 2.1). Reading: a record of no session is no session's own, so a model's claim of it is refused with `other-session` (P7-no-session). Should such a record gain a session (see "Open questions"), the builder compares it as any other.
4. **A model's claim carries its session.** The profile's `place-claim` kind holds an address and "also" entries, and its actor; it names no session. Reading: the builder takes a model's claim's session as an input member, and refuses a model's claim without one, so a claim of unknown session is never placed. Where `pneuma-state` reads it from is open (see "Open questions" below).
5. **The person's claims belong to no session.** Reading: the builder refuses a person's claim with a `session` member (P11-bad-input-person-session), so `other_session` is never written for the person, as [reason.md](reason.md), reading 39, says.
6. **Open as of the run's seq.** [reason.md](reason.md), reading 57, makes `closed` a test as of the run's seq. Reading: the batch's `open` is the open set as of `read_seq`, listing pairs, trios and kinds; modes are open from install (design 3; [place.md](place.md), section 7), so a mode listed is refused (P11-bad-input-open-mode). The first slice opens nothing, so every first-slice claim of a pair or trio is refused. Whether a claim refused while its category was closed places once the category opens, as this reading gives, is phase 2's to confirm when categories first open.
7. **The stored default.** Design 3 stores the default place with the capture. Reading: a batch carries each record's stored default, place and entries, and the builder never recomputes it, since the open set and the type list may have moved since the capture; `stored_default` is what capture calls.
8. **States and their order.** Design 6 gives the `place` tool four states. Reading: a claim's state is its candidate's fate, with the overturn conditions read in the order of the State table: a refusal first, since the tool must answer `refused` for a claim it refuses whatever else applies; then `retracted`, the person's own act on that claim; then `replaced`; then `same_as_default`. `by` lists every condition, so the order hides none. P4-replaced-and-retracted, P5-retracted-closed and P8-replaced each hold a claim two conditions overturn, one for each step of the order, which F3's milestone review (2026-12-08) found no case held.
9. **Every problem, never the first.** Foundation 3.3 has `pneuma-decide` avoid "only the first problem reported" (foundation 9). Reading: a builder reads the whole batch and refuses it with every problem in reading order (2.3), each check reading only the input; a later check that needs an earlier value the batch got wrong is skipped, so a bad seq gives no `after-read` beside it (P11-every).
10. **Seqs compare as numbers.** Reading: `later` compares seqs as integers (P3-three), never as text, and a seq after `read_seq` is refused, since a run decides as of its seq.
11. **An act's entry equal to the place in force.** Design 3 keeps "also" entries beside the place, and the builder refuses an entry equal to its own claim's address. Reading: the person's act names no address, so its entries may hold the address a later claim places (P9-also-same-address); the decision reports them as set, since design 8's counts read a place's modes as a set ([place.md](place.md), P16 and P32).
12. **P10's form.** Reading: P10 gives, as V10 does, each part's lints and the names of the cases it changes, not each changed outcome, which `decide.rs` recomputes; that keeps the file small and every change named.
13. **Where the evidence cases live.** As reading 1 for the place set: `evidence.json` replaces `crates/pneuma-rules/tests/cases/evidence.toml`, which is removed, and `shipped.rs` reads the evidence cases from it. The standing, recall and links sets keep their fixtures until F3.3c to F3.3e.
14. **The batch's own records and the log's.** Design 5 regrades at turn close, in the reply's write batch, and [reason.md](reason.md), reading 45, has plain code read the log's events and never decide them again. Reading: a batch splits its own records from the log's (`earlier`); a use's reply is the batch's own; and a run decides only the copies that include one of its own turns, so a copy the log already holds a witness for is never decided twice (V7-later-paste, V8-matched).
15. **Not captured and model-written, apart.** Design 9 lists "not captured" and "model-written" as two refusals, and the set's draft comment read `not_captured` as "not a captured turn", which every model-written record also is, so `model-written` would refuse nothing `not-captured` did not and its removal would change no case. Reading: `not_captured` holds for a turn by `paste` or `import`, the person's copy, which design 5's list of adaptation names and from which it excludes the app's own capture; `model_written` for a note, a decision and a supersession. Each refusal then has its own records (V4, V5), and a card, a capture though no hook saw it, is captured (V4-card).
16. **Sessions of model-written records.** Taint and `already_counted` read a record's session. A note, a decision or a supersession carries one only where the capture path supplies it (reading 3 and "Open questions"). Reading: such a record of no session is tainted by no event and writes no `already_counted`; `model-written` refuses its uses whatever its session (V5, V5-session). Once those kinds carry a session, design 7's "every record the model then writes" is tainted by its session's events through this builder as it stands.
17. **Taint lasts to the session's end.** Design 7 taints the turns made after reading outside content, and leaves clearing taint to decide (design 12, item 7); foundation 12's question 17 defaults to "not in the foundation". Reading: a record is tainted when its session has a taint event at an earlier seq, whatever comes after it; a later event taints no earlier turn (V3-after), and nothing clears taint, the plan's default for question 17 (`docs/decisions.md`, 2026-12-07). Should the person's act clear it later, that act is an overturn condition on the taint, as the default says, in a new version of the set. Superseded in part by reading 89 (F8.1c, 2026-12-16): the person's clearing of a record now lifts that record's taint, and nothing else does.
18. **Received taint.** Design 7 taints a turn that receives a tainted record in `hits[]` or from `get`, and the profile's taint event names its source, `received` among them. Reading: the builder reads a `received` event as any other (V3-received); recall writes it (F8.3, F9.1b), and capture the tool kinds' (F8.1c).
19. **The shipped taint sources.** [reason.md](reason.md), reading 46, left the list provisional. Reading: final for the first slice, `web-fetch`, `web-search` and `outside-tool`, the tools whose output is outside content (design 7); `shell`, `file-read` and `file-edit` stay out, since a command or a file in the project reads the person's own content, which design 7 does not call outside. Capture writes one event per use of a listed kind and none for another (V3-tool-kinds, V12-events), so F8.1c's client tests can add a kind by a new version of the set, which a changed hash names (V12).
20. **Both ways round.** Design 5 counts "each witness, one per capture path", and a copy of a reply is the same bytes the reply is. Reading: a group names every turn equal in bytes, and the run decides each ordered pair (r, w), r the reply and w its copy, so a capture and a paste of it witness each other (V4-paste-of-capture, V7-second-paste), as [reason.md](reason.md), reading 58's cases had it. `repeat_path(r, w)` holds when a third turn of the group has w's path and an earlier seq; r itself having w's path is `same_path`.
21. **An unmatched paste.** [reason.md](reason.md), reading 45, reads a paste as unmatched "while no witness event in the log matches it to a capture by another path". Reading: the builder reads the groups, which hold the log's witness events and the batch's own matches, so a paste or an import is unmatched when no turn of its group is captured: a match in the same batch counts (V8-matched-in-batch), and another paste or an import of it does not (V8-pasted-twice, V8-paste-and-import).
22. **Already counted in one batch.** [reason.md](reason.md), reading 45, writes `already_counted(y, x)` when a reply of x's session earlier in the batch quotes or cites y. Reading: only a captured turn's use counts there, since a paste's or a model-written record's use of y is refused and gives y nothing (V6-after-paste, V5-session); x's own quote and id of y are one use, which the conflicts keep one of (V1-and-id).
23. **What a refusal refuses, settled.** [reason.md](reason.md), reading 43, left it to F3.3b. Reading: design 5 adds a use's items to both records and counts either "only from a captured, untainted reply", and design 7 makes a verified use, which "adds items to both records", only of "the session's captured, untainted reply"; foundation 3.3 and 5.9 say the same ("a tainted reply's quotes and ids add nothing to any record"). So `tainted` and `not-captured` refuse every conclusion of a use, the reply's own citation as well as the used record's later citation and the quote's constraint item, and neither record gains anything (V3, V3-id, V4, V4-id). `model-written` and `already-counted` refuse what the used record gains, and the reply keeps its own verified citation: design 6 counts a note's citation for the note and gives the cited record nothing (V5), and "once per citing session" limits a session's uses of the used record, while each later reply is a record of its own whose citations are its own (V6, V6-same-batch). F3.3b first read design 7's tainted turns, whose uses "add nothing to other records", as leaving a tainted or pasted reply its own citation; F3's milestone review (2026-12-08) found that reading against design 5, design 7's verified use and the plan, and added `cite-by-quote` and `cite-by-id` to the targets of the two conditions, a new hash of the set (V3, V4, V7-beside-uses).
24. **One verify result per record.** Reading: a batch carries one `verifies` per record, the result at the write of the batch's replies, which share one write batch at turn close (design 5, "During a turn"); every use of a record in the batch reads it.
25. **Not verified.** Reading: a conclusion with no candidate is `not-verified`, since every use writes its match and only `verified(y)` can be missing (V2-unverified); the decision never reads absence otherwise.
26. **V9 and `inferred[]`.** Design 7 admits a verified use of a record returned only in `inferred[]`: "the verified quote, not similarity, is the evidence". Reading: the batch names no list a record was returned in, and the builder refuses a use that does (V11-bad-input-list), so V9's batch is V1's and decides as V1 does; that nothing in the facts tells the lists apart is the property.
27. **No new refusal code.** Reading: the evidence builder gives five of 2.3's codes and no new one; a use whose reply is a record of the log rather than the batch's own is `unknown-record` (V11-unknown-reply), since the batch holds no such reply.
28. **Items per batch.** Reading: the decision gives each record's items in this batch from the held conclusions, as a list with one name per item rather than a count per kind; F8.2 counts them into the record's factors, where the counts' caps and per-day limits apply (design 5). The run never reads a grade. A count per kind would put the three item names beside counts, and where all three are prime the word-to-prime check reads that as a table ([scan.md](scan.md), section 11); a list of names holds no integer.
29. **Every maker is a model's.** Design 5 counts as adaptation for a model-written maker's standing "only the person's own acts on it: copying it or attaching it to a prompt". In the first slice every supersession is written by `record_supersession` and every contradiction is a note's marked citation (design 6), so every maker is a model's. Reading: `maker_established` counts adaptation from a maker's `copy` and `attach` alone, for every maker, and the builder refuses a contradiction whose note is no note (W10-bad-input-contradiction-by-turn). Should a maker of another kind come later, its adaptation counts in full, in a new version of the builder.
30. **Opening and attaching apart.** Design 5 counts "a reuse: the person opens the record in the app or attaches it to a prompt" as one adaptation act, but the standing test counts attaching and not opening, and the profile's `act` kind names `attach` beside `copy` and `reuse`. Reading: a record's counts split design 5's reuse into `open`, the profile's `reuse` act, and `attach`, so the grade counts both and the maker's standing only `attach` (W7-before, W7-after); a `reuse` count is refused (W10-bad-input-count-reuse). Copies and attaches are counted once per record per day as design 5 says, before the batch: two copies on two days are two (W7-copies-two-days).
31. **The decision gives standing, not grades.** Design 9's table gives "stands or not; Disputed; one-grade demotion", and `pneuma-grade`'s final grade orders the step and the mark ([reason.md](reason.md), reading 47; [grades.md](grades.md), section 4). Reading: the decision gives each record's `Standing`, `{cap, demoted, disputed}`, as `final_grade` takes it, and no grade, so the precedence stays in one place; the generator asserts the final grades through the grades reference, and `decide.rs`, whose crate does not depend on `pneuma-grade`, checks the standing. F3.4's `pneuma-decide` and F3.5's state builder hand it to `final_grade`.
32. **Not established, whatever else.** Reading: a supersession or contradiction whose maker's own count is below Established forms no candidate, so its state is `not-established` whether or not taint or a retraction also applies; plain code reads only the trace, and the viewer shows it as not standing either way. Once its maker is lifted, taint and retraction decide it (W8, W3).
33. **The cap is the batch's.** Design 5 writes a model-written record no higher than Thin until an item is counted for it after its write, and [grades.md](grades.md), section 4.1, leaves `cap` to plain code. Reading: the batch carries `cap` for each model-written record, since counts say nothing of when their items came; a turn has none, the cap at write for captures being left out (design 5), and a turn with a `cap` member is refused (W10-bad-input-turn-cap). A maker's standing reads its counts and not its cap: the copy and attach that lift it are items counted after its write.
34. **One contradiction per note and target.** `retracted(s, t)` names the pair ([reason.md](reason.md), reading 63), so two contradictions of one record by one note could not be retracted apart. Reading: the builder refuses a second (W10-bad-input-contradiction-twice), and F8.3's `record_note` writes one contradiction per target, however many of the note's citations of it are marked.
35. **Where the standing cases live.** As readings 1 and 13: `standing.json` replaces `crates/pneuma-rules/tests/cases/standing.toml`, which is removed, and `shipped.rs` reads the standing cases from it. The recall and links sets keep their fixtures until F3.3d and F3.3e.
36. **As of the previous seq.** Design 5 reads the maker's own count "as of the previous seq, before any demotion, so a replay cannot flip it". Reading: the batch's counts are those as of `read_seq`, the seq before the recount's own events. A count holds no demotion or mark, which apply to the grade and not to the items, so a run depends only on the log up to `read_seq`, and a record superseded in the same recount still makes its own supersession stand (W3-chain).
37. **`thin` for every record.** Reading: the builder writes `thin(t)` for every record of the batch whose grade, counted and capped, is Thin, a maker included, not only for a contradiction's target, so `mark-disputed` must join the contradiction's own target (W5-two-targets, W8-one-of-two); `maker_established` is written for makers only, since no rule reads it of another record.
38. **A supersession is its own maker.** The profile's `supersession` kind carries its `target`: the record `record_supersession` writes is both the supersession and the record making it. Reading: `supersedes(s, t)` names that record as `s`, so its own count is the maker's and a retraction names it in `of`; a supersession of itself is refused (W10-bad-input-own-target), and a `target` on any other kind (W10-bad-input-note-target). A contradiction is an event of its own, so its id is the contradiction's and its `note` the maker.
39. **Where the recall cases live.** As readings 1, 13 and 35: `recall.json` replaces `crates/pneuma-rules/tests/cases/recall.toml`, which is removed, and `shipped.rs` reads the recall cases from it. The links set keeps its fixture until F3.3e.
40. **What plain code checks, and what the set decides.** Design 9 has plain code match, order and verify, and the set decide which records may be hits and when a query abstains. Reading: the batch carries the results of plain code's checks as booleans, a record's `in_scope` (the index key's scope, step 1), `matches` (place, mode and known terms, steps 2 and 3) and `verifies` (step 6), and the query's `out_of_scope` and `unknown_terms` (step 2's report: the term lookup is `pneuma-recall`'s, F4.5), and the builder writes them as given. It computes only what reads the log's state, the skip states and `unknown_place`, as the other builders compute `closed` and `tainted`. The order of hits (steps 4 and 5) and the similarity half (step 7) read nothing the set decides and stay in `pneuma-recall`; the set never orders.
41. **A record's state from its grade.** Design 7 skips collapsed, rolled-off, expired and faded records, and foundation 3.3's draft writes `state` "from its grade, age and ticks". Reading: the batch carries each record's final grade as of `read_seq`, its write period and its fade ticks as of `now`, and the builder asks the grades reference's `recall_state` for the grade at age `now` − `written` under the decay set's windows ([grades.md](grades.md), section 5): `never` is `collapsed`, and `in` writes no state. A record written after `now` would have a negative age, which `pneuma-grade` refuses, so the builder refuses it as `after-read` (L10-after-now). Periods are decimals from 0, since a write's period is its log entry's (foundation 2.4), never a client's claim.
42. **An unknown place.** Design 7 has `place` filter exactly and `includes` name a mode, and foundation 3.3's draft writes `unknown_place` when "the query's place or mode is no open category, or the core"; the codes-and-walks default makes a query placed at the core an unknown place (`docs/decisions.md`, 2026-12-06). Reading: `unknown_place` holds when the place is no category (L7-unknown-place-no-category), the core (L7-unknown-place-core), or a category not open as of `read_seq` under the batch's open set, as the place set's `closed` reads it (L7-unknown-place; reading 6); or when `includes` names anything but a mode, `b1` to `b6` (L7-unknown-place-includes), a kind path of a mode's block such as `b1-s3` included (L7-unknown-place-includes-kind). A place of an open pair, and a mode, are known (L7-place-open). `pneuma-recall` passes the query's place and includes as given and refuses neither, so a place at the core abstains `unknown-place` with no hit ([recall.md](recall.md), reading 1; "Open questions").
43. **An unmatched paste.** Foundation 3.3 keeps a paste "saved, not yet in recall" until a capture by another path matches it. Reading: `matched` is carried for a turn by `paste` or `import`, the person's copy (reading 15), read as reading 21 reads the groups: unmatched while no turn of its group is captured. An import is skipped as `unmatched-paste` too, since the set's enum names one reason for both (L5-import), and a matched paste is in recall (L5-matched). A turn by any other path, or a record a model writes, has no `matched` and is never an unmatched paste.
44. **Every skip reason that holds.** Design 7 skips each record "for a stated reason". Reading: the builder writes every state that holds, so a paste both unmatched and rolled off is skipped by both, and its `by` names each in the trace's order (L5-rolled-off); no reason hides another.
45. **A record out of scope.** Reading: a record the batch carries outside the caller's read scope writes no `in_scope`, forms no `eligible` candidate and is `out-of-scope` (L7-record-out-of-scope), as `get` of an id out of scope gives `why_not: out-of-scope` (foundation 3.3). It is not the query's `out_of_scope`, which holds only when the query names a scope the caller cannot read: a query whose records are all out of scope found no match in its scope, and abstains `no-match`.
46. **Every reason that applied.** Design 7: "`abstain` names the first reason that applies … `why_not` lists every reason that applied", and [reason.md](reason.md), reading 50, left to F3.3d how no-match shows there. Reading: `reasons` lists each abstain reason the run formed a candidate for and did not overturn, the held one first, then by how many reasons outrank each, as the trace gives it (L8-all-five). No-match has no condition, so it is listed whenever the query abstains: no hit survived, which is what it says. A query whose hit survives lists none, even where query-level reasons held (L7-hit-every-reason), since design 7's `why_not` explains an abstention, and every candidate `has-hit` overturns is no reason that applied.
47. **A match that decides nothing.** Reading: `none-verified` reads an eligible match, so a skipped or out-of-scope record's match and verify results, and an eligible record's verify result where it does not match, change no decision: a skipped match is not a match that failed to verify (L7-all-skipped, L7-skipped-beside-eligible). The generator flips each such result in every case and checks the decision.
48. **The abstain order is data.** Foundation 3.3: "The abstain order is data, so changing it is a new rule version, never a code change." Reading: the order lives in the set's four outranking pairs and nowhere else: the builder writes no order, and the decision reads `reasons` from the trace's `outranked_by`. L11 writes six orders as outranking pairs; each gives its own hash and, over the same facts, its own first reason and list. Question 15's default, design 7's order, is the shipped one (`docs/decisions.md`, 2026-12-06); another order is a new version of the set.
49. **Results per record.** Design 7 skips each record "for a stated reason" and returns hits; foundation 3.3's `eligibility` gives an `Eligibility`. Reading: each record of the batch gets one of four results from its `eligible` candidate (6.4), so plain code reads a skip's reasons, a hit and a record out of scope from the run alone, and never decides beside it.
50. **No new refusal code.** Reading: the recall builder gives four of 2.3's codes and no new one; a write period after `now` is `after-read`, the period's form of a seq after the run's (L10-after-now), since both name an input later than the run that reads it.
51. **The final grade, given.** [grades.md](grades.md), section 4.4, keeps question 5's sixth reading in one switch, the standing set's `thin(t)`. Reading: the recall builder takes the final grade, which that switch has already decided, and reads no counted or capped grade, so a stricter reading changes recall only through the final grades the state builder hands it (F3.5), and no recall case changes, since each names its grade.
52. **Where the links cases live.** As readings 1, 13, 35 and 39: `links.json` replaces `crates/pneuma-rules/tests/cases/links.toml`, the last of the hand-written fact fixtures, which is removed with its folder, and `shipped.rs` reads the links cases from it. Every shipped set's cases are now vectors a builder writes from batches.
53. **One batch, one idle pass.** Design 5's idle pass proposes links and has them confirmed, and keeps the seq it started at until it finishes. Reading: a links batch is the pairs of one idle-pass batch with what the log holds of their records as of `read_seq`, the seq the pass runs as of, and one run decides them all; so the run depends only on the log up to that seq, and the link events F10.2 writes from the decision name it ([reason.md](reason.md), reading 45).
54. **Proposals are plain code's.** Design 5 has the idle pass propose links between records "that share a category path, were used in the same turn, or are similarity neighbours", the first slice by shared use alone (design 10), and design 9 lets inference propose and never confirm. Reading: `proposed` lists what plain code proposed, and the builder writes it as given, checking only that each is two records of the batch and no link in force, which needs no confirming again (N9-bad-input-proposed-in-force); a pair whose latest event is `proposed` or `retired` may be proposed again as any other (N4-proposed-before). The set proposes nothing, and confirming facts for a pair nobody proposed give no link (N4-unproposed, N4-other-proposed).
55. **A moved link in force is proposed again.** [reason.md](reason.md), reading 51, has plain code propose a moved pair again with its current facts, but F1.5's N5, N6 and N6-mixed left that `proposed` out while N5-quote, N5-joint-use and N5-kind wrote it. Reading: the builder writes `proposed` for each link in force that moved (7.2), so the confirming rules decide it as any proposal: a link a checked fact still confirms stays `confirmed` (N5-quote, N5-joint-use, N5-kind), and one no fact confirms is `retired` (N5). Design 5's relinking, "retires the links its old category path confirmed, adds those its new one confirms", is then one run: the old pair retires, and the new pair, which plain code proposes, is confirmed (N6, N6-kind).
56. **Moved since the pair's latest link event.** Design 5 relinks "when the person moves a record", and [reason.md](reason.md), reading 45, has `moved` read the log. Reading: `moves` lists each change of a record's place in force, and `moved(a, b)` holds when one of the two moved at a later seq than the pair's latest link event, whatever its state. A move before the link was confirmed is no move of it (N5-moved-before), a move between the confirmations of two links of one record moves only the earlier (N5-one-of-two), and a pair whose latest event is `retired` or `proposed` has no link in force to retire (N5-retired, N4-proposed-before). A change of a record's "also" entries alone changes no place in force, so it is no move.
57. **The confirming facts are the log's.** Design 5 confirms on "a verified quote or citation between the two records" and "the person's own later use of both together". Reading: `uses` and `joint_uses` hold every such use the log holds between records of the batch as of `read_seq`, whenever it came, not only those since the pair's proposal or its last move, since a quote between two records stays true of them when one moves. A move then retires only a link no quote, joint use or shared kind supports; in the first slice every link is confirmed by a quote or a joint use, which the log keeps, so a move retires none (see "Open questions"). An act names records already written, so every joint use is later than its records.
58. **A verified use.** Reading: `uses` lists each verified use between two records of the batch: `reply` quotes `record`, or cites its id and `record` verifies, as the evidence set's matches read them (4.2). Whatever the evidence set decided of the use's items, the records are joined by it, so the links set applies only what its own overturn conditions read, taint and a model-written citing record ([reason.md](reason.md), reading 60), and a use the evidence set refused as `already-counted` or `not-captured` still confirms the pair. A quote and an id confirm alike, so the batch carries no `how`, and either record of the pair may be the reply (N1-second).
59. **A joint use.** Design 5's example of the person's use of both together is "attaching both to one prompt", and the profile's `act` kind names `attach`, `copy` and `reuse`, with the records an act names `with` its subject. Reading: a joint use is an act of the person's that names two or more records together, and gives `joint_use` for every pair of them the run decides, those `proposed` names (N2-three), so that the facts grow with the proposals, not with the square of an act's records, its subject and up to 1,024 more ([profile.md](profile.md), reading 12); the batch lists the person's acts only, and which acts plain code lists is open (see "Open questions"). A joint use of fewer than two records, or naming one twice, is refused.
60. **A shared kind from the places in force.** Design 7 gives the shared depth of two paths, and design 5 confirms on "a shared-category depth of 2 or more", a shared kind. Reading: the depth reads each record's place in force as of `read_seq`, never its "also" entries, which name modes, and `shared_depth` is plain code's (design 9, "What stays plain code"). The builder writes `shared_kind` only for the pairs `proposed` names, as it writes `joint_use`, so the facts grow with the proposals, not with the square of the batch's records; the set's confirming rules read `proposed` beside both all the same, and `verified_between` is written for each use, proposed or not, so the set reads it only through a proposal (N4-unproposed).
61. **The shared-kind rule ships dormant.** Question 19's default (foundation section 12; `docs/decisions.md`, 2026-12-06) ships `confirm-by-shared-kind` dormant until kinds exist. Reading: dormant is a property of first-slice inputs, not a switch in the set. The rule is part of the set, runs, and passes removal and every order on synthetic kind paths (N7-kind, N6-kind, N5-kind); no first-slice place has a kind, so the builder writes no `shared_kind` from one, which the generator checks over every pair of the 26 blocks and every case cut to its blocks (7.2). When kinds arrive (design 10, phase 3), places gain kind slots and the set confirms by them as it stands, with no new version.
62. **The decision names rules; why not names facts.** Design 9's table gives "Link added or retired, naming the confirming or missing fact". Reading: the decision's `by` names the rules that held, or the overturn conditions that refused, and a pair that stays proposed has the missing facts of its confirming rules as their why-not answers (N4; 7.3), so the decision is read from the run and the missing facts from the engine's why not, never written beside them. F10.2's link events give `because` from the decision: `confirm-by-quote` as `verified-quote`, `confirm-by-joint-use` as `joint-use`, `confirm-by-shared-kind` as `shared-kind`, `retire-after-move` as `moved`, and a proposal by shared use as `shared-use` ([profile.md](profile.md), the `link` kind).
63. **No new refusal code.** Reading: the links builder gives five of 2.3's codes and no new one; a pair that is not two records, a repeated pair and a proposal of a link in force are `bad-input`, values not of their form, and a link event, move, proposal, use or joint use naming a record the batch does not hold is `unknown-record`.
64. **The set reads no grade.** [grades.md](grades.md), section 4.4, lists every place that reads question 5's sixth reading. Reading: the links set reads no grade, counted, capped or final, so no links case changes under any reading of question 5, as section 4.4 now says. A confirmed link gives each record a link item (design 5), which F8.2 counts; the grade it moves is `pneuma-grade`'s.
65. **The decay set, final as drafted.** Foundation 7.1 has F3.3f deliver `rules/decay.toml`, parameters only, and question 3's default ships the windows as `pneuma-rules-decay/0` (`docs/decisions.md`, 2026-12-06). Reading: the windows and the period stay F1.5's, which are design 5's own numbers and foundation 2.4's period, so F3.3f changes the set's comments only, its hash is unchanged, and every grades vector and recall case holds as written (8.1).
66. **A set of parameters only.** Foundation 2.5's removal runs over rules, overturn conditions, outranking pairs and conflicts, and the decay set has none, so "every part of every set changes some case" holds of it with nothing to remove. Reading: its parameters stand in for parts. Each window the recall cases read, moved by one either way, changes some named case (U2), and each of its five parameters, moved by one, fails `pneuma-grade`'s claims, which recompute design 5's durations from them (8.3; [grades.md](grades.md), "Mutants").
67. **Two windows no decide case reads.** `fade_every` turns ages into fade ticks and `period_secs` times into periods, and a recall batch carries each record's ticks as counted and its write period as a number (reading 41), so neither reaches a decide case. Reading: their cases are `pneuma-grade`'s claims, `claim-windows`, which pins every window by value and the set's hash, and the duration claims, `claim-faded-80-to-84-days-after` among them, which F2.5's hand mutants fail through `every_claim_holds`; U2's generator asserts that neither, moved by one either way, changes a recall case, so the decide vectors claim nothing of them. When `pneuma-state` builds recall batches from the log (F3.5a), the ticks and periods it writes come from these two, and its vectors reach them.
68. **Each kind a set's text allows.** Foundation 2.5's hand list "covers a default rule made fixed, a reversed outranking pair, a widened conflict key, a parameter moved by one". Reading: each set gets each kind its text allows (8.4). The standing set has no outranking pair to reverse; a key that already names every argument of its predicates, as the standing set's `superseded` and the links set's `confirmed-or-retired` do, cannot be widened; and the decay set has only parameters. A list parameter, which no "one" moves, is changed by a value more or fewer. `shipped.rs` checks this of the whole list (D24), so a set that gains a default rule, a pair, a narrow key or a parameter needs an entry for it before its tests pass.
69. **Parameters plain code reads.** `min_words` and `max_other` are the quote rule's, which F7.1's quote finder and `ScopeCounter` apply ([match.md](match.md), section 7). No code reads the set's values of these two yet, so no case does. Reading: until their reader lands, `shipped.rs`'s pin of the evidence parameters stands for their cases, and each one's hand mutant fails it; the reader's vectors then name the cases. `day_secs` is the day of "once per record per day", which the state fold counts by the profile's `day_of`, 86,400 seconds, in `pneuma-state` and in `tools/ref/state.py` ([grades.md](grades.md), reading 4; [state.md](state.md), section 4.2). Reading: the day is the profile's, as the decay set's period is (reading 86), so `load` refuses an evidence set whose `day_secs` is any other, or none, as `bad-param` naming it, and the reference's `Shipped` refuses it too, so the rule is never read two ways (D34; `test_state.py`'s `DayTest`); the pin and its hand mutant stand beside them. D34 tests `day_secs` itself. No test reaches `load`'s call of it, since a text with another day has another hash and fails `other-hash` first, so the parameters' pin and the hash pin hold that call, as they hold the call that reads `taint_sources`.
70. **A rule made fixed that the checker refuses.** Every default rule of the recall set is the target of an overturn condition, `eligible` of the six skip reasons and each abstain rule of `has-hit`, so making any of them fixed gives `overturn-on-fixed` and the checker refuses the set. Reading: that refusal is the mutant's kill, as for the standing set's `demote` made default ("Mutants"): no recall case runs on a set the checker refuses, so `each_case_holds_what_the_design_says` fails, and the hand list names `eligible`, the rule every hit rests on.
71. **The U cases.** Reading: the six sets together are cases of their own, U1 and U2 in `sets.json`, so that the files of sections 3 to 7 keep one set each; U is no other letter of this contract, its ids are no internal term of design section 2, as some other letters' would be, and the cases read the other files, never write them. U1 lists each set's parts by id, not a count per kind: an object of kinds and counts, the place set's 7, 5, 2, 3 and 3, would pair words with lattice primes, which the scan's word-to-prime check refuses as a table ([scan.md](scan.md), section 11), and the ids say more.
72. **A seq's range.** CER's log numbers its entries with a u64, and the profile holds every number of its events, a seq among them, to at most 2^53 − 1 ([profile.md](profile.md), section 3.1); the plan gives the builders no range. Reading: every seq of a batch is at most 2^53 − 1, the profile's bound, so whatever plain code reads from the log fits, and a builder refuses a larger seq as `bad-input` at its member, with the batch's other problems (2.3). `pneuma-decide` (F3.4) reads a seq into a u64, and the bound keeps it exact as a JavaScript number too. The reference counts a value's digits before it reads it as a number, so a value of 5,000 digits is refused like any other out of range, never by the language's own limit on reading long numbers, and with every other problem of its batch: a seq, a count (2^32 − 1), a period and a tick count (2^53 − 1) alike. Each builder has a case with a `read_seq` of 5,000 digits and a seq of 2^53 (P11-bad-input-seq-out-of-range and its V11, W10, L10 and N9 twins), and W10-bad-input-count-long and L10-bad-input-long-decimals give the other decimals 5,000 digits. On the other side of the bound, D28's near misses give each builder a read seq and a seq of 2^53 − 1, and a recall batch its `now`, a write period and a tick count of 2^53 − 1, all decided, in the crate and the reference alike.
73. **One record per run, and a model's claims on one record.** `later_claim` and `later_also` pair each claim with every later one of its source on its record, so a record's facts grow with the square of its claims: 448 model claims on one record write 100,128 `later_claim` facts, past the place set's `max_facts` of 100,000, and a run that reaches a limit concludes nothing (foundation section 3.3, `pneuma-rules`, "Errors"). Design 9 keys a run by its subject, and the place set reads no fact that joins two records. Reading: plain code runs the place set once per record, on that record's claims, acts and retractions, so a limit one record reaches leaves every other record's run as it was. A vector's batch may still name several records, and the generator asserts that each record of such a case decides as the batch of that record alone does (P1-two-records, P3-also-two-records). The `place` tool refuses, before writing it, a model's claim on a record that already holds 256 model claims, of any session and whatever their state, refused and retracted ones included, so the log never holds more; the builder refuses each model claim past a record's 256th, in list order, as `bad-input` at its `record` (P11-bad-input-model-claims). The person's claims and acts have no such bound: beside 256 model claims, each of another session, closed and retracted, a record with 300 of the person's claims and acts, each closed and retracted but the last, runs within every limit and is placed by that last claim (`test_decide.py`). So however many claims models make, they never keep the person's claim from winning. Only the person's own claims and acts, several hundred on one record, could bring its run to a limit; that run then writes an error event naming the record and the limit (design 9), and the record keeps the place and "also" entries its last run decided ("Open questions").
74. **A copy group's size.** A group names every turn equal in bytes (reading 20), and the builder writes `copy_match`, `same_path` and `repeat_path` for each ordered pair of a batch's own turn and another turn of its group: with G of the log's turns and one of the batch's own, all by one captured path, 6G − 1 facts, so a turn equal to 16,667 earlier ones, a short reply captured many times or a blank one, would take its batch past the evidence set's `max_facts` of 100,000, and the run, the batch's uses with it, would conclude nothing. Reading: a group lists at most 128 turns, and the builder refuses a larger one as `bad-input` at the group (V11-bad-input-copy-many). Plain code that lists a batch's groups (F8.1a) cuts a larger one as the reference's `copy_group` does: every turn of the batch's own, the two earliest of the log's turns of each capture path, then the log's earliest others, 128 in all, in log order. A third turn of a copy's path before it, apart from the pair, is the earliest of that path or, when that one is the pair's reply, the next, so each pair of two listed turns has the facts it has in the whole group; and a paste is unmatched in the cut group just when it is in the whole one, since the earliest turn of each captured path stays. The cut drops only the pairs of the batch's own turns with the log's turns past it: refusals, since a turn of the log that is not among the two earliest of its path repeats that path, and the witnesses a copy by a path new to the group would give those older turns. What the batch's own turns gain is unchanged (`test_decide.py`, on seeded groups past the bound). `copy_group` raises when the batch's own turns and the two earliest of each path pass 128, which a capture's batch, its turn and the witness if any (design 6, "Writing"), never does. A group at the bound writes at most three facts for each of its 16,256 ordered pairs and three for each turn, 49,152 in all, under half the set's `max_facts`, and at most one `copy-witnesses` candidate for each pair, so one group never brings a run to a limit. The builder finds a group's pairs from the batch's own turns, and a repeat among the two earliest turns of the copy's path, so its work grows with the pairs it writes.

75. **CER's JSON in the crate.** Foundation 3.2 has `pneuma-decide` depend on `pneuma-rules`, `pneuma-grade`, `pneuma-place` and `pneuma-profile`, and the plan has a dev test compare each hash with `evidence_core::canon::digest`. A batch is a JSON value whose list order and members the builders read as written (2.3), and a rule-set record's content is a CER JSON value ([profile.md](profile.md), section 3.4). Reading: the crate names `evidence-core` as a normal dependency, as `pneuma-profile` does, for these two values alone; it reads a batch as CER's parser gives it, so its members keep their order and a repeated member never reaches a builder, and its tests compare the hashes with CER's own digest. No CER code runs in a decision but reading the batch's values.
76. **The seq a decision reads.** Foundation 3.3 writes the entry points with an `at: Seq` argument. Reading: the seq is the batch's own `read_seq`, which every seq of the batch is checked against (2.1), so a decision's stamp names the seq its facts were read at and no caller can give another.
77. **The period of a decision.** A stamp names the period of the seq read ([profile.md](profile.md), section 7), and a batch carries no time, only seqs. Reading: the caller gives the period of the read seq's `received_at` to `place_in_force`, `admit`, `standing` and `links`, and a recall decision is stamped with the batch's own `now`, the period its ages are counted to (6.1), so its stamp and its ages never disagree.
78. **What a conclusion names.** The profile's `RunStamp` gives each conclusion its set, atom, rules and overturn conditions. Reading: one conclusion for each held atom, in the run's order; its rules are those of the candidates that held that atom, and its overturn conditions those that overturned some candidate with that atom as its head, each sorted. The decision's own `rules` and `overturns` are the unions over the whole run, the second including conditions that overturned a candidate of an atom no rule held.
79. **No model.** A stamp names the model a run's inferred facts came from. Reading: the first slice's sets read no inferred fact (design 9, "Inference proposes, determinism confirms"), so every stamp's `model` is none; F11's similarity facts, when a set reads them, give it.
80. **The cut of a copy group.** Reading 74 has plain code that lists a batch's groups cut a group past 128 turns as the reference's `copy_group` does, which F8.1a writes. Reading: the crate refuses a group past 128 turns as the reference's builder does and leaves the cut to F8.1a, which lists groups from the log; a batch that names a group so cut decides as section 4 says.
81. **Removal and orders through the crate.** Foundation 2.5 asks removal and shuffle of every decision crate. Reading: the crate's builders give, for every case, exactly the facts its vector holds (D26), so `decide.rs`'s removal of each part over those facts (D2) and `shipped.rs`'s orders of every list and the facts (D3) are the crate's too, over the same facts, and are not run again; D27 adds each batch reversed, every list and every object's members, and each batch in every combination of its lists' orders as the state crate's every-order seam runs it, through the crate's own reading, which is where order could enter the crate.
82. **A changed rule file.** Foundation 3.3 has `shipped()` refuse a set whose hash is not the one compiled in. Reading: each set is checked in turn, its text loaded, its id, its hash, then the checker, and the first refusal refuses the whole (9.1); a text that changes nothing the hash covers, as a comment or another layout, loads, and `pneuma-scan rules` gives the same verdict in CI, so a changed rule file fails the `scan` job as well as every test that loads the sets ([scan.md](scan.md), section 13). A new version of a set is its new text with its new hash written beside it in `SHIPPED`.
83. **A rule-set record's time.** Design 9 writes each set once as a record with its hash; the profile's `rules` kind carries the seq read and its period. Reading: the record's `at` is the deterministic time of the read seq's `received_at` with no earlier record ([profile.md](profile.md), section 7), and its period that time's, so the vault writes the six at init, or at an open for a set whose hash the log lacks, from the seq it read and nothing else; O1-rules is the decay set's (D36).
84. **A set the crate does not ship.** [scan.md](scan.md), section 13, compares each set's hash with the one compiled in. Reading: a TOML file under `rules/` that `pneuma-decide` does not compile in is a finding of its own, `not a set pneuma-decide ships`, so no set sits under `rules/` that no decision runs.
85. **Typed facts from a batch.** The plan lists "typed fact structs". Reading: each builder's input is the batch of its section, as a JSON value, so the crate and the vectors share one input and a refusal points into it; its output is the set's typed facts, which hold the read seq, what the decision reads beside the run, and the atoms. `pneuma-state` (F3.5) builds batches from the log and calls the builders, so the rules of section 2 hold for it as written.
86. **The decay windows in Rust.** Section 8.1 has `pneuma-grade` read the four windows. Reading: `DecayParams::read` takes them from the decay set's parameters, each an integer of 0 to 2^32 − 1, and its `period_secs`, which must be the profile's 345,600, since the profile's periods are fixed ([profile.md](profile.md), section 7); the recall builder takes the windows from it, so U2's moved windows reach the facts through the same reader (D31).
87. **Generated inputs.** Foundation 2.5 names the tool for properties, "`proptest` 1.12, with regression files committed", and 5.1's matrix gives this crate none. Reading: D39 and D40 are properties added beyond the matrix (`docs/decisions.md`, 2026-12-08). The crate's inputs are batches, and plain code writes them: `pneuma-state`'s fold the evidence, place, standing and links batches, from the log, and its own properties generate cuts of the vector logs ([state.md](state.md), reading 51); `pneuma-recall` (F4.5) the recall batches, one per query. So the crate's properties generate from its 370 cases what a test can without a writer: which case, the seed of an order, and which list item or object member is taken out (D39, D40). A batch so cut is new to the crate, refused far more often than decided (about one in eighteen decides). A refusal's problems are in reading order (section 2.3), and a repeat is found against the well-formed items read before it, so the same batch in another order may list other problems: a link without its `seq` before its pair's other link gives one problem, after it two, the second a repeat (N9-bad-input-link-repeated cut so, kept in the regression file). D40 asks that both orders refuse, and that one order refuses the same twice. Batches generated whole wait for generated inputs to their writers: logs from F4's capture writer for the fold, as `pneuma-state`'s own properties wait for them, and queries for `pneuma-recall`.
88. **A model's flag.** Design 7 lets a model flag a turn of its own session as suspected injected content, a taint source, and the profile's taint event names its source. Reading: a flag is a taint event of `source` `flag` that names the flagged turn; its `from` is that turn's seq, at or before the flag's own, and the flag taints each record of the session at or after `from`, the flagged turn included, since the flag says that turn's content is suspect. Every other source taints from after its own seq, as before. A `from` on another source, a flag without one, or a `from` after the flag's seq is `bad-input` at the entry or its `from` (V11-bad-input-flag-without-from, V11-bad-input-from-not-a-flag, V11-bad-input-from-after-the-flag). Capture refuses a flag of another session's turn ([capture.md](capture.md), section 9.2), so the builder reads the flag's session as given (V3-flag-other-session shows a flag taints no other session). The standing and links builders read a flag alike, through the same reader; their sets read `tainted` as a fact still, and clear nothing.
89. **The person's clearing.** Design 12, item 7, left clearing taint to decide, and reading 17 took the default that nothing clears it, should the person's act later, as an overturn condition in a new version of the set. F8.1c is that version. Reading: the builder writes `session_tainted(record)` where `tainted` was written, the rule `taint-of-session` concludes `tainted(record)` from it, and the overturn condition `cleared` overturns that conclusion on `taint_cleared(record)`, for each record `cleared` names: the person's act of kind `taint-cleared` on that record ([profile.md](profile.md), section 2.1). The overturn condition `tainted` reads the conclusion, so the set has two stages. A clearing lifts the taint of its own record only, whatever its source, and only in this set: the session's later turns stay tainted (V3-cleared-one-turn, V3-cleared-passed-on), and a `received` event the record's taint gave another session stays (design 7). A clearing names a record of the batch (`unknown-record` otherwise), and its seq is one of the batch's. No model act is `taint-cleared`, and `cleared` reads a checked fact only the person's act gives, so no model clears taint; the checker's lints refuse an overturn condition that reads a fact a model writes. The changed set has a new hash under the same id, as the 2026-12-11 rename had: `SHIPPED`, U1 and every vector that names the hash follow, and a fold that read the old set refuses it at load.
90. **A session's family** (E14-T06). Design 6 counts a later citation once per citing session "keyed by the oldest known ancestor of the session's reported parents". Reading: a record of the batch may carry `family`, a session key, beside its `session`, and the builder keys `already_counted` by the family where one is given and by the session where none is: a `counted` entry's `session` is then the family the fold read when it admitted the use. The family is the fold's, read from the log's `session` records ([state.md](state.md), reading 57); plain code computes it, so `already_counted` stays a checked fact and no rule reads the reported parent itself. Taint keeps reading the session alone, so `session_tainted` does not change. `family` is optional on every kind and read as a session key, so a malformed one is `bad-input`; the fold gives it only beside a `session`. V6-family, V6-family-same-batch and V6-family-other.
91. **A withdrawn record** (E08-T08). Design 6 has recall skip a record the person withdrew and say so, and design 7's query, step 6, never returns a withdrawn record to a model. Reading: a recall batch's record carries `withdrawn`, a JSON boolean beside `erased`, which plain code reads from the fold: the person's latest withdrawal or restore of the record, by seq, is a withdrawal ([state.md](state.md), reading 58). The builder writes `state(record, withdrawn)` for it, and the set's enum `state` adds `withdrawn` after `erased`, with its own overturn condition `withdrawn` on `eligible`, so a withdrawn record is `skipped` by `withdrawn`, listed among the skips in `why_not`, never checked and never a hit (L12, L12-erased, L7-all-skipped-withdrawn and the every-skip cases with rc9). A restore writes no fact: the record is eligible again at the next query. The set's hash changes under its id, as reading 89's did: `SHIPPED`, U1 and every vector that names the hash follow, and the recall set's parts are 20, the six sets' 74. A withdrawal changes what recall serves and nothing a rule counts, so no other set reads it.

### Open questions

- **Where a model's place claim records its session** (readings 3, 4 and 16). The profile's `place-claim` kind carries no session, so `pneuma-state` cannot yet read a model's claim's session from the log; nor do `note`, `decision` and `supersession` carry the session that wrote them, so a model's claim of its own note is refused as another session's. Either those kinds gain a session member, or the capture path supplies the session of the `place` call and of each record a session writes. This is for F3.5a (the facts `pneuma-state` builds) and F8.3 (model-written records and place claims) to settle, before gate D; until then the builders' inputs are the sessions as given. The evidence builder reads the same session for taint and `already_counted` (reading 16). F3.5a reads a model's session from its agent id, `agent:<session key>`, with no new profile member ([state.md](state.md), reading 6); the kinds' session and F8.3's capture of it stay open.
- **A place at the core: refused or abstained** (reading 42). Settled at F4.5, on 2026-12-14: it abstains. Foundation 5.10 lists a place at the core among `pneuma-recall`'s refusals, while spine check 7 and the codes-and-walks default (`docs/decisions.md`, 2026-12-06) have it abstain `unknown-place`. `pneuma-recall` does not refuse it first: like any unknown place it matches no record, nothing is checked, and the set abstains `unknown-place` (L7-unknown-place-core), with no hit ([recall.md](recall.md), reading 1, Q4 and `spine::check_7_a_place_at_the_core_abstains_unknown_place_with_no_hit`). The tool's refusals are those of `limit` and `cites` only. The spine test (F4.7, E07-T08) checks the same through the tool.
- **Which hook tool names are which kind.** Settled at F8.1c, on 2026-12-16: [capture.md](capture.md), section 9.4, maps each client's hook tool names to the six kinds, and refuses a tool of no kind as `unknown-tool`, so the list is never read for a kind it does not know (`docs/decisions.md`, 2026-12-16).
- **Which acts are a joint use** (reading 59). Design 5's example is attaching both records to one prompt; the profile's `copy` and `reuse` acts can name records together too. The builder takes the joint uses as given; which acts plain code lists, and whether copying two records together counts, is F10.2's to settle with F8's capture of acts.
- **Relinking on first-slice data** (readings 57 and 61). Question 19's default retires "the links its old path supported", and a first-slice link is supported by a verified quote or a joint use, which the log keeps, never by its path, since no first-slice place has a kind; so a move retires no first-slice link, and design 10's "a place correction that relinks", which F10.2 runs end to end with N5 and N6, shows only on synthetic kind paths until kinds arrive (N5, N6-kind). F10.2 runs it on those unless the owner wants a move to retire a link a quote or joint use confirmed before it, which would be a new version of the set.
- **The person's claims on one record past those checked** (reading 73). The viewer refuses none of the person's claims and acts, and several hundred on one record, beside a model's 256, can bring the record's run to the place set's limits, so that it writes an error event and the record keeps the place its last run decided. Whether the viewer bounds the person's claims on one record, or plain code leaves out of a record's batch the claims long since replaced, which drops their states but changes no place, is for F3.5a and F8.3 to settle with the limits F3.4 and gate C measure.

## Done when

- `python3 tools/make_decide_vectors.py --check` passes, so the vectors match this contract and every case id above has a vector case.
- `decide.rs` and `shipped.rs` pass against the vectors, and so do `pneuma-decide`'s `vectors.rs` and `shipped.rs`.
- `pneuma-decide`'s `generated.rs` passes D39 and D40 over its generated cases, with the cases proptest found kept in `generated.proptest-regressions`.
- `cargo run -p pneuma-scan -- rules` passes on the six sets, each with the hash `pneuma-decide` compiles in, and the `scan` job runs it.
- Every part in "Ablation" changes a case when removed, and every hand mutant fails its test.
- `cargo mutants -p pneuma-decide` leaves no mutant unexplained.
- Every reading has a default, or is listed under "Open questions".
