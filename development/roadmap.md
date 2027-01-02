# From the audit to a working desktop app

Baseline [4357604](https://github.com/Berigny/pneuma/tree/4357604) · [Next tickets](status.md) · [Epic index](epics/README.md) · [Archive](archive/README.md) · [Working procedure](INITIATION.md)

**Recommendation.** Keep the 50,000-record target. Establish replay, durability and evidence quality before freezing behaviour. Require an independent check of the frozen revision and selected clients before starting the production app. Then ship the local Mac slice before expanding automatic categories, platforms or hosted features. On 2026-12-21 the owner made the second audit's recommendations priority work: [section 0](#0-priority-work-from-the-second-audit).

The [audit](../docs/audit.md) guides the questions. Its author reports partial source access. Some formulae and algorithms are missing, and some benchmark results have no reproducible inputs. Use the [design](../docs/design.md), [foundation](../docs/foundation.md), [decisions](../docs/decisions.md) and pinned tests to resolve them. None of the proposed thresholds or new rule semantics is an owner decision.

## Earlier selection and inference

Use the [E71 measurements](epics/epic-71-early-selection/findings/07-measurements.md) to compare direct cited answers with scoped assertions on fresh histories. Investigate checked relationships between unfamiliar fields before considering a persistent index. Require new independent evidence before any adoption.

## Selective chat

Use the [E70 measurements](epics/epic-70-selective-chat/README.md#measurements) to inform [recall](epics/epic-15-recall-in-full/README.md) and [verification](epics/epic-16-idle-pass-and-verifier/README.md). Compare earlier selection against complete reads, with separate checks for omissions, exposure and latency. Keep product adoption and E29 acceptance separate.

## December 27 follow-up

After the [E67 comparison](epics/epic-67-blind-recall/findings/08-comparison.md), run [E68 assertion checks](epics/epic-68-assertion-walk/README.md) and [E69 selective continuity](epics/epic-69-selective-continuity/README.md) in parallel. Compare nested walks with a flat check and measure the separate cost of indexing. Test current support after correction loss without retaining erased material.

[Independent recall](epics/epic-67-blind-recall/README.md) measures discovery, source authority, continuity, chat costs and silence on synthetic histories. [The owner decision](../docs/decisions.md#independent-recall-and-continuity) leaves E13 through E16 and the Mac handoffs in their original order. Recheck the nightly E09 miss before accepting Gate C. Compare plain notes early and retain E29's full acceptance test.

## December 25 follow-up

The [owner decisions](../docs/decisions.md#which-sources-can-support-a-lasting-fact) authorise isolated experiments. [Epic 60](epics/epic-60-retention-and-abstention/README.md) separates inaccessible sources, retention failures, incorrect matches and cases where the right answer is silence. Compare each reader with a plain recent window at the same cut. Keep the window size and token spend visible. Report both directions of changed answers, false responses and stale versions by question family. Keep scripted traces independent of the assistant client.

[The four-axis experiment](epics/epic-59-order-and-fact-axes/findings/04-fact-axes.md) tests a union of constrained ranges against simpler layouts. E59-T05 and T06 must preserve ordinary recall candidates when a range is empty or wrong. E59-T07 measures the same candidates under the same ranking and budget. A lookup speedup and a change in the facts a reader can answer are separate results. The audit's long-term recall figures are projections. Preserve rare-at-three-months, one-year and five-year counts separately.

E49 measures completed replies. E50 is local only. E51 prepares a limited trial and explicit milestone batches. E53 tests sealed folder exchange, with external timestamping deferred. The product keeps existing capture and retrieval rules. E52's review must account for log-only replay before any promotion.

## 0. Priority work from the second audit

A second audit, received on 2026-12-21, proposes how to clear Gate C and capture reach sooner and how pneuma could become a long-lived assistant's memory. Its text is not in the repository: it uses internal terms and model names that the scan refuses. Most of its figures come from its author's own models, not from runs of this repository. The epics below measure them. None of its thresholds, rule semantics, capture paths or process changes is an owner decision until a decision ticket records one.

| Order | Work and dependencies | Why it comes first |
|---|---|---|
| P1 | [E48-T01](epics/epic-48-compact-index/tickets/E48-T01-record-handles.md) and [E47-T01](epics/epic-47-assistant-eval/tickets/E47-T01-synthetic-person.md) start now. E09-T03 waits for [Epic 48](epics/epic-48-compact-index/README.md)'s handoff. | Index memory is Gate C's only measured miss. The eval measures before anything is built for it. |
| P2 | The owner takes [E49-T01](epics/epic-49-capture-card-reliability/tickets/E49-T01-fold-decision.md), [E50-T01](epics/epic-50-browser-capture/tickets/E50-T01-extension-decision.md), [E51-T01](epics/epic-51-first-users-sooner/tickets/E51-T01-trial-decision.md), [E51-T05](epics/epic-51-first-users-sooner/tickets/E51-T05-process-tiers.md) and [E53-T01](epics/epic-53-durable-across-years/tickets/E53-T01-durability-decision.md). | Each changes a standing plan, a capture path or a rule. A declined decision withdraws the tickets that wait on it. |
| P3 | [Epic 49](epics/epic-49-capture-card-reliability/README.md) after its decision. [E47-T02](epics/epic-47-assistant-eval/tickets/E47-T02-eval-harness.md) and [E47-T03](epics/epic-47-assistant-eval/tickets/E47-T03-first-run.md). | The capture card is below 95%, and the first run gives Epic 52 its findings. |
| P4 | [Epic 52](epics/epic-52-lasting-facts/README.md) after E47-T03. [E51-T03](epics/epic-51-first-users-sooner/tickets/E51-T03-trial-build.md) after E09. [E47-T04](epics/epic-47-assistant-eval/tickets/E47-T04-full-run.md) after E15 and E16. The [Epic 50](epics/epic-50-browser-capture/README.md) and [Epic 53](epics/epic-53-durable-across-years/README.md) spikes after their decisions. | These need a finding, a gate or a decision first. |

| Audit section | Disposition |
|---|---|
| 1, baseline | Matches the workspace's lints, formats and CI. No action. |
| 2, index memory and snapshot | [Epic 48](epics/epic-48-compact-index/README.md). The 50,000-record run at `fa99c75` measured 441,995,264 bytes. The audit's 487.8 MB, and its 40.5 MB after the change, are modelled. The cause it names, a record id copied into every posting, matches `ExactIndex`. Its 8-bit similarity vectors are E21's choice. |
| 3.1, capture card | [Epic 49](epics/epic-49-capture-card-reliability/README.md). E19-T04's misses were six repeated calls and two answers given only in the call, not contention. A single writer is already the design's one ingester (E23) and E09-T08's work. The Desktop failure was the probe's two processes not sharing session ids, fixed at `b26440d`. |
| 3.2, browser capture | [Epic 50](epics/epic-50-browser-capture/README.md), decision first. The design ships paste for claude.ai and ChatGPT. The export watcher is E31's import work. |
| 3.3, early users, wording and process | [Epic 51](epics/epic-51-first-users-sooner/README.md), decisions first. The audit's 116 open tickets are the tickets without a record at the last baseline, out of 252. |
| 4, derived facts and valid time | [E52-T02](epics/epic-52-lasting-facts/tickets/E52-T02-derived-facts.md) and [E52-T03](epics/epic-52-lasting-facts/tickets/E52-T03-valid-time.md), as candidates outside the shipped engine versions. |
| 5, lasting facts, brief and paraphrase | [E52-T04 to T06](epics/epic-52-lasting-facts/README.md), measured by [Epic 47](epics/epic-47-assistant-eval/README.md). Similarity still only proposes. |
| 6, timestamps and sync | [Epic 53](epics/epic-53-durable-across-years/README.md), decision first. E39 and E38 keep their place unless it changes them. |
| 7 and 8, the eval | [Epic 47](epics/epic-47-assistant-eval/README.md), from the [proposal](../docs/proposed-assistant-eval.md). Its tickets replace the audit's sketch of an Epic 47. The audit's prototype results are not reproduced. A model-answer stage runs by hand only. |

## 0b. Work from the third audit

A third audit, received on 2026-12-23, reviews how the design's prime and path arithmetic is used and compares pneuma with another open-source tool. Its text is not in the repository: it uses internal terms that the scan refuses. Its arithmetic was recomputed on 2026-12-23 and holds. Its savings and timings are modelled, several against an index layout this repository does not have, so the epics below measure before they build. None of its orders, limits, formats or rule changes is an owner decision, and none of this work displaces P1 to P4 above.

| Order | Work and dependencies | Why |
|---|---|---|
| A | [E54-T01](epics/epic-54-snapshot-in-pieces/tickets/E54-T01-snapshot-parts.md), [E55-T01](epics/epic-55-place-paths/tickets/E55-T01-path-order.md), [E55-T02](epics/epic-55-place-paths/tickets/E55-T02-steps-between.md), [E55-T03](epics/epic-55-place-paths/tickets/E55-T03-arithmetic-limits.md) and [Epic 56](epics/epic-56-term-order-and-saturation/README.md) can start now. | Each measures, adds a pure function with its tests, or is reference code over synthetic records. None changes a result. |
| B | The owner takes [E54-T02](epics/epic-54-snapshot-in-pieces/tickets/E54-T02-snapshot-format-decision.md), [E55-T04](epics/epic-55-place-paths/tickets/E55-T04-near-decision.md) and [E57-T01](epics/epic-57-borrowed-patterns/tickets/E57-T01-patterns-decision.md). | A new sealed snapshot format, a change to recall's order and anything taken from another tool's ideas are the owner's. |
| C | [E54-T03](epics/epic-54-snapshot-in-pieces/tickets/E54-T03-compact-body.md) and [E54-T04](epics/epic-54-snapshot-in-pieces/tickets/E54-T04-sealed-pieces.md) after their decision. The [Epic 57](epics/epic-57-borrowed-patterns/README.md) spikes after theirs. | A load's peak, 427 MB against a 512 MB limit, is the bottleneck the audit names that a run here confirms. |
| D | [E55-T05](epics/epic-55-place-paths/tickets/E55-T05-filter-and-order.md) and [E55-T06](epics/epic-55-place-paths/tickets/E55-T06-spread-notice.md) after their decision and E15's handoff. | `place` and `near` arrive with recall in full. |

| Audit section | Disposition |
|---|---|
| 1, where the arithmetic is used | Matches the code: `pneuma-depth` alone works on paths, and record codes are used for divisibility and verification. The design keeps its section 2 names and shipped text its plain ones. No action. |
| 2, another tool's patterns | [Epic 57](epics/epic-57-borrowed-patterns/README.md), decision first, written afresh from public descriptions. The audit reports that tool's licence as AGPL-3.0; the decision ticket confirms it. Its way of resolving conflicts is not adopted: the rule engine keeps reporting an unresolved conflict as undecided. Caching by content hash and a flat layout are already Epic 48's and E09-T07's direction. |
| 3, three limits | [E55-T03](epics/epic-55-place-paths/tickets/E55-T03-arithmetic-limits.md) records them with tests. Recomputed here: reducing the 11 exact grade products modulo 29^4 reverses 26 of their 55 pairs. The audit's table of block pairs is recomputed by the ticket. A line for AGENTS.md is the owner's, in E55-T04. |
| 4.1, a place and all under it as one range | [E55-T01](epics/epic-55-place-paths/tickets/E55-T01-path-order.md) and [E55-T05](epics/epic-55-place-paths/tickets/E55-T05-filter-and-order.md). All 12,831,156 pairs agree with the slot-by-slot answer. The saving of 18 to 54 times is against per-place rows of prime factors that `ExactIndex` does not hold, and nothing filters by place until E15-T01. |
| 4.1, a smaller snapshot opened in pieces | [Epic 54](epics/epic-54-snapshot-in-pieces/README.md). The 10 MB snapshot, 97 ms load and 42 times smaller peak are modelled. Measured here: a 199.9 MB snapshot and 427 MB added at a load's peak. Index memory, 95.3 MB, is already within Gate C. |
| 4.2, steps between two places | [E55-T02](epics/epic-55-place-paths/tickets/E55-T02-steps-between.md), then the owner's decision before recall's order changes. Recomputed: of 237,627 pairs in one block at shared depth 1, 26 are 1 step apart and 219,700 are 4. |
| 4.3, saturation at each level | [E56-T03](epics/epic-56-term-order-and-saturation/tickets/E56-T03-level-counts.md), as reference code. A kind already has a mark of its own, so the ticket says what level counts add. The audit's further measures are optional there. |
| 4.4, the order of terms and a window rule | [E56-T01](epics/epic-56-term-order-and-saturation/tickets/E56-T01-bounded-orders.md) and [E56-T02](epics/epic-56-term-order-and-saturation/tickets/E56-T02-window-rule.md), as inputs to E46-T03, which already compares frequency and co-occurrence orders, and E30-T06. The audit's corpus and the score's formula did not arrive with its text, so its purity and moved-record figures are rerun here. |
| 4.5, how far apart an inferred list's places lie | [E55-T06](epics/epic-55-place-paths/tickets/E55-T06-spread-notice.md), a notice only. Its four bands are tried on the eval's queries before any is named. |
| 5, code sketches and vectors | A guide only. Each ticket writes the Python reference first and its own vectors. The path and step vectors were recomputed and are adopted. The fingerprint's vector cannot be reproduced: its word sets are not given. |
| 6, phases | The order above. Its first phase assumed a category index that does not exist yet, so E54-T01 measures first. |

## 0c. Audit follow-up

[Epic 58](epics/epic-58-memory-checks/README.md) tests retries and intentional repeats, follows taint to the client, checks time and support for a cited fact, and reconciles the third report's examples alongside a named pair conflict. Run the first report's [E44-T06](epics/epic-44-replay-and-admission/tickets/E44-T06-vector-crosswalk.md) after its grade comparison. Receivers review the exclusions before applying any result to client trials or lasting facts.

## 0d. Work from the fourth audit

A fourth audit, received on 2026-12-25, asks whether arithmetic on place paths can hold a person's facts and find them, starting from the [first run](epics/epic-47-assistant-eval/findings/01-first-run.md) of Epic 47's eval. Its text is not in the repository: it uses internal terms that the scan refuses. Its split of the first run's misses and its counter-examples were recomputed on 2026-12-25 and hold ([synthesis](epics/epic-59-order-and-fact-axes/findings/SYNTHESIS.md)). Its figures for the whole stack are projected, and its figures for other tools were not checked. None of its structures, lines or rule changes is an owner decision, and none of this work displaces P1 to P4 above.

| Order | Work and dependencies | Why |
|---|---|---|
| A | [E52-T07](epics/epic-52-lasting-facts/tickets/E52-T07-prototype-rerun.md), widened on 2026-12-25. Its plan concludes it ready. | The six prototypes are built and none is yet wired into the eval. Until it runs, no one knows how many of the 602 misses that no index can reach they clear. |
| B | [E59-T02](epics/epic-59-order-and-fact-axes/tickets/E59-T02-order-on-eval.md) and [E59-T03](epics/epic-59-order-and-fact-axes/tickets/E59-T03-axes-probes.md) can start now, beside A. | The first measures the order that the 93 cut misses wait for, and how many of the false answers on abstain probes it clears. The second adds the questions that would tell an index from plain recall. Both change no result. |
| C | The owner takes [E59-T01](epics/epic-59-order-and-fact-axes/tickets/E59-T01-axes-decision.md). Then [E59-T04](epics/epic-59-order-and-fact-axes/tickets/E59-T04-fact-axes.md), [E59-T05](epics/epic-59-order-and-fact-axes/tickets/E59-T05-question-to-place.md) and [E59-T06](epics/epic-59-order-and-fact-axes/tickets/E59-T06-ranges-working-set.md), in that order. | A new structure, even in a spike, is tried on the owner's word and under Epic 52's limits. |
| D | After A closes: the owner takes [E59-T08](epics/epic-59-order-and-fact-axes/tickets/E59-T08-sources-decision.md), and [E59-T07](epics/epic-59-order-and-fact-axes/tickets/E59-T07-axes-measure.md) measures. | Prompts and pastes as sources account for 382 of the 695 misses, and are policy, not structure. The index is read against the prototypes already on. |
| E | [E59-T99](epics/epic-59-order-and-fact-axes/tickets/E59-T99-finalise.md). | The index is kept only if it beats plain sorted columns on B's probes or does the same work more simply. |

| Audit topic | Disposition |
|---|---|
| Where the misses are | Adopted as the basis of the order above. 93 of 695 can be reached by an order or an index; 192 are pastes, 190 have the word in the prompt alone, 141 faded, 52 rolled off and 27 have it in neither turn. E52-T07 now reports each cause for each prototype. |
| A range of one path over records, as a retrieval layer | Rejected, as the audit rejects it. It returns what [E55-T01](epics/epic-55-place-paths/tickets/E55-T01-path-order.md)'s range returns on all 18,278 paths. No ticket. |
| One number standing for a set of facts | Rejected, as the audit rejects it. The least common multiple of codes 62 and 123 is 7,626, which 82 divides with no such fact held. Record codes stay for divisibility and verification. No ticket. |
| Codes of each fact with a filter over a bucket | Not taken up. The audit's own trial has a plain set of bits doing the same work faster. No ticket. |
| Adding or subtracting path numbers | Already refused by [AGENTS.md](../AGENTS.md) and [E55-T03](epics/epic-55-place-paths/tickets/E55-T03-arithmetic-limits.md). E59-T04 tests that the index does neither. |
| An index of facts on four axes | [E59-T04](epics/epic-59-order-and-fact-axes/tickets/E59-T04-fact-axes.md), after the owner's decision in E59-T01, in the lasting-facts spike. No word, subject or predicate is given a prime or a lattice place. |
| A step from a question to a place | [E59-T05](epics/epic-59-order-and-fact-axes/tickets/E59-T05-question-to-place.md), plain code over the closed predicate list. A place widens what is read and is never the only filter, which is the audit's own limit. |
| A working set as a union of ranges | [E59-T06](epics/epic-59-order-and-fact-axes/tickets/E59-T06-ranges-working-set.md), equal to E52-T05's assembly on its vectors. |
| Similarity as a proposer beside the index | Unchanged: [E52-T06](epics/epic-52-lasting-facts/tickets/E52-T06-paraphrase-bridge.md) proposes and the rules confirm. A model beyond the test model is E21's. |
| Standing cannot be read from a code | Adopted. The index is derived and every fact is re-checked against the log (RULE-59-04-DERIVED). |
| Recall's order and crowding by common words | [E59-T02](epics/epic-59-order-and-fact-axes/tickets/E59-T02-order-on-eval.md) measures now; [E15-T01](epics/epic-15-recall-in-full/tickets/E15-T01-exact-half.md) builds. No word is dropped from matching: MVP (i). |
| Prompts and pastes as sources, and one subject from two mentions | The owner's, in [E59-T08](epics/epic-59-order-and-fact-axes/tickets/E59-T08-sources-decision.md), with E52-T07's figures. |
| Projected figures: 796 to 840 of 1,046 recalled, and the rest | Not adopted. [E59-T07](epics/epic-59-order-and-fact-axes/tickets/E59-T07-axes-measure.md) marks each as measured or not measured. |
| Lines for failure | Adopted as lines to report against, in E52-T07 and E59-T07: the recent window's 59%, paraphrased recall above 35%, false answers on abstain probes under 5%, and plain columns not doing the same with less. |
| Further directions in the audit's last part | Not taken up. The audit itself sets them aside. |

What each piece of this work closes or feeds among earlier tickets is listed in [Epic 59's README](epics/epic-59-order-and-fact-axes/README.md#earlier-tickets-this-work-closes-or-feeds).

## 1. Establish rigour

| Order | Work and dependencies | Evidence required to move on |
|---|---|---|
| 1a | [E09-T07](epics/epic-09-scale-and-gate-c/tickets/E09-T07-indexed-verification.md), [E09-T08](epics/epic-09-scale-and-gate-c/tickets/E09-T08-capture-contention.md) and [E09-T09](epics/epic-09-scale-and-gate-c/tickets/E09-T09-snapshot-load.md) can run together. Then [E09-T03](epics/epic-09-scale-and-gate-c/tickets/E09-T03-timings-and-gate-c.md) and [E09-T99](epics/epic-09-scale-and-gate-c/tickets/E09-T99-finalise.md). | Rebuild verification from the whole log. Compare independent replay and measure the original workload in release CI, including the thin snapshot load with the open-time check. Retain the timing artifact, revision, job and all missing cells. |
| 1b | In parallel, [Epic 44](epics/epic-44-replay-and-admission/README.md) starts with version inventory, interrupted recovery, state equivalence and evidence admission. Add grade replay and the audit case table after their local dependencies. | Demonstrate a negative case for each control. Route a format or policy change to a separate versioned ticket before accepting it. |
| 1c | Continue host and signing observations in [Epic 19](epics/epic-19-client-tests/README.md) and [Epic 22](epics/epic-22-security-and-platform/README.md). Start [Epic 20](epics/epic-20-mac-timings-and-idle/README.md) timings and [Epic 21](epics/epic-21-model-and-quote-limits/README.md) comparison as their handoffs arrive. | Record support per host, fallback, signing limits, idle settings, chosen model and labelled quote results. The owner supplies decisions where required. |
| 2 | After E09, finish [Epic 13](epics/epic-13-quotes/README.md) quotes, [E14-T04](epics/epic-14-capture-and-verified-use/tickets/E14-T04-verified-use.md) verified use, [E14-T05](epics/epic-14-capture-and-verified-use/tickets/E14-T05-model-written-records.md) model-written records and E14 review. Then [Epic 15](epics/epic-15-recall-in-full/README.md) full recall and [Epic 16](epics/epic-16-idle-pass-and-verifier/README.md) idle pass, links and full verifier. | Recheck Gate C for quotes and full recall. Require exact evidence, taint and scope checks for every admitted use. Replay a repeat idle pass with no further writes. |
| 3 | [E44-T99](epics/epic-44-replay-and-admission/tickets/E44-T99-finalise.md) takes E16 and E21. [Epic 17](epics/epic-17-freeze-and-hardening/README.md) takes E44 as well as the original handoffs. | Resolve the first-version choices and prove compatibility before Gate D. Freeze the contract, run content canaries, mutation checks and the CI acceptance suite on both log kinds. |
| 4 | [Epic 45](epics/epic-45-rigour-review/README.md) reviews E21 calibration and E19, E20 and E22 platform results separately. Its evidence review also takes E17. | A second reviewer checks all relied-on pins against the app base, reproduces the exclusions and finds no unsupported release claim. Only then can E23 accept E45. |

### How to decide that the foundation is ready

- **Scale.** At 50,000 on the Linux runner, require full verification and recount each within 60 s and p95 capture wait at most 250 ms behind 200 events. Require exact recall and brute-force similarity p95 at most 50 ms each, quote check at most 100 ms p95 when available, erase at most 5 s, load at most 2 s, rebuild at most 60 s and index memory at most 300 MB. Report writes and checkpoints. Apply [foundation §5.11](../docs/foundation.md#511-scale-and-timings-gate-c) and the original amendment rule. Beyond three times a limit, stop wider work until the owner selects an amendment. Keep the measured miss visible through retest. Never substitute a smaller run or trust a checkpoint to hit the number.
- **Reproducibility.** At the candidate revision, compare every relevant event prefix with the independent reference, including late retractions, family joins, time boundaries, interrupted writes and reopens. Match canonical bytes, evidence scope, outcomes and refusal reasons. Preserve the smallest counterexample. Separate a simulated cut from a demonstrated power failure.
- **Evidence.** The handoff must identify each rule, version, artifact, run, job and covered case. Local runs remain under `checks`. An offline plan walk checks structure and derivation only. For a changed dependency classify the drift, repeat the affected tests and add fresh evidence before relying on it. Preserve the prior pin and Result. A missing report, unresolved dispute or failed control blocks reliance.
- **Exit.** Use the [ticket procedure](INITIATION.md) for each task. In the final review check `epic-45-closure-ready` and its supporting facts. Record a successor handoff separately. After a regression, record the relevant trigger and withhold downstream acceptance until a verified remedy. Recheck affected successors even if an earlier handoff fact still exists.

## 2. Disposition of the audit recommendations

| Audit topic | Baseline and next decision |
|---|---|
| §§1.1–1.2 and 7.3, versions | [E44-T01](epics/epic-44-replay-and-admission/tickets/E44-T01-format-inventory.md) checks the version registry, bounded similarity and screen. Preserve store bytes, old readers and each engine version's actual restrictions. The name is settled. |
| §1.3, recovery and scale | [Key custody](../crates/pneuma-vault/src/custody.rs) and [sweep](../crates/pneuma-vault/src/sweep.rs) exist. [E44-T02](epics/epic-44-replay-and-admission/tickets/E44-T02-recovery-cuts.md) tests the gaps. [Post-fold measurements](epics/epic-09-scale-and-gate-c/findings/04-after-the-fold.md) and [E44-T03](epics/epic-44-replay-and-admission/tickets/E44-T03-fold-equivalence.md) cover speed and equivalence separately. |
| §§2–4 and 8.2, walks and depth | [E44-T06](epics/epic-44-replay-and-admission/tickets/E44-T06-vector-crosswalk.md) assigns W-T1 to W-T13, G-T1, D-T1, P-T1 and R-T1. Reuse the [exhaustive depth comparison](../crates/pneuma-synth/tests/shared_depth.rs) and [grade tables](../docs/contracts/grades.md). Keep ordered subject history alongside any product. No word-to-prime mapping or penalty on repeated citations. |
| §§5.1–5.2 and 6, items 1–2 | [E44-T05](epics/epic-44-replay-and-admission/tickets/E44-T05-counting-replay.md) compares the current outbound-citation case with a cap pending independent use or a qualifying personal act. Test the daily candidate against current decay. [E33-T02](epics/epic-33-links-hints-and-recalibration/tickets/E33-T02-decay-recalibration.md) later measures retention of at least 95% of records cited subsequently and labels at least 200 pairs under the design's data rules. A high paraphrase share opens a design question. Similarity remains a suggestion. |
| §§7–8, items 5–7 | [E44-T04](epics/epic-44-replay-and-admission/tickets/E44-T04-admission-cases.md) checks fixed conflicts, overturn conditions, unknown and unresolved outcomes, abstention priority and personal taint clearance. Preserve downstream taint. Compare legal cases in both implementations. Do not assume the audit's proposed rule form compiles. |
| §8.3, items 3, 8 and 9 | E21 and [E45-T01](epics/epic-45-rigour-review/tickets/E45-T01-calibration-review.md) compare quantisation and quote thresholds. Zero false uses in 300 independent pairs gives a one-sided 95% upper bound below 1%. One in 300 does not. Retune on separate data and retest. E20 and [E45-T02](epics/epic-45-rigour-review/tickets/E45-T02-platform-review.md) retain the workload and idle fallback evidence. |
| §§3–6 and 8.3, items 4, 10 and 11 | [Epic 46](epics/epic-46-category-experiments/README.md) tests empty votes, power, false alarms, growth limits, missing combinations, overlap ranking, coverage versus purity and format detection. Preserve exact addresses, fixed thirds and old placement until an authorised version changes behaviour. |
| §7.3, external meaning | [E40-T09](epics/epic-40-shared-vocabularies/tickets/E40-T09-open-design-kind.md), [E41-T05](epics/epic-41-external-ontologies/tickets/E41-T05-pinned-module-case.md) and [E42-T05](epics/epic-42-plan-with-own-logic/tickets/E42-T05-ticket-kind.md) depend on their formal kind and profile handoffs. Keep external versions, mapping directions and trust explicit. An unknown stays unknown. |

## 3. Progress after the review

1. **Build one offline app.** [Epic 23](epics/epic-23-app-and-ingester/README.md) takes E17, E18 and E45, with E20 for scheduling. A single ingester serialises writes. Then run [Epic 24](epics/epic-24-mcp-server/README.md) server, [Epic 25](epics/epic-25-keys-and-signing/README.md) key custody and signing, [Epic 26](epics/epic-26-capture-paths/README.md) selected capture paths, [Epic 27](epics/epic-27-viewer/README.md) viewer and [Epic 28](epics/epic-28-similarity-runtime/README.md) similarity runtime according to their handoffs. Capture cards also need E24. A fresh Mac must trust the release identity. The [desktop trial](desktop-handoff.md) remains synthetic.
2. **Accept the slice.** [Epic 29](epics/epic-29-first-slice-acceptance/README.md) checks the integrated binary against design §10, including restore, erasure, abstention and degraded paths. Record every exclusion and its authority. An unsupported client stays excluded. Keep the comparison data from E46 isolated during the build.
3. **Widen locally.** After E45 the synthetic studies can run alongside the app. [Epic 30](epics/epic-30-categories/README.md) requires both E29 and E46. Treat all-zero votes as insufficient in the candidate and require a decision before changing policy. After E29, [Epic 31](epics/epic-31-more-clients-and-imports/README.md) clients, [Epic 32](epics/epic-32-windows-linux-and-mirror/README.md) Windows and Linux qualification and [Epic 33](epics/epic-33-links-hints-and-recalibration/README.md) links and recalibration can proceed independently. Require platform-specific flush, restart, key and accessibility evidence before advertising support.
4. **Add kinds and shared meaning.** After E30, [Epic 34](epics/epic-34-kinds/README.md) implements the remaining kind and subject replay work. [Epic 40](epics/epic-40-shared-vocabularies/README.md) supplies the integration case for [Epic 41](epics/epic-41-external-ontologies/README.md). [Epic 42](epics/epic-42-plan-with-own-logic/README.md) can finish the ticket kind after E34. Reuse the existing engine, profiles and ticket walker.
5. **Keep network work conditional.** Follow [the account design](../docs/auth.md) for [Epic 35](epics/epic-35-accounts-release-one/README.md) and [Epic 36](epics/epic-36-passkeys-and-outside-sign-ins/README.md) when the first hosted feature is selected. Keep [Epic 37](epics/epic-37-capture-card-relay/README.md) relay and [Epic 38](epics/epic-38-sync-sharing-and-remote-mcp/README.md) sync behind the applicable account checks. [Epic 39](epics/epic-39-checkpoint-signing-and-key-rotation/README.md) external signing can proceed independently after E29. None is a prerequisite for a local vault.

## 4. Onboarding and setup

[Epic 82](epics/epic-82-onboarding-setup/README.md) prototypes the local Mac and Windows first-run experience in the isolated local HTTP spike: vault creation and the recovery-key ceremony (T02), the guided first record (T05), client connection with a health check (T03) and provider key custody on the Mac (T04). Production packaging (T01), updates and migration (T06), Windows key custody (T07) and the fresh-machine acceptance drill (T99) follow their stated entry conditions and feed Epic 29's first-slice acceptance. The spike does not change the foundation's gates.

## 5. The model-agnostic assistant runtime

The owner direction of 2026-12-30 makes Pneumeral a standalone, long-lived assistant: identity and state live in the Pneuma suite, and inference is a pluggable component. This adds a runtime track beside the foundation; it does not retire any gate. [Epic 83](epics/epic-83-identity-core/README.md) puts the identity core into signed records with an instance UUID and governed anchors, [Epic 84](epics/epic-84-model-orchestration/README.md) adds the provider registry, deterministic per-task routing and vault rehydration, and [Epic 85](epics/epic-85-continuity-validation/README.md) measures continuity across model swaps, overflow, offline use and device migration. E62's throwaway-vault scope is retired in favour of the persistent runtime. E85-T01's mid-session model-swap proof landed on 2026-12-30; [design section 13](../docs/design.md#13-the-identity-core) defines E83-T01. E84-T03 follows it and E84-T01.

[Epic 87](epics/epic-87-controlled-memory/README.md) tests the local prototypes together on synthetic vaults. The selector proposes workers. The assistant checks admission and limits each disclosure.

## 6. The Pneumeral roadmap

[docs/pneumeral-roadmap.md](../docs/pneumeral-roadmap.md) sets the strategic direction and its exit gates. Phase A (sovereign continuity) is [Epic 86](epics/epic-86-sovereign-continuity/README.md) with E83, E84-T03 and E85; Phase B (model independence) is [Epic 88](epics/epic-88-canonical-continuity-packet/README.md) with E84; Phase C (idiosyncratic intelligence) is [Epic 89](epics/epic-89-idiosyncratic-intelligence/README.md); Phase D (operator neutrality) is [Epic 90](epics/epic-90-operator-neutrality/README.md); Phases E and F (contribution economy and verified beneficial work) are [Epic 91](epics/epic-91-contribution-economy/README.md). Earlier foundation work continues unchanged.

[Shared retrieval](epics/epic-93-shared-retrieval/README.md) takes priority before completing the coding MVP.

[Foundation hardening](epics/epic-94-foundation-hardening/README.md) supports that work. Check the walk rules and profile application replay first. Keep geometry, grading and erasure changes experimental pending evidence and separate decisions.

[Project handoff discovery](epics/epic-92-project-handoff/README.md) runs in parallel with these phases. It tests a local coding workflow, explicit custody and worker selection using synthetic projects. It now checks how linked inputs changed across commits and worktrees before a reviewed release. Its results do not advance a release or worker gate.

## Work allocation

Keep one ticket per branch. Give verification to the state and verifier contributor, contention to the timing contributor, and the initial conformance inventory to a third contributor. Reserve independent review for someone who did not produce the evidence. Coordinate shared contract sections, CI steps and the final scale run. The reviewer integrates evidence after changes land and records handoffs through Hence. A change of intent goes into the owning epic before implementation.

## Recheck this plan

From the repository root with the pinned toolchain, Python and Hence on the path, run the following in a shell that expands wildcards.

```sh
python3 -I development/tools/spl_lint.py --root . development/epics/*/*.spl
python3 -I development/tools/plan_walk.py --strict --offline --emit target/plan-sets development/epics/*/*.spl
cargo test --release --locked -p pneuma-rules --test plans -- --ignored
hence query explain ready-indexed-verification development/epics/epic-09-scale-and-gate-c/epic-09-scale-and-gate-c.spl
hence query why-not ready-app-binary development/epics/epic-23-app-and-ingester/epic-23-app-and-ingester.spl
```

Read the explanation, including any negative conclusion. Repeat the strict walk online before closure. Inspect the commit and report for each claim. The tests above establish agreement on the plan, while the product checks belong to the tickets.
