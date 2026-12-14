# E07-T07 · F4.6 pneuma-verify thin and the export checker binary

## Summary

**Role** engineer. **Target** `crates/pneuma-verify` (thin) and the `pneuma-verify-export` binary. **Depends on** [E07-T03](E07-T03-vault-reads.md) and [E06-T99](../../epic-06-decide-and-state/tickets/E06-T99-finalise.md).

## Tasks

1. Build `verify_vault` and `verify_export` for CER checks, profile, codes and grades.
2. Add the findings `log-invalid`, `profile-invalid`, `hash-mismatch`, `decrypt-failed`, `blob-missing`, `blob-altered`, `code-mismatch` and `grade-mismatch`.
3. Report the unsigned tail's count, never as a finding. Record question 24's default.
4. Build `pneuma-verify-export`, which checks an export in a fresh process with no keys.

## Acceptance criteria

- [x] RULE-07-06. The export checks pass.
- [x] RULE-07-06. Spine check 10 passes: the export verifies in a fresh process with an empty HOME, a forged grade event gives `grade-mismatch`, a hand-edited line fails, and a canary search of the export finds no prompt or reply text.
- [x] RULE-07-06. The report gives the unsigned tail's count, never as a finding.
- [x] RULE-07-01. Zero unexplained mutants, CI is green, and question 24's default is recorded in `docs/decisions.md`.

## Verification

From the repository root, at the revision under check:

```sh
cargo test --locked -p pneuma-verify
cargo test --locked -p pneuma-synth --test spine
cargo mutants -p pneuma-verify
```

Spine check 10 runs `pneuma-verify-export` in a fresh process with an empty HOME, so the spine test is its check once F4.7 lands.

## Notes

