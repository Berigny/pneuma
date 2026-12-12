# Finding 01 · The plans already run on pneuma's engine

- **Kind** Design and first implementation, 2026-12-12, on `0f87cbc` with the day's changes uncommitted.
- **Asked** The owner asked for a test that practises what the design preaches: the code and defeasible logic that plan the epics should be pneuma's own, using the constraint and adaptation structure of the subject walk, with record blocks written in the tickets.

## What was found

1. **Hence SPL is close to pneuma's rule language.** Its plans use given facts, defaults, a few negative defaults and outranking pairs, all over 0-ary literals. Every form in the 38 plans translates:
   - `given` is a checked fact;
   - `normally` is a default rule;
   - a negative default is an overturn condition on the defaults that do not outrank it.
   
   The plans have no strict rules, no defeaters, no variables and no negative body literals.
2. **The two engines agree.** On all 38 plans, the positive literals Hence concludes are exactly what pneuma's reference engine holds. The one obstacle was name length: Hence writes propagation labels longer than pneuma's 64-character limit, and those now get a stable id from their hash.
3. **pneuma needs no counterpart for Hence's pending defaults.** Hence needs `r-pending-FACT` defaults so that strict validation knows every literal is false until it is recorded. pneuma never takes absence as falsity, so those rules translate to overturn conditions with no target and are dropped. This is the closed-world gap that design 9 and the proposal name, seen in our own plans.
4. **Our own ticket Results do not meet our own rule.** Every Result's "checks pass" line is a report a model ran and typed. Under the decision of 2026-12-12 (captured runs only) it supports nothing. A ticket's pinned artifacts are checked facts, read by plain code, so a closed ticket is at best defeasibly warranted. No ticket in this repository is strictly established until CI captures its checks (E42-T03).
5. **Pinning makes drift visible.** Before its record was pinned, each of E41-T01 to T04 was `unknown` against a plan that said completed, which is the `revisit` notice. After pinning, each is defeasibly warranted. Any later change to a pinned file overturns the claim it supports.

## Constraint and adaptation in the walk

| Pass | Constraint (O) | Adaptation (X) |
|---|---|---|
| First | The plan's dependencies have completed (`ready-TASK` from the pneuma run) | Work proceeds by default, unless the plan propagates `upstream-blocked-TASK` |
| Second | Each pinned artifact is present and unchanged, read by plain code | Each claim holds by default, unless an artifact changed or is missing or the claim is disputed |

A fixed rule from matching artifacts and a CI-captured check would make a claim strictly established; nothing asserts the captured fact yet.

## Conditions

- **S01.** Hence stays the authority; pneuma's engine is a second reading that must agree, and is never bent to fit.
- **S02.** No status is written by hand; the engine derives it.
- **S03.** `plan_walk` runs on the Python reference now. The Rust crate and a CI job follow (E42-T04); CI cannot run Hence, so CI checks the records and the translation's checker, and agreement with Hence is checked on the owner's Mac.
- **S04.** The ticket kind is a placeholder until Epic 34's kind process opens it (E42-T05).
