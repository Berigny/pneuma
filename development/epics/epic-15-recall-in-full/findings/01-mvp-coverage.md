# Finding 01 · F9 delivers recall's MVP checks with synthetic clients and the test model

- **Kind** Fact from the plan's MVP table and work list.
- **Checked** 2026-12-08, pneuma at `665f331a000b2d6a1a6dbe2ff657c97d61706f1d`.
- **Bears on** E15-T01 to E15-T04, RULE-15-02 to RULE-15-06 and CLAIM-15-01 to CLAIM-15-03.

## What was checked

- The MVP checks in [foundation 8.2](../../../../docs/foundation.md#82-mvp-checks).
- Milestone F9 in [foundation 7.1](../../../../docs/foundation.md#71-milestones-and-steps), and steps F9.1a to F9.3 in [foundation-steps.json](../../../../docs/foundation-steps.json).
- "Recall", the harness and "Views" in [foundation 5.10](../../../../docs/foundation.md#510-pneuma-similar-pneuma-recall-pneuma-idle-pneuma-verify).

## What was found

| MVP check | Where F9 shows it |
|---|---|
| (a) A decision is recalled in another client, verified | `two-clients` with two synthetic clients and a widened scope ([E15-T03](../tickets/E15-T03-get-brief-and-two-clients.md)). Real clients wait for the app ([E29-T02](../../epic-29-first-slice-acceptance/tickets/E29-T02-cross-client-checks.md)). |
| (d) A hand-edited log fails verify; recall abstains | Spine checks 10 and 11 at F4.7, then again with the full exact half ([E15-T01](../tickets/E15-T01-exact-half.md)). |
| (i) Recall abstains on no match and matches a term in 75% of records | Abstain vectors, and a term present in 75% of a synthetic vault ([E15-T01](../tickets/E15-T01-exact-half.md)). |
| (m) Tainted turns stay out of the brief | F8.1c's taint sources, the exact half at F9.1a and the brief at F9.2 ([E15-T01](../tickets/E15-T01-exact-half.md) and [E15-T03](../tickets/E15-T03-get-brief-and-two-clients.md)). |
| (n) No term id is a category prime | `TermId` has no integer conversion, the primes check, and a property over every term id ([E15-T01](../tickets/E15-T01-exact-half.md)). |
| (o) Similarity results are labelled inferred and change no record, place or grade | No dependency path to the deciding crates, and runs that leave the state unchanged ([E15-T02](../tickets/E15-T02-similarity-half.md)). |
| (r) On one machine, the same query, index and model return the same inferred list | With the test model ([E15-T02](../tickets/E15-T02-similarity-half.md)). The real model waits ([E29-T04](../../epic-29-first-slice-acceptance/tickets/E29-T04-real-model-check.md)). |
| (v) An abstaining recall with `inferred[]` entries returns empty `hits[]`, its reason and the notice | Recall vectors ([E15-T02](../tickets/E15-T02-similarity-half.md)). |
| (b) and (w), the read side | `lineage` beside each target at F9.3 ([E15-T04](../tickets/E15-T04-views.md)), and taint scenarios on the read side at F9.2 ([E15-T03](../tickets/E15-T03-get-brief-and-two-clients.md)). |

## Consequence

F9 closes eight MVP checks in CI, two of them in part: (a) with synthetic clients only, and (r) with the test model only. Their other halves are first-slice checks on the app ([Epic 17, finding 02](../../epic-17-freeze-and-hardening/findings/02-mvp-suite-scope.md)).
