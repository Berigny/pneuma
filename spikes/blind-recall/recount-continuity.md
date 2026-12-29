# Historical use, subject roles and a cold restart

[E81 plan](../../development/epics/epic-81-recount-continuity/README.md) · [Local measurements](../../development/epics/epic-81-recount-continuity/findings/01-measurements.md)

This is a scripted single-user experiment on a disposable project. Keep the E80 control, shipped rules, grade formula, evidence bytes and ordinary reads intact. The role readers are offline probes. They do not choose a provider or change the answer delivered by the application.

## History

Keep a verified match separate from the later decision to count it. Rebuild from the vault when entering or leaving the managed trial. After the first taint derive each new prefix in full. For each original evidence batch keep its match, order, family and copy information. Ask the existing rules about the taint and individual person clearances visible at the requested head. A source can be credited only once per family. A clearance cannot supply an absent match or revive a superseded source. Freeze admission at erasure of either participant. This preserves both denied and admitted decisions and keeps the occupied family slot.

Observe the source and the citing reply before the flag, after it, after individual clearance and after reopening. Include duplicate acts, an unrelated clearance, a match while already tainted, competing identifier and literal matches, and erasure. Compare ordinary and managed requests through one actor. Do not change old scores at earlier reads. Replaying every affected prefix is a small-log reference implementation. Measure the cost and compare an incremental derivation before wider use.

## Restart

Use the [local bridge](../local-http-api/README.md) built with `trial-read` and enable `PNEUMA_TRIAL_VERIFIED_USE=1` on the loopback chat server. Keep the same vault, keys, browser profile and fixed loopback origin including port. Use a single tab and a dedicated synthetic session. Only the trial keeps a random conversation label in browser storage. New chat and successful end rotate it. Clearing storage, changing port or denying access breaks browser continuity. The label is neither authentication nor authority over stored records.

The server reserves a numbered turn for a specific session and prompt. The bridge alone locates the session using existing idempotency keys, verifies prompt and reply records and checks the previous link. It rejects erased, incomplete, mixed or gapped numbered histories. The trial supports turn-1 through turn-2048 with idle timeout disabled. It probes the bounded suffix even when a different stored session could hide a gap. Unnumbered histories and arbitrary client identifiers are outside this guarantee. An intervening command or process restart invalidates the reservation. No receipt is retained in the browser. Continuity means newly recalled evidence and a linked next turn. The UI starts with an empty transcript and no native provider history.

## Subject roles

Start with E80 property interpretation as a control. Each panel consists of explicit synthetic statements, a question, an operation and separate answer keys. Pass only the operation, project, statements, question and optionally a proposed line to a reader. Read the exact property, domain and literal from the independently checked ledger. The model cannot choose a subject, override an objection, supply text or promote a hold.

1. Freeze the single-request reader after calibration. Test the independent evaluation split once.
2. Preserve the results. Use those questions for development of the background vocabulary. Test a separately authored challenge once.
3. Preserve both results. Require distinct whole names in two clauses, one explicit request and a bounded reference role. Test the independently authored final panel once. Treat later changes, including the overlap guard, as replay only.

The evaluator checks the original order and three seeded orders, 229, 547 and 863. Preserve chronology within a scoped claim. Keep opaque histories intact. Compare original source identities after undoing each permutation, verify exact offsets, value, prior value, subject, place, project, property and domain. Count any incorrect release as unsafe. For each presentation try no nomination, zero, malformed suggestions and every available source. Repeat the archived E80 responses separately only after checking each file digest, input and order. No provider call is required.

~~~sh
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_role_*.py'
python3 -I -B -X utf8 spikes/blind-recall/role_replay.py OUTSIDE/measurements.json
python3 -I -B -X utf8 spikes/blind-recall/role_replay.py OUTSIDE/with-history.json --previous E80_ARCHIVE
cargo test --locked --release -p pneuma-capture -p pneuma-state
cargo test --locked --manifest-path spikes/local-http-api/Cargo.toml --features trial-read
~~~

Run the Node suite with `PNEUMA_VERIFIED_BRIDGE` pointing at the trial binary and `PNEUMA_UI_BROWSER` set to an installed browser channel. The restart fixture uses a temporary browser profile, two loopback servers and two bridge processes, a scripted provider and a single disposable vault. Check the previous link again from the Rust side. The optional live provider checks are separate.
