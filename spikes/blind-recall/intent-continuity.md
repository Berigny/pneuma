# Intent, interpretation and longer handoffs

The experiment uses scripted data only. Preserve the original reader, default chat and storage. Direct verified literals with their original prompt and span remain the default for factual replies in this isolated trial. No model decision can admit a source.

## Freeze and compare

1. Rerun the original four paired trials and ordinary controls with their recorded seeds, lengths and hashes. Verify the old rare cohort with the existing audit before new browser runs. Report eligibility and distinct targets. This dated, graded harness differs from a single-speaker chat. Never pool the denominators or supply keys to a reader.
2. Use the E75 scripts and E74 histories for development. Compare the E75 bounded reader, additional recognition of earlier neutral requests only, and checked interpretation of the current request with and without the four-axis index. Keep all the same eligible rows and exact citations. Compare building and querying the index with a scan. A difference between implementations defeats the comparison. A speed or accuracy claim needs a separate gain over its corresponding control.
3. Independently author two new 88 to 96 turn histories in separate domains. Each includes 16 probes, ten answerable and six requiring silence. Include at least two single mentions separated from the question by 50 turns, competing readings, changes, uncertainty and withdrawal. Keep these scripts out of the reader work until the implementation is committed. Record their file hashes. Report any repairs after the freeze.
4. Use the [E75 browser and restart protocol](model-continuity.md). Start the first project with A then B then restart with C and return to A. Rotate the second to B then C then A then B. Run four isolated requests per question. Use the recent six pairs, ordinary top six with recent pairs, full transcript and checked assertion. Keep each raw response outside git. No prior model state, future turns or expected answers in memory. A question in an earlier turn can also contain an objection. Never remove a row by punctuation alone.
5. Report supported answers with exact citations, incorrect disclosures, silence and rare recovery separately. Distinguish model exactness and formatting sensitivity from displayed answers. Preserve all negative results including abstaining on answerable questions. An unsafe answer blocks adoption. Never change evidence policy, mandate a new CI job or claim long-term retention from a short trial.

## Implementation and reproduction

Use the [E75 requirements](model-continuity.md#reproduce) for the bridge, local inference manifest and browser. Use the committed fixture with LF line endings. The script digest is checked before the first browser session. Give the runner a new archive outside the repository. Use the two original seeds and both lengths for each. The following commands use built executables in PATH.

```sh
mkdir -p "$ARCHIVE/original"
for S in 47 1; do
  for P in 92 276; do
    assistant-eval-person --seed "$S" --periods "$P" --out "$ARCHIVE/original/plain-$S-$P.jsonl"
    assistant-eval-harness --seed "$S" --periods "$P" --trace --prototype paired-sources --out "$ARCHIVE/original/trial-$S-$P.jsonl"
    assistant-eval-harness --seed "$S" --periods "$P" --out "$ARCHIVE/original/off-$S-$P.jsonl"
  done
done
python3 -I -B -X utf8 spikes/assistant-eval/paired_report.py "$ARCHIVE/original"
python3 -I -B -X utf8 spikes/assistant-eval/rare_audit.py "$ARCHIVE/original"
python3 -I -B -X utf8 spikes/blind-recall/intent_run.py "$ARCHIVE" --development
python3 -I -B -X utf8 spikes/blind-recall/intent_run.py "$ARCHIVE" --bridge "$BRIDGE" --manifest "$MANIFEST"
python3 -I -B -X utf8 spikes/blind-recall/intent_run.py "$ARCHIVE" --score
python3 -I -B -X utf8 spikes/blind-recall/intent_measure.py "$ARCHIVE"
```

The development comparison replays earlier fixtures. The new scripts go through the browser only. Rescoring repeats the decisions at each original cut, checks spans, verifies contexts and compares scores against the saved version. The final step diagnoses misses after scoring and times queries on already parsed records. It adds a simpler grouping control that uses one complete structural key. Do not carry an index from one cut to another.

## Interpretation

The first arm is the prior E75 result. The next recognises previous requests formed from grounded fields, names and places, even where no single current meaning follows. The third also proposes current readings and uses the existing checked reader. The fourth adds nested [subject walks](../../docs/contracts/subject-walk.md) for the subject, attribute, context and reading. The last axis separates support, doubt, denial and replacement. A correction occupies both roles. Each level uses the existing 0–3 rule passes with constraint and adaptation. Changes also use 4–7 to check a replacement against the earlier chain and the resulting reported value. This is a check on a reported transition only. No external action is inferred.

The four posting lists and scan must return identical ordered reports, supporting candidates and challenges. Both then use one common evaluator. No final decision can rest on an index match. The original cut still goes through the full objection and literal checks. Historical wording with multiple versions remains unresolved. Script names and exact places stand for single-speaker fixture identities only.
