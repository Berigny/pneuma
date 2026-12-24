# E57-T01 · Decide which borrowed patterns to try

## Record

```record
trace = "ticket-walk/0"
subject = "task:patterns-decision"
context = "epic-57"
goal = "Third audit section 2. Decide which patterns from the other tool to try, and on what terms."
commit = "9e8af4cd6f2843895e78992de0d377faabf52318"
path = ["0", "O", "X", "1", "2", "O", "X", "3", "4", "O", "X", "5", "6", "O", "X", "7"]

[[claim]]
id = "rule-57-01"
says = "The owner's decision says which of the three patterns to try and whether a build may leave the similarity model out, that nothing is copied from or linked to the other tool, whose licence the ticket confirms first, and that the rule engine keeps reporting an unresolved conflict as undecided."
artifacts = [
  { path = "docs/decisions.md", section = "The third audit's epics go ahead", sha256 = "3eec1445502cc3f56abbfdb01dee4dd27c21da2bc60e543298d4eff44b7a110d" },
  { path = "docs/decisions.md", section = "Every build keeps the similarity model, for now", sha256 = "7dbea94d62b2c299aeff4ffe171686076b2785ec1014d349c19dd5eb5394bb82" }
]
captured = [
  { run = "51472606252", job = "scan" },
  { run = "51472606252", job = "vectors" }
]
```

## Summary

**Role** reviewer. **Depends on** none.

**Origin** Third audit section 2. Read the [contract](../epic-57.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Confirm the other tool's licence from its own repository. Whatever it is, work from public descriptions only and read none of its source.
2. Put the three patterns and the fourth question to the owner, with what each would touch: E21's comparison, a tool result or the viewer, and the engine's checks.
3. Record the decision and assert `borrowed-patterns-approved` once it is in `docs/decisions.md`.

## Acceptance criteria

- [x] RULE-57-01. The owner's decision says which of the three patterns to try and whether a build may leave the similarity model out, that nothing is copied from or linked to the other tool, whose licence the ticket confirms first, and that the rule engine keeps reporting an unresolved conflict as undecided.

## Verification

```sh
hence query explain ready-patterns-decision development/epics/epic-57-borrowed-patterns/epic-57-borrowed-patterns.spl
hence task assert '(given borrowed-patterns-approved)' development/epics/epic-57-borrowed-patterns/epic-57-borrowed-patterns.spl --agent reviewer --task patterns-decision
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before putting the question. Record the owner's words in `docs/decisions.md` and pin this record at the commit that adds them. A decision is not evidence that anything works: the tickets it unblocks carry that.

## Result

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.

**Closed on 2026-12-24 at `9e8af4c`**, the commit of [pull request 72](https://github.com/Berigny/pneuma/pull/72) that adds the owner's last answer, which main takes by a merge commit. In CI run [51472606252](https://github.com/Berigny/pneuma/actions/runs/51472606252) at that commit the `scan` job checked the words of the decisions and the `vectors` job walked Epic 57's plan and records; both passed. No job can check what the owner decided; that is read in the two sections of the decisions the record now pins, one each, in place of the whole file: all three patterns tried as spikes written afresh, nothing copied from or linked to the other tool, an unresolved conflict still reported as undecided, and every build keeping the similarity model for now. The other tool's licence was read from its own pages, not from its repository's licence files.

**Decided in part, not closed (2026-12-23).** The owner said to go ahead with the new epics ([decisions](../../../../docs/decisions.md#the-third-audits-epics-go-ahead)). It is read as: all three patterns may be tried as spikes, written afresh. `borrowed-patterns-approved` is asserted. The other tool's own pages give AGPL-3.0 for the tool and LGPL-3.0-or-later for its rule engine, read on 2026-12-23; its repository pages could not be read, so the licence files themselves are unconfirmed. Whether a build may leave the similarity model out is not decided. The record is pinned once a CI run passes at the commit that adds the decision.

**The similarity model is decided (2026-12-24).** Asked whether a build may leave the similarity model out and use the term fingerprint in its place, the owner answered no, for now ([decisions](../../../../docs/decisions.md#every-build-keeps-the-similarity-model-for-now)). Every build keeps the model. Nothing of this ticket is left undecided. The other tool's licence stands as read from its own pages on 2026-12-23; its repository's licence files were not read, and nothing of the tool is copied, linked or read whatever they say.
