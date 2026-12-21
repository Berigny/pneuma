# E17-T01 · F11.1 Contract freeze (gate D) as a checklist CI runs

## Summary

**Role** engineer. **Target** the checklist job in CI, the profile's kinds, field names and schema hashes frozen in `pneuma-profile`, and gate D's record in `docs/decisions.md`. **Depends on** [E16-T99](../../epic-16-idle-pass-and-verifier/tickets/E16-T99-finalise.md), [E15-T99](../../epic-15-recall-in-full/tickets/E15-T99-finalise.md), [E09-T99](../../epic-09-scale-and-gate-c/tickets/E09-T99-finalise.md) and [E08-T99](../../epic-08-erasure-and-recovery/tickets/E08-T99-finalise.md); inside this plan it is a root task (`no-deps-contract-freeze-gate-d`).

This work also requires [E44-T99](../../epic-44-replay-and-admission/tickets/E44-T99-finalise.md). Check `epic-44-handoff-accepted` in this plan.

## Tasks

1. Complete every crate contract under `docs/contracts/` with the sections of the template and a default for every reading.
2. Build the checklist job: the template sections and a default for every reading in each contract, a vector for every case id in its tables, the leak scan and a link check over `docs/`, schema hashes equal to the files, and every vector in Rust, Python and Node.
3. Test the job on the repository, and on fixtures with a missing section, a reading without a default and a stale schema hash.
4. Freeze the kinds, field names and schema hashes of `pneuma/0`.
5. Record the readings and the owner's answers in `docs/decisions.md`, and record gate D.
6. Put the owner's review of question 2 and question 5 on record, outside this step's acceptance.

## Acceptance criteria

- [ ] RULE-17-03. The checklist passes in CI: every contract has the template's sections and a default for every reading, and every case id in its tables has a vector.
- [ ] RULE-17-03. The leak scan and a link check over `docs/` pass, and every vector passes in Rust, Python and Node.
- [ ] RULE-17-02. The schema hashes equal the files, and the profile's kinds, fields and schema hashes are frozen.
- [ ] RULE-17-03. The job fails on the fixtures with a missing section, a reading without a default and a stale schema hash.
- [ ] RULE-17-02. Gate D is recorded in docs/decisions.md.
- [ ] RULE-17-07. The owner's review of kinds and readings is recorded in docs/decisions.md, outside this acceptance.
- [ ] RULE-17-01. Zero unexplained mutants, CI is green, and every generator's `--check` passes.

## Verification

From the repository root, at the revision under check:

```sh
python3 -B tools/check_vectors.py
cargo run --locked -p pneuma-scan -- leak
cargo test --locked -p pneuma-profile
python3 -B tools/check_workflow.py
```

The checklist job is new at F11.1, so record its name and its run on GitHub Actions in the Result. Once gate D's result is in `docs/decisions.md`, the reviewer records it on the owner's Mac with `hence task assert '(given gate-d-recorded)' "$P" --agent reviewer --task contract-freeze-gate-d`, where `P=development/epics/epic-17-freeze-and-hardening/epic-17-freeze-and-hardening.spl`. If a schema hash differs from its file or a vector fails in one implementation, the reviewer asserts `profile-freeze-unproven` instead. Record the revision, the results and the CI run on GitHub Actions in the Result. Then, on the owner's Mac, from the repository root: `HENCE_AGENT=engineer hence task complete contract-freeze-gate-d development/epics/epic-17-freeze-and-hardening/epic-17-freeze-and-hardening.spl --agent engineer`.

## Notes

Step F11.1 in [foundation-steps.json](../../../../docs/foundation-steps.json). Gate D in [foundation 7.2](../../../../docs/foundation.md#72-gates), risk 8 in [7.3](../../../../docs/foundation.md#73-risk-register), and the [contracts README](../../../../docs/contracts/README.md) and [template](../../../../docs/contracts/TEMPLATE.md).

F11.1 needs F10.3 ([E16-T03](../../epic-16-idle-pass-and-verifier/tickets/E16-T03-full-verifier.md)), F9.2 ([E15-T03](../../epic-15-recall-in-full/tickets/E15-T03-get-brief-and-two-clients.md)), F9.3 ([E15-T04](../../epic-15-recall-in-full/tickets/E15-T04-views.md)), F6.3 ([E09-T03](../../epic-09-scale-and-gate-c/tickets/E09-T03-timings-and-gate-c.md)) and F5.5 ([E08-T06](../../epic-08-erasure-and-recovery/tickets/E08-T06-recovery-key.md)). Handoffs are whole-epic, so the plan waits for E08-T99, E09-T99, E15-T99 and E16-T99.

The owner's review of question 2 and question 5 is this epic's open item. `71efc6f` records question 5's sixth reading as the owner's decision, in main since 2026-12-07. Question 2 and the other readings are the plan's defaults ([finding 01](../findings/01-gate-d.md)).

Before the freeze, settle the session of model-written records ([E14-T05](../../epic-14-capture-and-verified-use/tickets/E14-T05-model-written-records.md)), the name of a fall with no standing change ([E16-T03](../../epic-16-idle-pass-and-verifier/tickets/E16-T03-full-verifier.md)), and two of the state crate contract's questions ([state.md](../../../../docs/contracts/state.md)): the place-decision kind (reading 29), the owner's, and the batch marker (reading 1), the alternative of [foundation 12](../../../../docs/foundation.md#12-open-questions-for-the-owner)'s question 28. The plan takes question 28's default, a vault that opens each batch past the last batch's `received_at`, which [E07-T02](../../epic-07-vault-and-spine/tickets/E07-T02-vault-writes.md) and [E07-T05](../../epic-07-vault-and-spine/tickets/E07-T05-thin-capture.md) test; the owner may still choose the batch marker instead, which would remove those criteria. After gate D, either is a new profile version.

## Result

Pending. Ticket verification not run.
