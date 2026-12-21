# Evidence for Epic 48

The last full scale run, at `fa99c75`, measured resident index memory at 441,995,264 bytes against Gate C's 300,000,000 ([after the fold](../../epic-09-scale-and-gate-c/findings/04-after-the-fold.md)). Every other measure it reached was within its limit.

The cause is in the code: `ExactIndex` holds `BTreeMap<Scope, BTreeMap<TermId, BTreeSet<RecordId>>>`, so every posting carries its own copy of a record id. The second audit (2026-12-21, section 2) reaches the same cause and models a flat layout at about 40 MB. Its starting points (2k, 4k and 8k readings) and every figure after them are modelled, not measured here; this epic measures.

The audit's 8-bit similarity vectors belong to E21 (design section 12, item 3), not here. Its safe-Rust constraint holds: no memory-mapped files under `unsafe_code = "forbid"`.

[Roadmap disposition](../../../roadmap.md#0-priority-work-from-the-second-audit) · [Design](../../../../docs/design.md) · [Decisions](../../../../docs/decisions.md)

## What would overturn the handoff

A layout change alters a hit, its order, an explanation or an abstention, an older snapshot is misread, or the memory figure comes from a smaller run. Use the trigger in the [register](../claim-register.yaml). Preserve the finding and record subsequent retests separately.

## Review instructions

The scale job at 50,000 records reports index memory at most 300 MB, recall's hits, order, explanations and abstentions are byte-equal to the current index on the same vault, and the snapshot loads within 2 s. Use scripted data in throwaway projects and publish only synthetic fixtures or permitted counts. Add each planned findings file with its implementing ticket.
