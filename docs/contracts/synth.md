# Synth: contract

This contract fixes foundation section 3.3's `pneuma-synth` and step F4.7: the scenario format `pneuma-scenario/0`, its seeded pseudo-word generator, the runner that plays a scenario through the crates under test on `MemLog` and `SqliteLog`, the spine of foundation section 6.1, one scripted session of three turns and its twelve checks, and foundation 6.2's `pastes-and-siblings` scenario (F8.1b). The crate is tests only: nothing depends on it, not even as a dev-dependency (foundation 3.2). It changes nothing in the design; where the two disagree, the design wins and this contract is wrong.

**Sources.** Foundation sections 1.2 (integers), 2.5 (mutants), 3.2 (dependencies; rusqlite), 3.3 (`pneuma-synth`, "Scenario format"), 5.1 (the crate's row), 6.1 (the spine) and 8.2 (MVP (c) and (d)); step F4.7 in [foundation-steps.json](../foundation-steps.json); [capture.md](capture.md) sections 2 and 4 (the stored parts, the capturer); [recall.md](recall.md) reading 13 (the text source); [verify.md](verify.md) sections 7 and 8 and readings 4 and 7; [vault.md](vault.md) sections 8 and 10 to 12; [profile.md](profile.md) reading 24; `docs/decisions.md`, 2026-12-14, "Readings of the spine"; CER at commit `015d60cd31265d56bf155ece4e653e0afcad8ed5`: `evidence_store::{MemLog, SqliteLog, ScriptClock, verify_log, verify_store}` and its six guard triggers on `entries`, `objects` and `attestations`.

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
| `crates/pneuma-synth/tests/spine.rs` | The twelve checks, one test each on `MemLog` and on `SqliteLog` (section 6). |
| `crates/pneuma-synth/tests/pastes.rs` | `pastes-and-siblings` on `MemLog` and on `SqliteLog`, and the records its outcomes name (section 6.2). |
| `crates/pneuma-synth/tests/vectors.rs` | Every vector case, and the refusals the vector envelope cannot carry. |
| `crates/pneuma-synth/tests/runner.rs` | The runner's parts the spine's outcomes do not reach: the caller's clock, events, reports as outcomes, the watched log, the text source, traces and refusals. |
| `crates/pneuma-synth/tests/common/mod.rs` | The plants, the binary in a fresh process and the canary search. |
| `tools/ref/synth.py` | The Python reference: the format, the generator and a run over the modelled vault of `tools/ref/capture.py`. |
| `tools/make_synth_vectors.py` | The generator of `spikes/vectors/synth/` and of the scenario files; `--check` fails if any differs from a fresh run. |
| `tools/ref/tests/test_synth.py` | The reference's own tests: the same edge cases as `tests/vectors.rs`, and the scenario file as a fresh run. |

Every words spec's seed, and every count, seq, period and code, in a scenario and in a vector file is a decimal string. The setup's `vault_seed`, `capture_seed` and `signer_seed` are bytes, so they are hex (section 3).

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

An event is `{"event": "prompt" | "stop" | "display", "session", "turn", "text"}` with optional `client`, `event_id`, `labels` and `origin`; `{"event": "tool", "session", "turn", "kind", "input", "output"}`, each part `{"form": "text" | "json", "text"}`; or `{"event": "end", "session"}`. A step the foundation names that the runner does not take, `card`, `get`, `brief`, `reply`, `act`, `place`, `retract`, `supersede`, `contradict`, `taint`, `erase` or `checkpoint`, is `later-step` (reading 3); any other name is `bad-step`. The codes, in order: `bad-format`, `bad-member`, `bad-text`, `bad-decimal`, `bad-step`, `later-step`, `bad-plant`. The first problem in document order is the refusal: the top members, the setup, each step, each plant.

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

An `export` step writes `root/export-<n>` with `Vault::export` and the codes `codes_as_of` gives at the head: `{"size", "codes": [{"codes", "record"}]}`. A `verify` step runs `verify_vault` at the head or `verify_export` over the last export: `{"passed", "as_of", "findings": [{"finding", "record"?}], "grades": [{"record", "grade"}]}`, the grades by record id. A finding's seq and factor are left out of the outcome: the reference has no verifier, and `tests/spine.rs` checks them where a check names them.

### 4.7 Expect

`{"head", "records": [...]}`, for each record the fold grades, in its order: `record`, `grade`, `score`, `product`, `levels`, `counts` (`intact`, `linked`, `constraint`, `adaptation`), `place`, `also`, `codes` (the walk rule's, by name) and `screen` (the record's screen counts as written).

### 4.8 The watched log and the trace

`Watched<L>` forwards every read and write to `L`, counts `commit` calls, and makes each edit a test gives it, a text and its replacement of the same length, in every line and object it reads; leaf hashes are read unedited, since the spine writes no checkpoint (reading 9). Each step's `Trace` holds the head before and after, the commits, the blob files before and after, and for a recall, whether the index's bytes were unchanged.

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

- **Files and envelope.** `spikes/vectors/synth/words.json`, `texts.json` and `forms.json`, in the common envelope; the scenario file is canonical JSON, written by the same generator.
- **Error codes.** `ScenarioError::CODES`: `bad-format`, `bad-member`, `bad-text`, `bad-decimal`, `bad-step`, `later-step`, `bad-plant`, as `ERRORS` in the reference.
- **Decimal members.** `seed`, `count`, `advance`, `after`, `limit`, `size`, `head`, `score` and `unknown`, and every count of a step's outcome.
- **Byte for byte.** A text's bytes as hex; a scenario's outcomes as JSON values, compared whole.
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

## How this was checked

- `cargo test --locked -p pneuma-synth`, in debug and release: the spine and `pastes-and-siblings` on both logs in temporary folders, and every vector case.
- `python3 -B tools/make_synth_vectors.py --check`, and `python3 -B -m unittest discover -s tools/ref/tests -t tools`.
- `cargo run -p pneuma-scan -- deps` allows rusqlite only as this crate's dev-dependency, at `=0.43` with `bundled`.

## Readings

1. **Where the expectations come from.** Foundation 3.3 says a scenario holds "expected outcomes". Reading: the Python reference plays the scenario over its own modelled vault, fold, exact index and recall set, and writes each step's outcome into the step's `expect`; the crate compares, and never writes one. A plant's verifier outcome follows section 5's rules, since the reference has no verifier.
2. **Pseudo-words.** The foundation names the generator, not its algorithm. Reading: xorshift64* over the 32 syllables of section 2.2, two to four a word, seeded with a decimal string, so Python and Rust give the same words and none is all hex.
3. **The thin runner's steps.** Foundation 3.3's step list includes steps of later milestones. Reading: the runner takes `capture`, `idle`, `recall`, `clock`, `export`, `verify` and `expect`, and `paste` since F8.1b, and refuses the others with `later-step`, so a scenario that needs them fails at once rather than skipping them.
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
16. **The person for pastes.** A paste is written by the person (capture contract, reading 32), and the capturer takes the person's id as a setting. Reading: the setup's optional `person` sets it; a scenario with none refuses a paste step's event with `record`, as the capturer does.
17. **Pastes and siblings.** Foundation 6.2 lists the scenario's parts and not its steps. Reading: one session of three turns with the parts in the order section 6.2 gives, a recall before and after the match so that "kept out of recall" is an outcome, and an `expect` at the end; the pastes stay Collapsed, since a paste names no prompt or previous turn and counts no linked item, so the second recall returns the capture and not the pastes, and its reasons no longer name `unmatched-paste`.

## Done when

- `cargo test --locked -p pneuma-synth`, in debug and release, and `python3 -B tools/make_synth_vectors.py --check` pass.
- `cargo run -p pneuma-scan -- deps` passes with rusqlite as this crate's dev-dependency.
- `cargo mutants -p pneuma-synth` finds no missed or timed-out mutant that is not explained.
- Every reading has a default.
