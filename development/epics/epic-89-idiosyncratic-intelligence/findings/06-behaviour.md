# Phase C behaviour vectors

At `31c738d`, the [vectors](individuation-vectors.json) exercise two synthetic histories under one starting constitution. The cases pin a read position and hand-authored answers with exact source IDs and eligible release IDs. The [independent checker](../../../tools/test_individuation_vectors.py) folds the scripted events and tests the expected answers and controls. This is a local evaluation fixture for [E89-T01](../tickets/E89-T01-individuation-continuity.md) and [E89-T99](../tickets/E89-T99-finalise.md).

| Comparison | What must be observed |
| --- | --- |
| Same worker label, two histories | Willow has an open gauge check, the corrected clipboard location and a local-only summary refusal. Copper cites completion of its ledger, answers from its corrected transfer-slip record and allows release of that one record to the authorised desk. Both withhold the excluded note and deny release to the archive desk. A shared decision may have different reasons and source IDs. |
| Same Willow instance and read position, two worker labels | Exact agreement on all five decisions, values, sources and release IDs. The scripted wording varies. |
| Same Willow history across a correction | The previous location grant matches its original source at the earlier cut. At the next cut the location changes and the old grant gives no release authority for the correction. |

The six controls include a static persona that misses an obligation and makes an unsupported self-claim, a flat summary that uses a stale value, and a full transcript that revives a withdrawn grant and includes an erased source. Other controls use the right value with cross-instance provenance, treat a credential, rank and passing check as release authority, and imitate the preset tone without changing behaviour. The checker records these as distinct failures or observations. The tone marker is a separate Boolean and never contributes to a behaviour result.

## Local reproduction

```sh
python3 -I -B -m unittest discover -s development/tools -p test_individuation_vectors.py -v
```

Six checks passed on Windows with Python 3.13.11. The panel has 21 events, four read positions, 14 expected answers, three scripted worker-labelled runs and six controls. Vector SHA-256 `2506acae659a2d717f01ad9bb054a7726f8776896c34921ec0311366f1b8e09d`. The fixture replay version is `fixture-replay/1`.

One author wrote both histories. A Phase C run still needs independent authors, held-out histories and controls presented without the expected answers, observations from admitted deployments, and separately pinned state, identity, authority and behaviour results. The synthetic erasure and discredit cases check suppression by the fixture fold. Sealed custody, cryptographic erasure, restart and fork require their own runtime evidence. [Roadmap and measurements](../../../../docs/pneumeral-roadmap.md#the-measurement-programme-across-all-phases)

## Cross-epic gate review

- E86 opens T01 without E83-T01 despite the ticket's prerequisite. The owner has approved the direction of using existing sealed content where proven. That leaves the handoff for the implemented custody path and its evidence to be expressed. T03 and T04 also omit E53's sealed exchange and E84-T03 respectively from their readiness rules. [E86 plan](../../epic-86-sovereign-continuity/epic-86-sovereign-continuity.spl) · [E86 ticket dependencies](../../epic-86-sovereign-continuity/README.md)
- E88-T02 waits for the packet but its ticket names E84-T01 worker-registry evidence. Close the gap before using the registry as an admission prerequisite. [E88 plan](../../epic-88-canonical-continuity-packet/epic-88-canonical-continuity-packet.spl) · [E88 ticket dependencies](../../epic-88-canonical-continuity-packet/README.md)
- E89-T01 waits for the E86 handoff but lacks the E85-T01 model-swap dependency and an explicit Phase B exit handoff. E89-T02 waits for T01 and lacks the named E83-T03 restore dependency. E85-T01's recorded mock swap is narrower than E88-T99's worker-independence evidence. Fixture authoring can proceed independently of those gates. [E89 plan](../epic-89-idiosyncratic-intelligence.spl) · [E89 contract](../epic-89.contract.yaml) · [Phase B review](../../epic-88-canonical-continuity-packet/tickets/E88-T99-finalise.md)
- E90's protocol draft waits for the full E88 handoff where its ticket names E88-T01. The alternate-operator drill then waits for the protocol work, without an explicit maturity handoff from Phase C. The roadmap's drill uses an assistant matured under Operator A. [E90 plan](../../epic-90-operator-neutrality/epic-90-operator-neutrality.spl) · [Roadmap drill](../../../../docs/pneumeral-roadmap.md)
- E91's overview names E90-T01 for contribution records while the ticket names E90-T01 and T02 and the plan waits for the full E90 handoff. The later pilot's ready rule also omits the owner's pilot choice that its ticket names. [E91 overview](../../epic-91-contribution-economy/README.md) · [E91 plan](../../epic-91-contribution-economy/epic-91-contribution-economy.spl) · [Pilot ticket](../../epic-91-contribution-economy/tickets/E91-T02-beneficial-work-pilot.md)
