# E54-T02 · Decide on a new snapshot format and a load's limit

## Record

```record
trace = "ticket-walk/0"
subject = "task:snapshot-format-decision"
context = "epic-54"
goal = "Third audit section 4.1 and the decision of 2026-12-22 on a load's memory. Decide whether the index's snapshot gets a new sealed format."
commit = "1e07b4281294cd64ec21b189a7e5f82a619645cb"
path = ["0", "O", "X", "1", "2", "O", "X", "3", "4", "O", "X", "5", "6", "O", "X", "7"]

[[claim]]
id = "rule-54-02"
says = "The owner's decision says whether the index's sealed snapshot gets a new format read in pieces, what happens to a snapshot in the old format, and the limit for the memory a load may add."
artifacts = [
  { path = "docs/decisions.md", section = "The third audit's epics go ahead", sha256 = "3eec1445502cc3f56abbfdb01dee4dd27c21da2bc60e543298d4eff44b7a110d" },
  { path = "docs/decisions.md", section = "Five answers on the third audit's work", sha256 = "ba53d8f0dca90d2c825e3a3d7e66dbc460c9e9c60ee9c918f81dd97a0c072915" }
]
captured = [
  { run = "51448184441", job = "scan" },
  { run = "51448184441", job = "vectors" }
]
```

## Summary

**Role** reviewer. **Depends on** [E54-T01](E54-T01-snapshot-parts.md).

**Origin** Third audit section 4.1 and the decision of 2026-12-22 on a load's memory. Read the [contract](../epic-54.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Put E54-T01's figures to the owner with the options: keep the 512 MB limit and the present format; a compact body alone; or a compact body sealed in pieces. Say what each costs: a new derived format, its vectors, and a rebuild of each vault's snapshot at its first open.
2. Record the decision and assert `snapshot-format-approved` once it is in `docs/decisions.md`.

## Acceptance criteria

- [x] RULE-54-02. The owner's decision says whether the index's sealed snapshot gets a new format read in pieces, what happens to a snapshot in the old format, and the limit for the memory a load may add.

## Verification

```sh
hence query explain ready-snapshot-format-decision development/epics/epic-54-snapshot-in-pieces/epic-54-snapshot-in-pieces.spl
hence task assert '(given snapshot-format-approved)' development/epics/epic-54-snapshot-in-pieces/epic-54-snapshot-in-pieces.spl --agent reviewer --task snapshot-format-decision
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before putting the question. Record the owner's words in `docs/decisions.md` and pin this record at the commit that adds them. A decision is not evidence that anything works: the tickets it unblocks carry that.

## Result

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.

**Closed on 2026-12-24 at `1e07b42`**, the merge commit on main that holds both of the owner's answers. CI run [51448184441](https://github.com/Berigny/pneuma/actions/runs/51448184441) at that commit passed in every job. Its `scan` job checked the words of the two decisions, and its `vectors` job walked Epic 54's plan and records. No job can check what the owner decided; that is read in the two sections of the decisions the record now pins, one each, in place of the whole file: a new format read in pieces, an old snapshot rebuilt, and 256 MB as the most a load may add. E54-T01 closed the same day.

**Decided, not closed (2026-12-23).** The owner said to go ahead with the new epics ([decisions](../../../../docs/decisions.md#the-third-audits-epics-go-ahead)). It is read as: a compact body sealed in pieces under new format ids, an old snapshot rebuilt, and the 512 MB limit kept until the new format's figures are in. `snapshot-format-approved` is asserted. The answer came before E54-T01's figures, which this ticket was to put to the owner; they are still measured before anything is built. The record is pinned once a CI run passes at the commit that adds the decision.

**Figures put to the owner (2026-12-24).** [Finding 01](../findings/01-snapshot-parts.md) and the Result of [E54-T03](E54-T03-compact-body.md) give them: the compact form alone took a load's peak from 440.0 MB to 183.8 MB at 50,000 records. The sealed form read in pieces is not built, for the reasons in [E54-T04](E54-T04-sealed-pieces.md), and waits for the owner's word. A lower limit than 512 MB is now within reach and is the owner's to set.

**The limit and the sealed form, decided (2026-12-24).** With those figures the owner set the most a load may add to 256 MB in place of 512 MB, and asked for the sealed form read in pieces to be built all the same ([decisions](../../../../docs/decisions.md#five-answers-on-the-third-audits-work)). Nothing of this ticket is left undecided.
