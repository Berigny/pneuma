# Verify: contract

This contract fixes the thin verifier of design 5 and 10 and foundation section 3.3's `pneuma-verify`, step F4.6: the crate `pneuma-verify`, its two checks, `verify_vault` over a vault as of a seq and `verify_export` over an export, the report they give, and the small binary `pneuma-verify-export`, which checks an export in a process of its own with no keys. The thin verifier checks CER's report, the profile and its log rules, every blob, every grade event and every code. The full verifier of step F10.3 adds decay, demotion and rule replay as findings, unknown rule sets, negative ages and the anchor file, and appends its own sections after section 10. It changes nothing in the design; where the two disagree, the design wins and this contract is wrong.

**Sources.** Design sections 5 ("Verify") and 10; foundation sections 1.2 (integers), 2.5 (mutants), 3.2 (dependencies), 3.3 (`pneuma-verify`: the findings, erased records, the unsigned tail, `pneuma-verify-export`), 5.1 (the crate's row), 5.10 ("Verify"), 6.1 (the spine's checks 9 and 10), 8.2 (MVP (c)) and 12 (question 24); step F4.6 in [foundation-steps.json](../foundation-steps.json); [profile.md](profile.md) section 5.1 (the log rules); [state.md](state.md) section 12 (`verify_written`) and reading 54; [vault.md](vault.md) sections 10 to 12; `docs/decisions.md`, 2026-12-14, "Readings of the thin verifier"; CER at commit `015d60cd31265d56bf155ece4e653e0afcad8ed5`: `evidence_store::verify_log` (CER `crates/evidence-store/src/verify.rs:48`), `read_export_dir` and `evidence_log::verify_export` (`:144`), `evidence_log::parse_line`, `Checkpoint::from_object` and `Manifest::parse`. Since Epic 43 the evidence store is the app's own, copied from CER at commit `015d60cd` (design 1; `NOTICE`): CER's `evidence-core`, `evidence-coordinate`, `evidence-log` and `evidence-store`, and their `evidence_*` paths, are this repository's `pneuma-evidence`, `pneuma-coordinate`, `pneuma-log` and `pneuma-store`, and CER is named only as where they came from.

**Files.**

| Path | What it holds |
|---|---|
| `crates/pneuma-verify/src/finding.rs` | `Finding` and `Finding::ALL`, `Found`, `Report` and `VerifyError` (sections 1 and 2). |
| `crates/pneuma-verify/src/read.rs` | The lines of a log or an export read into a fact log (section 3). |
| `crates/pneuma-verify/src/logrules.rs` | The profile's log rules over the fact log (section 4.2). |
| `crates/pneuma-verify/src/recompute.rs` | The fold, the replay of written events, and each placed record's codes (sections 5 and 6); `codes_as_of` and `code_name`. |
| `crates/pneuma-verify/src/check.rs` | `verify_vault`, `verify_export` and their removal seams (sections 7 to 9), and `verify_vault_anchored` (section 1.3). |
| `crates/pneuma-verify/src/report.rs` | A report as canonical JSON (section 2.2). |
| `crates/pneuma-verify/src/bin/pneuma-verify-export.rs` | The binary (section 10). |
| `crates/pneuma-verify/tests/common/mod.rs` | A synthetic vault of one session of three turns, A, B and C, with the grade events the fold lists after each capture, B's last one forged on request. |
| `crates/pneuma-verify/tests/vault.rs` | Section 11.1's tests. |
| `crates/pneuma-verify/tests/erasure.rs` | Section 11.4's test. |
| `crates/pneuma-verify/tests/withdrawal.rs` | Section 11.5's test. |
| `crates/pneuma-verify/tests/export.rs` | Section 11.2's tests, most through the binary in a fresh process. |
| `crates/pneuma-verify/tests/contract.rs` | This contract's tables against the crate (section 11.3). |

No vector file: the thin verifier's cases are planted edits of a vault the tests write, and the checks it runs are those of crates that have vectors of their own (reading 15). Every seq, count and code in a report is a JSON string.

## 1. Findings

### 1.1 The eight

`Finding::ALL`, in this order, is foundation 3.3's first eight findings. Each `Found` names the finding, the seq of the line or record when there is one, the record's id or an event's subject when there is one, and the factor: what was found, as a code or a name, never record text.

| Finding | Given when | Factor |
|---|---|---|
| `log-invalid` | CER's verifier reports a finding at a seq at or below the one checked, or at no seq (section 4.1) | CER's finding code, such as `S_SEGMENT_HASH` |
| `profile-invalid` | A pneuma object fails the profile check, a record breaks a log rule, the fold refuses an item, or an export's `pneuma.json` is not the vault's (sections 4 and 5, 9.2) | The profile rule, the field the log rule names, the fold's refusal code, or `pneuma.json` and the member |
| `hash-mismatch` | A blob opens as its record's, but its plaintext does not hash to the record's `content.hash` | `blob` |
| `decrypt-failed` | A blob file's blob id has no data key in the key file, so it cannot be opened | `blob` |
| `blob-missing` | A blob record with no tombstone has no folder, or no blob file in it | `blob` |
| `blob-altered` | A blob file does not open as its record's under its data key, or the folder holds more than one | `blob` |
| `code-mismatch` | A placed record's codes do not derive by the walk rule, or an export's codes for a record differ from those the walk rule gives (sections 6, 9.2) | `place`, `also`, `walk`, or the first code name that differs |
| `grade-mismatch` | A grade event differs from the one the fold gives as of the seq its stamp names (section 5.2) | The first field that differs, as `pneuma-state` names it: `inline.counts.linked` |

