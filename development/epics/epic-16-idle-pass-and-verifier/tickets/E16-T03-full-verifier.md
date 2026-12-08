# E16-T03 · F10.3 pneuma-verify in full

## Summary

**Role** engineer. **Target** `pneuma-verify` in full, with `Finding::ALL` and `verify_without`. **Depends on** [E16-T02](E16-T02-links-and-relinking.md) and [E08-T99](../../epic-08-erasure-and-recovery/tickets/E08-T99-finalise.md).

## Tasks

1. Complete `Finding::ALL` with the findings F10.3 adds: `decay-mismatch`, `demotion-mismatch`, `rule-replay-mismatch`, `rule-set-unknown`, `negative-age` and `anchor-mismatch`.
2. Replay every rule run through `pneuma-state`, naming the rule on a mismatch.
3. Report the unsigned tail's count, never as a finding, and erased records separately.
4. Build `verify_without`, and plant one edit per finding kind.
5. Build a log without rule set n's record, and check `rule-set-unknown` for each event that names n.
6. Run the verifier on every synthetic vault.

## Acceptance criteria

- [ ] RULE-16-05. MVP (g): zero findings on every synthetic vault, and each planted edit gives exactly its finding.
- [ ] RULE-16-05. Removing any check leaves a planted edit unfound.
- [ ] RULE-16-05. A log without rule set n's record gives `rule-set-unknown` for each event that names n, and the report gives the unsigned tail's count.
- [ ] RULE-16-03. MVP (x): every regrade, place and refusal event names its rule set and version, and the verifier checks it.
- [ ] RULE-16-01. Zero unexplained mutants, CI is green, and the verify generator's `--check` passes.
- [ ] RULE-16-01. Reading 45 is settled: `docs/decisions.md` records whether `pneuma-verify` reports a due event a pass left unwritten, and with which code.

## Verification

From the repository root, at the revision under check:

```sh
python3 -B tools/make_verify_vectors.py --check
cargo test --locked -p pneuma-verify
cargo test --locked -p pneuma-synth
cargo mutants -p pneuma-verify
```

Record the revision, the results and the CI run on GitHub Actions in the Result. Then, on the owner's Mac, from the repository root: `HENCE_AGENT=engineer hence task complete full-verifier development/epics/epic-16-idle-pass-and-verifier/epic-16-idle-pass-and-verifier.spl --agent engineer`.

## Notes

Step F10.3 in [foundation-steps.json](../../../../docs/foundation-steps.json). The findings table of [foundation 3.3, `pneuma-verify`](../../../../docs/foundation.md#pneuma-verify-f4-thin-f10), "Verify" in [5.10](../../../../docs/foundation.md#510-pneuma-similar-pneuma-recall-pneuma-idle-pneuma-verify), and design 5, ["Checks and limits"](../../../../docs/design.md#checks-and-limits).

F10.3 needs F10.2 and F5.4 ([E08-T05](../../epic-08-erasure-and-recovery/tickets/E08-T05-erase-one-and-gate-b.md)). Handoffs are whole-epic, so the plan waits for E08-T99.

F5.3 first reports `anchor-mismatch` ([E08-T04](../../epic-08-erasure-and-recovery/tickets/E08-T04-checkpoint-and-export.md)). F10.3 adds it to `Finding::ALL` with the others, so `verify_without` covers it.

[state.md](../../../../docs/contracts/state.md#readings), reading 24, names a fall with no standing change `demoted`. If the verifier must tell it from a demotion, a new event name is a profile change before gate D ([finding 03](../findings/03-handed-on-questions.md)).

The state crate contract on the local main at `cce1f56` leaves an event due that the log lacks to F10 (reading 45, "Open questions"; not yet in this worktree). None of foundation 3.3's codes names one, so `verify_written` checks only what was written. This ticket decides whether the verifier reports it ([finding 03](../findings/03-handed-on-questions.md)).

## Result

Pending. Ticket verification not run.
