# Decide: contract

This contract fixes the first slice's decisions as runs of the shipped rule sets under `rules/` over facts that plain code builds: the shared fact builders, what a set's run gives, and what plain code reads back from it. It implements design 9's table ("What it decides") through the rule engine of [reason.md](reason.md), with design 3's placement and design 6's place states. Foundation step F3.3a wrote sections 1 to 3, the place set; F3.3b to F3.3e add a section each for the evidence, standing, recall and links sets (section 4). The crate built on it is `pneuma-decide` (F3.4); until it lands, `pneuma-rules` runs the facts these builders write. It changes nothing in the design; where the two disagree, the design wins and this contract is wrong.

**Sources.** Design sections 2 (the plain aliases), 3 ("Who picks the place", "What a record carries"), 6 (the `place` tool and its states), 8 (which "also" entries count) and 9 ("What it decides", "Inference proposes, determinism confirms", "Lesson from DSS"); foundation sections 2.2 (vectors), 2.5 (removal and shuffle), 3.3 (`pneuma-decide`, its draft table and its "Avoids" line), 5 (the crate's row of the test table), 5.4 (P1-P9), 7.1 (F3.3a) and 9 ("Only the first problem reported"); [reason.md](reason.md), section 9 and readings 1, 32, 36 to 41, 57, 62, 64 and 66; [place.md](place.md), sections 2 and 7 (the default place and open sets); [profile.md](profile.md), sections 2.1 and 2.2 (the `place-claim` kind and session keys). DSS `packages/code-state/dss_code_state/resolver.py` (the latest claim per source by log position) is a source of the case shapes P3 and P6, never of code.

**Files.**

| Path | What it holds |
|---|---|
| `tools/make_decide_vectors.py` | The generator. Before it writes anything it asserts, for every case of section 3, the decision the case table claims: each record's place in force with its source and claim, the "also" entries in force with their act and source, each claim's state with the ids that decided it, every atom the run holds, nothing undecided, and every why-not answer; that the stored defaults come from the place set's type list; that P6 decides as P3 does; that every order of each list of a batch, seeded orders of every list at once, a reversal and seeded orders of every list of the set give the same facts, run, answers, decision and hash; that removing any one of the set's 17 parts changes some case; and that each refusal gives exactly its problems and every code is some case's. Through `contract_checks`, `--check` also fails when the Code, State, Fact or Part table differs from the reference. It runs in under a second. |
| `tools/ref/decide.py` | The reference: the shipped sets read and compiled by `tools/ref/reason.py`, the removal and repair of section 1.3, the shared builders of section 2, and the place set's facts, run and decision of section 3. Standard library only. |
| `tools/ref/tests/test_decide.py` | Its unit tests, and the generator's contract checks against planted mistakes. |
| `spikes/vectors/decide/place.json` | P1-P11: a batch and its why-not queries; the facts, the run with its trace, the why-not answers and the decision, or the batch's refusal; P10, each part's removal. |
| `crates/pneuma-rules/tests/decide.rs` | Every case of `place.json` through `pneuma-rules`: the set's id and hash, the run and its trace, the why-not answers, the place and "also" entries the decision names as held atoms, each claim's state from its candidate's fate, and P10's lints and changed cases. |
| `crates/pneuma-rules/tests/shipped.rs` | Reads the place cases from `place.json` (reading 1) for its checks of every shipped set: removal, every order of every list, and the claims and acts each case names. |
| `rules/place.toml` | The place set, final for the first slice (section 3.5). |

Every seq and record id in these files is a JSON string.

## 1. The sets and their runs

### 1.1 The sets

Each shipped set is `rules/<name>.toml`, read by `reason.parse_toml` in Python and `pneuma_rules::parse_toml` in Rust, checked, and compiled to its id and hash ([reason.md](reason.md), sections 1, 2 and 6). Every decision names the set it came from, `{id, hash}`, so an event can be reproduced from the log seq and the rule version (design 9).

### 1.2 A case's record

For a batch, a builder writes the facts the set reads, sorted, and the engine runs them. A case's `expect` holds the facts, the run (held atoms, undecided records and trace, as [reason.md](reason.md)'s vectors write a run), the answer to each why-not query of its `input`, and the decision plain code reads from the run (section 3.3). Nothing of the decision is built apart from the run: plain code reads held atoms and candidates' fates, and never decides beside the set.

