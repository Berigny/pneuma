# E52-T01 · Propose the lasting-facts prototypes from the first run

## Record

```record
trace = "ticket-walk/0"
subject = "task:facts-proposal"
context = "epic-52"
goal = "E47-T03's findings and second audit sections 4 and 5. Propose the lasting-facts prototypes from the first run."
path = ["0", "O", "X", "1", "2", "O", "X", "3", "4", "O", "X", "5", "6", "O", "X", "7"]

[[claim]]
id = "rule-52-01"
says = "A written proposal routes every finding of E47-T03 to a prototype, a ticket or a decision, ties each prototype to a finding, and the owner's decision records which go ahead and their limits."
artifacts = [
  { path = "development/epics/epic-52-lasting-facts/findings/01-proposal.md" },
  { path = "docs/decisions.md" }
]
```

## Summary

**Role** reviewer. **Depends on** E47-T03 accepted.

**Origin** E47-T03's findings and second audit sections 4 and 5. Read the [contract](../epic-52.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Write `findings/01-proposal.md` from E47-T03's findings.
2. Record the owner's decision and assert `lasting-facts-approved` once it is in `docs/decisions.md`.

## Acceptance criteria

- [ ] RULE-52-01. A written proposal routes every finding of E47-T03 to a prototype, a ticket or a decision, ties each prototype to a finding, and the owner's decision records which go ahead and their limits.

## Verification

```sh
hence query explain ready-facts-proposal development/epics/epic-52-lasting-facts/epic-52-lasting-facts.spl
hence task assert '(given lasting-facts-approved)' development/epics/epic-52-lasting-facts/epic-52-lasting-facts.spl --agent reviewer --task facts-proposal
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before putting the question. Record the owner's words in `docs/decisions.md` and pin this record at the commit that adds them. A decision is not evidence that anything works: the tickets it unblocks carry that.

## Result

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.

**Proposal written, waiting on the owner (2026-12-22).** [Finding 01](../findings/01-proposal.md) accounts for all 695 of the first run's misses at `74e9b75`, routes each finding to a prototype, a ticket or a decision, proposes a new prototype, E52-T08 (prompt pairs), from the owner's direction that a prompt and its reply need a direct relationship and the prompt is minted too, and asks six questions.

**Decided (2026-12-23).** The owner accepted all six recommendations ([decisions](../../../../docs/decisions.md#lasting-facts-which-prototypes-go-ahead)). E52-T08 is in the plan, E15-T01 has the taint-label criterion, and RULE-52-01 now says that every finding is routed. `lasting-facts-approved` is asserted. One figure in the proposal was corrected: serving Collapsed pastes could answer up to 18% of all probes, which is 28% of the misses. Not closed yet: closing pins the record at a commit whose CI run passed.
