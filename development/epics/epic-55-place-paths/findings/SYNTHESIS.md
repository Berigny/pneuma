# Evidence for Epic 55

`pneuma-depth` codes a place's path as z = x1 + 29 × x2 + 841 × x3 and gives the shared depth of two paths: the leading slots they share ([design](../../../../docs/design.md), section 7). `near` orders hits by it. Nothing yet filters by place: the thin index holds term ids by scope, and `place`, `includes` and `near` arrive with recall in full (E15-T01).

The third audit (2026-12-23, sections 3, 4.1, 4.2 and 4.5) proposes three additions and three limits. Its arithmetic was recomputed on 2026-12-23 and holds:

- **One number per path.** Under 841 × x1 + 29 × x2 + x3 a place and everything under it are one range. All 12,831,156 pairs of a place that can hold kinds and a path agree with the slot-by-slot answer. It is the paths in dictionary order.
- **Steps between two places.** In one block, 237,627 pairs of places share depth 1. Of these 26 are a place and its own kind, 1 step apart, and 219,700 are cousins, 4 steps apart. 200,000 sampled sets of four paths met the four-point rule of a tree.
- **Limits.** Reducing the 11 exact grade products modulo 29^4 reverses 26 of their 55 pairs, so a grade is compared as a fraction. The audit's table of block pairs, where a prime divides the difference of two unrelated codes more often than that of two related ones, is recomputed by E55-T03.

What does not hold: the saving it gives for a range, 18 to 54 times, is against per-place rows of prime factors that no index here holds. Its four bands for an inferred list's spread separated a generator built to separate them. Both are measured before anything is claimed. The finer order changes which of two tied hits comes first, so it is the owner's decision and a new recall version, not a refactor.

[Roadmap disposition](../../../roadmap.md#0b-work-from-the-third-audit) · [Design](../../../../docs/design.md) · [Decisions](../../../../docs/decisions.md)

## What would overturn the handoff

With the switch off a hit or its order changes, a range returns a record the slot-by-slot filter does not, the spread notice reaches a rule, a grade or an abstention, or a difference of record codes is used as a distance. Use the trigger in the [register](../claim-register.yaml). Preserve the finding and record subsequent retests separately.

## Review instructions

Check the every-pair test, the vectors in Python and Rust, that recall is byte-equal with the switch off, and that no rule reads the notice. Use scripted data in throwaway projects and publish only synthetic fixtures or permitted counts. Add each planned findings file with its implementing ticket.
