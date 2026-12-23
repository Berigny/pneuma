# E52-T01 · Propose the lasting-facts prototypes from the first run

## Record

```record
trace = "ticket-walk/0"
subject = "task:facts-proposal"
context = "epic-52"
goal = "E47-T03's findings and second audit sections 4 and 5. Propose the lasting-facts prototypes from the first run."
commit = "0b92bf2043a3ceb9f4b29a5adc6dd25aad0e8cd0"
path = ["0", "O", "X", "1", "2", "O", "X", "3", "4", "O", "X", "5", "6", "O", "X", "7"]

[[claim]]
id = "rule-52-01"
says = "A written proposal routes every finding of E47-T03 to a prototype, a ticket or a decision, ties each prototype to a finding, and the owner's decision records which go ahead and their limits."
artifacts = [
  { path = "development/epics/epic-52-lasting-facts/findings/01-proposal.md", sha256 = "0874435c63ae3593ff273b50455530061b9f54c4c524026068adbe43faf82723" },
  { path = "docs/decisions.md", section = "Lasting facts: which prototypes go ahead", sha256 = "99952c279f1d12c3b9e570a4fdd2f7561f1608b0a79e5a95c43677a0cc5b8e74" }
]
captured = [
  { run = "51240935804", job = "scan" },
  { run = "51240935804", job = "vectors" }
]
```

## Summary

**Role** reviewer. **Depends on** E47-T03 accepted.

**Origin** E47-T03's findings and second audit sections 4 and 5. Read the [contract](../epic-52.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Write `findings/01-proposal.md` from E47-T03's findings.
2. Record the owner's decision and assert `lasting-facts-approved` once it is in `docs/decisions.md`.

## Acceptance criteria

- [x] RULE-52-01. A written proposal routes every finding of E47-T03 to a prototype, a ticket or a decision, ties each prototype to a finding, and the owner's decision records which go ahead and their limits.

## Verification

```sh
hence query explain ready-facts-proposal development/epics/epic-52-lasting-facts/epic-52-lasting-facts.spl
hence task assert '(given lasting-facts-approved)' development/epics/epic-52-lasting-facts/epic-52-lasting-facts.spl --agent reviewer --task facts-proposal
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before putting the question. Record the owner's words in `docs/decisions.md` and pin this record at the commit that adds them. A decision is not evidence that anything works: the tickets it unblocks carry that.

## Result

**Closed on 2026-12-23 at `0b92bf2`**, the first commit of [PR #58](https://github.com/Berigny/pneuma/pull/58), which main takes by a merge commit. CI run [51240935804](https://github.com/Berigny/pneuma/actions/runs/51240935804) at that commit passed. Its `scan` job checked the words of the proposal and the decision, and its `vectors` job walked Epic 52's plan and records. No job can check that the proposal routes every finding; that is read in the two documents pinned above. The owner chose this run over main's own, [51192616398](https://github.com/Berigny/pneuma/actions/runs/51192616398) at `66e9389`, whose macOS job was cancelled each time for want of a runner while its other jobs passed. Both documents are the same at the two commits. The decision's section is pinned alone, so that later entries in the log do not reopen this ticket.

**What would reverse it.** A finding of E47-T03 with no prototype, ticket or decision, or a prototype that goes ahead outside the owner's limits.

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.

**Proposal written, waiting on the owner (2026-12-22).** [Finding 01](../findings/01-proposal.md) accounts for all 695 of the first run's misses at `74e9b75`, routes each finding to a prototype, a ticket or a decision, proposes a new prototype, E52-T08 (prompt pairs), from the owner's direction that a prompt and its reply need a direct relationship and the prompt is minted too, and asks six questions.

**Decided (2026-12-23).** The owner accepted all six recommendations ([decisions](../../../../docs/decisions.md#lasting-facts-which-prototypes-go-ahead)). E52-T08 is in the plan, E15-T01 has the taint-label criterion, and RULE-52-01 now says that every finding is routed. `lasting-facts-approved` is asserted. One figure in the proposal was corrected: serving Collapsed pastes could answer up to 18% of all probes, which is 28% of the misses.
