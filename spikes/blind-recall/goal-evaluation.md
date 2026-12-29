# Goal evaluation in synthetic trials

Measure three things separately.

1. Recount each actual reply's four evidence counts with the existing [grade contract](../../docs/contracts/grades.md). Show its levels, fraction, score out of 336, reported grade and minimal gaps to Established and Durable. An unobserved grade is unknown. Never borrow a reply's grade for its prompt. A grade describes evidence about the record, without deciding the truth of its content.
2. For retrieval compare source, exact value and required silence with E77. Test which intervening acts affect a claim before evaluating its evidence. Use the original order, checked literal and live source chain. Never release an answer because of a score or a model choice.
3. On the same inputs for each of three local providers, score a proposed statement, replacement or answer against a synthetic task. For an unsupported request require an explicit hold. Record the raw response through the isolated bridge. Only the application can construct evidence/0, assign identity and count witnesses. A model is evaluated on the complete semantic proposal it controls. Its own reply cannot attest to itself.

## Frozen comparison

The three jobs are capture, revision and lookup. Use eight calibration cases and six separate evaluation cases per job, including two required holds in each split. Give all providers the same prompt and source order. No generated answer becomes another trial's input. Use deterministic generation, fresh contexts, 4,096 tokens and up to 64 output tokens. Preserve exact raw responses and elapsed times outside the checkout. Count invalid or truncated replies as failures. Keep an empty reply distinct from a hold.

Before evaluating the second split, choose separately by job. Require all calibration cases from all providers, at least eight cases with two holds and six positives, all holds correct, at least three quarters complete, no unsupported positive proposal and a lead of at least two complete cases. Otherwise abstain. This small-sample policy is a trial assumption. Compare against each fixed provider and a single calibration leader. Score coverage separately from accuracy. The selector can recommend a provider for advisory work only. Direct factual answers still require independent checks. No storage, rule, production selection or grading change follows.

## Reproduction

Use the isolated bridge and local provider manifest in the [continuity trial](model-continuity.md) and the original [E77 archive](conversational-meaning.md). Run from the repository root with a fresh external directory ROOT. The manifest must map a, b and c to local adapter and weight paths. The experiment passes no service credentials to generation. Keep all archives external.

~~~sh
python3 -I -B -X utf8 spikes/blind-recall/goal_capture.py ROOT calibration BRIDGE MANIFEST
python3 -I -B -X utf8 spikes/blind-recall/goal_capture.py ROOT/choice calibration BRIDGE MANIFEST --mode choice
python3 -I -B -X utf8 spikes/blind-recall/goal_run.py ROOT MANIFEST PREVIOUS --calibrate
python3 -I -B -X utf8 spikes/blind-recall/goal_capture.py ROOT evaluation BRIDGE MANIFEST
python3 -I -B -X utf8 spikes/blind-recall/goal_capture.py ROOT/choice evaluation BRIDGE MANIFEST --mode choice
python3 -I -B -X utf8 spikes/blind-recall/goal_run.py ROOT MANIFEST PREVIOUS
python3 -I -B -X utf8 spikes/blind-recall/goal_run.py ROOT MANIFEST PREVIOUS --verify
python3 -I -B -X utf8 spikes/blind-recall/goal_stress.py ROOT
python3 -I -B -X utf8 spikes/blind-recall/goal_stress.py ROOT --verify
~~~

Free responses use `act|name|field|place|value|previous|source` or `HOLD`. The added choice comparison asks for a numbered option or zero. Alternatives come from the evidence lines, without the key. Both runs use the same exact completion rubric. A malformed response receives no credit. An unsupported positive is a well-formed claim that fails the key. Raw choices remain separate from independently checked results.

The selector accepts a job supplied by the caller and the current local provider identities. It reads earlier completed tasks only. A missing job, a changed file identity or insufficient evidence produces no recommendation. This comparison pays the cost of all providers to observe the controls. It does not change the provider in the released chat. See [results and limitations](../../development/epics/epic-78-goal-evaluation/findings/01-measurements.md).
