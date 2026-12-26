# E49-T02 · Fold repeated calls in the probe and replay the recorded eval

## Record

```record
trace = "ticket-walk/0"
subject = "task:fold-repeats"
context = "epic-49"
goal = "E49-T01's decision. Fold repeated calls in the probe and replay the recorded eval."
commit = "bbe448efeaa3593efe03460545a723e5506c95fd"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-49-02"
says = "The probe folds repeats as decided, answering a repeat with the first capture's id, and a replay of the recorded eval's logs gives the folded rate. No fold joins different text unless the decision says so."
artifacts = [
  { path = "spikes/clients/card/README.md", sha256 = "7215a5d3fcdd74a0e0ee9790d58ba596b70320566ba05eb195cac43923ff9471" },
  { path = "spikes/clients/card/probe.py", sha256 = "ed9af8e4423fb260d615bc66f8661ba35e6912cc2890f2ded9e0369ab7b48783" },
  { path = "spikes/clients/card/compare.py", sha256 = "af0222e0a31817a5826fab026b95bdb6cd6aa85a89013a1c7bbd07f805b8934d" },
  { path = "spikes/clients/card/test_card.py", sha256 = "02ae3cf1ccdcbef99a0fd180a832673285af99cd680f0fe3c1c882695e2ed3d5" },
  { path = "spikes/clients/card/recorded/20261226/SHA256SUMS", sha256 = "fbbb1f3988bf265d1a6c419ad206eb60e64a2751e939b721b479d3a7f1c345ae" }
]
checks = [
  { command = "python3 -B -m unittest discover -s spikes/clients/card -p 'test_*.py'", by = "local" },
  { command = "python3 spikes/clients/card/drive.py --claude ~/.local/bin/claude --out DIR --work DIR", by = "local" },
  { command = "python3 -B spikes/clients/card/compare.py --cards spikes/clients/card/recorded/20261226/cards", by = "local" }
]
captured = [
  { run = "51884215124", job = "macos", test = "test_card.TestRecordedRun.test_a_replay_of_the_recorded_run_gives_the_folded_rate", report = "8309d805d269c37b15a39018eeae9e3c21ad9872a0e103eed08aa62f584a16c2" },
  { run = "51884215124", job = "macos", test = "test_card.TestRecordedRun.test_the_fold_joins_a_recorded_turns_repeat_and_keeps_other_text", report = "8309d805d269c37b15a39018eeae9e3c21ad9872a0e103eed08aa62f584a16c2" },
  { run = "51884215124", job = "macos", test = "test_card.TestRecordedRun.test_the_recorded_files_are_the_listed_ones", report = "8309d805d269c37b15a39018eeae9e3c21ad9872a0e103eed08aa62f584a16c2" },
  { run = "51884215124", job = "macos", test = "test_card.TestRecordedRun.test_the_recorded_run_keeps_no_text", report = "8309d805d269c37b15a39018eeae9e3c21ad9872a0e103eed08aa62f584a16c2" },
  { run = "51884215124", job = "macos", test = "test_card.TestTurnBinding.test_replay_of_published_counts_keeps_different_text_and_missing_answers", report = "8309d805d269c37b15a39018eeae9e3c21ad9872a0e103eed08aa62f584a16c2" },
  { run = "51884215124", job = "macos", test = "test_card.TestTurnBinding.test_session_turn_and_normalised_text_bound_retries_across_servers", report = "8309d805d269c37b15a39018eeae9e3c21ad9872a0e103eed08aa62f584a16c2" }
]
```

## Summary

**Role** engineer. **Depends on** [E49-T01](E49-T01-fold-decision.md).

**Origin** E49-T01's decision. Read the [contract](../epic-49.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Fold in `spikes/clients/card/probe.py` by session, turn and normalised text hash, as decided.
2. Count folds in `compare.py` and replay the recorded logs.
3. Test a repeat, a repeat with other text, a repeat in the next turn and a repeat from the other process.

## Acceptance criteria

- [x] RULE-49-02. The probe folds repeats as decided, answering a repeat with the first capture's id, and a replay of the recorded eval's logs gives the folded rate. No fold joins different text unless the decision says so.

## Verification

```sh
hence query explain ready-fold-repeats development/epics/epic-49-capture-card-reliability/epic-49-capture-card-reliability.spl
python3 -B -m unittest discover -s spikes/clients/card -p 'test_*.py'
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

The probes fold exact normalised repeats inside one bound turn across processes. The published categories reconstruct 57/60 pre-call successes. The original driver logs were unavailable, so their replay remains unmeasured and this ticket stays open.

**A recorded run to replay (2026-12-26).** E19-T04's logs were removed as its procedure asks, so they cannot be replayed. The same sixty scripted turns were run again in headless Claude Code 2.1.357 on the owner's Mac with `drive.py`, and the probe's and the driver's files are kept under [`recorded/20261226/`](../../../../spikes/clients/card/recorded/20261226/SHA256SUMS): names, counts, times and hashes, no text. A replay through `compare.py` gives 60 of 60 single writes before the fold and 60 of 60 after it, with no repeat to fold; the rate is 100.0% with a one-sided 95% lower bound of 95.1%. Four tests replay the run, check each file against the list, check that no value is prose, and fold a repeat made from the run's own first turn.

The run shows the fold leaves a clean run alone. It does not show the fold lifting a live rate, because this client repeated no call: 52 to 57 of 60 stays a reconstruction of E19-T04's counts. Every turn had text after the call, so this is the pre-call comparison and not the final visible reply, which is E49-T04's. The host supplied no turn key, so the probe's own fold ran only in the unit tests. Not closed here: the box stays unticked and the record unpinned until a CI run passes with the macOS job, which runs these tests.

**Closed at `bbe448e` (2026-12-26).** [CI run 51884215124](https://github.com/Berigny/pneuma/actions/runs/51884215124) passed every job on main, the macOS job included, which runs the card tests. The record cites six of its tests: the replay of the recorded run, its files against the list, no prose in them, a fold of a repeat made from the run's own first turn, the reconstruction of E19-T04's counts, and the probe's fold across two server processes. The replay gives 60 of 60 single writes before and after the fold.

What the claim rests on, plainly: the probe's fold is shown by unit tests with a scripted turn key, and the folded rate by a replay of a run recorded on 2026-12-26, not of E19-T04's own logs, which no longer exist. That run had no repeat, so it does not show the fold lifting a live rate. Reopen if a recorded run with repeats folds different text together or drops a turn's only capture, or if any pinned file changes. Hence 0.7.0 on the owner's Mac.