### 1.3 Removal

Every rule, overturn condition, conflict and outranking pair of a set must change some case (design 9, "Lesson from DSS"; foundation 2.5). For each part in `reason.parts` order, P10 gives the lints of its plain removal and the names of the cases whose held atoms, undecided records or error the set without it changes. A removal the checker refuses runs on its repair, as `shipped.rs` makes it ([reason.md](reason.md), reading 62): a rule's removal keeps the outranking the set completed to among the rules left; a conflict whose rivals no outranking then decides may stay undecided; a derived predicate no rule concludes any longer is given; and a conflict naming such a predicate goes. No part changes no case.

### 1.4 Order

No order changes a decision. Every order of each list of a batch alone (every permutation up to 6 items, 24 seeded orders beyond), 24 seeded orders of every list at once, and a reversal and 4 seeded orders of every list of the set leave the facts, the run with its trace, the why-not answers, the decision and the set's hash as written. `shipped.rs` takes the same cases through its own orders of the set's lists and the facts ([reason.md](reason.md), reading 32).

### 1.5 Tests

- **D1.** `decide.rs`: the place set has the id and hash every decision names, and each case's facts run through `pneuma-rules` to the run, trace included, and the why-not answers the reference engine gave.
- **D2.** `decide.rs`: P10's lints, and its changed cases, recomputed on each part's repair.
- **D3.** `shipped.rs`: every order of the rules, overturn conditions, conflicts, outranking pairs and facts, and every list at once, on the place cases.

## 2. The shared fact builders

### 2.1 Values

A record id, a claim's included, is `sha256:` and 64 lowercase hex. A seq is a decimal string without a leading zero, compared as a number. A session key is 32 lowercase hex ([profile.md](profile.md), section 2.2). A place is a category as [place.md](place.md) writes it (`b2`, `b7`, `b12-s3`), never the core.

### 2.2 Log order

`later(items)` gives every pair (earlier, later) of the items, each a seq and an id, in which the second has the greater seq, comparing seqs as numbers: seq 10 is later than seq 9 though its text sorts first (P3-three). Log position is time (design 9), so every set that reads "a later act" reads these pairs, never a clock.

### 2.3 Refusals

A builder refuses a batch whole, with every problem it finds, each a code and a JSON pointer into the batch, in reading order: the batch's members in the order section 3.1 lists them, each list in its order, and within each object its unknown members, then its missing ones, then each member's own problems in the order section 3.1 lists them, a problem that compares two members coming after both (reading 9). A refused batch gives no facts and no run.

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

## 4. What later steps add

F3.3b to F3.3e add the evidence, standing, recall and links sets, each with its builders, its section here, its file under `spikes/vectors/decide/` and its cases (V, W, L and N), and move that set's fixtures out of `crates/pneuma-rules/tests/cases/` as reading 1 does for the place set. They share `later`, the refusals of 2.3, removal and order (1.3 and 1.4). The decay set holds parameters only and has no cases.

## Cases

Every named case, one row each. A vector case covers an id when its name is the id or begins with the id and `-`. `r` and `r2` are records of this session, `b1` Text, `b2` Images, `b3` Sound, `b6` Actions and `b7` the pair of Images and Sound, closed in the first slice.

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

## Claims

Foundation 5.4's placement table, recomputed by the generator through the reference engine and by `decide.rs` through `pneuma-rules`.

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

## Conformance

What a second implementation must reproduce, and how it is compared.

