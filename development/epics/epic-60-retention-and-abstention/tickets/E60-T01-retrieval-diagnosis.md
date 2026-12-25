# E60-T01 · Trace rare misses and test reasons for silence

## Record

```record
trace = "ticket-walk/0"
subject = "task:retrieval-diagnosis"
context = "epic-60"
goal = "E47-T03, E52-T07, E59-T02 and E59-T03. Separate failures to retain from failures to match, and measure the cost of two reasons for silence."
commit = "7d50446d045dface395f554aa44661b2f3f430ca"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-60-01"
says = "On the synthetic harness, count each eligible rare probe once per age threshold and split ordinary misses by the original trace causes. Keep all rolled-off misses separate from their rare subset and refuse a missing or inconsistent pairing."
artifacts = [
  { path = "spikes/assistant-eval/retrieval.py", sha256 = "67918f268614dcf9f628513a5294e009ece2269028a6cfbb8cd5009950a69b6e" },
  { path = "spikes/assistant-eval/rerun.py", sha256 = "ec1a1ae248c17d643e5a6bd9eab9f60201507aaa9473a7d0ff02e50463af9a1a" },
  { path = "development/tools/test_retrieval.py", sha256 = "11487a472cb324fcd2cd8ecb10d79762551d98951fd3e9f330f45c26a834c0bb" },
  { path = "development/epics/epic-60-retention-and-abstention/findings/01-diagnosis.md", sha256 = "78e94ee29cd32666f413d01fce0303d3abd78b30b98445eadc59683497163b6e" }
]
captured = [
  { run = "51685523077", job = "vectors", test = "test_retrieval.RetrievalTests.test_rare_thresholds_count_probes_once_and_compare_window", report = "1e9777902d0acffa79ee1fab4839bf292f50f24fba1cf01b5a645c14296643e0" },
  { run = "51685523077", job = "vectors", test = "test_retrieval.RetrievalTests.test_unpaired_probes_mismatched_ages_and_swapped_people_fail", report = "1e9777902d0acffa79ee1fab4839bf292f50f24fba1cf01b5a645c14296643e0" }
]
checks = [
  { command = "python3 -I -m unittest discover -s development/tools -p 'test_retrieval.py' -v", by = "local" },
  { command = "python3 -I spikes/assistant-eval/retrieval.py target/measure 47-92 47-276 1-92 1-276", by = "local" },
  { command = "python3 -I spikes/assistant-eval/retrieval.py target/epic60 6001-92 6002-276", by = "local" }
]

[[claim]]
id = "rule-60-01-silence"
says = "Measure a single common matching term on ordered hits and exact coverage of the requested subjects on the residence probes. Decisions read neither keys nor future turns. Report false responses prevented and hits lost on the original runs and separate fresh seeds."
artifacts = [
  { path = "spikes/assistant-eval/retrieval.py", sha256 = "67918f268614dcf9f628513a5294e009ece2269028a6cfbb8cd5009950a69b6e" },
  { path = "spikes/assistant-eval/rerun.py", sha256 = "ec1a1ae248c17d643e5a6bd9eab9f60201507aaa9473a7d0ff02e50463af9a1a" },
  { path = "development/tools/test_retrieval.py", sha256 = "11487a472cb324fcd2cd8ecb10d79762551d98951fd3e9f330f45c26a834c0bb" },
  { path = "development/epics/epic-60-retention-and-abstention/findings/01-diagnosis.md", sha256 = "78e94ee29cd32666f413d01fce0303d3abd78b30b98445eadc59683497163b6e" }
]
captured = [
  { run = "51685523077", job = "vectors", test = "test_retrieval.RetrievalTests.test_exact_subject_coverage_both_wordings_and_no_future_turn", report = "1e9777902d0acffa79ee1fab4839bf292f50f24fba1cf01b5a645c14296643e0" },
  { run = "51685523077", job = "vectors", test = "test_retrieval.RetrievalTests.test_one_common_word_costs_hits_and_can_prevent_false_responses", report = "1e9777902d0acffa79ee1fab4839bf292f50f24fba1cf01b5a645c14296643e0" }
]
checks = [
  { command = "python3 -I -m unittest discover -s development/tools -p 'test_retrieval.py' -v", by = "local" },
  { command = "python3 -I spikes/assistant-eval/retrieval.py target/measure 47-92 47-276 1-92 1-276", by = "local" },
  { command = "python3 -I spikes/assistant-eval/retrieval.py target/epic60 6001-92 6002-276", by = "local" }
]
```

## Summary

**Role** engineer. **Depends on** none.

**Origin** E47-T03, E52-T07, E59-T02 and E59-T03. Separate failures to retain from failures to match, and measure the cost of two reasons for silence. Read the [contract](../epic-60.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md).

## Tasks

1. Join the generated person to the run by hash. Reconcile age totals to the harness and classify the original misses using E52’s precedence. A post-cut diagnosis may read the key.
2. For a nonempty result, try withholding when its only matched word occurs in more than one tenth of the indexed records. Separately, for the six scripted residence questions, require every requested name in a returned residence statement available at the cut. Freeze those tests before looking at seeds 6001 and 6002.
3. Check boundary cases, incomplete rows, both question wordings and lost hits. Keep withheld answers separate from successful recall. Publish the counts and limitations in the finding.

## Acceptance criteria

- [x] RULE-60-01. On the synthetic harness, count each eligible rare probe once per age threshold and split ordinary misses by the original trace causes. Keep all rolled-off misses separate from their rare subset and refuse a missing or inconsistent pairing.
- [x] RULE-60-01-SILENCE. Measure a single common matching term on ordered hits and exact coverage of the requested subjects on the residence probes. Decisions read neither keys nor future turns. Report false responses prevented and hits lost on the original runs and separate fresh seeds.

## Verification

```sh
hence query explain ready-retrieval-diagnosis development/epics/epic-60-retention-and-abstention/epic-60-retention-and-abstention.spl
python3 -I -m unittest discover -s development/tools -p 'test_retrieval.py' -v
```

Use the [ticket procedure](../../../INITIATION.md). Check readiness before starting. Cite named cases from a passing CI run at the pin. Keep local measurements under `checks`.

## Result

On 2026-12-25, Hence 0.7.0 confirmed readiness in the new plan. The [diagnosis](../findings/01-diagnosis.md) used the harness at `540a312` on Windows. The vault and window both missed all 200 original and 103 fresh rare probes at least three months old. On the fresh scripts the common-word check prevented 51 false responses but lost 26 hits. Exact subject coverage caught all 282 absent-subject controls while retaining 149 responses with stale versions. The full comparisons are local checks. No five-year result or product change follows. Reopen for a changed trace, cut, template, pairing or score.

[CI run 51685523077](https://github.com/Berigny/pneuma/actions/runs/51685523077) passed on main at 7d50446. The vectors report confirmed the age and pairing checks and both withholding controls. The original and fresh counts are local comparisons.
