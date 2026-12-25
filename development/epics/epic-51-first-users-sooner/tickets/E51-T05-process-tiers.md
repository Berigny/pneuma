# E51-T05 · Decide a lighter process for code outside the trust core

## Record

```record
trace = "ticket-walk/0"
subject = "task:process-tiers"
context = "epic-51"
goal = "Second audit section 3.3 and `AGENTS.md`. Decide a lighter process for code outside the trust core."
commit = "7d50446d045dface395f554aa44661b2f3f430ca"
path = ["0", "O", "X", "1", "2", "O", "X", "3", "4", "O", "X", "5", "6", "O", "X", "7"]

[[claim]]
id = "rule-51-05"
says = "The owner's decision says whether code outside the evidence store, vault, rule engine, grades, verifier and scan may close tickets on batched records at a milestone, and which CI path rules enforce the split. The trust core keeps every current check."
artifacts = [
  { path = "docs/decisions.md", section = "Record batches outside the trust core", sha256 = "8120a942fac7f3afb4e6de90a3b4feb0caa3d593bb3f135ec0ea6baa0edfdd29" },
  { path = "AGENTS.md", section = "Tickets", sha256 = "d80045610fe4c96bb5384f855b9499fe2c8fa9b6f0ff360ed6009019a0501488" },
  { path = "development/INITIATION.md", section = "Milestone batches", sha256 = "7c5d054bf0d880b1912b91734a8a7a901bf345e934d60f7d6bc443bca7785f2a" },
  { path = "tools/process_tiers.py", sha256 = "e8e526cc0e1332ad8ec257af0adcbfc158f4934504ab1df309c68f8b717a1d43" },
  { path = "development/tools/test_process_tiers.py", sha256 = "e5b316f25a78e422c922b25ee802c95a636d83a460bcd44f3821280cee6d8ddb" },
  { path = ".github/workflows/ci.yml", sha256 = "56943f746ef75da68bbb14b44f3cbc7ec6eb03f82532956e87b5a4cb524ccf25" }
]
captured = [
  { run = "51685523077", job = "scan" },
  { run = "51685523077", job = "vectors", test = "test_process_tiers.ProcessTiers.test_trust_core_and_unknown_paths_always_need_full_records", report = "1e9777902d0acffa79ee1fab4839bf292f50f24fba1cf01b5a645c14296643e0" },
  { run = "51685523077", job = "vectors", test = "test_process_tiers.MilestoneHistory.test_two_experiments_share_one_milestone", report = "1e9777902d0acffa79ee1fab4839bf292f50f24fba1cf01b5a645c14296643e0" },
  { run = "51685523077", job = "vectors", test = "test_process_tiers.MilestoneHistory.test_rename_out_of_core_is_still_a_core_change", report = "1e9777902d0acffa79ee1fab4839bf292f50f24fba1cf01b5a645c14296643e0" }
]
checks = [
  { command = "python3 -I tools/process_tiers.py", by = "local" },
  { command = "python3 -I -m unittest discover -s development/tools -p test_process_tiers.py -v", by = "local" }
]
```

## Summary

**Role** reviewer. **Depends on** none.

**Origin** Second audit section 3.3 and `AGENTS.md`. Read the [contract](../epic-51.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Put the proposal and the list of trust-core paths to the owner.
2. If approved, change `AGENTS.md` and `development/INITIATION.md` in one commit, with a CI test that the trust core's paths still need full records.
3. Assert `process-tiers-approved` once the decision is in `docs/decisions.md`.

## Acceptance criteria

- [x] RULE-51-05. The owner's decision says whether code outside the evidence store, vault, rule engine, grades, verifier and scan may close tickets on batched records at a milestone, and which CI path rules enforce the split. The trust core keeps every current check.

## Verification

```sh
hence query explain ready-process-tiers development/epics/epic-51-first-users-sooner/epic-51-first-users-sooner.spl
hence task assert '(given process-tiers-approved)' development/epics/epic-51-first-users-sooner/epic-51-first-users-sooner.spl --agent reviewer --task process-tiers
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before putting the question. Record the owner's words in `docs/decisions.md` and pin this record at the commit that adds them. A decision is not evidence that anything works: the tickets it unblocks carry that.

## Result

At `540a312` Hence 0.7.0 concluded `ready-process-tiers`. The owner approved [milestone batching](../../../../docs/decisions.md#record-batches-outside-the-trust-core). The [procedure](../../../INITIATION.md#milestone-batches) groups implementation checks and record closure for listed paths. Separate claims, artifact pins and CI captures remain mandatory. Reopen if a core path can enter a batch, a mixed change passes or any required job is skipped because of the split.

[CI run 51685523077](https://github.com/Berigny/pneuma/actions/runs/51685523077) passed on main at 7d50446. The scan applied the guard and the vectors report confirmed the trust-core, grouped-record and rename cases. No ordinary CI check was removed.
