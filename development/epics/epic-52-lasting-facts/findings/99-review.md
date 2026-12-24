# Finding 99 · Review of the lasting facts prototypes

**Hold the handoff.** A graded prompt loses its answer on replay of the same log. This demonstrates `prototype-breaks-evidence` under [CLAIM-52-01](../claim-register.yaml). The [owner's decision](../../../../docs/decisions.md#which-sources-can-support-a-lasting-fact) keeps the work experimental. No prototype, rule, format or grade change goes to the product.

## The counterexample

In [the replay test](../../../../spikes/lasting-facts/tests/prompt_pairs/fact_support.rs), a middle prompt with its transcript copy reaches Established and a query returns its paired reply. Rebuild the graded index from the same vault to the same log head. The prompt is Collapsed and the query returns no pair. Supply the copy again and the original answer returns. The fold lacks an event for that witness. Recreating the separate transcript from the synthetic script hides the missing input.

[Main run 51667117557](https://github.com/Berigny/pneuma/actions/runs/51667117557) at `540a312` reports `ok` for `pneuma-lasting-facts::prompt_pairs::fact_support::a_graded_prompt_needs_its_transcript_copy_again_after_replay`. The test passes by reproducing the difference. [T08](../tickets/E52-T08-prompt-pairs.md) already identified the replay limit and the lack of prompt withdrawal. T08's pairing tests and the ungraded replay check do not discharge the epic's stronger log-only requirement.

Keep this finding after repair. Before clearing the trigger, make the witnessed grade reproducible from the permitted log inputs. Check identical grades, attached records and answer bytes after a fresh rebuild without an external copy. Then test withdrawal, correction and erasure, loss of support for dependent facts and continued reading of later events. Require zero disclosures of closed facts and verify the named cases in CI at the repair commit. Changing stored bytes still requires its own decision.

## What was checked

Review baseline `540a312`. Hence 0.7.0 derives `ready-finalise` from the approved proposal and all eight completed tasks, including T08. The table distinguishes the tested commit from the later commit recording its Result. For each ticket I compared the record's artifact hashes to the files or sections at the tested commit and the current copies. I checked the run head, conclusion and all job and named test citations against GitHub, using the plan walker's capture checks and the archived reports. Every listed pin is an ancestor of the baseline.

| Rule and input | Tested commit | Result commit | Passing run | Scope |
|---|---|---|---|---|
| [E47-T03](../../epic-47-assistant-eval/tickets/E47-T03-first-run.md), entry | `74e9b75` | `66255f0` | [51051917263](https://github.com/Berigny/pneuma/actions/runs/51051917263) | Four cited harness cases. The reviewer accepted the first findings. |
| [52-01](../tickets/E52-T01-facts-proposal.md) after E47-T03 | `0b92bf2` | `b868419` | [51240935804](https://github.com/Berigny/pneuma/actions/runs/51240935804) | Scan and vectors as whole jobs. [Proposal](01-proposal.md) routes the 695 misses. The owner's approval covers prototypes. |
| [52-02](../tickets/E52-T02-derived-facts.md) after T01 | `bb69634` | `1d753f9` | [51550018060](https://github.com/Berigny/pneuma/actions/runs/51550018060) | 11 cases. Exact spans, hashes, closed predicates, ordinary note representation, source checks and Thin ceiling for model proposals. |
| [52-03](../tickets/E52-T03-valid-time.md) after T02 | `812f98f` | `988e8b5` | [51570126279](https://github.com/Berigny/pneuma/actions/runs/51570126279) | 11 cases. Day and log position, previous values, retraction, equal standing left undecided and replay permutations. |
| [52-04](../tickets/E52-T04-lasting-class.md) after T02 | `812f98f` | `988e8b5` | Same run | 10 cases. Integer decay, marking, Established threshold, supersession and source loss. |
| [52-05](../tickets/E52-T05-working-set.md) after T02 | `812f98f` | `988e8b5` | Same run | 9 cases. Fixed shares, whole conflicts and items, ceiling, exclusions and repeatability. |
| [52-06](../tickets/E52-T06-paraphrase-bridge.md) after T02 | `812f98f` | `988e8b5` | Same run | 10 cases. Empty exact read, independent checks of proposed facts, current values, refusals and abstention. |
| [52-08](../tickets/E52-T08-prompt-pairs.md) after T01 | `71c65be` | `c3bdcca` | [51524839614](https://github.com/Berigny/pneuma/actions/runs/51524839614) | 10 cases. Separate indexing, labels, grades, siblings and standalone prompts. See replay defect above. |
| [52-07 and 52-07-MISSES](../tickets/E52-T07-prototype-rerun.md) after T03–T06 and T08 | `e0c792f` | `5d018ae` | [51658924351](https://github.com/Berigny/pneuma/actions/runs/51658924351) | Four distinct tests across seven citations. Matrix, ineligible paste, standalone disclosure and dependent fingerprint report. |
| [52-99](../tickets/E52-T99-finalise.md) after all eight | Open | This review | Pending | Preserve the trigger. No remediation or receiving acceptance is asserted. |

All 70 Epic 52 citations checked at their pins. All 65 distinct named cases plus the four entry cases also passed in the baseline's `vectors` report, SHA-256 `6113f9a78898fa0ed433ea5ec4619780e01c0483066165bc372b07c0f91a9aeb`. This baseline predates the review. It cannot certify this finding or subsequent edits.

The E47 reader documentation grew. Within Epic 52, the historical files differing at the baseline are the lasting-facts README, the workflow and T08's test file. The latter moved shared setup to the test harness while keeping the prompt cases. The workflow still runs all six suites. No cited implementation module differed at the baseline. In the candidate, E59 adds the axes module, README section, workflow checks and dependencies on depth, lattice and the keyed hashing libraries. The lasting-facts, evaluation and fingerprint lockfiles change together. In particular T07's two dependent locks need fresh checks. Preserve their original pins. Recheck these comparisons against the eventual integration commit.

## Limits of the results

The [four-script comparison](02-rerun.md) reports local synthetic measurements. It holds the history of use fixed and covers one and three years. The CI harness checks short cases. No five-year run, new history of use, real similarity model or independent full rerun is claimed here.

- All 22 matches among 4,416 scanned turns were pastes. No eligible fact reached the readers. Derived facts, valid time, retention and the bridge each left recall at the vault's 351/1,046. The bridge had 402 attempts. Empty input cannot establish the benefit of a populated index or exercise independent fact admission end to end.
- [The harness](../../../../spikes/assistant-eval/src/harness/trials.rs) filters current values separately and passes `lasting::NoneSuperseded` to `fade`. A current-value filter cannot supply the period from which a superseded fact must age. Test that connection with eligible changing facts. All 200 rare probes after three months failed and none of the 52 rolled-off misses recovered.
- The brief alone reached 333/1,046 and returned material on 211/364 silence probes. Graded prompts reached 523 with 47 closed disclosures and 356 false answers. The combined reader reached 502, disclosed no closed fact and still returned material on 353 silence probes. The recent window reached 618. Neither the total recall line nor the joint paraphrase and abstention line passed. Returning tainted ordinary hits and admitting a fact from a tainted source are distinct checks.
- For the other overturn conditions, the pinned tests check unchanged stored bytes, refusal of tainted, withdrawn and erased support, and rejection of proposals regardless of similarity. No counterexample to those checks was found in the reviewed paths. New source, alias and index experiments must repeat the checks on eligible facts.

## Reproduction and recipients

Run the strict walker with GitHub access to recheck the citations. From the repository root run the following local checks. The six lasting-facts suites passed 143 cases and the harness passed 15 in the candidate. The replay case is part of the 38 prompt-pair tests.

```sh
python3 -I development/tools/plan_walk.py --strict development/epics/epic-52-lasting-facts/epic-52-lasting-facts.spl
cargo test --locked --manifest-path spikes/lasting-facts/Cargo.toml --test prompt_pairs --test derived --test valid_time --test lasting --test brief --test bridge
cargo test --locked --manifest-path spikes/assistant-eval/Cargo.toml --test harness
```

For any later proposal E14 needs versioned capture and verified use, E15 versioned recall and briefing, E33 versioned links and retention, and E44 conformance cases for admission, correction, replay, withdrawal and erasure. No version increment is authorised by this review. The receiving reviewers must accept any later handoff separately.
