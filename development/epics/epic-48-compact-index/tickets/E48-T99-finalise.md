# E48-T99 · Finalise and hand off

## Record

```record
trace = "ticket-walk/0"
subject = "task:finalise"
context = "epic-48"
goal = "Epic 48 contract and claim register. Finalise and hand off."
commit = "1f824261dcb75682ed3cd9c41fc03d189e7a792f"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-48-99"
says = "The review accounts for every rule, pin, dependency and overturn condition. The receiving reviewer can reproduce the conclusions and identify any exclusions."
artifacts = [
  { path = "development/epics/epic-48-compact-index/findings/99-review.md", sha256 = "494c20b03154bd6c67fe3226f9574f55fed120ea1fac209ce000f6fb4d78e934" },
  { path = "development/epics/epic-48-compact-index/claim-register.yaml", sha256 = "f8614ddd209c8a3f43a5011b8a4f25dcd10cb9fd3db9fb9ca429539c402df8ab" },
  { path = "development/epics/epic-48-compact-index/epic-48.contract.yaml", sha256 = "97d668e03a1a562f7da5c3bc2ca14400e3efdca17d92e88cdc8cebb3969db700" },
  { path = ".github/workflows/ci.yml", sha256 = "d2cfb75a82d95f6b2dce0d5ff5f3186e408972b43f3198956d5693ca1cd52476" },
  { path = "crates/pneuma-synth/src/timing/measures.rs", sha256 = "91bcd2a6b8610ebc0df6e3dc4100cf8b058949d471ba8d344e248d05f3e7870e" }
]
captured = [
  { run = "51483987420", job = "snapshot-recall", test = "pneuma-synth::lib::timing::measures::snapshot_tests::snapshot_recall_matches_rebuild_at_50000_records", report = "fb50d083ac8e47cb46cce2a68126e171f4d117eaea946cdd7f8d20c45703a771" }
]
```

## Summary

**Role** reviewer. **Depends on** [E48-T01](E48-T01-record-handles.md), [E48-T02](E48-T02-compact-postings.md), [E48-T03](E48-T03-compact-snapshot.md).

**Origin** Epic 48 contract and claim register. Read the [contract](../epic-48.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. The scale job at 50,000 records reports index memory at most 300 MB, recall's hits, order, explanations and abstentions are byte-equal to the current index on the same vault, and the snapshot loads within 2 s.
2. Read the linked Results at their pins. Test the overturn condition and record missing checks. Check every contract rule, named test, accepted handoff and current artifact against the candidate. Obtain a passing run for the review evidence.
3. Only then record review facts and completion through Hence. Give E09-T03 the revision, the scale job run and the memory figure for the Gate C rerun. E09-T03 now waits for this handoff. The receiving reviewer accepts the handoff separately.

## Acceptance criteria

- [x] RULE-48-99. The review accounts for every rule, pin, dependency and overturn condition. The receiving reviewer can reproduce the conclusions and identify any exclusions.

## Verification

```sh
hence query explain ready-finalise development/epics/epic-48-compact-index/epic-48-compact-index.spl
python3 -I development/tools/plan_walk.py --strict development/epics/epic-48-compact-index/epic-48-compact-index.spl
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.

The engineering records and the passing scale and Rust jobs at `ed47ad1` were checked. The 50,000-record index-memory figure is 80,912,384 bytes. The review gives the pin for each rule, the snapshot format change and the conditions that would block acceptance. [Review](../findings/99-review.md)

The review is pinned at `1f82426`. The on-demand Linux test matched the canonical index bytes and all 200 replies on the same sealed vault. It covered 1,622 hits, 78 abstentions and a separate empty-scope abstention. The earlier timed run remains the source for the performance figures. Hence 0.7.0 was used through WSL. E09-T03 receives the scale and comparison evidence, with acceptance recorded separately by its reviewer. [Named test job](https://github.com/Berigny/pneuma/actions/runs/51483987420/job/159103216861) · [Test report](https://github.com/Berigny/pneuma/actions/runs/51483987420/artifacts/17726951505)
