# E07-T07 · F4.6 pneuma-verify thin and the export checker binary

## Summary

**Role** engineer. **Target** `crates/pneuma-verify` (thin) and the `pneuma-verify-export` binary. **Depends on** [E07-T03](E07-T03-vault-reads.md) and [E06-T99](../../epic-06-decide-and-state/tickets/E06-T99-finalise.md).

## Tasks

1. Build `verify_vault` and `verify_export` for CER checks, profile, codes and grades.
2. Add the findings `log-invalid`, `profile-invalid`, `hash-mismatch`, `decrypt-failed`, `blob-missing`, `blob-altered`, `code-mismatch` and `grade-mismatch`.
3. Report the unsigned tail's count, never as a finding. Record question 24's default.
4. Build `pneuma-verify-export`, which checks an export in a fresh process with no keys.

## Acceptance criteria

- [ ] RULE-07-06. The export checks pass.
- [ ] RULE-07-06. Spine check 10 passes: the export verifies in a fresh process with an empty HOME, a forged grade event gives `grade-mismatch`, a hand-edited line fails, and a canary search of the export finds no prompt or reply text.
- [ ] RULE-07-06. The report gives the unsigned tail's count, never as a finding.
- [ ] RULE-07-01. Zero unexplained mutants, CI is green, and question 24's default is recorded in `docs/decisions.md`.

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

In progress, on 2026-12-14. Built `docs/contracts/verify.md` and `crates/pneuma-verify`: `verify_vault(vault, as_of)` and `verify_export(dir)`, each reading the log's lines itself and running CER's verifier, the profile check and its log rules (profile contract, section 5.1), the fold with every written grade event replayed by `pneuma-state::verify_written`, and each placed record's codes by the walk rule; `verify_vault` checks every blob through the new `Vault::blob_detail`, and `verify_export` checks `pneuma.json`'s codes and rule-set records against those the lines give. `Finding::ALL` holds the eight findings, each removed by `verify_vault_without` and `verify_export_without`; the report lists erased records and gives the unsigned tail's count, never as a finding, and lists the state crate's other differences as deferred, so a report that has them has not passed. `pneuma-verify-export <folder>` writes the report as canonical JSON and exits 0, 1 or 2. Question 24's default is taken and recorded in `docs/decisions.md` (2026-12-14, "Readings of the thin verifier") with the contract's 17 readings. Two changes outside the crate were needed: `pneuma-state`'s fold now takes any seq after the head, since a vault's fact log skips the seqs of CER's own lines (state contract, reading 54, with the Python reference and the state vectors: `Q1-seq-gap` became `Q1-seq-repeat`); and `pneuma-vault` gives `Vault::blob_detail`, the reason within each blob state (vault contract, reading 31). The crate's tests write a synthetic session of three turns on `MemLog` and `SqliteLog`, plant each kind of edit, and run `pneuma-verify-export` in a fresh process with an empty environment and an empty HOME over a clean export, a forged grade event (`grade-mismatch` naming `inline.counts.linked`), a hand-edited segment line (CER's `S_SEGMENT_HASH` and `S_OBJECT_INVALID`), and a canary search that finds no prompt or reply text. A local `cargo mutants -p pneuma-verify` tested 121 mutants: 99 caught, 22 unviable, none missed and no timeouts, with three exclusions in `.cargo/mutants.toml`, one equivalent and two a test gap until link events exist (F10.1); the first run's ten misses and one timeout are explained in the contract's "cargo-mutants" section. Over this step's changes to `pneuma-state` and `pneuma-vault`, `cargo mutants --in-diff` tested 34: 24 caught, 10 unviable, none missed. The second criterion waits for the spine: its check 10 runs in `pneuma-synth --test spine`, which arrives with [E07-T08](E07-T08-three-turns-spine.md); this crate's own tests make the same four checks over its own session. The first and fourth wait for a CI run.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). At close: pin at the commit CI passed with `plan_walk.py --at <commit> --pin`, and cite the run under `captured`.

```record
trace = "ticket-walk/0"
subject = "task:thin-verify"
context = "epic-07"
goal = "Check a vault as of any seq, and an export in a process of its own with no keys, recomputing every grade and code, and report what differs as named findings with the unsigned tail's count beside them."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-07-06-export-checks"
says = "The export checks pass: an export verifies with no keys, recomputes A, B and C, and each edit of it, of its pneuma.json and of the vault it came from gives exactly its finding."
artifacts = [{ path = "docs/contracts/verify.md", section = "8. An export" }, { path = "docs/contracts/verify.md", section = "7. A vault" }, { path = "crates/pneuma-verify/src/check.rs" }, { path = "crates/pneuma-verify/src/read.rs" }, { path = "crates/pneuma-verify/src/recompute.rs" }, { path = "crates/pneuma-verify/tests/export.rs" }, { path = "crates/pneuma-verify/tests/vault.rs" }]
checks = [{ command = "cargo test --locked -p pneuma-verify", by = "local" }]
captured = []

[[claim]]
id = "rule-07-06-spine-check-10"
says = "Spine check 10 passes: the export verifies in a fresh process with an empty HOME, a forged grade event gives grade-mismatch, a hand-edited line fails, and a canary search of the export finds no prompt or reply text."
artifacts = [{ path = "docs/contracts/verify.md", section = "10. `pneuma-verify-export`" }, { path = "crates/pneuma-verify/src/bin/pneuma-verify-export.rs" }, { path = "crates/pneuma-verify/tests/export.rs" }]
checks = [{ command = "cargo test --locked -p pneuma-verify --test export", by = "local" }]
captured = []

[[claim]]
id = "rule-07-06-unsigned-tail"
says = "The report gives the unsigned tail's count, never as a finding."
artifacts = [{ path = "docs/contracts/verify.md", section = "2. The report" }, { path = "crates/pneuma-verify/src/finding.rs" }, { path = "crates/pneuma-verify/tests/vault.rs" }]
checks = [{ command = "cargo test --locked -p pneuma-verify --test vault the_unsigned_tail", by = "local" }]
captured = []

[[claim]]
id = "rule-07-01-close"
says = "Zero unexplained mutants, CI is green, and question 24's default is recorded in docs/decisions.md."
artifacts = [{ path = "docs/contracts/verify.md", section = "Mutants" }, { path = "docs/contracts/verify.md", section = "Readings" }, { path = "docs/decisions.md", section = "2026-12-14" }, { path = ".cargo/mutants.toml" }]
checks = [{ command = "cargo mutants -p pneuma-verify", by = "local" }]
captured = []
```
