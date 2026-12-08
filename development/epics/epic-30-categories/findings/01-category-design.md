# Finding 01 · How a new category earns primes

- **Kind** Fact from the design's category section and its open items.
- **Checked** 2026-12-08, pneuma at `665f331a000b2d6a1a6dbe2ff657c97d61706f1d`.
- **Bears on** E30-T01 to E30-T04, RULE-30-01 to RULE-30-03 and CLAIM-30-01.

## What was checked

- [Design 8](../../../../docs/design.md#8-how-a-new-category-earns-primes): eligibility, the distinctness test, the four outcomes, reasoned rules and the [category tools](../../../../docs/design.md#category-tools).
- [Design 9](../../../../docs/design.md#what-it-decides): the three phase-2 rows of the decisions table, and [inference proposes, determinism confirms](../../../../docs/design.md#inference-proposes-determinism-confirms).
- [Design 12](../../../../docs/design.md#still-to-decide), items 4, 10 and 11.
- [Foundation 11](../../../../docs/foundation.md#11-deferred): what the foundation leaves ready for categories.

## What was found

| Part | What the documents say |
|---|---|
| Who decides | Models propose through `open_category`, the app checks, and the person picks every outcome in the app. No rule opens or retires a category. |
| Eligibility | A pair needs 6 records evidencing both modes, 3 sessions and 2 days, and a trio 7, 3 and 2. Only evidence a model cannot write counts. A refusal lists every reason that applies. |
| Distinctness | Tested on definition and records, never on name. The starting bands, 4/5 and 1/5 as whole counts, are uncalibrated (design 12 item 4). |
| Outcomes | Same as X, refinement of X, partial overlap, or mutually exclusive. Only a refinement or an exclusive outcome takes new primes. |
| Reasoned rule | Each decision is an evidence/0 record with its overturn condition, kept as a default rule. The idle pass tells the person when a condition holds, and the notice changes nothing by itself. |
| Budgets | One proposal a day, three pending, two renames in 30 days, a 30-day cooldown, twelve categories beyond the modes, 26 slots per parent and depth 3. What the twelve counts, and whether a refusal uses budget, are open (design 12 item 10). |
| Motion and Measurements | No default place reaches them, so their pairs and trios need the person's own placements until design 12 item 11 is decided. |
| Ready in the foundation | `Open` as a place input passed as `Open::none()`, the overlap bands as whole-count facts, and compiled-in sets with their hashes, written to the vault as rule-set records. |

Design 12 item 4 asks for the bands on real overlaps, and foundation 11 adds a two-language case that needs a model reading both languages. [AGENTS.md](../../../../AGENTS.md#data) allows only synthetic data in tests, so how real overlaps are read without committing them is for the owner to settle before E30-T04.

## Consequence

E30-T01 adds the tools within the budgets, E30-T02 writes the three phase-2 sets, E30-T03 builds `Open` and loads the sets from the vault, and E30-T04 calibrates the bands as a new rule version. [E30-T01](../tickets/E30-T01-category-claims.md) · [E30-T02](../tickets/E30-T02-category-rule-sets.md) · [E30-T03](../tickets/E30-T03-logged-open-and-loaded-sets.md) · [E30-T04](../tickets/E30-T04-distinctness-calibration.md)
