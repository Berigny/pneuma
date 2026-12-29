# Conversational meaning before evidence checks

Use E76 and older examples for development. Freeze the rules before reading two independently authored conversations. No adoption or change to storage, grades, default chat, published rules or CI requirements follows.

- Interpret each turn before deciding if it can support a claim. Distinguish narration, instructions and questions from assertions, changes, confirmations, withdrawals and uncertainty. A question may contain an objection. Reject a broken cut. Keep unclear objections when their scope cannot be cleared.
- Establish the affected subject, attribute and place. Check corrections against the earlier chain, all surviving contrary evidence and the reported value. Use the original literal, receipt and character span for direct display. Do not treat an earlier reply as testimony.
- Give the selected local model a question and a list of candidate interpretations with no values, source IDs, answers or grading keys. Ask it to nominate one candidate or abstain. Independently verify the nominated interpretation. Report agreement, rejected proposals and no proposals separately. Do not let a model choose evidence, suppress an objection, override ambiguity or block an independently verified direct answer.
- Compare the frozen E76 result with the new reader. Use the existing [browser trial](model-continuity.md) with three local providers, two four-phase sequences and a real cold restart per project. All generation contexts are fresh. In addition to the proposal, preserve the checked memory, recent, ordinary and full-history responses for each probe. Keep the scripts and any edits independent of the reader. Score after capture and replay against the recorded inputs. Include every wrong value, withheld supported answer and incorrect release in the analysis.
- A single unsafe display defeats adoption. Zero releases cannot establish discrimination. Report model performance separately from direct delivery. Use synthetic data only, retain raw outputs outside the repository and distinguish local observations from confirmed CI captures.

## Running the two comparisons

Follow [the continuity trial](model-continuity.md) for the isolated bridge, browser and local adapters. Use a fresh archive outside the checkout. From the repository root run the following for each pair. Replace ARCHIVE, BRIDGE and MANIFEST with local paths.

~~~sh
python3 -I -B -X utf8 spikes/blind-recall/meaning_run.py ARCHIVE --development
python3 -I -B -X utf8 spikes/blind-recall/meaning_run.py ARCHIVE --bridge BRIDGE --manifest MANIFEST
python3 -I -B -X utf8 spikes/blind-recall/meaning_run.py ARCHIVE --score
python3 -I -B -X utf8 spikes/blind-recall/meaning_diagnosis.py ARCHIVE
~~~

Run once with the defaults. For the second pair use ARCHIVE/transfer as the directory and add `--transfer` to each command. The first scripts were withheld until the first reader was fixed. Those scripts informed the revision. The second scripts were withheld until the revised reader was fixed. Their tests check turn order and challenge keys. The runner checks script digests before capture. The revised reader replays the earlier scripts as development examples. The first reader is also rescored on the second pair using the same prompts and receipts.

The proposal contains numbered subject, field and place labels. An integer can nominate a reading. An empty response, malformed output, zero or an invalid number cannot. A unique independently established match must pass the same evidence checks even if the model nominates it. Replaying with zero must produce the same direct assertion. The proposal is a measured advisory step and cannot add recall by construction. The E76 fallback for previously supported readings is restricted to requests without a new matching reading or an unresolved objection of the specified kinds.

Diagnosis runs after score verification. It looks up each expected citation, checks whether that claim was represented and retries the evidence check given its identity. It never inserts a missing claim, supplies an expected value to the reader or changes a score. A miss can have several causes. The [findings](../../development/epics/epic-77-conversational-meaning/findings/01-measurements.md) distinguish failure to recognise the question from opposition to a recognised claim.
