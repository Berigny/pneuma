# Evidence for Epic 52

The second audit (2026-12-21, sections 4 and 5) proposes a derived fact layer over stored records, facts with valid time and record time in the rule engine, two classes of durability, a budgeted `brief://` and a paraphrase bridge. Its results come from its own prototype and are not reproduced here.

Each touches something the design fixes: E14-T05's model-written records stay at Thin at most, design section 5's decay, `brief://` in section 7, and the two shipped engine versions. So this epic builds candidates in a spike and measures them with Epic 47 before any of them is proposed for the product. Similarity still only proposes: the rules confirm every fact the bridge returns.

The audit's claim that resolving facts over time stays linear and order-independent is tested in E52-T03 by replaying every order of the same events.

[Roadmap disposition](../../../roadmap.md#0-priority-work-from-the-second-audit) · [Design](../../../../docs/design.md) · [Decisions](../../../../docs/decisions.md)

## What would overturn the handoff

A prototype changes stored bytes, lets similarity admit a fact, lets a tainted, withdrawn or erased record support a fact, or gives a result that cannot be replayed from the log. Use the trigger in the [register](../claim-register.yaml). Preserve the finding and record subsequent retests separately.

## Review instructions

Each prototype has its tests and its measured effect on the Epic 47 measures, and the owner has a recorded decision on which move to the product, with the epic and version change each needs. Use scripted data in throwaway projects and publish only synthetic fixtures or permitted counts. Add each planned findings file with its implementing ticket.
