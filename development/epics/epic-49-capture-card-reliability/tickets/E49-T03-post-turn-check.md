# E49-T03 · Check after each turn that one capture landed

## Record

```record
trace = "ticket-walk/0"
subject = "task:post-turn-check"
context = "epic-49"
goal = "Second audit section 3.1, item 3. Check after each turn that one capture landed."
commit = "b3e821648e1bfea512a7bb3fb98c8bfd7a999c38"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-49-03"
says = "In hosts with a post-turn hook, one check per turn finds a turn with no capture and records it as missed, or writes the displayed answer if the decision allows, never twice. Hosts without such a hook are listed as uncovered."
artifacts = [
  { path = "spikes/clients/card/compare.py", sha256 = "af0222e0a31817a5826fab026b95bdb6cd6aa85a89013a1c7bbd07f805b8934d" },
  { path = "spikes/clients/card/probe.py", sha256 = "ed9af8e4423fb260d615bc66f8661ba35e6912cc2890f2ded9e0369ab7b48783" },
  { path = "spikes/clients/card/README.md", sha256 = "79944513770bf9e8c064bf5e0179336a9bcc9f97349766f8e584c8ba6534b8e9" },
  { path = "spikes/clients/card/test_card.py", sha256 = "c46fc4d1dc8a7d497d8324893bc9b25596d86aff04fa92c3dd86f00c8dc2352f" }
]
captured = [
  { run = "51693363985", job = "macos", test = "test_card.TestTurnBinding.test_post_turn_hook_repeats_in_separate_processes", report = "f046f15ff81fea193ab642e599f03c50d350e510c8c1f7456152a110be4e40e6" },
  { run = "51693363985", job = "macos", test = "test_card.TestTurnBinding.test_post_turn_is_idempotent_across_servers_and_never_writes_a_reply", report = "f046f15ff81fea193ab642e599f03c50d350e510c8c1f7456152a110be4e40e6" },
  { run = "51693363985", job = "macos", test = "test_card.TestTurnBinding.test_session_turn_and_normalised_text_bound_retries_across_servers", report = "f046f15ff81fea193ab642e599f03c50d350e510c8c1f7456152a110be4e40e6" }
]
checks = [
  { command = "python3 -B -m unittest discover -s spikes/clients/card -p 'test_*.py'", by = "local" }
]
```

## Summary

**Role** engineer. **Depends on** [E49-T01](E49-T01-fold-decision.md).

**Origin** Second audit section 3.1, item 3. Read the [contract](../epic-49.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. List which hosts have a post-turn hook. Where a host has hooks, hook capture (E19-T01) already captures the turn, so say which hosts the check actually helps.
2. Where it helps, write the check and its tests on scripted chats.

## Acceptance criteria

- [x] RULE-49-03. In hosts with a post-turn hook, one check per turn finds a turn with no capture and records it as missed, or writes the displayed answer if the decision allows, never twice. Hosts without such a hook are listed as uncovered.

## Verification

```sh
hence query explain ready-post-turn-check development/epics/epic-49-capture-card-reliability/epic-49-capture-card-reliability.spl
python3 -B -m unittest discover -s spikes/clients/card -p 'test_*.py'
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

The scripted completion adapter records a miss once across processes without writing a reply. The coverage table in the probe README explains why the existing host observations do not demonstrate a live turn binding. Reopen for cross-turn folding or a duplicate check.

[CI run 51693363985](https://github.com/Berigny/pneuma/actions/runs/51693363985) passed on main at b3e8216. The scripted hook, two server processes and missing-turn checks passed. Live host coverage remains unmeasured.
