# E59-T07 · Measure the index against plain columns and one tree

## Record

```record
trace = "ticket-walk/0"
subject = "task:axes-measure"
context = "epic-59"
goal = "Fourth audit's lines for failure, E52-T07's rerun and E47-T03's first run. Say with figures whether the index earns its place."
commit = "e74cdf5c9b53089d7f57e40038aac52a263ceb56"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-59-07"
says = "The eval runs with the index, the question step and the ranged working set each on and off, on Epic 47's seeds and on E59-T03's probes, beside the same facts in plain sorted columns and in one tree. The report gives every measure for each with bounds, including any loss, and each layout's size, build time and time to answer."
artifacts = [
  { path = ".github/workflows/ci.yml", sha256 = "91e901cd865489d93ebc005a10a2f354fa955b2581824d87502cc123b6e05775" },
  { path = "spikes/lasting-facts/src/axes.rs", sha256 = "a427d4a330f0d7fc23974e35375e456bf03455408b1111ce3bbf56c3fc8eaa76" },
  { path = "spikes/lasting-facts/tests/layouts.rs", sha256 = "bfc76a16794c7732294a9a86a6f4d92140d56087e08c744b0ac04f71f082c5c8" },
  { path = "spikes/assistant-eval/Cargo.toml", sha256 = "792b08ff0ed704d357ee3b34c50194b17484b513b13fe24ef824429cfb8902fc" },
  { path = "spikes/assistant-eval/src/harness/layouts.rs", sha256 = "d922af13fce834ebf2886e286d9708733449a19989f21440f6cbefe1f5dce78b" },
  { path = "spikes/assistant-eval/src/harness/trials.rs", sha256 = "3e3ac0a975b8259460290c87b6bef4cd9436d5ee9858f23263fa7bf40c462472" },
  { path = "spikes/assistant-eval/tests/dated_layouts.rs", sha256 = "e2e13aa0b4047521fb942b163416d9ae7c47afa43ea9948819be981562e07a12" },
  { path = "spikes/assistant-eval/tests/layout_probes.rs", sha256 = "f85ead47b7415ea0e8f043932ef8cae223cad474fb1d61e9f3d2993c41dbeeb1" },
  { path = "spikes/assistant-eval/layout_report.py", sha256 = "35d61e5c4052c14cc4742f477715ce71f2ab2635e11a774254e70b9b9adcbe8a" },
  { path = "development/epics/epic-59-order-and-fact-axes/findings/07-layout-method.md", sha256 = "0406eb0273b320890bfc67783e0c31f361d10b18889dae7784950c7b5f7ba9c5" },
  { path = "development/epics/epic-59-order-and-fact-axes/findings/07-dated-layouts.md", sha256 = "cb11d17ce37b807fd5aa257615ee396fb7886c50191265b461c17edc5ee0c8ee" },
  { path = "spikes/assistant-eval/src/harness.rs", sha256 = "f272db95f373582fefcbb1418619635c787c6110dffcb8cb9388a74e7c86601a" },
  { path = "spikes/assistant-eval/README.md", sha256 = "e4f6fa9fd6c6e9e956e615738852fb22590deba442fa546444f8404d8daffabc" },
  { path = "development/epics/epic-59-order-and-fact-axes/findings/07-axes-measure.md", sha256 = "aa8d6a798f6a916908d918b06528d556b5c616c938ea0500085c5b2a21937d9d" }
]
captured = [
  { run = "51929143340", job = "vectors", test = "pneuma-assistant-eval::layout_probes::layout_probes_preserve_the_original_run_and_each_source_policy", report = "b74514a45ba0d1f3e62e08a3eb59a2decd1305655102ddc51483ae941e83d292" },
  { run = "51929143340", job = "vectors", test = "pneuma-assistant-eval::dated_layouts::dated_layouts_match_the_scan_and_keep_ordinary_candidates", report = "b74514a45ba0d1f3e62e08a3eb59a2decd1305655102ddc51483ae941e83d292" },
  { run = "51929143340", job = "vectors", test = "pneuma-lasting-facts::layouts::checked_rows_keep_input_offsets_and_match_the_scan", report = "b74514a45ba0d1f3e62e08a3eb59a2decd1305655102ddc51483ae941e83d292" },
  { run = "51929143340", job = "vectors", test = "pneuma-lasting-facts::layouts::checked_rows_refuse_a_different_head_list_or_source", report = "b74514a45ba0d1f3e62e08a3eb59a2decd1305655102ddc51483ae941e83d292" },
  { run = "51929143340", job = "vectors", test = "pneuma-lasting-facts::layouts::dated_snapshot_has_a_real_day_posting", report = "b74514a45ba0d1f3e62e08a3eb59a2decd1305655102ddc51483ae941e83d292" }
]
checks = [
  { command = "cargo test --locked --manifest-path spikes/assistant-eval/Cargo.toml --features layout-measure --test layout_probes", by = "local" },
  { command = "cargo test --locked --manifest-path spikes/assistant-eval/Cargo.toml --test dated_layouts -- --ignored --nocapture", by = "local" },
  { command = "python3 -I spikes/assistant-eval/layout_report.py MEASURE PAIRED BASELINE", by = "local" }
]

[[claim]]
id = "rule-59-07-lines"
says = "The report sets the results beside the fourth audit's lines and says plainly which are met: paraphrased recall above 35%, false answers on abstain probes under 5%, and plain columns not doing the same work with less. Every figure the audit projected is marked as measured here or not measured, and the result is put to the owner."
artifacts = [
  { path = "development/epics/epic-59-order-and-fact-axes/findings/07-axes-measure.md", sha256 = "aa8d6a798f6a916908d918b06528d556b5c616c938ea0500085c5b2a21937d9d" }
]
captured = [
  { run = "51929143340", job = "vectors", test = "pneuma-assistant-eval::layout_probes::layout_probes_preserve_the_original_run_and_each_source_policy", report = "b74514a45ba0d1f3e62e08a3eb59a2decd1305655102ddc51483ae941e83d292" },
  { run = "51929143340", job = "vectors", test = "pneuma-assistant-eval::dated_layouts::dated_layouts_match_the_scan_and_keep_ordinary_candidates", report = "b74514a45ba0d1f3e62e08a3eb59a2decd1305655102ddc51483ae941e83d292" },
  { run = "51929143340", job = "scan" }
]
```