Step F4.6 in [foundation-steps.json](../../../../docs/foundation-steps.json). [Foundation 3.3, `pneuma-verify`](../../../../docs/foundation.md#pneuma-verify-f4-thin-f10), check 10 of [the spine](../../../../docs/foundation.md#61-the-spine-three-turns), and MVP (c) in [8.2](../../../../docs/foundation.md#82-mvp-checks).

Question 24 is in [foundation 12](../../../../docs/foundation.md#12-open-questions-for-the-owner). Its alternative signs each capture batch, at one signature per turn.

The full verifier is F10.3 ([E16-T03](../../epic-16-idle-pass-and-verifier/tickets/E16-T03-full-verifier.md)).

## Result

Done on 2026-12-14. Built `docs/contracts/verify.md` and `crates/pneuma-verify`: `verify_vault(vault, as_of)` and `verify_export(dir)`, each reading the log's lines itself and running CER's verifier, the profile check and its log rules (profile contract, section 5.1), the fold with every written grade event replayed by `pneuma-state::verify_written`, and each placed record's codes by the walk rule; `verify_vault` checks every blob through the new `Vault::blob_detail`, and `verify_export` checks `pneuma.json`'s codes and rule-set records against those the lines give. `Finding::ALL` holds the eight findings, each removed by `verify_vault_without` and `verify_export_without`; the report lists erased records and gives the unsigned tail's count, never as a finding, and lists the state crate's other differences as deferred, so a report that has them has not passed. `pneuma-verify-export <folder>` writes the report as canonical JSON and exits 0, 1 or 2. Question 24's default is taken and recorded in `docs/decisions.md` (2026-12-14, "Readings of the thin verifier") with the contract's 17 readings. Two changes outside the crate were needed: `pneuma-state`'s fold now takes any seq after the head, since a vault's fact log skips the seqs of CER's own lines (state contract, reading 54, with the Python reference and the state vectors: `Q1-seq-gap` became `Q1-seq-repeat`); and `pneuma-vault` gives `Vault::blob_detail`, the reason within each blob state (vault contract, reading 31). The crate's tests write a synthetic session of three turns on `MemLog` and `SqliteLog`, plant each kind of edit, and run `pneuma-verify-export` in a fresh process with an empty environment and an empty HOME over a clean export, a forged grade event (`grade-mismatch` naming `inline.counts.linked`), a hand-edited segment line (CER's `S_SEGMENT_HASH` and `S_OBJECT_INVALID`), and a canary search that finds no prompt or reply text. A local `cargo mutants -p pneuma-verify` tested 121 mutants: 99 caught, 22 unviable, none missed and no timeouts, with three exclusions in `.cargo/mutants.toml`, one equivalent and two a test gap until link events exist (F10.1); the first run's ten misses and one timeout are explained in the contract's "cargo-mutants" section. Over this step's changes to `pneuma-state` and `pneuma-vault`, `cargo mutants --in-diff` tested 34: 24 caught, 10 unviable, none missed. The second criterion waits for the spine: its check 10 runs in `pneuma-synth --test spine`, which arrives with [E07-T08](E07-T08-three-turns-spine.md); this crate's own tests make the same four checks over its own session.

**Closed on 2026-12-14.** Merged in `af9b9ec` from [pull request #13](https://github.com/Berigny/pneuma/pull/13), with E34-T10's in `5bb76d4`; CI run 49187578098 passed 10 of 10 jobs at `5bb76d4`. The record is pinned at that commit, and each claim cites the verifier's tests from the `rust` job's report, with the report's sha256 pinned; `plan_walk.py --strict` found each passed. The pull request's `mutants` workflow, run 49176523568 at `b60ba10`, passed. The change to `pneuma-state` (state reading 54: the fold takes any seq after its head) makes the thin capture's renumbering from 1 unneeded, though it still holds. The second criterion stays open: its claim says only what the crate's own export tests show, and the criterion asks for spine check 10 itself, which [E07-T08](E07-T08-three-turns-spine.md) runs under its own RULE-07-06.

**Spine criterion met on 2026-12-14.** The spine test arrived with [E07-T08](E07-T08-three-turns-spine.md) and passes check 10 on `MemLog` and `SqliteLog` (`pneuma-synth::spine::{mem,sqlite}::` `check_10_the_export_in_a_fresh_process`) in CI run 49217772565 at `fee28c3`, in the `rust` and `macos` jobs. Its evidence is E07-T08's record; this ticket's Result and record stand as written.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). At close: pin at the commit CI passed with `plan_walk.py --at <commit> --pin`, and cite the run under `captured`.

```record
trace = "ticket-walk/0"
subject = "task:thin-verify"
context = "epic-07"
goal = "Check a vault as of any seq, and an export in a process of its own with no keys, recomputing every grade and code, and report what differs as named findings with the unsigned tail's count beside them."
commit = "5bb76d447187f36bfdf1f37b938f521f097850a6"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-07-06-export-checks"
says = "The export checks pass: an export verifies with no keys, recomputes A, B and C, and each edit of it, of its pneuma.json and of the vault it came from gives exactly its finding."
artifacts = [{ path = "docs/contracts/verify.md", section = "8. An export", sha256 = "cb08d86a123077ceeb19113355d8999c251b938b982f7a2d51755d7b37c19d99" }, { path = "docs/contracts/verify.md", section = "7. A vault", sha256 = "a7fd98dbcee90a1b6748c110902e4c22ea4e15c66f49530bde07997d7e284c89" }, { path = "crates/pneuma-verify/src/check.rs", sha256 = "39b94438796ce9f8b639a319e3ea778c70c4ddf9f0fec5bbc5107875d9e57030" }, { path = "crates/pneuma-verify/src/read.rs", sha256 = "2fe6282f1e959cd7e7736bef1e33695105e86523bc2c9ce59d7a0c98a09d0a03" }, { path = "crates/pneuma-verify/src/recompute.rs", sha256 = "dcedef172467efba4dc5e44cdccd8c02178271a20ef3197ae8b570954876837c" }, { path = "crates/pneuma-verify/tests/export.rs", sha256 = "fe57e421a013d20d0cbf72701a7ac57b994a74aa172f7e12b93913531b01afab" }, { path = "crates/pneuma-verify/tests/vault.rs", sha256 = "2483f9b5ec3f2a873d94a3d3eb6820270267f2303824bbf8132e5df2b3a174a4" }]
checks = [{ command = "cargo test --locked -p pneuma-verify", by = "local" }]
captured = [{ run = "49187578098", job = "rust", test = "pneuma-verify::export::a_clean_export_passes_in_a_fresh_process_and_recomputes_a_b_and_c", report = "4c75cf8bc7d22b1e31e04ac8d62a65f58d179bb9c84bb10e4722aca409f6fa14" },
            { run = "49187578098", job = "rust", test = "pneuma-verify::export::each_edit_of_pneuma_json_is_its_finding", report = "4c75cf8bc7d22b1e31e04ac8d62a65f58d179bb9c84bb10e4722aca409f6fa14" },
            { run = "49187578098", job = "rust", test = "pneuma-verify::vault::a_clean_vault_has_no_finding_and_recomputes_a_b_and_c", report = "4c75cf8bc7d22b1e31e04ac8d62a65f58d179bb9c84bb10e4722aca409f6fa14" },
            { run = "49187578098", job = "rust", test = "pneuma-verify::vault::each_planted_blob_edit_gives_exactly_its_finding", report = "4c75cf8bc7d22b1e31e04ac8d62a65f58d179bb9c84bb10e4722aca409f6fa14" },
            { run = "49187578098", job = "rust", test = "pneuma-verify::vault::an_edited_row_of_log_db_is_log_invalid", report = "4c75cf8bc7d22b1e31e04ac8d62a65f58d179bb9c84bb10e4722aca409f6fa14" },
            { run = "49187578098", job = "rust", test = "pneuma-verify::vault::a_forged_grade_event_is_a_grade_mismatch_naming_the_linked_factor", report = "4c75cf8bc7d22b1e31e04ac8d62a65f58d179bb9c84bb10e4722aca409f6fa14" }]

[[claim]]
id = "rule-07-06-spine-check-10"
says = "The crate's export tests pass spine check 10's four checks: the export verifies in a fresh process with an empty HOME, a forged grade event gives grade-mismatch, a hand-edited line fails, and a canary search of the export finds no prompt or reply text. E07-T08's spine test runs them again."
artifacts = [{ path = "docs/contracts/verify.md", section = "10. `pneuma-verify-export`", sha256 = "b351fad2b4d8530e15c9b7aab15f1975b7d1e27899ee9a77d9c3f8e207b68f10" }, { path = "crates/pneuma-verify/src/bin/pneuma-verify-export.rs", sha256 = "ff27c20a3cd19f446046de46034529aadef478fe1b0911c62cfefad051a4ce56" }, { path = "crates/pneuma-verify/tests/export.rs", sha256 = "fe57e421a013d20d0cbf72701a7ac57b994a74aa172f7e12b93913531b01afab" }]
checks = [{ command = "cargo test --locked -p pneuma-verify --test export", by = "local" }]
captured = [{ run = "49187578098", job = "rust", test = "pneuma-verify::export::a_clean_export_passes_in_a_fresh_process_and_recomputes_a_b_and_c", report = "4c75cf8bc7d22b1e31e04ac8d62a65f58d179bb9c84bb10e4722aca409f6fa14" },
            { run = "49187578098", job = "rust", test = "pneuma-verify::export::a_forged_grade_event_fails_the_export_with_grade_mismatch", report = "4c75cf8bc7d22b1e31e04ac8d62a65f58d179bb9c84bb10e4722aca409f6fa14" },
            { run = "49187578098", job = "rust", test = "pneuma-verify::export::a_hand_edited_line_fails_cer_s_check", report = "4c75cf8bc7d22b1e31e04ac8d62a65f58d179bb9c84bb10e4722aca409f6fa14" },
            { run = "49187578098", job = "rust", test = "pneuma-verify::export::no_prompt_or_reply_text_is_in_an_export", report = "4c75cf8bc7d22b1e31e04ac8d62a65f58d179bb9c84bb10e4722aca409f6fa14" }]

[[claim]]
id = "rule-07-06-unsigned-tail"
says = "The report gives the unsigned tail's count, never as a finding."
artifacts = [{ path = "docs/contracts/verify.md", section = "2. The report", sha256 = "58a3c4928ce22ec5362e8d6cdb853ca3c34b669206fdd1c250bbd6efa093bbe3" }, { path = "crates/pneuma-verify/src/finding.rs", sha256 = "1d285ad0526632c76a6bce5b9e387028e714fcc5583b5dd7aa74d86643dee007" }, { path = "crates/pneuma-verify/tests/vault.rs", sha256 = "2483f9b5ec3f2a873d94a3d3eb6820270267f2303824bbf8132e5df2b3a174a4" }]
checks = [{ command = "cargo test --locked -p pneuma-verify --test vault the_unsigned_tail", by = "local" }]
captured = [{ run = "49187578098", job = "rust", test = "pneuma-verify::vault::the_unsigned_tail_is_counted_never_a_finding", report = "4c75cf8bc7d22b1e31e04ac8d62a65f58d179bb9c84bb10e4722aca409f6fa14" }]

[[claim]]
id = "rule-07-01-close"
says = "Zero unexplained mutants, CI is green, and question 24's default is recorded in docs/decisions.md."
artifacts = [{ path = "docs/contracts/verify.md", section = "Mutants", sha256 = "396b74ab48b01f225b53fd1498cbd171f2cf2ffbf7f4dd29cc47f96efce7a15a" }, { path = "docs/contracts/verify.md", section = "Readings", sha256 = "3b148b962d668f9cf20511a86f245f80dfba0de188d3e2f00e6d13e6d84c431b" }, { path = "docs/decisions.md", section = "2026-12-14", sha256 = "a60095fd6775523e2939233b5fefea857b00755cbbc28e148a42f259ddacabf4" }, { path = ".cargo/mutants.toml", sha256 = "0f73d660f3553474abf837c05ef2169e011df73dd8542cb1192cdc395b823fd5" }]
checks = [{ command = "cargo mutants -p pneuma-verify", by = "local" }]
captured = [{ run = "49187578098", job = "rust" },
            { run = "49187578098", job = "vectors" },
            { run = "49187578098", job = "macos" },
            { run = "49187578098", job = "no-network" }]
```
