# E71-T06 · Test actual inference with a local provider

## Record

```record
trace = "ticket-walk/0"
subject = "task:inference"
context = "epic-71"
goal = "Owner request of 2026-12-28. Test actual inference with a local provider."
commit = "b8029f7aec6d5d36ddaab3227d6531b7109bb4ae"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-71-06"
says = "Evaluate a real local model against the frozen scripts with identical response instructions. Score raw and checked outcomes, silence and latency separately and keep model output outside the evidence path."
artifacts = [
  { path = "development/epics/epic-71-early-selection/findings/06-inference.md", sha256 = "f6f55a55af3c30340dd31b7da00125b92df634b556763e04f22b551dbda3b497" },
  { path = "spikes/blind-recall/early-selection.md", sha256 = "1394f41c92716b17342c599acf2f0082aac433fa2b2c558c2604789d626a7377" },
  { path = "spikes/blind-recall/generate.mjs", sha256 = "f5a5aae5c35ce4e5713c4068f7e089110cab291688e15d485500fc48eb3a8c16" },
  { path = "spikes/blind-recall/local_inference.py", sha256 = "443f067ac6e162cbbe6f0ef69f92d707ddb11f8305ddb0d2c4c0acc56124c520" },
  { path = "spikes/blind-recall/test_local_inference.py", sha256 = "f2e9c6fa61eb02a6fc589641d1df757ff5d11e247d9640cd8e5a389c3683c42a" }
]
checks = [
  { command = "python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_local_inference.py' -v", by = "local" },
  { command = "python3 -I -B -X utf8 spikes/blind-recall/local_inference.py target/packets71.json <local-runtime> <local-weights>", by = "local" }
]
captured = [
  { run = "52245157654", job = "vectors", test = "test_local_inference.Inference.test_incomplete_or_reordered_results_stop_the_trial", report = "6a36271089a32d4f82c93a69833101a4def14659e80c09125768ec031e0ab06b" },
  { run = "52245157654", job = "vectors", test = "test_local_inference.Inference.test_no_keys_citations_or_history_passed_to_provider", report = "6a36271089a32d4f82c93a69833101a4def14659e80c09125768ec031e0ab06b" },
  { run = "52245157654", job = "vectors", test = "test_local_inference.Inference.test_unavailable_model_cannot_count_as_silence", report = "6a36271089a32d4f82c93a69833101a4def14659e80c09125768ec031e0ab06b" },
  { run = "52245157654", job = "vectors", test = "test_local_inference.Inference.test_unchecked_generation_is_measured_before_release", report = "6a36271089a32d4f82c93a69833101a4def14659e80c09125768ec031e0ab06b" },
  { run = "52245157654", job = "vectors", test = "test_local_inference.Inference.test_wrong_source_and_extra_wording_do_not_count_as_checked_success", report = "6a36271089a32d4f82c93a69833101a4def14659e80c09125768ec031e0ab06b" }
]
```

## Summary

**Role** engineer. **Depends on** None. See the [contract](../epic-71.contract.yaml), [claim register](../claim-register.yaml), [background](../findings/SYNTHESIS.md) and [decision](../../../../docs/decisions.md#early-selection).

## Tasks

Follow the [trial protocol](../../../../spikes/blind-recall/early-selection.md). Use synthetic inputs only. Report losses, limits and local checks in [the finding](../findings/06-inference.md).

## Acceptance criteria

- [x] RULE-71-06. Evaluate a real local model against the frozen scripts with identical response instructions. Score raw and checked outcomes, silence and latency separately and keep model output outside the evidence path.

## Verification

~~~sh
hence query explain ready-inference development/epics/epic-71-early-selection/epic-71-early-selection.spl
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_local_inference.py' -v
~~~

## Result

[CI 52245157654](https://github.com/Berigny/pneuma/actions/runs/52245157654) passed at [b8029f7](https://github.com/Berigny/pneuma/commit/b8029f7aec6d5d36ddaab3227d6531b7109bb4ae). The vectors report confirms the 5 named tests cited above. See [the finding](../findings/06-inference.md) for methods and limits.

The controls are synthetic. Local Windows measurements are separate checks. These cases establish no production accuracy, latency or authority change. The sealed E67 inputs were excluded.

The [local CPU trial](../findings/07-measurements.md#local-inference-after-the-replay) made 74 generations. Recent and checked inputs respectively gave 8 and 4 exact answers out of 24, and the required silence marker on 2 and 1 of 13. The release check preserved 4 exact answers, enforced all 13 holds and left 20 positive questions unanswered. CI verified the protocol without running a model.
