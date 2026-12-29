# Cited answers experiment

Use synthetic scripted histories in disposable vaults only. The [plan](../../development/epics/epic-73-cited-answers/README.md) covers this experiment. Do not read private study data or use a real account. Keep previous scripts and scores intact. No record format, ordinary provider default, live evidence rule or persistent index changes. Roles may begin independently against these interfaces. The integration lead owns shared files and CI.

## Direct and structured answers

T01 defines `delivery.confirm(question, rows, allowed_ids)` over the already screened chronological live prompt rows used by `early_chat.check`. Check source authority, objections and the deterministic decision again. Return None on a hold, otherwise an ordinary dictionary with exactly `subject` (object phrase), `attribute` (a definite property or "value" when the field cannot safely be subdivided), `field` (full canonical field), `scope` (a list of dictionaries with role "place" or "subject" and a label in canonical path order), `value` and `evidence` (a dictionary with id, start, end and quote). Use character offsets into the cited input with exclusive end. The quote is the exact current value. No raw text of superseded statements. Do not invent a missing attribute or widen permission to cite. Reject invalid rows or cuts. Authority and completeness of the supplied cut must be checked upstream. Validate Unicode, nested subjects, old corrections, bindings and refusals.

T02 defines `field_links.separate(wanted, offered)` and `explain(wanted, offered)` for canonical field strings, with the same interfaces and reference rule checks as E71 relations. Preserve existing decisions. Extend by explicit domains and independent properties or roles, including less familiar ones. No pairwise exemptions based on benchmark answers. No generic disjointness from spelling. Keep ambiguous shared objects, value matches, aliases, uncertainties and corrections conservative. Session-level checks remain with T05.

## Independent evaluation

T03 defines `independent_panel.histories()` following the [E71 panel interface](early-selection.md). Two scripts of 200 to 240 turns with 16 to 20 questions per script. Include four or more answerable old single mentions in each, plausible direct checks, unfamiliar wording, opposing claims, attachments, named scope and corrections. Write independently of changes to extraction, selection and delivery. Keep the keys out of all provider packets. Preserve the first integrated outcome. No tuning after seeing answers.

T04 defines `generations.predict(cases, generate, provider, output)` where cases is a list of dictionaries with `question` and `assertion` (T01 dictionary or None), generate takes a dict of system and user strings and returns a string, provider is a neutral local alias and output a fresh JSONL Path. Write each response immediately, preserving whitespace, case index, provider, arm, framed input, duration, prompt bytes, and actual raw text. Fail visibly on errors and do not silently retry. Compare bare value with structured JSON using identical literal instructions, alternating order. A third structured arm requests one short sentence. No model on absent evidence. For prose use `generations.prose_prompt(question, assertion)` and `generations.release(text, assertion)` returning the exact accepted text or None. Permit only the exact literal or a narrowly specified verbatim sentence template grounded in that assertion. Explicit refusals and any additional claims must stay withheld. No unverified output reaches chat. Define `generations.score(cases, keys, provider, output)` to validate archive coverage and frames, then rescore using keys consisting of answer and citation (opaque source id or None). Return JSON serializable per-arm metrics including exact literal generation, released support, incorrect releases, holds, suppressed positives, prompt bytes and timings. Protocol tests use stand-ins only.

## Comparison and chat

T05 compares the old and expanded relationship policies. On every question, use the immutable ordered receipt list and verify both selected and complete reads against the same Rust trial bridge. Compare exact source, literal, retained IDs and body opens. Preserve the old policies as controls. Count named-only exclusions separately from those supported by field checks. Freeze before opening the new panel. Record local runs separately from CI. Never check weights, raw archives, provider credentials or machine paths into the project.

T06 provides an explicit isolated chat trial over the local bridge with the same answer path. Closed factual questions get the literal and exact citation. Interpretation is an explicit alternative. Before a model sees an assertion, check the evidence. Show the source as a record link even for a one-word value. Failure never falls back to a broader history. Keep the ordinary server separate.

T99 requires a fresh independent check of the six pinned handoffs. An omitted relevant objection, wrong or missing source, silent loss of a generation, unsafe release, key leakage or misrepresented inference can overturn the comparison. Keep synthetic observations separate from production claims.

## Reproduction

Use the [trial bridge](../local-http-api/README.md#cited-answers-trial) and two local runtimes with the interface in `generate.mjs`. From this directory, set `RUN` to a fresh directory outside the repository. Its parent must exist. Use absolute paths for the bridge, modules and weights.

```sh
python3 -I -B provider_trial.py "$RUN" prepare "$BRIDGE"
python3 -I -B provider_trial.py "$RUN" predict first "$ENTRY_A" "$WEIGHTS_A"
python3 -I -B provider_trial.py "$RUN" predict second "$ENTRY_B" "$WEIGHTS_B"
python3 -I -B provider_trial.py "$RUN" score
```

Retain cases, separate keys, receipt lists, read counts, file digests and each individual JSONL response including withheld attempts. Score both complete archives without regenerating responses. Keep incomplete attempts for inspection. Repeating a run requires a fresh directory. The model trials are local observations. CI tests the reader and scoring protocol with synthetic inputs.
