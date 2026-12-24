# What the reader learns about an outside page

[E58-T02](../tickets/E58-T02-taint-paths.md) · [First evaluation](../../epic-47-assistant-eval/findings/01-first-run.md#where-the-vaults-misses-come-from) · [Capture contract, section 9](../../../../docs/contracts/capture.md) · [Evidence decisions, section 4](../../../../docs/contracts/decide.md)

## Replay the observed case

The [evaluation test](../../../../spikes/assistant-eval/tests/taint_paths.rs) runs the generator and the vault for seed 2, one period, with tracing enabled. The answer key for `p00006` calls for abstention. Four turns match on a common word. The script records two outside page reads among those hits. The hook sent the tool use for `t000006`, and the fold labels the turn. The card sent the reply and its displayed hash for `t000003`, and the fold sees a clear flag. Counting both reads measures how often the reader encounters the scripted material. Counting only the second measures the gap in labelling.

## Reopen a vault under the thin server

The [reader and citation tests](../../../../spikes/mcp-thin/tests/taint_paths.rs) use four sessions in a throwaway project. The clean hook answer names one berth. Three variants of a different answer cite that first record by id. Only the hook reports the page read. The capturer writes the inputs directly. A fresh server opens the vault over stdio and answers `recall`, `get`, `why` and `handover`.

| Input | Recall | Get and explanation | Handover | Matched id citation from this reply |
|---|---|---|---|---|
| Clean hook control | Hit | Clear flag | Context only | Cited target |
| Hook with `web-fetch` | Hit | Tainted | Refused for taint | Refused for taint |
| Card with a matching display hash | Hit | Clear flag | Context only | One link item each for reply and target |
| Unmatched paste | Skipped | Clear flag, `get` reports `unmatched-paste` | Ineligible | Refused as `not-captured` |

The final column comes from a separate call to the shipped evidence set. It uses the ids parsed from the stored bytes, vault verification, the recorded capture paths, sessions and the single logged taint event. The test supplies each match as a batch input. The decision adds zero constraint and adaptation items in every case. The reader logs use, and the probe writes no citation or grade change. A link says the record was cited. Here the citing text disagrees with its target.

## Candidate source check for facts and the brief

The acceptance case `proposed_fact_and_brief_sources_require_observed_history_even_on_a_hook` reads each captured path and replays the actual taint events. The test supplies one additional input, whether the adapter observed outside reads for that turn. The current trial has no such assurance. The candidate accepts the clean hook with observed history. It excludes the same hook with history unavailable, the labelled hook even with complete reporting, the card despite its link items and the unmatched paste. This is a proposed source requirement. It establishes neither the truth of the cited claim nor a change to shipped eligibility.

## Checks for the receiving tickets

- **E24 and E26** should carry these cases through each host adapter. The [thin hook](../../../../docs/spikes/mcp-thin.md) omits tool events. Distinguish a reported clean history from an unavailable one before treating any card as a trusted source. A matching display hash witnesses the bytes. Test that a card with missing history cannot supply positive trust for a new fact even when its id citation qualifies for a link.
- **E14 and E15** should send each hit and direct read into a fresh session. Assert that a tainted result writes a `received` event, that the receiving turn and its proposed replacement stay tainted across replay, and that the clean record keeps its grade and links. Repeat after clearing only the original turn. [Receiving session](../../epic-14-capture-and-verified-use/tickets/E14-T05-model-written-records.md) · [Full read path](../../epic-15-recall-in-full/tickets/E15-T03-get-brief-and-two-clients.md)
- **E15 and E52** should repeat the candidate case with observed host capabilities through fact derivation and the brief. Make the clean control reachable. Require the other three records and the hook with missing history to contribute no fact and no brief text. Check that the labelled hook stays out of the full similarity list. The thin server always returns an empty similarity list and has no brief. [Derived facts](../../epic-52-lasting-facts/tickets/E52-T02-derived-facts.md)
