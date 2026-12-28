# E71-T05 · Acquire bodies after checking relevance

The [reader](../../../../spikes/blind-recall/early_chat.py) compares the original E70 policy with two readers using the same object relationships. One opens all earlier prompt bodies, checks the literal text and resolves objections. The other checks receipt metadata first and requests only eligible IDs. Both feed retained bodies to the same exhaustive answer check. Replies have no authority. The older wording tests keep their original citation restrictions.

## Before opening the new histories

The [object vocabulary](01-objects.md) recovers the cap and paper cases, moving support on the original 48 questions from 12 to 14 of 25. On the two extended scripts it separates the tag holder from the badge itself, taking support from 27 to 29 of 30. The 23 and 11 required silences are preserved. The five older rare misses and the wire tray miss remain. No changes were made to the existing scripts.

An early challenge exposed a shared error. Both paths originally discarded a holder report that repeated the requested value, including a place label used as a subject. A report could also repeat the old value in a correction. Regression cases now retain current and superseded literals of the requested field at the precise scope and withhold on shifting labels. A named subject in one position cannot make the same label in another position harmless. Identical paths with repeated names remain valid. References to the requested object, place or field are preserved even if the offered assertion is unscoped.

## Acquisition and comparison

The capture caller adds metadata only after both receipts arrive. Only bounded, plain, positive single-label assertions can be skipped. Rejections, corrections, unknown clauses, bindings and cautions are retained. Complex reports protect their field from exclusion, including its possible predecessors. The directory contains no source bodies. The session additionally keeps canonical qualifiers, role and transient equality tags of the current and old literals. The tags are process-local hints. A collision can retain extra rows. No tag or field supplies an answer. These data are never persisted or sent to a provider.

Check scope, role, overlap, repeated literals and every possible question reading. A proven independent attribute or separate object can justify exclusion. Explicitly different named subjects at matching depth may also be separated if no labels have shifted. Ties, omissions, changing relationships or unavailable data call for more evidence. A mismatched ordered cut or bad body aborts the run. Only the controlled capture caller can supply the trial metadata. This is no general mechanism for authenticating a caller's choice of IDs.

The two reads alternate order on each question of the same synthetic vault. Each answer and exact source position, including a hold, must agree. The comparison checks the retained ID sequence separately. Both paths memoize each field pair only during one read. The timing includes selection, loopback transport, decoding and decision. Incremental directory maintenance is charged separately and also added to total elapsed time. It excludes capture, the original E70 comparison, the following provider trial and UI rendering. Bytes count UTF-8 prompt bodies. Context counts only the answer literal. These differ from E70's formatted prompt costs.

The deliberately favourable control interleaves 120 known distractors and a late objection. Report this separately from the two unseen histories. See [the pinned result](../tickets/E71-T05-compare.md#result) for the measurements and any losses. The optional manual CI input `early_selection` runs both vault checks. Default CI runs only the self-contained Python tests.

~~~sh
cargo build --release --locked --features trial-read --manifest-path spikes/local-http-api/Cargo.toml
python3 -I -B -X utf8 spikes/blind-recall/early_chat.py
python3 -I -B -X utf8 spikes/blind-recall/early_chat.py spikes/local-http-api/target/release/pneuma-local-http-api target/packets.json
~~~
