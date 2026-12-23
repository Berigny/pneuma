# Evidence for Epic 54

At 50,000 records the exact index's snapshot is 199,853,717 bytes ([E48-T01](../../epic-48-compact-index/tickets/E48-T01-record-handles.md)). A load added 427,130,880 bytes at its peak, most of it the snapshot held sealed and opened at once ([scale run 50997228538](https://github.com/Berigny/pneuma/actions/runs/50997228538)). On 2026-12-22 the owner set that peak's limit at 512 MB and noted that a lower one means opening the snapshot in pieces, under a new sealed format. The indexes themselves hold 95.3 MB and a load takes 1.27 s at p95, both within Gate C.

The third audit (2026-12-23, section 4.1) models a 10.1 MB snapshot, a 10.2 MB peak and a 97 ms load. None of these is measured here. Its model replaces per-place rows of prime factors, which `ExactIndex` does not hold: the index holds term ids by scope, and `pneuma-exact-index/0` is text that spells a record id in every posting row ([recall contract](../../../../docs/contracts/recall.md)). What carries over is the plan: a compact body, then sealing in pieces, in safe Rust with no memory-mapped file. E54-T01 measures where the bytes are before anything is built.

[Roadmap disposition](../../../roadmap.md#0b-work-from-the-third-audit) · [Design](../../../../docs/design.md) · [Decisions](../../../../docs/decisions.md)

## What would overturn the handoff

A new layout or sealing alters a hit, its order, an explanation or an abstention, an old, cut-off or reordered snapshot is read as good, or a figure comes from a run smaller than 50,000 records. Use the trigger in the [register](../claim-register.yaml). Preserve the finding and record subsequent retests separately.

## Review instructions

Check the owner's decision, the byte-equal recall on the 50,000-record vault, each refusal of a wrong piece, and that the figures come from a scale job that concluded success. Use scripted data in throwaway projects and publish only synthetic fixtures or permitted counts. Add each planned findings file with its implementing ticket.
