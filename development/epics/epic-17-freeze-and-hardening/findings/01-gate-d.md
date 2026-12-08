# Finding 01 · pneuma/0 is hashed into every record id, so gate D freezes it

- **Kind** Fact from the plan's gates and risks, the design and the decision record.
- **Checked** 2026-12-08, pneuma at `665f331a000b2d6a1a6dbe2ff657c97d61706f1d`, and origin/main at `7da99aa`, which `665f331` and the F3 work past it did not then hold.
- **Bears on** E17-T01, RULE-17-02, RULE-17-03, RULE-17-07 and CLAIM-17-01.

## What was checked

- Gate D in [foundation 7.2](../../../../docs/foundation.md#72-gates), and risk 8 in [7.3](../../../../docs/foundation.md#73-risk-register).
- [Design 12, "Decided"](../../../../docs/design.md#decided), the row on the name.
- The [profile crate contract](../../../../docs/contracts/profile.md): its file table and section 1 on `schema.hash`.
- Questions 2 and 5 in [foundation 12](../../../../docs/foundation.md#12-open-questions-for-the-owner), and [docs/decisions.md](../../../../docs/decisions.md#defaults-taken), 2026-12-07.
- The git log of origin/main past the checked revision, read only.

## What was found

| Source | What it says |
|---|---|
| Design 12, "Decided" | `pneuma/0` keys the profile data in every record, and so is hashed into every record id. |
| profile.md | Each record's `schema.hash` is the SHA-256 of its kind's file, `schemas/pneuma/<kind>@1.json`. |
| Risk 8, foundation 7.3 | The profile freezes wrong. Retired at the F2 draft and F11.1. Before gate D, change freely; after it, a new profile version. |
| Gate D, foundation 7.2 | Holds if the profile's kinds, fields and schema hashes are frozen and every vector passes in Rust, Python and Node. |
| Question 2, decisions.md 2026-12-07 | The 22 kinds, one `schema.ref` and lane per kind, `@1` versions, ASCII-only profile data and decimal strings for every number. The plan's default, taken for F2.1 and frozen at gate D. |
| Question 5, origin/main at `71efc6f` | The sixth grade reading is the owner's decision there, on origin/main (`7da99aa`), which `665f331` and the F3 work past it did not then hold. The other readings are the plan's defaults. |

## Consequence

A shape change after gate D is a new profile version, and every record id written under the old one keeps its hash. So the owner's review of the kinds, field names and readings comes before the freeze, and so do the open shape questions of earlier steps: the session of model-written records (F8.3) and a fall named `demoted` (F10.3). The review is recorded in `docs/decisions.md` outside F11.1's acceptance (RULE-17-07).

## Since then

The merge `7af4f68` brought `71efc6f` and `7da99aa` into the F3 work and was pushed to main on 2026-12-08; CI run 48001745889 at `7af4f68` passed 10 of 10 jobs. Question 5's sixth reading is the owner's decision in main. The owner's review of question 2 and of the other readings is still to come before gate D. The state crate contract now leaves two more shape questions for gate D: a batch marker in the profile (reading 1) and a kind for a place decision (reading 29). Both are settled before the freeze.
