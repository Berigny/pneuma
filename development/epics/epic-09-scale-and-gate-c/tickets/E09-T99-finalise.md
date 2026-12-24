# E09-T99 · Finalise and hand off

## Summary

**Role** reviewer. **Target** the epic contract, the claim register and the evidence at the checked revision. **Depends on** [E09-T03](E09-T03-timings-and-gate-c.md), [E09-T04](E09-T04-model-comparison-spike.md) and [E09-T05](E09-T05-batch-vault-syncs.md).

The scale rerun and final review also require [E09-T07](E09-T07-indexed-verification.md), [E09-T08](E09-T08-capture-contention.md) and [E09-T09](E09-T09-snapshot-load.md). Keep the original 200-event comparison. Review the snapshot-load timing with the open-time check and the separate rebuild measure. Reuse the [measurement findings](../findings/04-after-the-fold.md).

## Tasks

1. Check each RULE-09 condition against the similar crate contract, `timings.json`, the spike note and the ticket Results, E09-T05's Mac timings among them.
2. Re-run the `pneuma-similar` tests, the `deps` guard and the 2,000-record check on a fresh checkout at the checked revision, and read the latest `scale` run.
3. Check gate C's entry in `docs/decisions.md`, and the entries for questions 11 and 23 and the spike.
4. Review CLAIM-09-01 and CLAIM-09-02 against the findings and the Results, and record each disposition.
5. On the owner's Mac, record the facts with Hence and validate the plan.

## Acceptance criteria

- [ ] RULE-09-01 to RULE-09-08. Every foundation 5.11 measure except the quote check is within its limit on the Linux runner, or gate C's amendment is recorded, and the model comparison spike is recorded.
- [ ] The reviewer records the evidence supporting the contract and the disposition of each claim.
- [ ] The handoff is reproducible from pinned revisions and retained evidence.
- [ ] RULE-09-06. Gate C's result, holds or amended, is recorded.

## Verification

On the owner's Mac, from the repository root:

```sh
P=development/epics/epic-09-scale-and-gate-c/epic-09-scale-and-gate-c.spl
hence --version
hence task assert '(given contract-rules-hold)' "$P" --agent reviewer --task finalise
hence task assert '(given review-evidence-recorded)' "$P" --agent reviewer --task finalise
for n in 01 02; do hence task assert "(given claim-09-$n-reviewed)" "$P" --agent reviewer --task finalise; done
HENCE_AGENT=reviewer hence task complete finalise "$P" --agent reviewer
hence plan validate "$P" --strict
hence plan board "$P"
hence query explain epic-09-closure-ready "$P"
```

Record `hence --version` here: Hence is in beta. `gate-c-recorded` is asserted at [E09-T03](E09-T03-timings-and-gate-c.md). If `epic-09-closure-ready` does not hold, `hence query why-not epic-09-closure-ready "$P"` names what is missing.

## Notes

The [findings synthesis](../findings/SYNTHESIS.md) and the [claim register](../claim-register.yaml) hold the evidence. The [contract](../epic-09.contract.yaml) lists the rules and the open items.

Handoffs are whole-epic: Epics 13, 15, 17, 20 and 21 each assert `epic-09-handoff-accepted` once this ticket is accepted.

If gate C was amended rather than held, CLAIM-09-01 clears only after the amendment is recorded and the reviewer rechecks it. Beyond 3 times, that waits for the owner's pick. The original finding stays.

## Result

The evidence for independent review is assembled. The passing scale job at `ed47ad1` gives the 8,000- and 50,000-record timings, including 200 full idle batches for capture-wait at each size. The Rust report at `f3b4632` confirms the 2,000-record byte-for-byte release check and the similarity crate's debug and release cases. The dependency and no-network jobs passed at the same revision. The model comparison and the Mac flush measurements retain their original records. [Scale job](https://github.com/Berigny/pneuma/actions/runs/51460743861/job/159025181420) · [Main CI](https://github.com/Berigny/pneuma/actions/runs/51470220182) · [E09-T04](E09-T04-model-comparison-spike.md#result) · [E09-T05](E09-T05-batch-vault-syncs.md#result)

The review still needs acceptance of E48-T99, the disposition of both claims, and a fresh check of the chosen Gate C record. The two timed recall misses on the interim review branch are recorded in E09-T03; that branch included the full-size equality check in the benchmark sequence. [E09-T03](E09-T03-timings-and-gate-c.md#passing-scale-job-on-main)
