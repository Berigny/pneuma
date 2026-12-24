# Synth: contract

This contract fixes foundation section 3.3's `pneuma-synth` and steps F4.7, F6.2 and F8.1b: the scenario format `pneuma-scenario/0`, its seeded pseudo-word generator, the runner that plays a scenario through the crates under test on `MemLog` and `SqliteLog`, the spine of foundation section 6.1, one scripted session of three turns and its twelve checks, foundation 6.2's `pastes-and-siblings` scenario, E08-T05's `erase-one` scenario and gate B's seeded erasures (section 8), E08-T07's `restore-after-erase` scenario (section 6.4), and the generated vault of section 7, 50,000 records from seed 193 with the shape foundation 3.3 states, and its 2,000-record determinism check, and E20-T01's flush cost per capture batch (section 9). The crate is tests only: nothing depends on it, not even as a dev-dependency (foundation 3.2). It changes nothing in the design; where the two disagree, the design wins and this contract is wrong.

**Sources.** Foundation sections 1.2 (integers), 2.5 (mutants), 3.2 (dependencies; rusqlite), 3.3 (`pneuma-synth`, "Scenario format" and "Synthetic vault shape"), 4.5 (the `rust` and `scale` jobs), 5.1 (the crate's row), 5.11 (the paragraph after the table), 6.1 (the spine) and 8.2 (MVP (c) and (d)); steps F4.7, F6.2 and F8.1b in [foundation-steps.json](../foundation-steps.json); [capture.md](capture.md) sections 2 and 4 (the stored parts, the capturer); [recall.md](recall.md) reading 13 (the text source); [verify.md](verify.md) sections 7 and 8 and readings 4 and 7; [vault.md](vault.md) sections 8, 10 to 12 and 15; [state.md](state.md) readings 30 and 56; foundation 7.2 (gate B); E08-T05; [profile.md](profile.md) reading 24; `docs/decisions.md`, 2026-12-14, "Readings of the spine" and "Readings of the generated vault"; CER at commit `015d60cd31265d56bf155ece4e653e0afcad8ed5`: `evidence_store::{MemLog, SqliteLog, ScriptClock, verify_log, verify_store}` and its six guard triggers on `entries`, `objects` and `attestations`. Since Epic 43 the evidence store is the app's own, copied from CER at commit `015d60cd` (design 1; `NOTICE`): CER's `evidence-core`, `evidence-coordinate`, `evidence-log` and `evidence-store`, and their `evidence_*` paths, are this repository's `pneuma-evidence`, `pneuma-coordinate`, `pneuma-log` and `pneuma-store`, and CER is named only as where they came from.

**Files.**

| Path | What it holds |
|---|---|
| `crates/pneuma-synth/src/words.rs` | xorshift64* and the syllable table (section 2.1 and 2.2). |
| `crates/pneuma-synth/src/scenario.rs` | A text's bytes, decimal strings, and the check of a scenario's form (sections 2.3 and 3). |
| `crates/pneuma-synth/src/error.rs` | `ScenarioError`, with its seven codes, and `RunError`. |
| `crates/pneuma-synth/src/runner.rs` | `Runner`: a scenario's setup as a vault, each step's outcome, and the trace of each step (section 4). |
| `crates/pneuma-synth/src/texts.rs` | `VaultTexts`: recall's text source over the vault's blobs (section 4.4). |
| `crates/pneuma-synth/src/watched.rs` | `Watched`, a log whose commits are counted and whose reads can be edited (section 4.8). |
| `crates/pneuma-synth/scenarios/three-turns.json` | The spine's scenario, every step's outcome and the two plants written by the Python reference. |
| `crates/pneuma-synth/scenarios/pastes-and-siblings.json` | Foundation 6.2's scenario of pastes, siblings and a late stop, every step's outcome written by the Python reference (section 6.2). |
| `crates/pneuma-synth/scenarios/erase-one.json` | E08-T05's scenario: a cited record with a paste copy and a canary, erased; every step's outcome written by the Python reference (section 6.3). |
| `crates/pneuma-synth/tests/erase_one.rs` | `erase-one` on `MemLog` and on `SqliteLog`, the records its outcomes name and the canary search (section 6.3). |
| `crates/pneuma-synth/scenarios/restore-after-erase.json` | E08-T07's scenario: a backup, an erasure, the anchor file over it, then the backup restored with that file and with none; every step's outcome written by the Python reference (section 6.4). |
| `crates/pneuma-synth/tests/restore_after_erase.rs` | `restore-after-erase` on `SqliteLog`, the restored vault's log and files, and the backup step refused on `MemLog` (section 6.4). |
| `crates/pneuma-synth/tests/erasures.rs` | Gate B: seeded erasures in every scripted session of the state contract and every scenario, on `SqliteLog` (section 8). |
| `crates/pneuma-synth/tests/spine.rs` | The twelve checks, one test each on `MemLog` and on `SqliteLog` (section 6). |
| `crates/pneuma-synth/tests/pastes.rs` | `pastes-and-siblings` on `MemLog` and on `SqliteLog`, and the records its outcomes name (section 6.2). |
| `crates/pneuma-synth/tests/vectors.rs` | Every vector case, and the refusals the vector envelope cannot carry. |
| `crates/pneuma-synth/tests/runner.rs` | The runner's parts the spine's outcomes do not reach: the caller's clock, events, reports as outcomes, the watched log, the text source, traces and refusals. |
| `crates/pneuma-synth/tests/common/mod.rs` | The plants, the binary in a fresh process and the canary search. |
| `tools/ref/synth.py` | The Python reference: the format, the generator and a run over the modelled vault of `tools/ref/capture.py`. |
| `tools/make_synth_vectors.py` | The generator of `spikes/vectors/synth/` and of the scenario files; `--check` fails if any differs from a fresh run. |
| `tools/ref/tests/test_synth.py` | The reference's own tests: the same edge cases as `tests/vectors.rs`, and the spine's and `erase-one`'s scenario files as fresh runs. |
| `crates/pneuma-synth/src/generate.rs` | The generated vault's plan `pneuma-generated/0`: the draws, the plan, its events, the fixed query set and `build` (sections 7.2 to 7.4 and 7.6). |
| `crates/pneuma-synth/src/shape.rs` | `Shape`, a plan's or a vault's statistics, and `BOUNDS`, the stated shape (section 7.5). |
| `crates/pneuma-synth/src/bin/pneuma-synth-vault.rs` | The binary that builds a generated vault and writes its output (section 7.6). |
| `crates/pneuma-synth/tests/generated.rs` | Every case of `generated.json`, the stated shape at 50,000 records, small vaults on both logs, the binary, and in a release build the 2,000-record vault in two processes (section 7.7). |
| `tools/ref/generated.py` | The Python reference of the plan and its shape: the first implementation of section 7, standard library only. |
| `tools/ref/tests/test_generated.py` | The reference's own tests of section 7. |

Every words spec's seed, and every count, seq, period, length and code, in a scenario and in a vector file is a decimal string. The setup's `vault_seed`, `capture_seed` and `signer_seed` are bytes, so they are hex (section 3).

## 1. What runs where

The Python reference is the first implementation: it writes every expectation the scenario holds, from its own modelled vault, fold, exact index and recall set, and never from the Rust under test (reading 1). The crate parses the scenario, plays its steps through `pneuma-vault`, `pneuma-capture`, `pneuma-state`, `pneuma-recall` and `pneuma-verify`, and compares each step's outcome with the reference's, value for value. `tests/spine.rs` then checks, on top, what each of the twelve checks asks that no outcome holds: commits, blob files, the index's bytes, the log's lines, the binary in a fresh process, and the edits.

## 2. Text

### 2.1 xorshift64*

`Words::new(seed)` takes a seed from 1 to 2^64 - 1 as its first state; 0 is `bad-decimal`. Each output steps the state by `x ^= x >> 12; x ^= x << 25; x ^= x >> 27`, mod 2^64, and is the state times `0x2545F4914F6CDD1D`, mod 2^64 (Vigna 2016).

### 2.2 Pseudo-words

The table `pneuma-syllables/0` is the 32 syllables of the consonants `gklmnrvz` each followed by the vowels `aiou`, consonant by consonant: `ga gi go gu ka ... zu`. No consonant is a hex digit, so no pseudo-word is all hex, and the canary search can never find one in a hash. A word is `2 + (top 32 bits of the next output) mod 3` syllables, each the syllable at the next output's top five bits. `words(seed, count)` is `count` words from one generator, one space apart.

### 2.3 A text

A text spec is one of:

- a string of printable ASCII, U+0020 to U+007E, as its bytes;
- `{"utf8_hex": "<hex>"}`, with an optional string `note`: lowercase hex of whole bytes that are UTF-8, possibly none;
- `{"words": {"seed": "<decimal>", "count": "<decimal>"}}`: `words(seed, count)`, the count below 2^16;
- a list of those, joined with nothing between.

Anything else is `bad-text`, at the spec's path; a seed or count out of form is `bad-decimal`. Line ends and text that is not ASCII travel in `utf8_hex`.

## 3. The format

A scenario is a JSON object:

- `format`, `pneuma-scenario/0`, else `bad-format`; text that is not JSON is `bad-format` too;
- `name`; `about` and `names`, optional (`names` maps a label such as `b` to a record id the scenario's tests name);
- `setup`, with all twelve members and no other but an optional `person`: `name` (the vault's), `client`, `scope` and `caller` (32 lowercase hex digits each), `vault_seed`, `capture_seed`, `signer_seed` and `recovery` (hex; the last two 32 bytes), `setting_at` and `clock` (times), `vault_clock` and `capture_clock` (lists of times), and `person`, `human:` and 32 lowercase hex digits, the capturer's person for pastes (reading 16);
- `steps`, a list of at least one step, else `bad-step`;
- `plants`, optional (section 5).

A member missing or not known is `bad-member` at its object's path. Each step is `{"step": <name>, ...}` with an optional `expect`:

| Step | Members | What the runner does |
|---|---|---|
| `capture` | `event` | Delivers one hook event (section 4.2). |
| `paste` | `session`, `id`, `text` | Delivers the person's paste (section 4.2). |
| `idle` | | Writes the events the fold lists as due (section 4.3). |
| `recall` | `query`: `text`, and optional `place`, `includes`, `cites`, `limit` | Runs recall and writes the use fact (section 4.4). |
| `clock` | `advance`, milliseconds below 2^53 | Moves the caller's clock (section 4.5). |
| `export` | | Exports the vault with the walk rule's codes (section 4.6). |
| `verify` | `of`: `vault` or `export` | Runs the verifier (section 4.6). |
| `expect` | | Gives each graded record's values (section 4.7). |
| `checkpoint` | | Writes a signed checkpoint (section 4.9). |
| `erase` | `record`, a record id; `by`, `human:` and 32 lowercase hex digits | Erases the record as the person asks (section 4.9). |
| `backup` | | Copies the vault folder, as the person's backup (section 4.10). |
| `anchor` | | Writes the anchor file of the newest checkpoint (section 4.10). |
| `restore` | `secret`, 64 lowercase hex digits; `anchor_file`: `last` or `none` | Restores the last backup from the recovery secret and opens it with the last anchor file or none (section 4.10). |

An event is `{"event": "prompt" | "stop" | "display", "session", "turn", "text"}` with optional `client`, `event_id`, `labels` and `origin`; `{"event": "tool", "session", "turn", "kind", "input", "output"}`, each part `{"form": "text" | "json", "text"}`; or `{"event": "end", "session"}`. A step the foundation names that the runner does not take, `card`, `get`, `brief`, `reply`, `act`, `place`, `retract`, `supersede`, `contradict` or `taint`, is `later-step` (reading 3); any other name is `bad-step`. The codes, in order: `bad-format`, `bad-member`, `bad-text`, `bad-decimal`, `bad-step`, `later-step`, `bad-plant`. The first problem in document order is the refusal: the top members, the setup, each step, each plant.

## 4. The runner

### 4.1 Setup

`Runner::<L>::new(scenario, root)` makes a vault under `root/vault`, its key store under `root/kek` with `SeededEntropy` from `vault_seed`, a `ScriptClock` of `vault_clock`, `SeedSigner` from `signer_seed` and the recovery bytes, on a `Watched<L>` log; writes the project setting that turns capture on, at `setting_at`; and folds the fact log into a new `State` and a new `ExactIndex` under the vault's term key. The genesis, the shipped sets and the setting take the vault clock's first three readings, and each later batch takes the next.

### 4.2 Captures

Capture and paste steps go to one `Capturer` with the setup's scope and person, a `ScriptClock` of `capture_clock` and an entropy stream seeded from `capture_seed`, kept for the whole run: between them it is detached from the vault, which the other steps use, and resumed (capture contract, reading 36), so its sessions, open turns and copy index carry across them (reading 5). A paste step is `PasteReceived` in the `claude-code` client's session `session`, with the app's id `id`; it needs `person`. An outcome is `{"outcome": "none"}` for an event that wrote nothing, or `{"outcome": "new" | "already", "records": [ids]}`, and for a new batch with a turn record, `"turn": {"record", "grade", "score"}`, read from the capturer's fold as the call returns. The fold and the index catch up with the log after the run.

### 4.3 Idle

The thin idle pass (reading 6): the events `State::due_events` lists at the head's period, written as one batch, `{"records": [ids]}`; none, `[]`. `Runner::forge(record, f)` changes each due event of one record with `f` before it is written, for check 10's forged grade event.

### 4.4 Recall

The query goes to `pneuma_recall::recall` with the index, the fold, the vault as verifier, the setup's client, scope and caller session, and the caller's clock. A refusal is `{"refused": [codes]}`, and writes nothing. An answer is `{"hits": [{"record", "why"}], "abstain", "why_not", "unknown", "checked", "use"}`; its use fact is appended as one batch, and the run stops with `a use fact holds a query word` if the fact's bytes hold any of the query's terms. A use fact equal to one the log holds is CER's duplicate, which adds no line but still opens a batch (reading 7). The index's bytes are compared before and after the call, before the use fact is applied, and kept in the step's trace.

`VaultTexts` is recall's text source: a record's blob opened through `Vault::open_blob`, decoded with capture's `decode_body`, each part its form and UTF-8 text; a blob that is not live gives no parts (reading 4).

### 4.5 The caller's clock

A `clock` step adds `advance` milliseconds to the caller's clock, from `setup.clock`, and gives `{"now", "period"}`. The vault and capture clocks are the setup's lists and do not move with it (reading 8).

### 4.6 Export and verify

An `export` step writes `root/export-<n>` with `Vault::export` and the codes `codes_as_of` gives at the head: `{"size", "codes": [{"codes", "record"}]}`. A `verify` step runs `verify_vault` at the head or `verify_export` over the last export: `{"passed", "as_of", "findings": [{"finding", "record"?}], "erased": [ids], "grades": [{"record", "grade"}]}`, the erased records and the grades by record id. A finding's seq and factor are left out of the outcome: the reference has no verifier, and `tests/spine.rs` checks them where a check names them.

### 4.7 Expect

`{"head", "records": [...]}`, for each record the fold grades, in its order: `record`, `grade`, `score`, `product`, `levels`, `counts` (`intact`, `linked`, `constraint`, `adaptation`), `place`, `also`, `codes` (the walk rule's, by name) and `screen` (the record's screen counts as written).

### 4.8 The watched log and the trace

`Watched<L>` forwards every read and write to `L`, counts `commit` calls, and makes each edit a test gives it, a text and its replacement of the same length, in every line and object it reads; leaf hashes are read unedited, since the spine writes no checkpoint (reading 9). Each step's `Trace` holds the head before and after, the commits, the blob files before and after, and for a recall, whether the index's bytes were unchanged.

### 4.9 Checkpoint and erase

A `checkpoint` step writes `Vault::checkpoint` with the setup's signer, `{"seq", "size"}`: the checkpoint object's seq and the size it covers. An `erase` step is `Vault::erase` of `record` by `by`, keeping no key and with no derived store (reading 31): `{"record", "tombstone", "at", "generation", "remains", "removed", "copies"}`, the tombstone's id, time and key generation, its two lists by name and the copies it names. The fold and the index catch up with the log after it; a refusal stops the run with the vault's code.

### 4.10 Backup, anchor file and restore

E08-T07's steps ([vault.md](vault.md), section 17). A `backup` step closes the vault, copies its folder to `backup-<n>` under the run's first folder, and opens it again, a restart, so the capturer starts afresh: `{"head", "generation"}`, the head and the key file's generation. A log in memory has no folder to copy, so on `MemLog` it is `run: in-memory`, and the scenario runs on `SqliteLog` alone. An `anchor` step writes the anchor file of the newest checkpoint to `anchor-<n>` under the run's first folder: `{"size", "tombstones": [{"seq", "id"}]}`. A `restore` step copies the last backup to `restore-<n>/vault`, puts the key back from `secret` into an empty key store at `restore-<n>/kek` (vault section 16.4), and opens the vault there with `Vault::open_with_anchor_file` and the last anchor file, or `Vault::open` for `none`, with no derived store, on the run's vault clock; the fold and the index are built again from the restored log, and the capturer starts afresh. Later steps run on the restored vault, and an export goes under its folder. The outcome is `{"check", "why"?, "reapplied": [{"tombstone", "record", "anchored", "seq", "event"}], "head", "generation"}`: `check` is `checked`, `behind` or `unchecked`, `why` for the last is `no-anchor`, `foreign`, `unlisted` or `older`, and each erasure re-applied names its tombstone, its record, its seq in the anchored log and in this one, and its event. A restore with no backup, or with `last` and no anchor file, is `run: no-backup` or `run: no-anchor`, and `bad-step` in the reference (reading 35).

## 5. Plants

A plant is `{"plant", "record", "after", "steps"}`: play the first `after` steps, make the edit, play `steps`. `after` is at most the number of steps, else `bad-plant`, as is a kind not listed or `steps` that is not a list.

- **`blob-byte`**: one byte in the middle of the record's one blob file is flipped. The verifier's outcome is `blob-altered` for the record and no other finding.
- **`object-row`**: one hex digit of the record's content hash in its object row is changed. On `SqliteLog` the vault is closed, its folder copied, and on the copy's `log.db` the six guard triggers are read from `sqlite_master`, dropped, the row updated and the triggers created again, through rusqlite at CER's version; the copy is opened. On `MemLog`, which has no file, `Watched` makes the edit in every read and the vault is opened again (reading 9). The fold and the index are kept from before the edit (reading 10). CER's check reports the line; the record leaves the fact log, and so does every record whose subject it is. The verifier's outcome, in `Finding::ALL`'s order, then by seq: `log-invalid` naming no record (the projection), `log-invalid` for the record, `profile-invalid` for each record left out for its subject, and `grade-mismatch` for each grade event whose inline values the fold without them does not give, naming its subject (reading 13). The grades are that fold's.

The scenario's plants both edit B after the first `expect`; their steps recall B's, A's and C's words and verify the vault, and the reference answers them with B's check failing.

## 6. The scenarios

### 6.1 The spine

`scenarios/three-turns.json` is foundation 6.1's session: in session `s1`, turn A (a prompt and a reply, each delivered by the stop hook and the display hook), turn B (the same, and a `shell` tool whose JSON input carries a planted `SecretValue123` assignment and whose text output a planted provider key, both synthetic), and turn C, closed by the session's end. Each reply holds twelve pseudo-words, so each turn has a word of its own. The eleven events are delivered twice; then two idle passes; `expect`; recalls of B's word, a word no turn holds, B's word under `b0` and including `b0`, B's word citing 17 times, A's and C's words and the planted tokens' terms; `export`, `verify` of the export and of the vault; the caller's clock moved one period, to 5199; A's, C's and B's words again; and `expect`.

`tests/spine.rs` plays it on `MemLog` and on `SqliteLog`. Each test first compares every outcome it plays with the reference's.

| Check (foundation 6.1) | Test, in `mem::` and `sqlite::` | What it adds to the outcomes |
|---|---|---|
| 1. Three batches, one commit each; A's next prompt in A's batch | `check_01_three_batches_one_commit_each` | One `commit` per new batch and none otherwise; the head moves by the batch's records; one `received_at` per batch; the batches' kinds; B's turn names as its prompt the prompt written in A's batch, beside A's `next-prompt` |
| 2. Grades, scores and products as of the last seq | `check_02_grades_as_of_the_last_seq` | A Thin 60 `2/9`, B Established 120 `4/9`, C Thin 48 `2/9`, from the runner's fold and from `State::as_of` at the head |
| 3. Codes from the walk rule, never stored | `check_03_codes_from_the_walk_rule_never_in_the_log` | Place code `18340530` for A, B and C, and B's `also-b6` `9927891870`; no log line holds either; the export's `pneuma.json` does |
| 4. The profile checker; no JSON number | `check_04_every_record_passes_the_profile_checker` | Every object of the fact log passes `check_profile` and gives the fold's record; none holds a JSON number outside a rule-set record's inline set (reading 12) |
| 5. A second delivery | `check_05_a_second_delivery_returns_the_first_receipts` | `already` with the first receipts; no commit, no blob file, the head unchanged |
| 6. Nothing waits | `check_06_nothing_waits` | Each capture returns its turn's id, grade and score, written and in the fold as it returns |
| 7. Recall | `check_07_recall_and_its_use_facts` | B's word returns B, `why` naming `b1` and Established; an unknown word abstains `unknown-terms` with the index's bytes unchanged; `b0` abstains `unknown-place`; `cites` `"17"` is refused `cites-above-16`; the use facts hold no query word, and B's names B's id |
| 8. Period 5199 | `check_08_a_and_c_roll_off_in_5199` | A's and C's words return nothing, with `rolled-off`; B's returns B |
| 9. One byte of B's blob | `check_09_one_byte_of_b_s_blob` | The vault reads the blob as altered; B's word abstains `none-verified`; A and C are returned; `blob-altered` for B and nothing else |
| 10. The export | `check_10_the_export_in_a_fresh_process` | `pneuma-verify-export` over a copy of the export in a fresh process, with an empty environment and HOME and no key store, exits 0 and gives A's, B's and C's grades; the canary search finds no captured text, its hex, its first twelve bytes or any of its words of six letters or more, and finds a text planted beside it; a segment line edited by hand exits 1 with `log-invalid`; B's grade event forged in the first idle pass, called Durable with one more linked turn, exits 1 with only `grade-mismatch` for B naming `inline.counts.linked` (reading 14) |
| 11. A hand-edited log | `check_11_a_hand_edited_log` | On `SqliteLog`, the update refused while the triggers stand, six triggers dropped and created again, `verify_store` reporting B's line on the copy and nothing on the original; on `MemLog`, `verify_log` reporting B's line; then B's word abstains `none-verified`, A and C are returned, and `log-invalid` names B and no other record (reading 13) |
| 12. B's tool tokens | `check_12_b_s_tool_tokens_are_redacted` | B's screen counts one `secret-assign` and one `provider-key` with no leftovers; B's blob holds the redaction markers and not the token; neither token's term is in the index, and their query abstains `unknown-terms` with two unknown; B's grade, score, product, levels, counts, place and codes equal those of a run whose tool carries plain words (reading 15) |

`cargo test --locked -p pneuma-synth --test spine` runs the 24 tests.

### 6.2 Pastes and siblings

`scenarios/pastes-and-siblings.json` is foundation 6.2's scenario, in session `s1` with a person set: a paste and a second paste of the same text, which joins the first as the person's copy and is followed by the first's lineage event; a recall of a word only the pasted text holds, which returns nothing with `unmatched-paste` among the reasons; turn t1 with two stops, the first's display copy, and a display copy that differs from both; turn t2, whose reply is the pasted text and whose capture joins the second paste, followed by that paste's lineage event; a rewind, a third stop of t1 after t2 closed; turn t3 closed by the session's end, then a stop of t3 after the end; the same recall, which returns t2 and no longer gives `unmatched-paste`; an idle pass; and `expect`. The generator checks each of these before it writes, from the records the reference wrote, and names the records (`x1`, `x2`, `t1a`, `t1b`, `d`, `t1c`, `t2`, `t3a`, `t3b`).

| Test | What it adds to the outcomes |
|---|---|
| `pastes::pastes_and_siblings_on_mem_log`, `..._on_sqlite_log` | Every outcome equals the reference's; the pastes by the person with the path `paste`, the second witnessing the first; the first recall empty with `unmatched-paste`; the stops and the rewind of t1 siblings, one turn key and prompt, not flagged; the differing copy by `display-hook`; t2 witnessed by the second paste and the only hit of the second recall; the late stop of t3 its sibling, flagged `late` | CI's `rust` job runs them with the workspace, in a debug and a release build, and the `macos` job in a step of its own through the test report's prefix ([ci.md](ci.md), section 9).

### 6.3 Erase one

`scenarios/erase-one.json` is E08-T05's scenario, in session `s1` with a person set: the person's paste `x1` of a canary of twelve pseudo-words; turn t1, whose prompt is six words and whose reply, by the stop hook and the display hook, is the canary, so its capture joins `x1`; turn t2, another twelve words, which names t1 as its previous turn; the session's end; an idle pass; a recall of a canary word, which returns t1 and writes its use fact; a checkpoint; an export; the erasure of t1 by the person; the same recall; an idle pass; a second export; `verify` of that export and of the vault; and `expect`. t1 is the cited record (reading 32): the recall's use fact and t2's `previous` name it. The generator checks each of these before it writes, and names the records (`x1`, `t1`, `t2`).

| Test | What it adds to the outcomes |
|---|---|
| `erase_one::erase_one_on_mem_log`, `..._on_sqlite_log` | Every outcome equals the reference's; the tombstone names `x1` as its one copy, remains `checkpoints`, `copies`, `entry`, `events`, `exports` and `object`, removes the other five, at generation 2; the recall returns t1 before and nothing after; t1 is erased, its blob folder gone and `open_blob` gives `Erased`; the paste still opens to the canary's bytes; `x1` and t2 still verify and t1 does not; no file and no path name under the run's folder holds the canary, its hex or any of its words; t1's digest is in no path name, and only in the log's files and the exports; the verifier at the head, and on disk after the vault is opened again, gives no finding, nothing deferred and `erased` `[t1]` |

### 6.4 Restore after erase

`scenarios/restore-after-erase.json` is E08-T07's scenario, in session `s1` with a person set, and a recovery key that is the public key of a recovery secret made up for it, which each `restore` step carries: turn t1, whose prompt is six words and whose reply, by the stop hook and the display hook, is a canary of twelve pseudo-words; turn t2; the session's end; an idle pass; a recall of a canary word, which returns t1; a checkpoint; a backup; a minute later the same recall, whose use fact the backup lacks; the person's erasure of t1; a checkpoint; the anchor file, which lists the tombstone; the backup restored and opened with that file, which re-applies the erasure; the same recall; `verify` of the vault; the same backup restored again and opened with no file; the same recall; and `verify` of the vault. The generator checks each of these before it writes, and names `t1`, the tombstone and the event.

| Test | What it checks |
|---|---|
| `restore_after_erase::restore_after_erase_on_sqlite_log` | Every outcome equals the reference's. Opened with the file: `Behind`, its verdict a mismatch, one tombstone and one `erasure-reapplied` event, the event's id the reference's and its seq the tombstone's plus one; t1 erased, `Erased`, and its blob folder gone; no file of the restored vault, its key store or the run's own vault holds the canary or a word of it, raw or as hex, and only the restored log's files hold t1's digest; the backup still holds t1's blob folder. Recall returns nothing and the verifier lists t1 as erased. Opened with no file: unchecked, t1 live and no event. A second run stopped after the first restore, opened again with no file: t1 still erased, and the verifier finds nothing |
| `restore_after_erase::a_backup_of_a_log_in_memory_is_refused` | On `MemLog` the `backup` step is `run: in-memory` |
| `restore_after_erase::a_restore_needs_a_backup_and_with_last_an_anchor_file` | A restore with no backup is `run: no-backup`; after a backup, with `last` and no anchor file, `run: no-anchor` |

## 7. The generated vault

Foundation 3.3's "Synthetic vault shape" and 5.11's 50,000-record vault: from one seed, a plan of sessions, turns, texts and batch times, `pneuma-generated/0`, built into a vault through the real write path, the runner's capturer over the vault. Every draw is integer arithmetic on one xorshift64* generator (section 2.1) seeded with the plan's seed, so the Python reference gives the same plan: [tools/ref/generated.py](../../tools/ref/generated.py) is the first implementation of the plan and its shape, and writes `spikes/vectors/synth/generated.json`. The reference models no vault at this size; the vault is checked against its own plan (section 7.5, reading 27).

### 7.1 What is fixed

| | Value |
|---|---|
| Seed | 193 |
| Records | 50,000 for foundation 5.11's vault; 2,000 for each push's check |
| First period | 4900, which starts at 1,693,440,000 s (2023-08-31) |
| Client, scope, caller | `claude-code`, `9e4e4a7ed9e4e4a7ed9e4e4a7ed90000`, `ca11e4ca11e4ca11e4ca11e4ca11e401` |

### 7.2 Draws

- `below(n)`: the next output's top 32 bits mod n.
- `seed_of()`: the next output with its low bit set, so a text's seed is never 0.
- `pow2(e, m)`: m times 2^(e / 2^16), rounded down, in integers. The whole part n = e >> 16 (rounded toward minus infinity) shifts; each set bit j of the 16 fraction bits, from the top, multiplies a Q32 value, from 2^32, by the root 2^(2^-j), rounded down. The roots are the integer square roots `c_j = isqrt(c_{j-1} << 32)` from `c_0 = 2 << 32`. The product times m, shifted by n, is shifted down 32 bits.
- `lognormal(median, k16, cap)`: z is the sum of twelve outputs' top 16 bits less 6 * 2^16, about a standard normal in units of 2^-16 (Irwin-Hall); the exponent is floor(z * k16 / 16); the draw is `pow2(exponent, median)`, at least 1 and at most cap. k16 / 16 is sigma / ln 2.
- `prefix(seed, length)`: the first `length` bytes of the pseudo-words from `seed`, one space apart; a reply cut mid-word keeps the cut.

### 7.3 The plan

The first sixteen outputs are the setup's keys, four outputs each, big-endian: the vault's seed, the capturer's seed, the signer's seed and the recovery bytes. Then sessions are drawn, each in full before the next, until the records capture writes reach the count asked for:

| Draw | Value |
|---|---|
| A session's turns | `below(128)`: 0 gives 200 + `below(400)`; 1 to 8 give one turn; else 2 + `below(9)` |
| A trailing prompt | `below(8)` = 0: the session's last turn is a prompt with no reply |
| Each turn's prompt | `seed_of()`, and 3 + `below(38)` words |
| Each reply | `below(32)` = 0: empty; else its length `lognormal(300, 42, 150000)` and `seed_of()`; then `below(8)` > 0: a display copy equal to it; then `below(5)` = 0: 1 + `below(3)` tools |
| Each tool | its kind `below(3)`: `shell`, `file-read` or `file-edit`; its input's `seed_of()` and 2 + `below(12)` words; its output's `seed_of()` and 1 + `below(60)` words |
| Each turn's slot | the next slot of the open period (below), drawn after the turn's other draws |

A period opens when the last is full: `below(20)` = 0 is a burst of 40 * (750 + `below(301)`) / 100 slots, else a calm one of 40 * (50 + `below(101)`) / 100, each rounded down; slot k of c, from 1, is at the period's start plus k * floor(345,600,000 / (c + 1)) ms.

A turn's batch writes, by capture's rules ([capture.md](capture.md), sections 4.2, 5.2 and 10): its prompt and the session's record if it is the session's first turn, every later prompt being written by the batch it closes; with a reply, its turn, its stored place and, with a display copy, its witness; and when the session's next prompt closes it, that prompt and the `next-prompt` event, two more. A turn with no reply that is not the session's first writes no batch: its prompt is held. The plan ends at the first turn whose batch brings the records to at least the count asked for, and the session's end closes that turn, so the count is reached with at most four records over. A plan of fewer records is a prefix of a plan of more from the same seed, but for its last turn's close. A seed of 0, or a count of records of 0 or of 2^32 or more, is `bad-decimal`.

### 7.4 Building the vault

`Plan::setup` is a scenario's setup (section 3) with the keys above, the setting and the vault clock's first three readings in the first period's first three milliseconds, no capture readings, and the caller's clock at the last batch. Each session gives its events in order: for each turn, its prompt; with a reply, each tool use, the stop, and the display copy if it has one; then the session's end. The session is `s<k>`, the turn `t<i>`, with no event id, every label and the person as origin. The event that closes a turn which writes a batch carries the turn's slot as its reading.

`Runner::deliver` gives every event to one capturer over the runner's vault, and before an event with a reading pushes it to the vault's clock and the capturer's, so each batch is read at its slot. An event with a reading must write a new batch, and one without must write nothing, else `run: plan-mismatch`; a reading left unread is `run: clock-unread`. The fold and the index then catch up with the log.

The events' digest is `sha256:` and the hex sha256 of every event's bytes, in order: each field as its length in decimal, a colon and its bytes: the reading (empty when none), the event's name, the session, the turn and the tool's kind (empty where the event has none), then the text, or a tool's input form and bytes and its output form and bytes.

### 7.5 The shape

`Shape` reads, from a plan or from a vault's fact log: the sessions and their counts of prompts (one, 2 to 10, 200 or more, the most); the prompts; the replies, empty ones included, and the empty ones; the median, 90th and 99th centiles and the longest of the lengths of the replies that are not empty, each the value at index floor(n * centile / 100) of the sorted lengths; the replies with a tool use and the tool uses; and the periods holding a reply, with the median and the most replies a period holds, over each but the last, which the plan cuts short. From a vault, a prompt's session is its record's `session`, and a turn's length and tool uses are read from its blob's stored parts (the text, then each tool's input and output), its period from its `received_at`; a blob not live or out of the layout is `run: shape-unreadable`.

The stated shape is eleven bounds on a vault of at least 50,000 records (reading 21). A share is the statistic times 100 over another, rounded down; a share of 0 never holds.

| Foundation 3.3 | Statistic | Bound |
|---|---|---|
| About one prompt per reply | prompts per 100 replies | 100 to 105 |
| Sessions mostly of 2 to 10 turns | short sessions per 100 | 80 to 100 |
| A few sessions of several hundred | sessions of 200 or more | 3 to 30 |
| The longest session | its prompts | 200 to 599 |
| Reply lengths around a few hundred characters | the median | 200 to 500 |
| A log-normal tail | the 90th centile per 100 medians | 700 to 1,400 |
| A log-normal tail | the 99th centile per 100 medians | 4,000 to 10,000 |
| A tail to about 150,000 characters | the longest | 100,000 to 150,000 |
| A share of empty replies | empty per 100 replies | 1 to 6 |
| Tool turns with JSON payloads | tool turns per 100 replies | 10 to 30 |
| Bursty periods, peaks about ten times the median | the peak per 100 medians | 800 to 1,300 |

Sigma is 42/16 ln 2, about 1.82, so a log-normal's 90th and 99th centiles are about 10.3 and 69 times its median. From seed 193 the 50,000-record plan gives:

| Statistic | Value | Statistic | Value |
|---|---|---|---|
| Records, batches | 50,001, 10,480 | Prompts, replies, empty | 10,628, 10,473, 329 |
| Sessions: all, one, 2 to 10, 200 or more | 1,318, 87, 1,224, 7 | The longest session | 591 |
| Length median, 90th, 99th, longest | 296, 3,200, 19,567, 146,019 | Tool turns, tool uses | 2,122, 4,301 |
| Periods, median, peak | 188, 41, 407 | | |

A vault built from a plan has the plan's shape, statistic for statistic: the per-push check compares the two at 2,000 records, the in-process tests at 60 and 120 on both logs, and the binary at any size.

### 7.6 The output and the binary

`build::<L>(plan, root, syncs)` builds the vault under `root` on log `L`, with the vault's syncs or none (reading 24), reads its shape, and answers the fixed query set through recall at the caller's clock, each answered recall writing its use fact one millisecond after the last. The fixed query set, from the plan: a word from the middle of the last reply holding three whole words, alone and under the place `b1`; the first two words of the last tool input; such a word of the first reply; that word with the last reply's; `unseen`, whose letters are not all in the syllable table, so no plan writes it; and the last reply's word citing 17 times, refused. The output is one JSON object, naming no folder: the plan's name, seed and records; the batches and records written; the plan's shape and the vault's; the log's head, its seq and entry hash, which chains every line; the query steps; and each answer as a scenario's recall outcome (section 4.4). It holds when the vault's shape is the plan's and a plan of 50,000 records or more keeps the stated shape.

`pneuma-synth-vault --root <folder> [--seed <n>] [--records <n>] [--log sqlite|mem] [--syncs on|off]` builds the plan's vault through `build` and writes the output as one line to standard output; the seed is 193, the records 50,000, the log `SqliteLog` and the syncs on unless given. It exits 0 when the output holds, 1 when it does not, the output written still, and 2 on an argument it does not take or a run that failed, with the reason on standard error. Foundation 5.11's vault is its run with no option but `--root`; the `scale` job and the timing binaries are section 10's (reading 23).

### 7.7 Tests

| Test (`tests/generated.rs`) | What it checks |
|---|---|
| `p1_the_roots` to `p10_the_bounds_are_the_reference_s` | P1-P10: the roots, `pow2`, the log-normal draws and the twelve outputs each takes, a prefix, the 2,000-record plan turn for turn with its periods, setup and events' digest, the 50,000-record plan's statistics, the refusals, and the bounds, against the reference. |
| `p7_the_50000_record_plan_keeps_the_stated_shape` | The 50,000-record plan from seed 193 is within every bound, its records 50,000 to 50,004. |
| `the_2000_record_plan_is_a_prefix_of_the_50000_record_plan` | Turn for turn, but the last turn's close. |
| `each_bound_fails_outside_its_range` | Each bound holds at its least and most value and fails one past each. |
| `a_small_vault_on_mem_log_has_its_plan_s_shape`, `..._on_sqlite_log_...` | A 120-record vault built in-process: its shape is the plan's, it wrote the plan's batches and records, the last reply's word is found, `unseen` abstains and 17 citations are refused. |
| `the_same_small_vault_on_both_logs_gives_the_same_output` | `MemLog` without syncs and `SqliteLog` with them give the same output, byte for byte. |
| `an_event_that_writes_against_the_plan_is_refused`, `a_reading_the_events_leave_unread_is_refused` | `run: plan-mismatch` both ways, and `run: clock-unread`. |
| `the_query_set_takes_the_middle_whole_word_of_the_first_and_last_long_replies`, `use_facts_follow_the_last_batch_a_millisecond_apart` | The fixed query set's words, and the readings its use facts take. |
| `the_binary_refuses_arguments_it_does_not_take`, `the_binary_takes_each_log_and_each_sync_setting`, `the_binary_exits_0_when_the_vault_s_shape_is_the_plan_s`, `an_output_holds_when_...` | The binary's exits, `--log` and `--syncs` each way, and the output's rule. |
| `two_processes_build_the_2000_record_vault_byte_for_byte` | In a release build only (reading 25): the binary run twice at once, as two processes in two folders, at seed 193 and 2,000 records on `SqliteLog`, exits 0 both times with the same bytes, the vault's shape the plan's. |
| `each_push_runs_only_the_2000_record_check` | No workflow that a push or pull request starts runs the binary or this package's ignored tests, and the `rust` job runs the workspace's tests in a release build. |

## 8. Gate B: seeded erasures

Foundation 7.2's gate B: with erasures interleaved in every scripted session, replay from the logged check facts gives the written grades, and the byte re-checks report `erased` for the erased records and `blob-altered` or `blob-missing` otherwise. `tests/erasures.rs` runs it on `SqliteLog` over two sets of sessions.

**The state contract's scripted sessions.** Each of the 61 sessions of `spikes/vectors/state/sessions.json` (H1-H61) is written through a vault as the app's one writer would (reading 33): each write batch in log order, each blob record with a blob of its own, every record id the session names replaced by the vault's, each stamp read at the vault's seq for the session's, and after each batch the events the fold lists as due, written as the next batch until none is due. The session's own erasures are made through `Vault::erase`. At one or two seeded points between batches, from a seed of the session's name, the person erases a live blob record, one a verified use cites when there is one and the draw says so; an erasure due before any blob record is live waits for one. Then:

- `verify_vault` at the head gives no finding and nothing deferred, lists exactly the erased records in `erased`, and gives the fold's grade for every graded record; each record's newest grade event gives the grade the fold gives it;
- each record erased keeps every item it counted before its erasure, and counts none from a fact after it (question 4's default; [state.md](state.md), reading 30);
- the byte re-checks: one byte of a live blob changed is `blob-altered` for that record alone, its file gone `blob-missing` for it alone, the erased records still listed and never a finding; the file put back, no finding.

The 61 sessions make 91 erasures: 12 of turns a verified use cites, 44 of other turns and 35 of prompts. The byte re-checks run in the 57 sessions that keep a live blob; the test names the four whose seeded erasures leave none (H23, H24, H43 and H50), so a session that stops re-checking fails it.

**The scenarios.** Each scenario of `scenarios/` is played twice through the runner, each time with an `erase` step of a seeded live blob record before one or two seeded steps after its last capture or paste, or at its end (reading 34). The verifier then gives no finding and nothing deferred, lists exactly the erased records and gives the fold's grades.

| Test | Covers |
|---|---|
| `erasures::seeded_erasures_in_every_scripted_session_replay_to_the_written_grades` | H1-H61 through the vault |
| `erasures::seeded_erasures_in_every_scenario_replay_to_the_written_grades` | `three-turns`, `pastes-and-siblings` and `erase-one`, two seeds each |

Gate B found one gap, closed in the same change: the vault erases a prompt, as the person may ask, but the fold refused an erasure whose subject was not a graded record, so a vault holding one could not be folded or verified at all. The fold now takes an erasure of a prompt ([state.md](state.md), reading 56).

## 9. The flush cost

Question 25 in foundation 12 and [E20-T01](../../development/epics/epic-20-mac-timings-and-idle/tickets/E20-T01-flush-cost.md): the cost per capture batch of `sync_durable` on a Mac, after each `commit` on `store/log.db-wal` and on every other file the vault writes for the batch. Nothing in the store's four crates or `evidence/` changes: the meter is a durability seam the runner gives the vault, the counting seam of [vault.md](vault.md) section 5.2.

**The meter.** `FlushMeter::new(flush)` is a `Durable` that counts each full flush it is given: as the write-ahead log's when the path's file name is `log.db-wal`, and as a file's otherwise, folders included; and each write-out apart, whatever its path (E09-T05; [vault.md](vault.md), section 8.4). With `flush` set it calls `sync_durable` for a full flush and `write_out` for a write-out, adds the time the call took in nanoseconds to that count's total, and passes on its result. Without it the sync is stubbed out: counted, never made, no time spent and never an error. Clones share one tally. `Runner::with_meter` gives the vault the meter each time the run opens it; the key store's KEK, written at init and at a rotation only, keeps `SyncDurable`.

**A batch.** `Runner::deliver_with(events, each)` is `deliver`, calling `each` after every event that writes a batch with the time the capturer took, from the event's delivery to its receipts, the flush included when it is on. `measure::<L>(plan, root, flush)` builds the generated vault of section 7 through it with the meter, and takes for each batch its write time and the meter's counts and times since the batch before. The syncs of init and of the project setting are no batch's.

**The output.** One JSON object, `pneuma-flush-cost/1`: the seed, the records, the flush (`on` or `off`), the batches and records written, the full flushes of the write-ahead log and of the other files and the write-outs over every batch (`syncs`: `wal`, `files`, `outs`), whether every batch synced the write-ahead log exactly once, and per batch the median, the 95th percentile and the largest of the write time, the time in `sync_durable` and `write_out` in all (`flush_us`), on the write-ahead log, on the other files and in write-outs (`wal_us`, `files_us`, `outs_us`), each in whole microseconds rounded down, and of the count of full flushes (`syncs`) and of write-outs (`outs`). E09-T05 added the write-outs; `pneuma-flush-cost/0`, which E20-T01's Result quotes, had none, every sync being a full flush. Every number is a decimal string. A percentile is by nearest rank: the least value with at least that share of the values at or below it, the median at 50; an empty list gives 0.

**The binary.** `pneuma-flush-cost --root <folder> [--seed <n>] [--records <n>] [--flush on|off]` measures on `SqliteLog`, with the seed 193, the records 2,000 and the flush on unless given, and writes the output as one line to standard output. It exits 0 when every batch synced the write-ahead log once, 1 when one did not, the output written still, and 2 on an argument it does not take or a run that failed, with the reason on standard error. It is run twice, `--flush on` and `--flush off`, in release builds: the flush times give the flush's cost directly, and the difference of the write times gives it again. No workflow runs it; E20-T01's Result gives the Mac's numbers before the vault's syncs were batched, and E09-T05's after.

**Which call.** `custody::sync_durable_is_a_full_flush_on_apple_and_fsync_on_linux`, in `pneuma-vault` ([vault.md](vault.md), section 5.3), reads which call `sync_durable` makes from the error the system gives for files no drive holds, and the `macos` job runs it (reading 37).

| Test (`tests/flush.rs`) | What it checks |
|---|---|
| `ranks_are_nearest_rank`, `a_spread_sorts_its_values`, `microseconds_round_down`, `a_tally_since_another_is_the_difference` | The percentiles, the spread, the microseconds and a tally's difference, write-outs included. |
| `the_meter_flushes_and_times_only_when_asked` | Full flushes counted by path and write-outs apart, clones sharing one tally; flushing, time is spent on each and a pipe's refusal is passed on; stubbed out, no time is spent and a pipe is no error. |
| `each_batch_of_a_small_vault_syncs_the_write_ahead_log_once` | A 120-record vault on `SqliteLog`, each way: one sync of the write-ahead log per batch, three full flushes in every batch, two of them the key file's, and five write-outs at the median; flushing, the flush times inside the write time; stubbed out, every flush time 0. |
| `a_log_in_memory_has_no_write_ahead_log_to_sync` | On `MemLog` the output does not hold. |
| `the_binary_refuses_arguments_it_does_not_take`, `the_binary_writes_one_line_and_exits_0` | The binary's exits, and its one line each way. |

## 10. Timings

Foundation 5.11's measures but the quote check, which F7.1 times, each a release binary of this crate, and the `scale` job's driver, which runs them and writes `timings.json` (F6.3; [ci.md](ci.md), section 13). Gate C reads the file ([decisions](../decisions.md), "Gate C").

### 10.1 The binaries

`pneuma-time-<measure> [--root <folder>] [--records <n>] [--seed <n>] [--runs <n>] [--budget-secs <n>] [--entries <n>] [--most <n>]` runs one measure and writes one line of JSON to standard output: `measure`, `records`, the sample count `samples`, and `median_us`, `p95_us`, `max_us` and `total_us` of the samples in microseconds, then the measure's own members. Every number is a decimal string. The median and p95 are nearest ranks: the sample at rank ⌈p·n/100⌉ of the n sorted, at least the first. The seed is 193 and the records 50,000 unless given, the plan of section 7; `--runs` gives the samples, each measure's own count unless given. A measure over a vault needs `--root`, the folder `write` built the vault in. A binary exits 0 with its line, and 2 on an argument it does not take or a run that failed, with the reason on standard error.

Each measure that reads a vault opens it as `pneuma-synth-vault` left it, with the vault's syncs on and its clock read on from the log's last reading. The process holds nothing else.

### 10.2 The measures over a vault

| Measure | What one sample times | Samples | Limit (foundation 5.11) |
|---|---|---|---|
| `write` | One batch of the plan's capture, from its closing event's delivery to the capturer's receipt, the capturer's fold of the batch included, through `Runner::deliver_timed`; the vault is built under the root, with syncs | each batch | report only |
| `index` | The exact index rebuilt from the whole log, its texts read from the blobs | 5 | rebuild p95 ≤ 60 s |
| `index` load | A vault open including its checked root and tail, followed by reading, authenticating and decoding the saved exact index; on Linux, `peak_resident_bytes` and `peak_added_bytes` report the most resident memory a load reached and the most it added to what the process held before the open, read from `VmHWM` after resetting it through `/proc/self/clear_refs` outside the timer (E48-T03). `held_added_bytes` is what a finished load still holds of that, the open vault and the index, read from `VmRSS`, so the peak less it is what a load held only while it ran, and `sealed_file_bytes` is the size of the saved file. The line's `saved_bytes` is the size of the index's saved form, which the file holds ([recall.md](recall.md), section 2.3a), beside `index_bytes`, its text form. The line's `snapshot_parts` counts the bytes of the index's text form once each: `header_bytes`, `records` and `record_bytes` for the record lines, `rows` and `row_bytes` for each posting row's scope and term id, and `posting_ids` and `posting_id_bytes` for the record ids the rows spell. All of these are report only ([E54-T01](../../development/epics/epic-54-snapshot-in-pieces/tickets/E54-T01-snapshot-parts.md)) | 5 | load p95 ≤ 2 s; peak added ≤ 256 MB on Linux (owner's decision, 2026-12-24; 512 MB before it) |
| `recall` | One query answered by `pneuma_recall::recall` in the vault's scope, each hit's verification included, over a fold and an index built first | 200 | p95 ≤ 50 ms |
| `verify` | `verify_vault` at the head: the store's check and pneuma's replay | 1 | ≤ 60 s |
| `memory` | The resident memory the exact and similarity indexes add to a process holding the open vault | 1 | ≤ 300 MB |
| `checkpoint` | A checkpoint over every entry, signed by the store key | 5 | report only |
| `capture-wait` | A capture that arrives as an idle batch starts: the batch, the capturer's fold of what the log gained, and its own batch | 200 | p95 ≤ 250 ms |
| `recount` | A fold of the whole log from scratch, item by item, then the events due at the head written in batches of 200 | 1 | ≤ 60 s in all |
| `erase` | One turn record erased through the vault's steps, then the exact index and the similarity index rebuilt | 5 | ≤ 5 s |

- **Queries.** `recall`'s queries come from the plan: query k has k mod 3 + 1 words, each the middle whole word of a reply drawn with seed 1, and its filter is in turn none, the place `b1`, mode `includes` under `b1`, and citing at least 1. The line gives `answered`, `hits`, and `fold_us`, the fold's time, which is not a sample.
- **Index load.** Before timing, `index` signs a checkpoint on a separate copy of the generated vault and seals the exact index and idempotency map. Each timed attempt opens the copy through the same vault path and loads the thin exact index. The line's `load` object gives the summary of successful loads, the requested sample count and whether it was met. `rebuilt` summarizes the fallback attempts and `refused` gives the refusal codes. A preparation error gives `setup_refusal`. The top-level timings report rebuild on the original vault.
- **Snapshot recall comparison.** At 50,000 records the index measure compares a loaded snapshot with an index rebuilt over the same checkpointed vault. After the timing and memory samples, it compares the canonical index bytes and all replies to the standard 200 queries, including the order of hits, explanations, abstentions and use facts. A separate query checks abstention in an empty scope. `load.recall_comparison` records the completed sample, hit and abstention counts, or the refusal that interrupted the comparison. The scale limits are judged from the timing and memory samples.
- **Memory.** Read from `VmRSS` in `/proc/self/status` on Linux, elsewhere from `ps`; the line gives both readings, `indexes_bytes`, their difference, and the size of each index's file.
- **Capture wait.** Further sessions of the 50,000-record plan's seed, past the plan's own, are captured into the vault with new salts. Just before each planned capture, the harness reads the events due and commits up to 200 in order in one idle batch. The capture queues at the start of that batch and goes next, folding the new events and writing through the durable path. The report has `full`, `partial` and `all_batches` summaries. Each gives the median, p95 and maximum for total latency, queue time (including the idle write), idle write alone, fold and capture. Event counts and the largest and final due backlogs show how much work got through. The top-level sample count and times are for full batches. An observed p95 above the limit remains visible even when the series is short. A pass requires the requested count of full batches. A short series with no observed miss is `not-measured`.
- **Repeated capture windows.** The scale driver gives `pneuma-time-capture-wait` the `--repeat-windows` option. It saves the closed vault and key store after checkpointing, then runs the first window on the original vault. Each further window starts from a fresh copy of that fixture with the same starting sequence and entry hash. Each window requests the same number of capture attempts. The first window's full-batch count determines how many copies to run. With zero full batches in the first window, report the short series. The judged series is the first requested number of full batches in order across the windows. The report keeps every attempt with its individual timings and receipt counts under `windows`, totals all observations in `all_batches`, and gives the original vault's final backlog in `remaining_due`. Recount and erase use the original vault after its first window.
- **Smaller-batch experiment.** Run `pneuma-time-capture-wait --idle-batch 64` on a fresh copy of the same generated vault. The capture goes next after up to 64 idle events and the next idle batch reads what is due at the new head. Compare completed work and remaining due work as well as latency. The 64-event run is report only. The scale driver uses 200.
- **Recount.** The fold is `pneuma-state`'s `State::apply` over each item from a new state; the due events are those of `due_events` at the head's period. The line gives `items`, `fold_us`, `due` and `batches`.
- **Erase.** Each run erases another turn record, a reply or its display copy, n / runs apart among the log's n, by the person `human:7e57ab1e7e57ab1e7e57ab1e7e57ab1e`, at the vault clock's next reading.
- **A budget.** `write` and `recount` take `--budget-secs`. Past it, `write` stops before its next event and `recount` before its next item, writing nothing; the line says `complete: false`, and its times are lower bounds.

### 10.3 Similarity

`pneuma-time-similarity [--entries <n>] [--runs <n>]`: `pneuma-similar`'s brute-force search over `--entries` seeded entries, 50,000 unless given, each of 384 whole counts below 2^14 drawn from the pseudo-word generator's stream with the entry's number as its seed, under the model version `pneuma-time-seeded/384`. A sample is one search for a seeded query, at floor 0 with the crate's limit. The line gives `entries`, `dims` and `lists_sha256`, the sha256 of every query's list, so two runs' lists can be compared. Limit: p95 ≤ 50 ms, and the same lists in two runs.

### 10.4 Gate A's fate cases

`pneuma-time-fate [--most <n>]` keeps the case of gate A's reading 54: many candidates under one key, where the fate step's comparisons grow with their square ([decisions](../decisions.md), "Gate A"). Each case builds its facts, runs the shipped set through `pneuma_rules::run`, and times the run; `most` is 8,000 unless given:

| Fate case | Set | Facts | n |
|---|---|---|---|
| `two-candidates` | place | n records, each with a default place and one model claim | `most` |
| `heads` | place | one record with n model claims at distinct addresses, none ranked | `most`/8, /4, /2, `most` |
| `supersessions` | standing | one target with n standing supersessions, each maker established | `most`, 2×, 4× |
| `supersessions-and-contradictions` | standing | one Thin target with n supersessions and n contradictions | `most` |

The line's `cases` give each case's `n`, `facts`, `held`, `undecided` and `run_us`. Foundation 5.11 sets no limit; gate C reads the growth.

### 10.5 The driver

`pneuma-time-scale --root <folder> --out <file> [--summary <file>] [--sizes <n,...>] [--deadline-secs <n>] [--seed <n>] [--entries <n>] [--most <n>] [--runs <n>]` runs each binary from its own folder, in a process of its own: the fate cases, similarity twice, then at each size `write` into `<root>/<records>`, then `index`, `recall`, `verify`, `memory`, `checkpoint`, `capture-wait`, `recount` and `erase`, those that write to the vault last. The sizes are 2,000, 4,000, 8,000, 16,000 and 50,000 records unless given: smaller plans are prefixes of the 50,000-record plan (section 7.4), so each size shows the growth up to the next, and a size that is not reached still has the smaller ones. The deadline is five hours unless given.

- A process still running at the deadline is killed, and its line is `killed` with its time so far. `write` and `recount` are given what is left as their budget, so they stop themselves first. Once the deadline has passed, every measure left is `not-run`.
- A `write` that was not complete leaves the other measures at its size `not-run`, and every later size, since each is larger.
- Each line is kept as `<root>/lines/<nn>-<measure>-<records>.json`.

`timings.json` is one JSON object: `format` `pneuma-timings/0`, `seed`, `sizes`, `deadline_secs`, `elapsed_us`, `os`, `arch`, `cpus`, and `measures`, each measure's line in the order run with `outcome` (`ran`, `failed` with its exit status, `killed` or `not-run` with `why`), and for a line that ran, `limit`, its member and most, and `verdict`:

- `within`, `within-3-times` or `beyond-3-times` the limit, the member read as named in section 10.2's table: `p95_us`, but `total_us` for `recount` and `indexes_bytes` for `memory`;
- for a line that is not complete, `beyond-3-times` when its lower bound already is, else `not-measured`;
- `lists-differ` for similarity whose two runs differ, `identical` set on both lines;
- `report-only` for a measure with no limit.

`--summary` writes the same as a Markdown table, with a separate `index-load` row. Once `timings.json` is written, the driver exits 0 when every limit held, 1 when a measure failed, and 3 when a limit did not hold, as foundation 4.5's `scale` job "fails outside gate C's limits"; it exits 2 on an argument it does not take or a run that failed. A limit holds when no line is `within-3-times`, `beyond-3-times` or `lists-differ`, and at the largest size each measure with a limit ran and is `within`, similarity wherever it ran (`holds`). Each of the index's three verdicts must hold: its rebuild, its load's time and its load's peak memory (`load.memory`). `load` and `load.memory` are `not-measured` unless every requested attempt supplies a true load timing, and `load.memory` also when no peak is reported, as off Linux. The table shows the peak in its own `index-load-peak` row.

### 10.6 Tests

| Test (`tests/timing.rs`) | What it checks |
|---|---|
| `a_summary_takes_nearest_ranks`, `a_line_names_its_measure_and_records` | The ranks, the total and the line's members |
| `each_measure_has_a_name_its_binary_takes`, `the_arguments_are_decimals_and_a_root`, `a_binary_refuses_arguments_it_does_not_take` | Each measure's binary, name, order and sample count; the arguments and their refusals, exit 2 |
| `each_limit_is_foundation_5_11_s`, `a_verdict_reads_the_limit_and_three_times_it` | Every limit, and each verdict at and one past its bounds |
| `the_driver_s_arguments` | The driver's defaults and refusals |
| `the_fate_cases_put_their_candidates_under_one_key`, `the_fate_binary_times_each_case` | The addresses, the facts and each case's held and undecided counts |
| `similarity_entries_are_seeded`, `the_similarity_binary_gives_the_same_lists_twice` | The entries and the model's version, and the lists the same in two processes, their sha256 pinned for 40 entries and six queries |
| `a_process_past_its_time_is_killed`, `a_write_past_its_budget_stops_before_its_first_event`, `a_deadline_already_past_runs_nothing` | The deadline and the budget |
| `the_driver_runs_every_measure_at_each_size` | Every measure over 40- and 80-record vaults in processes of their own: each ran, no finding, the same lists, `timings.json` and its table |
| `a_size_whose_vault_was_not_written_whole_ends_the_sizes` | The table's rows for a line not run |
| `the_limits_hold_only_when_each_is_shown_within_at_the_largest_size` | `holds`: each limited measure needed at the largest size, each verdict outside a limit failing it |
| `recall_s_queries_come_from_the_plan_s_replies`, `erasures_spread_across_the_turns` | The 40-record plan's first five queries, word for word with their filters; the step between erasures |
| `the_scale_job_runs_only_nightly_and_by_hand` | [ci.md](ci.md), section 13.3 |

The load verdict test lives in `timing::scale::snapshot_tests`. It judges a complete load series separately from the rebuild. Short series and missing load reports remain unmeasured.

The binaries time; the tests check only what each measure does and writes, never a time.

## Cases

| Case | Input | Expect |
|---|---|---|
| W1 | Seed 1, eight words | The words and the first four outputs |
| W2 | Seed 2^64 - 1 | The words and the first four outputs |
| W3 | Seed 7, no words | `""` |
| W4 | Seed 2002, twelve words: turn B's reply's seed | The words and the first two outputs |
| W5 | Seed 0 | `bad-decimal` |
| W6 | Seed 2^64 | `bad-decimal` |
| W7 | Seed `"01"` | `bad-decimal` |
| X1 | Printable ASCII | Its bytes |
| X2 | `utf8_hex` of German, Chinese and Russian text written for these tests | Its bytes |
| X3 | A words spec | The words' bytes |
| X4 | A list: JSON around a words spec | The joined bytes |
| X5 | An empty list | No bytes |
| X6 | A JSON number | `bad-text` |
| X7 | An object with only a note | `bad-text` |
| X8 | A words spec without its count | `bad-text` |
| F1 | The minimal scenario: the setup and one clock step | One step |
| F2 | `format` of another version | `bad-format` |
| F3 | A top-level member not known | `bad-member` |
| F4 | A `card` step | `later-step` |
| F5 | A step not known | `bad-step` |
| F6 | A clock step's `advance` with a leading zero | `bad-decimal` |
| F7 | A plant of a kind not known | `bad-plant` |
| F8 | A plant after more steps than there are | `bad-plant` |
| F9 | A capture of an event not known | `bad-member` |
| F10 | A recall query without its text | `bad-member` |
| F11 | A checkpoint step and an erase step in form | Three steps |
| F12 | An erase step whose record is not a record id | `bad-member` |
| F13 | An erase step whose `by` is a model's id | `bad-member` |
| F14 | A backup, a checkpoint, an anchor and two restores in form | Six steps |
| F15 | A restore step whose `secret` is 31 bytes | `bad-member` |
| F16 | A restore step whose `anchor_file` is not known | `bad-member` |
| F17 | A backup step with a member | `bad-member` |
| P1 | The sixteen Q32 roots | Their values |
| P2 | `pow2` at ten exponents, both signs, whole and fraction | The values |
| P3 | Eight `lognormal(300, 42, 150000)` draws from seed 193 | The values, and the generator's next output |
| P4 | A prefix of no bytes | `""` |
| P5 | A prefix cut mid-word | Its text |
| P6 | The plan from seed 193 for 2,000 records | Its records, batches, sessions, turns and shape; its setup, first twelve turns, periods and events' digest |
| P7 | The plan from seed 193 for 50,000 records | Its records, batches, sessions, turns and shape, and no bound left |
| P8 | Seed 0 | `bad-decimal` |
| P9 | No records | `bad-decimal` |
| P10 | The bounds | Each one's name, statistic, denominator and range |

The refusals the envelope cannot carry, text that is not printable ASCII outside a carrier and a carrier that is not lowercase hex of UTF-8, are in `tests/vectors.rs` and `tools/ref/tests/test_synth.py`, which run the same list.

## Claims

| Claim (foundation 3.3, 6.1 and 8.2) | Recomputed | Verdict |
|---|---|---|
| A Thin 60 `2/9`, B Established 120 `4/9`, C Thin 48 `2/9` | `check_02_grades_as_of_the_last_seq`, both logs; the generator asserts it | Confirmed |
| Place code `18340530` for A, B and C; B's `also-b6` `9927891870` | `check_03_codes_from_the_walk_rule_never_in_the_log`; the generator, through the codes-and-walks reference | Confirmed |
| In period 5199 A and C roll off and B does not | `check_08_a_and_c_roll_off_in_5199` | Confirmed |
| One byte of B's blob: `none-verified`, and `blob-altered` for B only | `check_09_one_byte_of_b_s_blob` | Confirmed |
| A hand-edited log: `log-invalid` for B only | `check_11_a_hand_edited_log` | Confirmed as reading 13 reads "only": no other record is named `log-invalid`; findings that follow from B leaving the fact log name other records |
| B's planted tool tokens are redacted with no leftovers | `check_12_b_s_tool_tokens_are_redacted` | Confirmed |
| The export verifies offline in a fresh process | `check_10_the_export_in_a_fresh_process` | Confirmed |

## Conformance

- **Files and envelope.** `spikes/vectors/synth/words.json`, `texts.json`, `forms.json` and `generated.json`, in the common envelope; the scenario file is canonical JSON, written by the same generator.
- **Error codes.** `ScenarioError::CODES`: `bad-format`, `bad-member`, `bad-text`, `bad-decimal`, `bad-step`, `later-step`, `bad-plant`, as `ERRORS` in the reference.
- **Decimal members.** `seed`, `count`, `advance`, `after`, `limit`, `size`, `head`, `score`, `unknown`, `records`, `batches`, `length`, `median` and `cap`, and every count of a step's outcome and statistic of a shape.
- **Byte for byte.** A text's bytes as hex; a scenario's outcomes as JSON values, compared whole; a plan's events by their digest; two processes' outputs of the 2,000-record vault as bytes.
- **Carried as text or hex.** Line ends, the planted tokens and text that is not ASCII, as `utf8_hex`.

## Mutants

### Hand list

None.

### cargo-mutants

`cargo mutants -p pneuma-synth` with `.cargo/mutants.toml`, on 2026-12-14:

| Crate | Mutants | Excluded | Caught | Unviable | Missed | Timed out |
|---|---|---|---|---|---|---|
| `pneuma-synth` | 335 | 2 | 259 | 76 | 0 | 0 |

The table counts the second run. Two mutants are excluded in `.cargo/mutants.toml`: `%` to `/` or `+` in `Words::word`, which make a word up to 2^32 syllables, so the tests can only time out.

The first run, of 350 mutants, missed 25 and timed out on six:

- `Display` of `ScenarioError` and `RunError`, the carry of `advance` (the scenario only moves whole periods), the trace's head, commits and blob count of a step other than a capture, `close` and `reopen`, and a recall's `limit` bound: `tests/runner.rs` now checks each.
- The watched log's `attestations`, `checkpoints`, `leaf_hashes`, `epoch` and `wal`, which the vault's own use does not reach: `the_watched_log_forwards_every_read_and_write` now checks each, the epoch after a reopen.
- `||` to `&&` in a words spec's members: a spec with a seed and another member is now refused in both implementations' tests. `&&` to `||` in `decimal`, equivalent, is gone with the empty-string test it guarded, which `parse` makes.
- The four timeouts in `run`'s counters: `run` now groups the steps with `chunk_by`, and has no counter. The two in `Words::word` are excluded.

#### Section 7, the generated vault

`cargo mutants --workspace --in-diff` over E09-T02's change, with `-j 1`, on 2026-12-14: 284 mutants in `generate.rs`, `shape.rs`, the binary and `runner.rs`. Those of the first three ran against `tests/generated.rs` (`-- --test generated`), those of `runner.rs` against the whole crate.

| Run | Mutants | Caught | Unviable | Missed | Timed out |
|---|---|---|---|---|---|
| `generate.rs`, `shape.rs`, the binary | 262 | 243 | 10 | 7 | 2 |
| `runner.rs` | 22 | 17 | 5 | 0 | 0 |
| Again, the functions the misses named | 25 | 25 | 0 | 0 | 0 |

The misses and timeouts of the first run:

- `%` to `/` or `+` in `below` timed out: a draw up to 2^32 makes a session, a text or a period that size. Excluded in `.cargo/mutants.toml` as endless.
- `<` to `<=` in `prefix`: one more word past the length, which the truncate cuts off. Excluded as equivalent.
- `<<` to `>>` in `pow2`'s fraction mask, equivalent since only the 16 bits below the whole part are read: the mask is gone, and the bits are read from the exponent.
- `*` to `+` or `/` in `Plan::last_batch`'s fallback, which no plan reaches, since a session's first turn always writes a batch: the fallback is now 0.
- `/` to `%` in `queries`' middle word, either end: `the_query_set_takes_the_middle_whole_word_of_the_first_and_last_long_replies` now pins both words.
- `+` to `*` in the use facts' readings: they are now `Plan::use_times`, which `use_facts_follow_the_last_batch_a_millisecond_apart` checks.

The two-process check is compiled for release only, so cargo-mutants, which builds for debug, never runs it; the binary's mutants are caught by its debug tests over small vaults.

#### Sections 4.9, 6.3 and 8, erasure

`cargo mutants --in-diff` over E08-T05's change to the Rust sources, with `-j 2`, on 2026-12-16: 27 mutants in `runner.rs`, `scenario.rs` and `pneuma-state`'s `log.rs`, each against its own crate's tests: 21 caught, 6 unviable, none missed or timed out.

#### Section 9, the flush cost

`cargo mutants --in-diff` over E20-T01's change to `pneuma-synth`, with `-j 2`, on 2026-12-17: the mutants of `flush.rs` and of `pneuma-flush-cost` against `tests/flush.rs` (`-- --test flush`), 54 of them, 53 caught and 1 unviable; those of `runner.rs` against the whole crate, 23 of them, 10 caught and 13 unviable. None was missed or timed out.

#### Sections 4.10 and 6.4, restore

`cargo mutants --in-diff` over E08-T07's change, with `-j 2`, on 2026-12-16, in one run with the vault's ([vault.md](vault.md), "cargo-mutants"): 28 mutants in `runner.rs` and `scenario.rs`, 24 caught, 4 unviable, none missed or timed out.

#### Section 10, timings

`cargo mutants --in-diff` over E09-T03's change: the pull request's `mutants` run, which [the ticket](../../development/epics/epic-09-scale-and-gate-c/tickets/E09-T03-timings-and-gate-c.md) cites.

## How this was checked

- `cargo test --locked -p pneuma-synth`, in debug and release: the spine and `pastes-and-siblings` on both logs in temporary folders, and every vector case.
- `python3 -B tools/make_synth_vectors.py --check`, and `python3 -B -m unittest discover -s tools/ref/tests -t tools`.
- Section 6.3 and 8, on 2026-12-16: `cargo test --locked -p pneuma-synth --test erase_one --test erasures`, in debug and release; `cargo test --locked -p pneuma-state -p pneuma-verify`; `python3 -B tools/make_synth_vectors.py --check` with F11-F13 and `erase-one.json`.
- Sections 4.10 and 6.4, on 2026-12-16: `cargo test --locked -p pneuma-synth --test restore_after_erase --test vectors`, in debug and release; `python3 -B tools/make_synth_vectors.py --check` with F14-F17 and `restore-after-erase.json`.
- `cargo run -p pneuma-scan -- deps` allows rusqlite only as this crate's dev-dependency, at `=0.43` with `bundled`.
- Section 9, on 2026-12-17: `cargo test --locked -p pneuma-synth --test flush` and `cargo test --locked -p pneuma-vault --test custody`, in debug and release, on a Mac; `pneuma-flush-cost` run by hand in a release build (E20-T01's Result gives the times).
- Section 10, on 2026-12-17: `cargo test --locked -p pneuma-synth --test timing`, which runs every binary over small vaults; `pneuma-time-scale` by hand at 300 and 600 records and at 1,000, 2,000 and 4,000 on a Mac, to see each measure run; and the `scale` job on GitHub's Linux runner, CI run 49943964682, whose `timings.json` gate C reads ([decisions](../decisions.md), 2026-12-17, "Gate C").
- Section 7, on 2026-12-14: `cargo test --locked -p pneuma-synth --test generated`, in debug and release, the release build running the 2,000-record vault in two processes; `python3 -B tools/make_synth_vectors.py --check` with P1-P10; and `pneuma-synth-vault` run by hand at 2,000 records and more (E09-T02's Result gives the times).

## Readings

1. **Where the expectations come from.** Foundation 3.3 says a scenario holds "expected outcomes". Reading: the Python reference plays the scenario over its own modelled vault, fold, exact index and recall set, and writes each step's outcome into the step's `expect`; the crate compares, and never writes one. A plant's verifier outcome follows section 5's rules, since the reference has no verifier.
2. **Pseudo-words.** The foundation names the generator, not its algorithm. Reading: xorshift64* over the 32 syllables of section 2.2, two to four a word, seeded with a decimal string, so Python and Rust give the same words and none is all hex.
3. **The thin runner's steps.** Foundation 3.3's step list includes steps of later milestones. Reading: the runner takes `capture`, `idle`, `recall`, `clock`, `export`, `verify` and `expect`, `paste` since F8.1b, `checkpoint` and `erase` since E08-T05, and `backup`, `anchor` and `restore` since E08-T07, and refuses the others with `later-step`, so a scenario that needs them fails at once rather than skipping them.
4. **The text source.** [recall.md](recall.md) reading 13 leaves the implementation over capture's stored parts to the spine. Reading: `VaultTexts` here, since this crate depends on both; a blob that is not live gives no parts.
5. **Capture's seams.** The capturer holds the vault while it lives. Reading: a run of capture steps shares one capturer, and its entropy and clock are one seeded stream and one scripted list for the whole run, so the scenario's record ids do not depend on where its other steps fall. At F8.1b, so that a paste and the capture that matches it can have a recall between them, the runner keeps one capturer for the whole run, detached while other steps use the vault (capture contract, reading 36); the spine's outcomes do not change, since its captures are all consecutive. Opening the vault again, as a plant does, forgets it, as a restart would.
6. **The idle step.** F8 and F10 bring the idle pass. Reading: the thin pass writes exactly the events `due_events` lists at the head's period as one batch, with no budget and no checkpoint.
7. **Use facts.** Each answered recall's use fact is written, as design 4 asks. Two recalls by the same session at the same time with the same hits give the same fact. Reading: it is appended as any batch is, and CER returns the first receipt as a duplicate; the batch still takes the vault clock's next reading, as the reference models it.
8. **Clocks.** Reading: the vault and capture clocks are scripted lists in the setup, and `clock` moves only the caller's clock, which recall's period and the use facts' `at` read; so period 5199 is reached without a vault write at that time.
9. **An edit of a log with no file.** Foundation 6.1 check 11 edits `log.db`. Reading: on `MemLog` the same edit is made by `Watched` in every line and object read, and the vault opened again; leaf hashes are not edited, since no checkpoint covers the spine's lines.
10. **The fold and index across the edit.** A vault opened on an edited log leaves B out of its fact log, so an index rebuilt from it could not find B's word, and the check asks for `none-verified`. Reading: the runner keeps the fold and the index it held before the edit, as a running process would, and only the vault, through which every hit is checked, is opened again.
11. **The binary.** Cargo gives a test the path of its own package's binaries only. Reading: the spine builds `pneuma-verify-export` with `cargo build --locked --offline` in the test's profile and runs the file cargo names, copied export and all into folders of their own.
12. **No JSON number.** Check 4 asks that no profile data hold a JSON number. Reading: a rule-set record's inline value is the shipped set in the rule engine's own JSON, which holds small integers ([profile.md](profile.md), reading 24); every other value of every record is a string.
13. **"For B only" after a hand edit.** [verify.md](verify.md) reading 7 reports findings that follow from another rather than tracing them. Reading: `log-invalid` names B and no other record, and one names none (the projection, kept by verify reading 4); the records whose subject is B are `profile-invalid`, and C's grade event, which counted B as linked, is `grade-mismatch`. No finding names A. The scenario holds the whole report.
14. **The forged grade event.** Reading: B's event is forged in the first idle pass and the vault exported after it; a second pass would write B's grade again, which the verifier also reports, as `nothing-due`.
15. **"Grades and codes unchanged" by the screen.** Reading: compared with a run of the same scenario whose tool parts carry plain words where the tokens were.
16. **What a record is.** Foundation 5.11 counts "50,000 records in capture batches". Reading: the records capture's batches write; the vault's genesis, the shipped sets, the project setting and the query set's use facts are not counted. The plan ends at the first turn whose batch reaches the count, so a vault holds it with at most four records over.
17. **The shape's numbers.** Foundation 3.3 states the shape in words, from aggregate counts of archived ledgers that this repository does not hold. Reading: the draws of section 7.3, chosen so that the 50,000-record plan from seed 193 keeps every bound of section 7.5; the owner may change any of them, and the vectors with them.
18. **"About one prompt per reply."** Reading: one session in eight ends with a prompt that has no reply, and no other prompt lacks one: 101 prompts per 100 replies at 50,000 records.
19. **Lengths.** Reading: a length is in bytes, which are characters, since every text is pseudo-words; log-normal in integers (section 7.2), with a median of 300 and sigma about 1.82, capped at 150,000. Irwin-Hall's twelve uniforms reach six sigma at most, past the cap. An empty reply is a draw of its own, one in 32, never a log-normal draw, which is at least 1.
20. **Bursty periods.** Reading: each period's count of turn slots is drawn as it opens, one in 20 a burst of 7.5 to 10.5 times the calm base of 40, and its turns are spread evenly across it; sessions are delivered one after another, never interleaved, and a long one spans periods.
21. **The stated shape as bounds.** Reading: eleven ranges around the foundation's words (section 7.5), held by a vault of 50,000 records or more. A 2,000-record vault has no session of several hundred and no tail near 150,000, so the per-push check holds the vault to its plan's shape, statistic for statistic, and the 50,000-record plan is held to the bounds in every build.
22. **Tool turns with JSON payloads.** Reading: one reply in five uses one to three tools of the kinds `shell`, `file-read` and `file-edit`, which the evidence set lists and names no taint source, so thin capture takes them; each input is JSON with one member, and each output text, or JSON for a file edit.
23. **The 50,000-record run.** Foundation 4.5 runs it in the `scale` job, nightly and by hand, with the timing binaries of F6.3; question 23's default is the same, with each push running only the 2,000-record check. Reading: this step gives the binary, whose run with no option but `--root` builds that vault, and adds no job; E09-T03 adds the `scale` job and times it.
24. **Syncs in the per-push check.** Reading: the per-push check builds with `NoSync`, a durability seam that never syncs, and the binary syncs unless given `--syncs off`. A sync orders writes against a power loss and changes no byte a run writes or reads; on macOS each is `F_FULLFSYNC`, and with them one 2,000-record build took about three minutes.
25. **A release build only.** Reading: the two-process check is compiled only without debug assertions, so the `rust` job's release tests run it on each push and its debug tests do not: in a debug build `pneuma-state`'s fold, which derives every graded record again at each item it folds, made one 2,000-record build take 346 s, against 108 s in release, on a loaded Mac. The in-process vaults of 60 and 120 records run in both builds, and cargo-mutants, which builds for debug, runs those.
26. **The output.** Foundation 5.11 asks two processes to "answer a fixed query set". Reading: the output holds the query set's answers, both shapes, the counts written and the log's head, whose entry hash chains every line and object; no `expect` or `verify` step, each of which folds the log from scratch again and together more than doubled the check's time.
27. **What the reference covers.** Reading: the Python reference gives the plan, its events' digest and its shape, not a vault: its modelled vault serves the scenarios, and a vault of this size is checked against its own plan in Rust (section 7.5) and between two processes byte for byte.
28. **Times.** Reading: each batch is read at its turn's slot, pushed to the vault's clock and the capturer's just before the event that closes the turn, and each use fact one millisecond after the last batch; the first period is 4900, so a 50,000-record vault ends about two years later.
29. **The person for pastes.** A paste is written by the person (capture contract, reading 32), and the capturer takes the person's id as a setting. Reading: the setup's optional `person` sets it; a scenario with none refuses a paste step's event with `record`, as the capturer does.
30. **Pastes and siblings.** Foundation 6.2 lists the scenario's parts and not its steps. Reading: one session of three turns with the parts in the order section 6.2 gives, a recall before and after the match so that "kept out of recall" is an outcome, and an `expect` at the end; the pastes stay Collapsed, since a paste names no prompt or previous turn and counts no linked item, so the second recall returns the capture and not the pastes, and its reasons no longer name `unmatched-paste`.
31. **The erase step.** Foundation 3.3 names `erase` and `checkpoint` among the steps. Reading, at E08-T05: `erase` is `Vault::erase` with no kept key and no derived store, since the runner's index is rebuilt from the fact log and holds no erased record's terms once caught up; `checkpoint` signs with the setup's signer. The reference models both: a checkpoint takes two seqs at one vault reading, and the tombstone lists `checkpoints` when one covers the record's seq, `events` when another record names it, and the matching copies as the vault finds them (vault contract, reading 52), at the vault clock's next reading past the last batch.
32. **"A cited record" in `erase-one`.** The ticket asks for the erasure of a cited record. The thin capturer writes no verified-use check yet, so no scenario holds a quote-match check. Reading: in `erase-one` t1 is cited by recall's use fact and by t2's `previous`, events that name it, so its tombstone lists `events`; the erasure of a record a quote-match check cites is gate B's (section 8), over the state contract's sessions, which hold such checks, and the verifier's own test of question 4 ([verify.md](verify.md), reading 19).
33. **Scripted sessions through a vault.** The state contract's sessions are fold-level logs: their blob records carry made-up content hashes, and their grade events were written by the reference. Reading: gate B writes each through a real vault, so the verifier can re-check its bytes. Each blob record gets a blob of its own, of synthetic text, and so a new id, which replaces the old in every later record, a pair's halves put back in byte order; a stamp's `read` becomes the vault's head before the batch when the session read its own head there, and otherwise the vault seq of the record the session read; `period` and a derived `at` follow from that seq's time; a kind that replaces its `prev` takes its subject's heads in the vault. The fold's own events, grade events and link events whose stamp names a rule set, are not copied: the fold lists them as due after each batch and they are written then, as the app's writer would. A session's second erasure of a record is left out, since the vault refuses it as `already-erased` (H53).
34. **Erasures in a scenario.** The capturer reads the scenario's own capture clock and an erasure the vault's, so an erasure between two captures could take a vault reading past the next capture's, which the capturer would then wait past until its clock ran out. Reading: a scenario's seeded erasures fall after its last capture or paste, with three hours of vault readings added, a minute apart, past the scenario's last; the interleaving of erasures between capture batches is the scripted sessions'.
35. **Backup and restore steps.** The ticket's scenario backs up, erases, writes a fresh anchor file, restores the backup and opens it with the file, then opens the same backup with none. Reading, at E08-T07: a backup is the vault folder copied with the vault closed, outside it, and the vault opened again; a restore copies the last backup to a folder of its own, beside the first vault rather than over it, so nothing is removed, and puts the key back from the recovery secret, which the step carries since the vault never holds it; the setup's recovery key is that secret's public key. The reference models the restored vault as the backup's, its clock read on from the run's; a re-applied erasure as one batch of the tombstone and its event at the clock's next reading, one generation on; and the verdict an anchor file gives as holding when the restored log covers the file's entries as they were and holds its checkpoint. The scenario's restores are `behind` and `unchecked`, which need no tree; `checked` and `older` are the vault's own tests' ([vault.md](vault.md), section 17.6). Gate B's seeded erasures do not play it, since it erases t1 itself and its later steps name t1.
36. **Where the flush is timed** (E20-T01). The ticket asks for the write timing "as the `scale` job runs it" (E09-T03), whose timing binaries do not exist yet. Reading: the generated vault of section 7 written through the runner's capturer, as `build` writes it, with no fold, index or recall between batches, so a batch's time is the capturer's write alone. The default is the per-push vault, 2,000 records from seed 193, since the cost asked for is per batch, and a 50,000-record vault would sync each of its batches too.
37. **Which call `sync_durable` makes** (E20-T01). Foundation 3.3 expects `File::sync_all` to issue `F_FULLFSYNC` on Apple targets and leaves how to confirm it open, and tracing a system call on a Mac needs its system protection turned off. Reading: a test reads the call from the error the system gives for `/dev/null` and a pipe, which on a Mac differs between `fcntl(F_FULLFSYNC)` and `fsync` (vault.md, section 5.3), so each push confirms the call on the `macos` job; that the `fcntl` command is `F_FULLFSYNC`, and not another flush, is read from the disassembly of the release binary's `File::sync_all` at the pinned Rust, which E20-T01's Result records.

38. **The timings' vault.** Foundation 5.11 times the measures over the generated 50,000-record vault. Capture folds after each batch, and `pneuma-state`'s fold derives every graded record again at each item (state contract, reading 52), so a build's time grows at least as the square of the records: E09-T02 measured 108 s for 2,000 records and 385 s for 4,000 on a loaded Mac, in release without syncs, and 50,000 at that rate would not fit in a job's six hours. Reading, at E09-T03: the driver runs every measure at 2,000, 4,000, 8,000, 16,000 and 50,000 records in turn, inside a deadline that leaves the job time to upload what it has. Each smaller plan is a prefix of the 50,000-record plan, so each size's vault is the start of foundation 5.11's, and its times are lower bounds on that vault's wherever the cost grows with the log. `write` and `recount` given what is left stop themselves and say how far they got; gate C reads a measure not reached at 50,000 from the sizes below it.
39. **A process for each measure.** Reading: each measure runs in a process of its own, so that no measure's memory, caches or open files are another's, `memory` reads a process that holds only the open vault, and a measure the deadline reaches can be stopped. The measures that write to the vault, `checkpoint`, `capture-wait`, `recount` and `erase`, run after those that only read it, and `recount` after `capture-wait`, since it writes every event due.
40. **What a sample is.** Foundation 5.11 asks for the median and p95 of each measure. Reading: a measure taken once per run, such as `verify` or `recount`, has one sample per run, and its median and p95 are that one time; the limits of a whole run, recount's "in all", verify's and the index rebuild's, are read against it. Recall, similarity and the capture wait take 200 samples, `index`, `checkpoint` and `erase` 5, as long runs allow.
41. **Similarity in whole counts.** Foundation 5.11 searches "seeded 384-float vectors". `pneuma-similar` compares whole counts exactly, and its float form waits for the real model's runtime (Epics 21 and 28). Reading: entries of 384 whole counts below 2^14, through the crate's own brute-force search; the time is that search's, and its lists are compared across two processes by their sha256.
42. **The idle batch.** Foundation 5.11 times capture "during an idle batch of 200 events". The idle pass's own writer arrives with F10. Reading: before each extra capture, the vault's one writer writes up to 200 due events. The full-batch series supplies the Gate C measurement. The other samples document how often the workload produced less contention, including captures for which no idle write was due. The 64-event experiment tests yielding to capture after a smaller write with the same durability barriers.
43. **Index snapshot.** Question 11's default seals the index to a snapshot, and foundation 5.11 limits its load to 2 s. E09-T09 measures checked opens of the thin exact index on a prepared copy and retains the separate rebuild timing.
44. **Erase.** Foundation 5.11 limits "erase one, including both index rebuilds" to 5 s. Reading: one run erases one turn record, a reply or its display copy, through `Vault::erase`, then rebuilds the exact index from the log and the similarity index over the records it holds, all timed as one, and the limit is read against the p95 of five such runs, each of another record.

## Done when

- `cargo test --locked -p pneuma-synth`, in debug and release, and `python3 -B tools/make_synth_vectors.py --check` pass; the release build runs the 2,000-record vault in two processes.
- The 50,000-record plan from seed 193 keeps every bound of section 7.5, and a vault built from a plan has the plan's shape.
- `cargo run -p pneuma-scan -- deps` passes with rusqlite as this crate's dev-dependency.
- `cargo mutants -p pneuma-synth` finds no missed or timed-out mutant that is not explained.
- Every reading has a default.
