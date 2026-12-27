# What survives a change of evidence?

**Keep the shipped reader unchanged.** The best performance lead is checking a source once within an immutable read. The hardest safety problem is distinguishing a genuine change back from the reappearance of stale material after erasure.

## Evidence

The four tickets pin [8d5af61](https://github.com/Berigny/pneuma/commit/8d5af616c785d5e189c3a3eb8a5dde4045424ee1) on main. All 12 jobs passed in [run 52036532417](https://github.com/Berigny/pneuma/actions/runs/52036532417) after a retry of the macOS job that never acquired a runner. The strict online walk verified 34 named results in the `vectors` report, SHA-256 `d0d6bfbe0ad18b7189d4d1d7190a3aa3ddd2f1f3779fc78591b102cfe2df0d2d`. Those checks cover synthetic cases. Timings and the replay of the four original person scripts are local measurements.

Independent review challenged the use of a pending question across vaults, a refusal with no reply and a late reply to a pre-loss request for an identity binding. The final tests also cover logged capture gaps and erasure of a conflicting binding. An act with no recorded trace cannot be checked. The [review tests](../../../tools/test_epic65_review.py) remove each dependency and review fact in turn and exercise a failed comparison, retest and review.

## What to keep testing

### [T01](../tickets/E65-T01-incremental.md) · Check each source once per read

The [incremental reader](01-incremental.md) kept the same ordered evidence at 18 checkpoints. Hot lookups were faster. Discovering changes and maintaining the index raised the median per read to 12.215–13.544 µs against 1.924–2.324 µs for a scan under the observed reuse counts. Checked reads took about 36–37 ms either way. Keep the scan at this size. The largest live table had 105 rows. A larger table with many independent selective reads before each change remains an open question.

In the [separate parsing experiment](01-parsing.md) a single verification per source per read reduced the dense 18-read series from 1,237.97 to 458.21 ms. Reusing parses as well reduced it to 139.70 ms. On the short series the combined change reduced 162.25 to 43.30 ms. The trials time different operations. None measures full assistant latency.

### [T02](../tickets/E65-T02-natural.md) · Keep clarification optional

One exchange gave 9/11 eligible answers on [library and clinic wording](02-natural.md). On [another author's set](02-independent.md) E64 gave 4/16 and the first E65 parser gave 6/16 with one optional clarification. The extension gave 3/16 from words alone and 7/16 with the same allowance. Eight prompts were offered. No identity or answer escaped on the eight controls. An offer can still interrupt someone. Sixteen eligible requests repeat four answer records. Test new relations and names before generalising.

### [T03](../tickets/E65-T03-reconfirm.md) · Ask only when invited

[Ten neutral offers](03-reconfirm.md) cost 170 question tokens and eight follow-up turns. Two restatements and one new report qualified. Two still supported a dated answer after 23 four-day periods. The loan expired. The [historical estimate](03-historical-asks.md) put 11 of 12 first offers on silence controls. The original histories had no such invitation. Their unaided score stays at 82/200. Count refusal, disagreement and silence separately and never infer permission to ask again.

### [T04](../tickets/E65-T04-continuity.md) · Separate a dated report from a current instruction

On [21 stale challenges](04-continuity.md) after loss within scope, the earlier reader gave 12 stale answers, the later-gap check gave eight and the conservative reader gave zero. The conservative reader also lost all 12 useful current answers in that panel. Matched histories can leave identical surviving evidence. A lookup over that evidence cannot tell which history occurred.

Explicit dated requests retained 41/57 attributions. With an independently bound synthetic speaker, two fresh confirmations supported attribution in the exchange. Neither restored automatic authority on replay. Keep withholding a current answer when the evidence cannot settle it. Test fresh authority without keeping a trace of erased content.

## Handoff

- **E15** should first prove a stable read boundary under concurrent edits and erasure. Time full reads including source checks, peak memory and tail latency. Compare scan and maintained postings again on larger, distinct histories only after measuring how many requests share each read.
- **E16** should offer a neutral question only with permission, identify a statement's source and date, and distinguish a newly supplied report from a current instruction. Test refusal, missing turns and a changed speaker before relying on any pending exchange.
- **E47** should keep independently authored panels and report distinct targets, repeated probes, prompts on controls, dialogue tokens, time to expiry, stale returns and useful answers lost. Require the same ordered citations after replay. Keep assisted and unaided results separate.

No owner decision is needed to continue synthetic checks. Any proposal to persist parsed material, retain a link across erasure, change stored bytes or give new authority to a fresh statement needs separate review before adoption.
