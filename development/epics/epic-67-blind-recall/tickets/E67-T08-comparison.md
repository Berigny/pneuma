# E67-T08 · Compare frozen readers at the independent milestone

## Record

```record
trace = "ticket-walk/0"
subject = "task:comparison"
context = "epic-67"
goal = "Owner decision on independent recall, 2026-12-27. Compare frozen readers at the independent milestone."
commit = "0ae775b29021e3df7f7fc0edc8a7887f8454f7a7"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-67-08"
says = "On two independently authored sets report all four denominators, grouped uncertainty, representative limitations and full context costs. Report failures even if every answer is withheld."
artifacts = [
  { path = "development/epics/epic-67-blind-recall/findings/08-comparison.md", sha256 = "9486f282d8046e38fc6abe9f46a5dd87567f04d5332823fa95fc60dd430c2eb6" },
  { path = "development/epics/epic-67-blind-recall/findings/08-results.json", sha256 = "47349345831aaa891f246292c2c3b8ce7f197328ae2c9a363b31b1b2f96ec5a8" },
  { path = "spikes/blind-recall/frozen.json", sha256 = "aa7d3f8f09b5974ad3ade8ee6b3bdd65b478537b0a391e2e4a5ab474abab5f31" },
  { path = "spikes/blind-recall/campaign.py", sha256 = "46adadfcc23b296a1d5ac43e8d00aaecc93a5bbfe8f50a71e7de618abcaafdf6" },
  { path = "spikes/blind-recall/judge.py", sha256 = "0de1d53556fc806dae4d776ef88566bbea0473568c7e7e905b1705a57778ec7d" },
  { path = "spikes/blind-recall/read.py", sha256 = "edba3037ffeab416ce1dd0de990e1be6d0beda1deea9dcf651b3611c7da03e1b" },
  { path = "spikes/blind-recall/score.py", sha256 = "ecb5e36f96404fd25bac8acf66b74e81d500e9d8a50d757b648c3b02f88b2c78" },
  { path = "development/tools/test_epic67_results.py", sha256 = "afbc1333e7c29cd6eec3e4118ba2333cc6e9d73de5719bf9af0697ccf4e4504f" }
]
checks = [
  { command = "python3 -I -B -m unittest discover -s development/tools -p 'test_epic67_*.py' -v", by = "local" }
]
captured = [
  { run = "52092176302", job = "vectors", test = "test_epic67_results.AggregateReview.test_retrieval_and_silence_never_count_as_supported_answers", report = "3d8469a807f6d03edc46b054f5d8898a2f107abc762caf59a385c95274303123" },
  { run = "52092176302", job = "vectors", test = "test_epic67_results.AggregateReview.test_six_separate_readers_with_matching_denominators", report = "3d8469a807f6d03edc46b054f5d8898a2f107abc762caf59a385c95274303123" }
]
```

## Summary

**Role** engineer. **Depends on** E67-T01, E67-T02, E67-T03, E67-T04, E67-T05, E67-T06, E67-T07. See the [contract](../epic-67.contract.yaml), [claim register](../claim-register.yaml), [scope](../findings/SYNTHESIS.md) and [reader interface](../../../../spikes/blind-recall/README.md).

## Tasks

After the seven build records pass, run the sealed milestone once on the pinned comparison. Separate local retrieval from actual answer generation and the shipped reader. Repeat only on a fresh sealed cut if tuning follows disclosure. Pass adoption questions to E15, E21 and E29.

## Acceptance criteria

- [x] RULE-67-08. On two independently authored sets report all four denominators, grouped uncertainty, representative limitations and full context costs. Report failures even if every answer is withheld.

## Verification

```sh
hence query explain ready-comparison development/epics/epic-67-blind-recall/epic-67-blind-recall.spl
python3 -I -m unittest discover -s spikes/blind-recall -p 'test_*.py'
```

## Result

The [single synthetic milestone](../findings/08-comparison.md) on the seven tickets' reader revision gave no supported answers. The [aggregates](../findings/08-results.json) show all six comparisons, context costs and exposures. A second reader of the aggregate reports reconciled author, style and group counts without viewing individual sealed items. The local numbers are separate from CI. The aggregate tests check the published comparison and its accounting. They do not rerun the private histories.

[CI 52092176302](https://github.com/Berigny/pneuma/actions/runs/52092176302) passed at [0ae775b](https://github.com/Berigny/pneuma/commit/0ae775b29021e3df7f7fc0edc8a7887f8454f7a7). The vectors report confirms all 2 named cases cited above. Local checks used Windows with Hence 0.7.0 under Linux. The named tests verify the published counts and protect the distinction between support, answering and disclosure. CI did not see the sealed rows. The private measurement is a separate local check.
