# Domain performance

A text capture can describe a visual requirement. Keep the original capture mode. Index a checked synthetic statement by project, subject, place, property and the declared domain of that property. No inferred placement, new kind, code or grade is written to the shipped application. Use the [E60 interpretation](../../development/epics/epic-60-retention-and-abstention/findings/SYNTHESIS.md).

## Comparison fixed before scoring

An independent author provides two disjoint sets of 32 tasks. Each has eight capture, interpretation, correction and retrieval jobs, six positives and two required holds per job. Use three local providers including the earlier candidate leader and two larger ones. Each gets the identical request and original statements. It returns one source ordinal and one domain letter, or zero. No keys, validated field map or previous responses enter the prompt. The model can nominate a source. Only the independent reader may establish a literal, its subject, scope and admissibility.

Keep separate chronological histories per job and provider. A complete positive requires the exact current source and the correct foundation domain. Separate name, full scope, domain and required holds. Invalid responses fail. Freeze choices from calibration only, using the [E78 conditions](goal-evaluation.md). Require two correct holds, at least six of eight complete results, no wrong positive decisions and a two-case lead. All raw outputs may be generated before scoring. Do not use evaluation scores to select, tune or break ties. Compare with each fixed provider and the best single provider on calibration. Check whether accepting a nomination without the independent reader would have been unsafe. Preserve independent direct replies even if the proposal disagrees. A missed opportunity and an unsupported release have different consequences.

## Evidence path

The full score of 336 explains a record's evidence. It cannot select a provider or admit an answer. Distinguish observed write receipts from the separate reference replay of verified uses. Exercise an exact later quotation, a direct reference, an unused return, a short quotation, an ambiguous quote and repeated use by the same session. Check the original bytes and record identities before accepting a later use. Report the actual counts and gaps to the target at every step.

## Local reproduction

Use an isolated [trial bridge](model-continuity.md) and a fresh directory ROOT outside the checkout. MANIFEST is a local JSON object. It maps each provider alias b, d and e to a two-element list of local adapter and weight paths compatible with the earlier provider trial. The runner uses the earlier generation worker with fresh contexts, 4,096 tokens and 12 output tokens. Supply the same files for a generation rerun. Replay of saved results needs neither the weights nor network access.

Run the following under `spikes/blind-recall`. For a new run use the same provider files, including the weight checksums recorded in the external environment file.

~~~sh
python3 -I -B domain_generation.py ROOT MANIFEST b
python3 -I -B domain_generation.py ROOT MANIFEST d
python3 -I -B domain_generation.py ROOT MANIFEST e
python3 -I -B domain_run.py ROOT capture --bridge BRIDGE
python3 -I -B domain_run.py ROOT freeze
python3 -I -B domain_run.py ROOT evaluate
python3 -I -B domain_run.py ROOT verify
python3 -I -B domain_cycle.py ROOT --bridge BRIDGE
python3 -I -B domain_cycle.py ROOT
python3 -I -B use_trial.py ROOT --bridge BRIDGE
python3 -I -B use_trial.py ROOT
python3 -I -B domain_order.py ROOT --manifest MANIFEST --bridge BRIDGE
python3 -I -B domain_order.py ROOT
~~~

The main trial applies the same E78 comparison through three provider slots. Separate calibration and evaluation rows in each history retain the prompt and reply references, job, predicted source and domain, failure type, direct answer and generation time. The policy binds calibration files, observed runtime identities and scoring code. Runtime changes require new evidence. A caller supplies the job. The trial cannot infer it for the deployed application.

The domain cycle reconstructs a temporary index from the cold, verified source cut. It separates reading with an explicit expected key from interpreting a natural question. The order check is a later exploratory run on the same cases. It moves other subjects before the first one without changing any subject's internal order. It also tries source-only requests. Its measurements do not inform the earlier policy.

The use trial checks exact spans using the reference word boundaries on a restricted ASCII fixture. It separately checks direct record references. The log replay uses the reference project setting and scripted display match, content digests, checked use events and the state fold. It never rewrites vault grades. See [findings](../../development/epics/epic-79-domain-performance/findings/01-measurements.md).
