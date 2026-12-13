# E07-T08 · F4.7 pneuma-synth scenario format and the three-turns spine

## Summary

**Role** engineer. **Target** `crates/pneuma-synth`: the `pneuma-scenario/0` format, the seeded pseudo-word generator, the runner, `scenarios/three-turns.json` and `tests/spine.rs`. **Depends on** [E07-T05](E07-T05-thin-capture.md), [E07-T06](E07-T06-thin-recall.md) and [E07-T07](E07-T07-thin-verify.md).

## Tasks

1. Define `pneuma-scenario/0` and the seeded pseudo-word generator (xorshift64*), stated so Python reproduces it.
2. Build the runner on MemLog and SqliteLog.
3. Write `scenarios/three-turns.json`, with expectations from the Python references, never from the Rust under test.
4. Add `rusqlite` as a dev-dependency at CER's exact version, for check 11's hand-edited log.
5. Write `tests/spine.rs` with the twelve checks of foundation 6.1.

## Acceptance criteria

- [ ] RULE-07-08. Checks 1-12 pass on MemLog and SqliteLog.
- [ ] RULE-07-08. A is Thin 60 `"2/9"`, B Established 120 `"4/9"` and C Thin 48 `"2/9"`, with place code `"18340530"` for all three and B's `also-b6` `"9927891870"`.
- [ ] RULE-07-08. With the clock in period 5199, A and C roll off and B does not.
- [ ] RULE-07-06. One changed byte of B's blob gives `none-verified` and `blob-altered` for B only, and a hand-edited log gives `log-invalid` for B only.
- [ ] RULE-07-05. B's planted tool tokens are redacted with zero leftovers.
- [ ] RULE-07-06. The export verifies offline.
- [ ] RULE-07-01. CI is green, with the spine in the `rust` and `macos` jobs.

## Verification

From the repository root, at the revision under check:

```sh
cargo test --locked -p pneuma-synth --test spine
cargo run --locked -p pneuma-scan -- deps
cargo mutants -p pneuma-synth
```

`pneuma-scan deps` allows `rusqlite` only as `pneuma-synth`'s dev-dependency, at CER's version with `bundled`.

## Notes

Step F4.7 in [foundation-steps.json](../../../../docs/foundation-steps.json). [Foundation 6.1](../../../../docs/foundation.md#61-the-spine-three-turns) gives the turns and the twelve checks, and [3.3, `pneuma-synth`](../../../../docs/foundation.md#pneuma-synth-tests-only-f4-onward) the format.

The spine stays green from F4.7 on (RULE-07-08). MVP (c), (d) and (p) rest on it in part ([foundation 8.2](../../../../docs/foundation.md#82-mvp-checks)).

CLAIM-07-01 is tested here.

Check 7's place at the core was settled at F4.5 ([E07-T06](E07-T06-thin-recall.md); [recall.md](../../../../docs/contracts/recall.md), reading 1): the query is not refused, it abstains `unknown-place` with no hit and nothing checked. The spine test checks that through the tool, beside `cites: "17"` refused with `cites-above-16`. `crates/pneuma-recall/tests/spine.rs` asks checks 7 to 9 of the state contract's scripted spine log through `recall`, with a stub verifier for check 9; this ticket asks them of the real vault.

## Result

Pending. Ticket verification not run.