- **Files and envelope.** `spikes/vectors/decide/place.json` follows the envelope in [README.md](README.md). A place case's `input` is `{batch, why_not?}`, each why-not query `{rule, head}`; its `expect` is `{facts, run, why_not?, decision}`. P10's `input` is `{set: "place"}` and its `expect` `{parts: [{part, lints, changes}]}`. A P11 case's `expect` is `{refused: [{code, where}]}`.
- **Error codes.** The builders' codes are the Code table's, in its order: `BuildError::ALL` in `pneuma-decide` (F3.4). They appear in `refused`, never as a case's `error`, since a refusal lists every problem.
- **Decimal members.** None beyond the envelope's: `read_seq` and `seq` are seqs, and every id is a string.
- **Byte for byte.** The set's hash, every fact, held atom and trace entry, and every pointer. Runs, answers and decisions are compared as parsed values.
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

The builders' refusal codes are an enum without a removal seam: no code is a rule, and each is some P11 case's.

## Mutants

### Hand list

`tools/hand_mutants.toml` holds the place set's mutants, changes that removal cannot make: a default rule made fixed, conflict keys widened and narrowed, outranking reversed, an overturn condition's targets cut or widened, and a variable rebound. Each names the test that must fail: for a change to what the set decides, `shipped::each_case_holds_what_the_design_says`, which now reads the place cases from `place.json`, or `decide::each_place_case_runs_as_its_vector_says`; for the type list, `pneuma-place`'s pin of it. [reason.md](reason.md), "Mutants", lists them with the cases each fails. F3.3a adds two for the other-session test, and points the repair's mutant at `tests/common/mod.rs`, where `shipped.rs` and `decide.rs` now share it:

| File | Text | Replacement | Case that must fail |
|---|---|---|---|
| `rules/place.toml` | `targets = ["by-model", "later-replaces"]` under `other-session` | `targets = ["by-model"]` | P7-after-claim |
| `rules/place.toml` | `body = [["other_session", "?c"]]` | `body = [["other_session", "?e"]]` | P7-after-claim |

### cargo-mutants

None: F3.3a adds no crate code, only tests over `pneuma-rules`, whose run is in [reason.md](reason.md). `pneuma-decide`'s row lands with F3.4.

## How this was checked

- The generator asserts every claim of the case table and section 1, in under a second.
- The 37 cases F1.5 wrote by hand in `crates/pneuma-rules/tests/cases/place.toml` were rebuilt from batches through the builders, and gave the same facts, held atoms and why-not queries, before that file was removed; five cases were added (P3-also-cleared, P5-open, P7-no-session, P7-person, P9-also-same-address).
- `decide.rs` runs every case through `pneuma-rules` and compares the run, trace included, the why-not answers, the decision's atoms and states, and P10, with the vectors; `shipped.rs` runs its order and removal checks over the same cases.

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
12. **P10's form.** Reading: P10 gives each part's lints and the names of the cases it changes, not each changed outcome, which `decide.rs` recomputes; that keeps the file small and every change named.

### Open questions

- **Where a model's place claim records its session** (readings 3 and 4). The profile's `place-claim` kind carries no session, so `pneuma-state` cannot yet read a model's claim's session from the log; nor do `note`, `decision` and `supersession` carry the session that wrote them, so a model's claim of its own note is refused as another session's. Either those kinds gain a session member, or the capture path supplies the session of the `place` call and of each record a session writes. This is for F3.5a (the facts `pneuma-state` builds) and F8.3 (model-written records and place claims) to settle, before gate D; until then the builder's inputs are the sessions as given.

## Done when

- `python3 tools/make_decide_vectors.py --check` passes, so the vectors match this contract and every case id above has a vector case.
- `decide.rs` and `shipped.rs` pass against the vectors.
- Every part in "Ablation" changes a case when removed, and every hand mutant fails its test.
- Every reading has a default, or is listed under "Open questions".