### 1.2 What is not a finding

- A record a tombstone names is listed in `Report::erased`, whatever its blob, never as a finding (foundation 3.3); one a verified use cites is listed the same, its grade replayed as written, and the events that name it hold its id only (question 4's verifier part, reading 19).
- The unsigned tail is a count, `Report::unsigned_tail`, never a finding (question 24's default; section 2.1).
- A written event whose replay differs under one of `pneuma-state`'s other codes, `decay-mismatch`, `demotion-mismatch`, `rule-replay-mismatch` or `rule-set-unshipped`, is listed in `Report::deferred` with its seq, subject and field. These are the full verifier's findings; the thin verifier lists them so that no difference passes unseen, and a report that lists any has not passed (reading 9).

### 1.3 The anchor file

Step F5.3 adds `anchor-mismatch`, foundation 3.3's ninth finding, for the anchor file the person keeps ([vault.md](vault.md), section 14). `verify_vault_anchored(vault, as_of, anchor)` runs `verify_vault` and checks the anchor against the vault's log with `pneuma_vault::check_anchor_file`; `verify_vault_anchored_without` is its removal seam. A mismatch is one `Found`:

| Finding | Given when | Factor |
|---|---|---|
| `anchor-mismatch` | The anchor names another log; its signature line does not sign its checkpoint under the log's store key and signer, or, in a `pneuma-anchor/1` or `/2` file, a tombstone it lists does not hold, or in a `/2` file an act it lists ([vault.md](vault.md), section 14.2, readings 73 and 81); the log's newest checkpoint is older than the anchor or there is none; or the log's entries do not give the anchor's root at equal size, or a consistency proof from it after growth | `log-id`, `signature`, `size` or `root`, in the order the check runs; the seq is the anchor's size |

A log grown past the anchor is no finding when the proof holds. `anchor-mismatch` follows the eight in `Finding`'s order, and so in a report's, but is not in `Finding::ALL`: the full verifier (F10.3) adds it there with the rest, and checks the anchor over an export (reading 18).

### 1.4 Errors

`VerifyError` is for a source that cannot be read at all, never for damage to what was read: `store` with CER's code (`S_NOT_A_STORE`, `S_IO`) and never CER's detail, which may name a path; `vault` with the vault's code, for a blob folder or key file that cannot be read; `shipped` when the shipped rule sets or the dictionaries do not load; and `refused` with `pneuma-state`'s code when the fold refuses a call that names no item it could leave out.

## 2. The report

### 2.1 What it holds

`Report` holds `as_of`, the seq checked up to; `findings`, sorted by finding in `ALL`'s order, then seq, record and factor, with duplicates removed; `erased`; `unsigned_tail`, the entries after the newest checkpoint up to `as_of`, which is `as_of` less the newest checkpoint's size, or `as_of` with none; `records`, the pneuma objects checked against the profile; `events`, the written events the fold replayed (every grade event, and every link event whose stamp names a rule set); `codes`, the codes the walk rule gave; `grades`, each graded record's grade as recomputed as of `as_of`; and `deferred`. `Report::passed()` is true when `findings` and `deferred` are both empty. A checkpoint's own two lines, its object and its attestation, come after the size it covers, so they are in the tail until the next checkpoint (reading 5).

### 2.2 As JSON

`Report::to_json()` is canonical JSON: `{"as_of", "codes", "deferred", "erased", "events", "findings", "grades", "passed", "records", "unsigned_tail", "v"}`, where `v` is `pneuma-verify-report/0`, `passed` a JSON boolean, every seq and count a decimal string, each finding `{"finding", "seq", "record", "factor"}` with `seq` and `record` left out when it names none, each grade `{"record", "grade"}` and each deferred difference `{"finding", "seq", "record", "factor"}`. It holds ids, seqs, codes, grade names and field names only.

## 3. Reading the lines

The verifier reads a log's lines itself, in seq order up to the seq checked, with CER's `parse_line`: a vault's through `LogRead::lines` in chunks of 1024, an export's from its segment files split at each line feed. For each line it keeps the entry's `received_at` by seq. Then:

1. A line that does not parse, an attestation, an object CER's object check refuses, and an object whose id is not its entry's ref give nothing more: CER's verifier reports each (reading 6).
2. An object whose subject's system is CER's own (`evidence-store`: the genesis and checkpoints) is not a pneuma record. A checkpoint's size is kept for the unsigned tail.
3. Every other object is a pneuma record and is counted. One the profile check refuses is `profile-invalid` naming the first rule it breaks; one it takes goes into a fact log with its seq, `received_at` and id.

A tombstone (`erasure`) adds its subject to `erased` on the way. A vault's blob record whose blob is erased now, by a tombstone past `as_of`, is added too (reading 3).

## 4. CER's check and the profile

### 4.1 CER's report

`verify_vault` runs `evidence_store::verify_log` over the vault's log; `verify_export` runs `evidence_log::verify_export` over the manifest and segments `read_export_dir` reads. Each takes every finding (`max_findings` unbounded). Each finding at a seq at or below the one checked, and each that names no seq, is `log-invalid` naming CER's code and the line's ref, or the file it names (reading 4).

### 4.2 The log rules

[profile.md](profile.md) section 5.1's log rules, which "`pneuma-verify` checks", over the fact log: each `prev` must name an earlier record of the same kind and subject, with an `at` that parses (`prev`); and for each kind whose `at` is derived, `data.read` must be a decimal seq below the record's own that the log holds (`data.read`), `data.period` the period of that seq's `received_at` (`data.period`), and `at` the deterministic time of that `received_at` and the `prev` records' times (`at`); and an `erasure-reapplied` event's subject must be a tombstone of its own write batch, logged before it with its `received_at` (`subject`, reading 21). Each break is `profile-invalid` naming the field.

## 5. The replay

### 5.1 The fold

The fact log is folded as of the seq checked with `pneuma_state::fold_and_verify_written`. It replays every written event against the shipped rule sets and uses the same layered fold for the report when it applied the exact logged records. For each read seq, it indexes due events by kind and full subject, keeping their order within each group and counting the earlier written events in that group. It discards the groups after the last event that reads at that seq. A vault's fact log skips the seqs of CER's own lines, which the fold takes since [state.md](state.md)'s reading 54.

### 5.2 An item the fold refuses

When replay substitutes an item or refuses, the verifier runs the original fold separately. Its first refusal takes precedence and its state supplies the report if both folds succeed. When the fold or the replay refuses an item, the verifier reports it as `profile-invalid` naming the refusal's code (`unknown-record`, `refused-batch`), leaves it out of the fact log, and folds again, until the fold takes every item left, at most once more than the log holds items; so one bad item does not hide the findings after it (reading 8). A refusal that names no item the log holds is `VerifyError::Refused`.

### 5.3 Grade events

Each `grade-mismatch` of `verify_written` is a finding naming the event's seq, its subject and the first field that differs. Its other codes go to `deferred` (section 1.2).

## 6. Codes

A record the fold has placed has codes; one with no place has none. The walk rule reads its place and "also" entries as `pneuma_lattice::Place`, its verified citations as the count of its `citation` items, and whether it has a constraint item and an adaptation item (reading 11), and gives a code per dictionary on its path for its place and each "also" entry (`pneuma_codes::Record::codes`). A code's name is the codes crate's name, `place` or `also-<address>`, for the lattice dictionary's code, and that name, a colon and the dictionary's profile for a kinds dictionary's (reading 12). `codes_as_of(facts, seq)` gives these by record, as a vault's export carries them. A record whose place or "also" does not parse, or whose walk fails, is `code-mismatch` naming `place`, `also` or `walk`; with places the fold derives, none does (reading 13).

## 7. A vault

`verify_vault(vault, as_of)` checks the vault as of `as_of`, or its head when `as_of` is past it: CER's report (4.1), the lines (3) and log rules (4.2), the replay (5), the codes (6), and every blob record's blob up to `as_of`, through `Vault::blob_detail` ([vault.md](vault.md), section 10.2):

| `BlobDetail` | Finding |
|---|---|
| `Live`, `Erased` | none; an erased record is listed |
| `NoFile` | `blob-missing` |
| `NoKey` | `decrypt-failed` |
| `Unopened`, `Several` | `blob-altered` |
| `OtherContent` | `hash-mismatch` |

A blob is checked as it is now, not as of `as_of` (reading 3).

## 8. An export

### 8.1 The check

`verify_export(dir)` checks an export with no keys: CER's report (4.1), the lines (3) and log rules (4.2), the replay (5) and the codes (6), as of the manifest's size, or the last seq read when CER refuses the manifest. An export holds no blob, so none is checked; a folder that holds no export CER can read is `VerifyError::Store`.

### 8.2 `pneuma.json`

The vault writes `pneuma.json` beside CER's files ([vault.md](vault.md), section 12.1). The verifier reads it only as a regular file of the size it reports, and:

1. When it is missing, cannot be read, is not canonical JSON, or its members are not `codes`, `profile`, `rules` and `size`: `profile-invalid` naming `pneuma.json`.
2. When `profile` is not `pneuma/0`: `profile-invalid` naming `pneuma.json.profile`; when `size` is not the export's size: `pneuma.json.size`; when `rules` is not, in log order, each rule-set record up to the size as `{hash, record, seq, set}`: `pneuma.json.rules`; when `codes` is not a list of `{codes: {name: code}, record}` with string codes: `pneuma.json.codes`. The first of these that fails is the only one reported.
3. Otherwise each record whose codes differ from those the walk rule gives, or that one side has and the other lacks, is `code-mismatch` naming the record and the first code name, in byte order, whose code differs or is on one side only.

## 9. The removal seam

`verify_vault_without(vault, as_of, finding)` and `verify_export_without(dir, finding)` run the same check and report none of `finding`; `deferred` is reported as before. Foundation 5.1's seam is `verify_without`; the thin verifier has two checks, so it has two (reading 14).

## 10. `pneuma-verify-export`

`pneuma-verify-export <export folder>` runs `verify_export` and writes the report as one line of canonical JSON to standard output. It exits 0 when the report passed, 1 when it did not, and 2, with the reason on standard error and nothing on standard output, when it is not given exactly one folder or `verify_export` gives an error. It reads no environment variable, no key and no vault; the binary is not the MCP server, whose channel standard output will carry, so it is the one place in the crate that writes to standard output.

## 11. Tests

### 11.1 A vault

`tests/vault.rs`. The session (`tests/common/mod.rs`) writes, through the vault, the project setting, then for each of turns A, B and C one capture batch, prompt, the previous turn's next prompt, the turn, its display witness and its stored default `b1`, B's with `b6` in "also", each followed by the events the fold lists as due in a batch of their own. Every prompt and reply is synthetic text.

| Test | What it checks |
|---|---|
| `a_clean_vault_has_no_finding_and_recomputes_a_b_and_c` | On `MemLog` and `SqliteLog`: no finding, nothing deferred or erased; the unsigned tail is the head with no checkpoint; 25 records, 4 events; A, B and C Thin, Established and Thin; codes `place` 18340530 for each, and `also-b6` 9927891870 for B; as of B's capture, no finding and one event; past the head, as of the head. |
| `each_planted_blob_edit_gives_exactly_its_finding` | On both logs: one byte of B's blob changed, `blob-altered` for B and nothing else (spine check 9); a second blob file, `blob-altered`; the blob under a blob id with no data key, `decrypt-failed`; another plaintext sealed under B's blob id and data key, `hash-mismatch`; no blob file and no folder, `blob-missing`; each left out by the seam goes unfound and nothing else changes. |
| `an_erased_record_is_listed_as_erased_never_as_a_finding` | A tombstone of A and its blob gone: no finding, A listed. |
| `a_blob_erased_after_as_of_is_listed_as_erased` | A tombstone of A after `as_of` and its blob gone: no finding, A listed (reading 3). |
| `an_export_is_read_only_up_to_its_manifest_s_size` | An export's segments replaced by a later export's: the lines past the manifest's size are not read, counted or named by a finding. |
| `a_record_that_breaks_a_log_rule_is_profile_invalid` | A witness of C as written breaks none; stamped with the period after its read seq's, `data.period`; read at its own seq or at seq 0, `data.read`; an `at` a second late, `at`; each `profile-invalid`, and left out, the vault passes. |
| `a_prev_of_another_kind_or_subject_breaks_a_log_rule` | B's grade event appended again by hand to a closed `SqliteLog` (the vault refuses a lane's stale heads), its `prev` B's place claim, then A's grade event: `profile-invalid` naming `prev`. |
| `a_code_reads_the_record_s_constraint_and_adaptation_items` | Over the session's fact log with no witness, A's code is the walk rule's with no constraint item; with no setting, C's is the walk rule's with no adaptation item; each differs from 18340530. |
| `an_object_that_breaks_the_profile_is_profile_invalid` | A setting whose profile data holds a JSON number, appended to a closed `SqliteLog`: CER takes it, and it is `profile-invalid` naming `unknown-field`. |
| `an_item_the_fold_refuses_is_profile_invalid_and_the_fold_goes_on` | Two next prompts naming prompts the log does not hold: each `profile-invalid` naming `unknown-record`, and A, B and C still graded. |
| `a_forged_grade_event_is_a_grade_mismatch_naming_the_linked_factor` | B's grade event after C's capture calling B Durable with one more linked turn: `grade-mismatch` at its seq for B naming `inline.counts.linked`, and nothing else; left out, the vault passes. |
| `an_anchor_file_that_does_not_match_the_log_is_a_mismatch_finding` | On both logs, an anchor of a checkpoint written by `Vault::checkpoint`: no finding at equal size or after growth, and the report is `verify_vault`'s; another log id, a flipped signature, and a root that is not the signed checkpoint's: `anchor-mismatch` at the anchor's size naming `log-id`, `signature` and `signature`; a vault of the same calls with no checkpoint, `size`; the same genesis with other records, `root`; each left out by the seam passes, and another left out keeps it. |
| `the_mismatch_finding_follows_the_eight_and_is_not_yet_in_finding_all` | Its code, its order after the eight, and that `Finding::ALL` does not hold it (section 1.3). |
| `the_unsigned_tail_is_counted_never_a_finding` | A checkpoint written to a closed `SqliteLog`: tail 2, the checkpoint's own lines, the same as the vault's open-time check; as of the seq before it, the whole log; after a batch of two, 4; never a finding. |
| `an_edited_row_of_log_db_is_log_invalid` | The setting's line edited in `log.db`: `log-invalid` naming `S_LINE_INVALID`; left out, no `log-invalid`. |

### 11.2 An export

`tests/export.rs`. `pneuma-verify-export` runs in a fresh process with no variable from the test's, HOME an empty folder and the working folder the same, which the test checks is still empty after.

| Test | What it checks |
|---|---|
| `a_clean_export_passes_in_a_fresh_process_and_recomputes_a_b_and_c` | Exit 0, no finding; every count a decimal string; A, B and C Thin, Established and Thin; the binary's output is the library's report and a line feed (spine check 10, first part). |
| `no_prompt_or_reply_text_is_in_an_export` | No file of the export holds any prompt's or reply's text, its first 12 bytes or its hex; the same search finds the text when it is planted (spine check 10, canary). |
| `a_forged_grade_event_fails_the_export_with_grade_mismatch` | B's forged grade event, exported: exit 1 and exactly `grade-mismatch` at its seq for B naming `inline.counts.linked`; left out, the export passes (spine check 10, forged event). |
| `a_hand_edited_line_fails_cer_s_check` | The setting's `capture` changed in a segment file: exit 1; CER's `S_SEGMENT_HASH` for the file and `S_OBJECT_INVALID` at seq 9; every other finding a replay or code that differs downstream (spine check 10, edited line; reading 7). |
| `each_edit_of_pneuma_json_is_its_finding` | A's code changed, B's `also-b6` dropped, a code the walk does not give, a record that has none: `code-mismatch` naming the record and code name; not canonical, the wrong profile, size or rule sets, a code that is a number, a renamed member, the file removed: `profile-invalid` naming the member. |
| `an_export_after_a_checkpoint_verifies_offline_and_its_retry_changes_nothing` | A checkpoint through `Vault::checkpoint` and a fourth turn, exported: exit 0 in a fresh process, the tail the entries past the checkpoint's size, five codes; the same export again writes nothing, and the binary's report is the same (MVP (c), step F5.3). |
| `the_binary_refuses_no_export_or_the_wrong_arguments` | No folder, two, a folder with no export, and a folder name that is not UTF-8: exit 2, nothing on standard output; `verify_export` gives an error. |
| `the_binary_gives_the_reason_when_standard_output_fails` | A clean export with standard output closed: exit 2, the reason on standard error. |

### 11.3 The contract

`tests/contract.rs`: section 1.1's table and the conformance line list `Finding::ALL` in order, by code; section 7's table names findings of `Finding::ALL`; each finding's `Display` is its code, and a `Found` reads as its code, seq, record and factor.

### 11.4 An erasure by the vault

`tests/erasure.rs`, over the session of section 11.1, with A erased through `Vault::erase` as the person asks (step F5.2; [vault.md](vault.md), section 15.8) under the vault's own recovery seal, `X25519Seal`. `Session::turn_with` writes a turn of another chat session with checks in its batch.

| Test | What it checks |
|---|---|
| `erasure::a_record_the_vault_erases_is_listed_as_erased_never_as_a_finding` | On `MemLog` and `SqliteLog`, A erased through `Vault::erase` (step F5.2, [vault.md](vault.md) section 15.8): at the head and as of the seq before the tombstone, no finding, A listed and the report passed, with `"erased"` naming A and `"findings"` empty in its JSON; B and C still graded; an export made after, checked with no keys, the same, and through `pneuma-verify-export` in a fresh process, exit 0 with `"erased"` naming A and no finding; on `SqliteLog`, the vault opened again, the same. |
| `erasure::a_cited_record_erased_is_listed_as_erased_and_its_events_hold_ids_only` | Question 4's verifier part (reading 19), on `MemLog` and `SqliteLog`: turn D of another session quotes A, with the quote's match and A's verify result in D's batch, and A counts more items; A erased, its tombstone lists `events`; turn E of a third session quotes A again, and A's items are those it had before the erasure; the verifier at the head gives no finding, lists A as erased and gives A the grade it had before; the four checks naming A, and the tombstone, are inline and hold A's id and not its text, which no file under the test's folder holds; an export made after, checked with no keys, the same, here and in a fresh process. |
| `erasure::an_erasure_reapplied_event_names_a_tombstone_of_its_own_batch` | Reading 21, on `MemLog` and `SqliteLog`: A erased, then an `erasure-reapplied` event naming its tombstone in a write batch of its own: one `profile-invalid` naming `subject` at the event's seq; an event naming B, a turn: `subject` and the fold's `unknown-record`. |
| `erasure::an_erasure_reapplied_across_a_restore_holds_no_finding` | Reading 21, on `SqliteLog`: a backup of the closed vault and its key store, then A erased, a checkpoint and the anchor file; the backup put back and opened with the file, which writes A's tombstone again with its `erasure-reapplied` event after it in one batch: the event names the tombstone, no finding, and A listed as erased. |

### 11.5 A withdrawal and a restore

`tests/withdrawal.rs`, over the session of section 11.1, with the person's withdrawal of A, its restore and its withdrawal again appended as capture writes them (E08-T08; [capture.md](capture.md), section 8.4).

| Test | What it checks |
|---|---|
| `withdrawal::a_withdrawal_and_a_restore_give_no_finding_and_change_no_grade` | On `MemLog` and `SqliteLog`: each act one entry appended; as of each, no finding, nothing erased, and A, B and C graded as before the first; an export made after, checked with no keys, the same; on `SqliteLog`, the vault opened again, the same (reading 20). |

## Cases

None as vector cases: section 11's tests plant each edit in a vault the test writes (reading 15). Spine check 10 runs these checks again over the spine's own export in `pneuma-synth`'s `spine` test, which arrives with step F4.7.

## Claims

| Claim (foundation 3.3, 5.10, 6.1 and 8.2) | Recomputed | Verdict |
|---|---|---|
| Zero findings on a synthetic vault | `a_clean_vault_has_no_finding_and_recomputes_a_b_and_c`, on both logs | Confirmed |
| Each kind of planted edit gives exactly its finding | Section 11.1's tests, each of the eight | Confirmed |
| Removing any check leaves a planted edit unfound | Each test's `*_without` call | Confirmed |
| A cited record erased is listed as erased; the events about it stay, with ids only (question 4) | `erasure::a_cited_record_erased_is_listed_as_erased_and_its_events_hold_ids_only` (E08-T05) | Confirmed |
| An erased record is listed as erased | `an_erased_record_is_listed_as_erased_never_as_a_finding`, and over an erasure by the vault, its export and the vault opened again, `erasure::a_record_the_vault_erases_is_listed_as_erased_never_as_a_finding` (step F5.2) | Confirmed |
| A withdrawal and a restore give no finding and change no grade (E08-T08) | `withdrawal::a_withdrawal_and_a_restore_give_no_finding_and_change_no_grade` | Confirmed |
| The report gives the unsigned tail's count, never as a finding | `the_unsigned_tail_is_counted_never_a_finding` | Confirmed |
| One byte of a blob changed gives `blob-altered` (spine check 9) | `each_planted_blob_edit_gives_exactly_its_finding` | Confirmed on this crate's session; the spine's own is F4.7's |
| The export verifies in a fresh process with no keys and recomputes A, B and C; a forged grade event calling B Durable gives `grade-mismatch` naming the linked factor; a hand-edited line fails CER's check; the canary finds no prompt or reply text (spine check 10; MVP (c)) | Section 11.2's tests | Confirmed on this crate's session; the spine's own is F4.7's |
| A log without set n's record gives `rule-set-unknown` | Not checked: F10.3's | Open |
| The anchor file is checked after growth and at equal size, and a mismatched log id, signature or root gives `anchor-mismatch` (step F5.3) | `an_anchor_file_that_does_not_match_the_log_is_a_mismatch_finding`, and [vault.md](vault.md) section 14 | Confirmed over a vault; over an export it is F10.3's |
| Exports verify offline in a fresh process (step F5.3, MVP (c)) | `an_export_after_a_checkpoint_verifies_offline_and_its_retry_changes_nothing` and section 11.2's other tests | Confirmed |

## Conformance

- **Files and envelope.** No vector file (reading 15). The report's JSON is section 2.2's.
- **Error codes.** `Finding::ALL`, in this order: `log-invalid`, `profile-invalid`, `hash-mismatch`, `decrypt-failed`, `blob-missing`, `blob-altered`, `code-mismatch`, `grade-mismatch`. `tests/contract.rs` checks this line and section 1.1's table against the crate. `VerifyError`'s codes are `store`, `vault`, `shipped` and `refused`. `anchor-mismatch` is a finding outside `Finding::ALL` until F10.3 (section 1.3).
- **Decimal members.** Every seq and count of the report, `as_of`, `unsigned_tail`, `records`, `events`, `codes` and each finding's `seq`, and every code of `pneuma.json`, is a decimal string.
- **Byte for byte.** The report is canonical JSON. `pneuma.json` is compared as canonical bytes, then its codes as strings.
- **Carried as text or hex.** Nothing: a report holds no record text.

## Ablation

| Part | `ALL` list | Seam | A test that fails without it |
|---|---|---|---|
| Each finding | `Finding::ALL` | `verify_vault_without`, `verify_export_without` | Section 11's, one per finding: `each_planted_blob_edit_gives_exactly_its_finding` (four blob findings), `a_record_that_breaks_a_log_rule_is_profile_invalid`, `a_forged_grade_event_is_a_grade_mismatch_naming_the_linked_factor`, `an_edited_row_of_log_db_is_log_invalid`, `a_forged_grade_event_fails_the_export_with_grade_mismatch`, `each_edit_of_pneuma_json_is_its_finding` |
| `anchor-mismatch` | Not yet in `Finding::ALL` (section 1.3) | `verify_vault_anchored_without` | `an_anchor_file_that_does_not_match_the_log_is_a_mismatch_finding` |

## Mutants

### Hand list

None: the checks are comparisons, matches and orders, which cargo-mutants changes, and each finding is removed by the seam of section 9.

### cargo-mutants

`cargo mutants -p pneuma-verify` with `.cargo/mutants.toml`, on 2026-12-14:

| Crate | Mutants | Excluded | Caught | Unviable | Missed | Timed out |
|---|---|---|---|---|---|---|
| `pneuma-verify` | 124 | 3 | 99 | 22 | 0 | 0 |

The table counts the second run. Three mutants are excluded in `.cargo/mutants.toml`, each with its reason:

- `<` to `<=` in `prev_times`: equivalent, since a `prev` naming a record at the record's own seq names the record itself, and a record's id hashes its `prev`.
- Deleting `Kind::Link`'s arm, and its `!`, in `written_by_fold`: a test gap until the idle pass writes link events (F10.1). No log the crate's tests can write holds a link event whose stamp names a rule set, so `Report::events` cannot see one; the replay of link events is `pneuma-state`'s, and its own tests cover it.

The first run, of 122 mutants, missed ten and timed out on one:

- Leaving out `deferred` when `grade-mismatch` was left out: no test had a deferred difference. The seam now leaves `deferred` alone (section 9).
- `Display` of `Finding` and of `Found` returning nothing: `tests/contract.rs` now reads both.
- `&&` to `||` among `prev`'s conditions, and `<` to `<=` on a read seq: `a_prev_of_another_kind_or_subject_breaks_a_log_rule` and a witness read at its own seq in `a_record_that_breaks_a_log_rule_is_profile_invalid` now kill them.
- `>` to `>=` on the constraint and adaptation counts in `codes_of`: every record of the session has both items. `a_code_reads_the_record_s_constraint_and_adaptation_items` now derives codes over the fact log without witnesses and without the setting.
- The timeout, `!=` to `==` in `without`, kept the refused item forever: the refusal loop now runs at most once more than the log holds items, and the mutant fails at once.
- `<` to `<=` in the `prev` check, and the two link mutants above, are excluded.

`cargo mutants -p pneuma-state -p pneuma-vault --in-diff` over this step's changes to those crates, on 2026-12-14: 34 mutants, 24 caught, 10 unviable, none missed and no timeouts.

`cargo mutants --workspace --in-diff` over E08-T99's fixes, on 2026-12-17, missed five mutants of reading 21's rule, `in_batch_of_tombstone`, since no test held an event the rule passes: the whole rule returning `false`, `==` to `!=` on the tombstone's kind, and `<` to `==`, `>` or `<=` on its seq. `erasure::an_erasure_reapplied_across_a_restore_holds_no_finding` now kills the first four. `<` to `<=` is excluded in `.cargo/mutants.toml` as equivalent: the record an event names at its own seq is the event itself, which is not an erasure, so the kind check before it fails already.

## How this was checked

- `cargo test --locked -p pneuma-verify` runs section 11's tests, on `MemLog` and `SqliteLog` in temporary folders, with synthetic records only; the export tests run the binary in a fresh process with an empty environment and an empty HOME.
- `cargo test --locked -p pneuma-state` and `python3 -B tools/make_state_vectors.py --check` cover [state.md](state.md)'s reading 54, which this step needed.
- `cargo test --locked -p pneuma-vault --test reads` covers `Vault::blob_detail` ([vault.md](vault.md), section 10.2).
- `cargo run -p pneuma-scan -- deletes` and `purity` pass: the crate removes no file, and denies float arithmetic.
- `cargo mutants -p pneuma-verify` checks for unexplained mutants.

## Readings

1. **The checks' signatures.** Foundation 3.3 sketches the verifier as "recompute every code, grade, decay and demotion as of any seq" without signatures. Reading: `verify_vault(vault, as_of) -> Result<Report, VerifyError>` over a vault of either log and `verify_export(dir) -> Result<Report, VerifyError>` over an export folder; an error only when the source cannot be read at all, and every kind of damage a finding.
2. **Dependencies.** Foundation 3.2 gives `pneuma-verify <- evidence-store, vault, state, profile, codes, walks, rules`. Reading, a departure: the crate also names `evidence-core` and `evidence-log` (in its tree through `evidence-store`) for the line and object checks, `pneuma-decide` for the shipped rule sets the fold takes, and `pneuma-lattice` for the dictionaries the walk rule reads; it names neither `pneuma-walks` nor a rules crate, since the thin verifier replays no rule run and the codes crate walks. The full verifier adds what rule replay needs.
3. **A blob as of a seq.** A blob is a file, with no seq. Reading: `verify_vault` checks each blob record up to `as_of`, as the blob is now; a blob erased after `as_of` is listed as erased.
4. **CER's findings as of a seq.** CER's `verify_log` checks the whole log. Reading: a finding at a seq past `as_of` is left out; one that names no seq, such as a segment's hash or the projection, is kept, since it may touch any seq.
5. **The unsigned tail.** Foundation 3.3 counts "entries since the newest checkpoint". Reading: `as_of` less the size of the newest checkpoint read at or before `as_of`, as the vault's open-time check counts its tail; a checkpoint's own object and attestation come after the size it covers, so a log whose last act was a checkpoint has a tail of two. Question 24's default is taken: the window is accepted, and the count is never a finding (`docs/decisions.md`, 2026-12-14).
6. **Lines CER refuses.** Reading: a line that does not parse, an object CER's object check refuses, and an object whose id is not its ref are reported once, by CER's verifier, as `log-invalid`; the verifier does not read them into the fact log, so it neither checks them against the profile nor folds them.
7. **Findings that follow from another.** A record left out (reading 6, or an item the fold refuses) changes what the fold gives after it. Reading: the verifier reports what follows, a grade event or a code that differs, a `data.read` whose seq has no time, rather than guessing which finding caused which; the planted-edit tests that need exactly one finding plant edits that change nothing downstream.
8. **An item the fold refuses.** `pneuma-state` refuses a whole fold at its first bad item. Reading: the item is `profile-invalid` naming the refusal's code, it is left out, and the fold runs again, so that the findings after it are still found; a log with k such items folds k + 1 times.
9. **The full verifier's codes.** `pneuma-state::verify_written` also gives `decay-mismatch`, `demotion-mismatch`, `rule-replay-mismatch` and `rule-set-unshipped`, which foundation 3.3 lists with the full verifier's findings, and the thin verifier's `Finding` holds only the first eight. Reading: they are listed in `Report::deferred`, and a report that lists any has not passed, so the thin verifier never passes what the full one would fail.
10. **CER's own objects.** Reading: an object whose subject's system is `evidence-store` is CER's (genesis, checkpoints) and is not checked against the profile; every other object must pass it.
11. **What the walk rule reads.** [profile.md](profile.md) and the codes crate take a place, "also" entries, a citation count and two flags. Reading: the fold's view of the record: its place and "also" entries, the count of its `citation` items, and whether its constraint and adaptation counts are above zero.
12. **Code names.** Foundation 3.3 exports "each record's codes by name". Reading: the lattice dictionary's code under the codes crate's name, `place` or `also-<address>`, and each kinds dictionary's under that name, a colon and its profile, so that each name is unique and the lattice codes read as the vault's tests write them.
13. **`code-mismatch` in a vault.** A vault stores no code, so there is nothing to differ from. Reading: in a vault, a placed record whose codes do not derive is `code-mismatch`; with the places the fold derives, none can fail, so the finding is reached only through an export's `pneuma.json` until a store of codes arrives (F9).
14. **The removal seam.** Foundation 5.1 names one seam, `verify_without`. Reading: one per check, `verify_vault_without` and `verify_export_without`, each removing one finding from `Finding::ALL`.
15. **No vector file.** Foundation 5.1 gives the crate `verify/` vectors, "expected findings per planted edit". Reading: the thin verifier's planted edits need a vault, keys and blobs that only the crate's tests write, so they are tests, not vectors; F10.3 adds `spikes/vectors/verify/` with the full verifier's edits to logs.
16. **The seqs a vault's log skips.** A vault's fact log starts after CER's genesis and skips the seqs of checkpoints, and `pneuma-state`'s fold took only seq head + 1. Reading, a change to [state.md](state.md) (its reading 54): the fold takes any seq after the head, so a vault's fact log folds as written; the Python reference, the state vectors (`Q1-seq-repeat` for the case that was `Q1-seq-gap`) and the state contract changed with it.
17. **Blob details.** [vault.md](vault.md) section 10.2 gives four states, which cannot tell `hash-mismatch` from `blob-altered` or `decrypt-failed` from `blob-missing`. Reading: the vault gives `Vault::blob_detail` with the reason for each state, and section 7's table maps it; a blob file that does not open under its data key is `blob-altered` (spine check 9), not `decrypt-failed`, which is kept for a blob with no data key.
18. **The anchor finding before the full verifier.** Foundation 3.3 lists `anchor-mismatch` among the full verifier's findings, and step F5.3 adds it with the anchor file. Reading: F5.3 gives the `Finding` and reports it from `verify_vault_anchored`, and F10.3 puts it in `Finding::ALL`, which this contract's section 1.1 and its conformance line still list as the eight ([E16-T03](../../development/epics/epic-16-idle-pass-and-verifier/tickets/E16-T03-full-verifier.md)). An export carries no anchor file and `pneuma-verify-export` takes none, so the anchor is checked over a vault, whose log the check reads; F10.3 checks it over an export. Added at F5.3 ([E08-T04](../../development/epics/epic-08-erasure-and-recovery/tickets/E08-T04-checkpoint-and-export.md)).
19. **Question 4's verifier part.** Question 4's default (`docs/decisions.md`, 2026-12-07) says items counted while a record verified stay counted, the verifier lists the record as erased, a recount after the erasure adds no new item, and the events about it stay with ids only, the tombstone listing them. The fold's part is [state.md](state.md)'s reading 30. Reading, at E08-T05: the verifier's part is what it already does, now checked over a cited record: the record is in `Report::erased` and in no finding; its grade events replay as written, so the grade it had stays; and the events that name it are inline records that hold its id, as every event does, and never its text, which only its blob held. The tombstone lists them as the class `events`, not one by one (vault contract, section 15.3), so the verifier does not list them either.
20. **A withdrawn record** (E08-T08). Design 6 makes a withdrawal an appended event that changes what is served, not what was written. Reading: the verifier replays the person's `withdraw` and `restore` acts as it replays any act: the fold counts neither ([state.md](state.md), reading 58), so every grade it recomputes is the grade before the first, and a withdrawn record is neither a finding nor erased. The report does not list withdrawn records: what is served is recall's, and the verifier checks what was written. Section 11.5.
21. **The event of an erasure re-applied** (E08-T99, the F5 milestone review's L04, decided by the owner on 2026-12-16). Vault reading 77 says an `erasure-reapplied` event follows its tombstone in one batch, so a reader sees both or neither, but nothing checked it. Reading: a log rule of section 4.2, `profile-invalid` naming `subject` when the event's subject is not an `erasure` record logged before it with the same `received_at`, that is, in its write batch ([state.md](state.md), section 1.1). The fold refuses a subject that is not an erasure too (state reading 60), so such an event gives both. `erasure::an_erasure_reapplied_event_names_a_tombstone_of_its_own_batch` checks it, and `erasure::an_erasure_reapplied_across_a_restore_holds_no_finding` that the event a restore writes passes.

## Done when

- `cargo test --locked -p pneuma-verify` passes, in debug and release.
- Every finding is removed by the seam and a test fails.
- `cargo mutants -p pneuma-verify` finds no missed or timed-out mutant apart from those `.cargo/mutants.toml` excludes with a reason, or those "Mutants" explains.
- `cargo run -p pneuma-scan -- deletes` and `purity` pass.
- Every reading has a default.
- The spine's export checks (spine check 10) pass in `pneuma-synth`'s `spine` test (step F4.7).
