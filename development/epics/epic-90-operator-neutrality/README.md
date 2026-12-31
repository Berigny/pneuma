# Epic 90 · Operator neutrality (Phase D)

Make every operator replaceable: an open, versioned continuity protocol with golden vectors and a verifier, replaceable registries, evaluators, selectors and runtime operators, root custody with the person or their chosen institution, and an alternate-operator drill as the gate.

The [open protocol and conformance suite](tickets/E90-T01-protocol-vectors.md) publishes the specifications and verifier. The [alternate-operator drill](tickets/E90-T02-alternate-operator-drill.md) exports a mature assistant from Operator A and resumes it under an independently implemented Operator B with registry, evaluator, selector and inference providers replaced. The [neutrality review](tickets/E90-T99-finalise.md) requires a second independent implementation to pass before the protocol is called operator-neutral.

[Background](findings/SYNTHESIS.md) · [Contract](epic-90.contract.yaml) · [Claim register](claim-register.yaml) · [Plan](epic-90-operator-neutrality.spl)

## Tickets

| Ticket | Role | Depends on | Status |
|---|---|---|---|
| [E90-T01 · Open protocol, golden vectors and verifier](tickets/E90-T01-protocol-vectors.md) | engineer | E88-T01 | Planned |
| [E90-T02 · Alternate-operator drill](tickets/E90-T02-alternate-operator-drill.md) | engineer | E90-T01, E86-T03 | Planned |
| [E90-T99 · Operator-neutrality review](tickets/E90-T99-finalise.md) | reviewer | E90-T01, E90-T02 | Planned |
