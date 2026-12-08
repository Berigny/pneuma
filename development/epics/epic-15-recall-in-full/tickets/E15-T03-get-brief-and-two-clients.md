# E15-T03 · F9.2 get, brief, why, the known-and-unknown harness and two clients

## Summary

**Role** engineer. **Target** `get`, the brief and `why` in `pneuma-recall`, the known-and-unknown harness in `pneuma-synth`, and `crates/pneuma-synth/scenarios/two-clients.json`. **Depends on** [E15-T02](E15-T02-similarity-half.md).

## Tasks

1. Build `get`, which gives withheld or absent with a `why_not`.
2. Build the brief: the session's own last turns plus the top hits of an implied recall over the same scope and skips, untainted only, within a fixed size. It writes a use fact as `get` does.
3. Render `why` tokens through one fixed template, with no free text and no query text.
4. Build the known-and-unknown harness over seeded pseudo-words, with lengths 4, 8, 16 and 32 and seeds 193, 42 and 7, and exact counts for the present, absent and borderline classes.
5. Write `two-clients`: a decision written under one synthetic client and recalled, verified, by another with a widened scope, and a tainted hit that taints its turn and stays out of `inferred[]` and the brief.
6. Record question 16's default, or the owner's choice.

## Acceptance criteria

- [ ] RULE-15-05. MVP (a) with synthetic clients: `two-clients` passes on MemLog and SqliteLog.
- [ ] RULE-15-05. The read side of MVP (w): a tainted hit taints the turn that receives it and stays out of `inferred[]` and the brief.
- [ ] RULE-15-02. The harness reports exact counts per class as foundation 5.10 states, and fails on any count off them.
- [ ] RULE-15-01. Zero unexplained mutants, CI is green, and question 16's default is recorded in `docs/decisions.md`.

## Verification

From the repository root, at the revision under check:

```sh
python3 -B tools/make_recall_vectors.py --check
cargo test --locked -p pneuma-recall
cargo test --locked -p pneuma-synth
cargo mutants -p pneuma-recall
```

Record the revision, the results and the CI run on GitHub Actions in the Result. Then, on the owner's Mac, from the repository root: `HENCE_AGENT=engineer hence task complete get-brief-and-two-clients development/epics/epic-15-recall-in-full/epic-15-recall-in-full.spl --agent engineer`.

## Notes

Step F9.2 in [foundation-steps.json](../../../../docs/foundation-steps.json). [Foundation 3.3, `pneuma-recall`](../../../../docs/foundation.md#pneuma-recall-f4-thin-f9), "Brief", the known-and-unknown harness in [5.10](../../../../docs/foundation.md#510-pneuma-similar-pneuma-recall-pneuma-idle-pneuma-verify), and the scenario in [6.2](../../../../docs/foundation.md#62-later-scenarios).

Question 16 in [foundation 12](../../../../docs/foundation.md#12-open-questions-for-the-owner) is an open item of this epic ([finding 02](../findings/02-open-questions.md)).

The harness scores each class with exact counts, not rates. Present: the one record holding every query term is the first hit. Absent: every query abstains `unknown-terms`. Borderline: a partial match names how many terms matched and is never an abstention, and a paraphrase abstains while anything similar stays in `inferred[]`.

MVP (a) with real clients waits for the app ([E29-T02](../../epic-29-first-slice-acceptance/tickets/E29-T02-cross-client-checks.md)).

## Result

Pending. Ticket verification not run.
