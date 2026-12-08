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

Pending. Ticket verification not run.