## Summary

**Role** engineer. **Depends on** [E59-T02](E59-T02-order-on-eval.md), [E59-T03](E59-T03-axes-probes.md), [E59-T04](E59-T04-fact-axes.md), [E59-T05](E59-T05-question-to-place.md), [E59-T06](E59-T06-ranges-working-set.md), E52-T07 closed.

**Origin** Fourth audit's lines for failure, E52-T07's rerun and E47-T03's first run. **Feeds** Its report is an option with figures for [E47-T05](../../epic-47-assistant-eval/tickets/E47-T05-eval-findings.md), and the last evidence E59-T99 needs. If plain columns do the same work, the index is withdrawn and that is the result. Read the [contract](../epic-59.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Start from [E52-T07](../../epic-52-lasting-facts/tickets/E52-T07-prototype-rerun.md)'s runs, so that what the index adds is read against the Epic 52 prototypes already on, not against the first run alone.
2. Run each of the three layouts over the same facts. Their answers are equal by E59-T04's tests; report what differs: size, build time, time to answer and lines of code.
3. Run with E59-T02's order on and off, and with prompts as sources off and, labelled as a candidate, on.
4. Mark each of the audit's projected figures as measured or not measured. A similarity model beyond the repository's test model is not measured here.
5. Put the report to the owner with the keep-or-drop line of E59-T01.

## Notes

The comparison of layouts is over an almost empty set unless the facts exist. [E59-T09](../findings/09-stated-facts.md) measured checked facts under `lasting-facts-predicates/1` with a closed question list and no index at all: 817 of 1,046, read by a scan of 843 records at each probe. That is the figure plain columns and each layout have to match, and the one the keep-or-drop line should be read against. Tasks and criteria are unchanged.

## Acceptance criteria

- [x] RULE-59-07. The eval runs with the index, the question step and the ranged working set each on and off, on Epic 47's seeds and on E59-T03's probes, beside the same facts in plain sorted columns and in one tree. The report gives every measure for each with bounds, including any loss, and each layout's size, build time and time to answer.
- [x] RULE-59-07-LINES. The report sets the results beside the fourth audit's lines and says plainly which are met: paraphrased recall above 35%, false answers on abstain probes under 5%, and plain columns not doing the same work with less. Every figure the audit projected is marked as measured here or not measured, and the result is put to the owner.

## Verification

```sh
hence query explain ready-axes-measure development/epics/epic-59-order-and-fact-axes/epic-59-order-and-fact-axes.spl
cargo test --manifest-path spikes/assistant-eval/Cargo.toml --locked
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

The [comparison and keep decision](../findings/07-axes-measure.md) separate source policy, selection and verified answers. The index added no hits over sorted columns. Keep the comparisons as experiments and withdraw the four-axis index from product consideration on these results. Reopen if a different, representative query mix demonstrates a net benefit against the same checks.

[CI run 51929143340](https://github.com/Berigny/pneuma/actions/runs/51929143340) passed on main at e74cdf5. The named tests check layout and candidate parity, source eligibility, dated probes and replay preservation. The full measurements and their bounds come from the separate local runs described in the report.
