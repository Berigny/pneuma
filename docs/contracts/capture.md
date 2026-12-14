# Capture, thin: contract

This contract fixes the thin capture of foundation section 3.3's `pneuma-capture` (step F4.4): the hook events a client delivers, each session's open turn and what closes it, the secret screen on every stream a capture seals, the display-hook witness, the stored default place, the grade inputs, and one write batch per closed turn through the vault's idempotency lookup. It implements design 6 ("Each write is one store/0 batch, all or nothing: the prompt if new, the turn's record ..., the witness if any, the place and the grade inputs") for the spine's turns (foundation 6.1). Full capture, with siblings, late deliveries, idle timeouts, pastes, capture cards, acts, taint sources, verified use and unused counts, is F8 ([W14-T01](../../development/epics/epic-14-capture-and-verified-use/tickets/W14-T01-turn-close.md)). It changes nothing in the design; where the two disagree, the design wins and this contract is wrong.

**Sources.** Design sections 3 ("Who picks the place"), 5 ("Intact") and 6; foundation sections 1.2 (integers), 2.2 (vectors), 2.5 (removal, mutants), 3.2 (dependencies), 3.3 (`pneuma-capture`, `pneuma-vault`, `pneuma-screen`, `pneuma-state`), 5.9, 6.1 (checks 1 to 6 and 12), 7.1 (F4.4) and 12 (question 28); `docs/decisions.md`, 2026-12-08 ("One time for two batches") and 2026-12-14; [profile.md](profile.md) (records, keys, the deterministic `at`), [vault.md](vault.md) (batches, the idempotency map, blobs), [screen.md](screen.md), [match.md](match.md) (the witness normalisation), [place.md](place.md) and [decide.md](decide.md) (the stored default), [state.md](state.md) (write batches, the fold). CER is used unchanged at its pinned commit: its clock seam and its millisecond form (`crates/evidence-log/src/clock.rs`).

**Files.**

| Path | What it holds |
|---|---|
| `tools/make_capture_vectors.py` | The generator. Before it writes anything it asserts the spine's three turns: A Thin 60 and C Thin 48 at `b1`, B Established 120 at `b1` also `b6`, three batches with A's next prompt in A's batch, B's planted tool tokens redacted with zero leftovers, and a second delivery of every event writing nothing and returning the first receipts. The grades are the Python fold's (`tools/ref/state.py`) over the records the reference writes. `--check` fails when the committed file differs from a fresh run or a case id below has no vector case. There are no checks against CER (`--cer`). |
| `tools/ref/capture.py` | The reference: `encode_body`, `decode_body`, `screen_streams`, `build_batch`, a `Capturer` over a modelled vault (its keys from its seed, its idempotency map, its log's seqs and times), `same_text` and `CaptureError`. Standard library only, no floating point, no clock or network access. |
| `spikes/vectors/capture/turns.json` | W1-W12: scripted sessions, from their seeds and clocks to every event's outcome, the record ids each batch wrote, and each turn's grade, score, counts, place and screen counts; R1-R8: refusals; P1-P6: stored parts; S1-S2: screened streams; T1-T5: pure batches. |
| `crates/pneuma-capture/` | The crate (F4.4): `HookEvent` and its parts, `Capturer`, `build_batch`, `ClosedTurn`, the stored parts and the screen counts, `CaptureError`. |
| `crates/pneuma-capture/tests/vectors.rs` | Every vector case through the crate: W on `MemLog` and on `SqliteLog`, record for record. |
| `crates/pneuma-capture/tests/capture.rs` | Re-ingest on both logs, the screen on every stream, two write batches under a clock that repeats or stays in one millisecond, the clock and the fold. |
| `crates/pneuma-vault/src/reads.rs` | Three reads for the capturer: `holder`, `idem_key` and `witness_hash` ([vault.md](vault.md), section 9.2). |

Every count, seq and record id in these files is a JSON string. Every secret-shaped input is carried as `utf8_hex`, planted from the screen vectors' synthetic tokens. The sessions are scripted and synthetic.

## 1. Events

### 1.1 The model

`HookEvent` is foundation 3.3's nine events: `PromptSubmitted(Turn)`, `ReplyStopped(Turn)`, `ReplyDisplayed(Turn)`, `PasteReceived(Paste)`, `CardCalled(Card)`, `ActTaken(Act)`, `ToolUsed(ToolUse)`, `SessionEnded(SessionRef)` and `Tick(Timestamp)`. A `SessionRef` is a `Client` (`claude-code`, `codex-cli`, `cursor`, `desktop`, `other`) and the client's session id. A `Turn` carries its session, the client's turn id, the client's own event or message id when the hook gives one, its bytes as delivered, the provenance labels the client's data gave (`actor`, `client`, `model`, `prompt-origin`, `turn-id`; design 5, "Intact") and, for a prompt, its origin (`person` or `automated`). A `ToolUse` carries its session and turn id, its kind and its input and output, each with its form, text or JSON (reading 1). Ids are the client's, as bytes; hook input is unauthenticated, and nothing here takes an identity from it. The Debug form of a `Turn`, `ToolPart`, `Paste` or `Card` shows its bytes as their count only, so captured text never reaches a panic message or a log line that way.

### 1.2 What the thin capture takes

A prompt, a stop, a display copy, a tool use of a kind the evidence set lists and is not a taint source, a session's end and a tick. A paste, a capture card, an act and a tool of a taint source are refused with `later-step`, and a tool of a kind the evidence set does not list with `unknown-tool`; a refused event changes nothing (reading 16). That holds for refusals of the event itself; a close the vault or the fold refuses keeps the prompt that would have closed the turn, as section 4.2 says. A tick changes nothing: the idle timeout is full capture's.

### 1.3 Tests

| Test | What it checks |
|---|---|
| `vectors::refusals_change_nothing` | R1-R8: each refusal's code, its message opening with the code, and the log head unchanged. |
| `capture::each_later_step_names_its_step` | Each `later-step` refusal's message names what full capture takes. |
| `capture::names_and_codes` | Every client, label, origin and path name round trips; the error codes in this contract's order; a vault or fold refusal carries its code. |
| `capture::an_event_s_debug_output_holds_no_captured_bytes` | A prompt, a stop and a tool use holding planted tokens: their Debug form holds none of the tokens' bytes, only counts. |

## 2. Stored parts

A capture's blob holds its redacted bytes as its declared parts (reading 2). Each part is one byte for its kind (1 `text`, 2 `tool-use`, 3 `tool-result`), one for its form (1 text, 2 JSON), its length in four bytes, big-endian, and its bytes. A prompt is one text part; a reply is its text, then each tool's input as a `tool-use` part and output as a `tool-result` part, in the order the tools arrived. An attachment is never stored by the thin capture (`record`), and a body that is not this layout is `bad-body` when read. The parts' kinds are the record's declared parts, which its stored default place reads (section 5.2).

| Test | What it checks |
|---|---|
| `vectors::stored_parts` | P1-P6: each body byte for byte, read back to its parts, and each refusal. |
| `capture::an_attachment_is_never_stored` | `encode_body` of an attachment is `record`. |

## 3. The screen on every stream

Each part is screened on its own before it is stored: `pneuma-screen`'s `redact` to a fixed point, then `leftovers` over what `redact` returned. The record's profile data counts both by class, summed over its parts, with the screen's version: `screen: {version, redacted, leftovers}`, each count a decimal string. The version is the screen's `VERSION`, "2" since screen v2 ([screen.md](screen.md), section 5), which reads a JSON string's decoded value too, so a tool input's escaped private key is redacted and counted (W12). A leftover count above zero is written with the record, never held (foundation 3.3, "Streams"). The streams are the prompt, the reply's text, each tool's input and output, a display copy kept as its own capture, and the closing prompt; pastes and card text are refused before they reach a stream (section 1.2).

The witness compare and the reply's key read the bytes before the screen (section 4.2); nothing else does, and only the blob's redacted parts and the keyed witness hash reach the disk.

| Test | What it checks |
|---|---|
| `vectors::screened_streams` | S1-S2: the redacted parts and the counts. |
| `capture::an_escaped_private_key_in_a_file_edit_is_sealed_redacted` | A file edit's JSON input holding a private-key block with `\n` escapes: the stored input holds no key body, is still JSON with `new_string` `[redacted:private-key]`, and the turn's screen data is version "2" with one `private-key` and no leftovers. |
| `capture::every_stream_is_screened_before_it_is_sealed` | Tokens planted in a prompt, a reply, a tool's input and output, a differing display copy and a closing prompt: every blob opens, holds no planted token, has zero leftovers and counts its own hits. |
| `capture::a_leftover_is_written_with_the_record_never_held` | A reply holding a provider-key shape too short to redact: the turn is written when the session ends, its profile data counts one `provider-key` leftover, and its blob keeps the shape. |

## 4. The capturer

### 4.1 Open turns

`Capturer::new(vault, shipped, scope, entropy, clock)` keeps, for each session, its key, its turns' keys by the client's turn id, its open turn (a prompt, a stop, a display copy and the tools used) and the reply carried forward as `previous`. The open turn's id is its prompt's, else its stop's, display copy's or first tool's. A stop, display copy or tool use that names another turn id is refused with `later-step` (reading 7). A prompt that names the open turn's id is kept if the turn had none, and otherwise is a second delivery that changes nothing. A second stop or display copy with the same bytes and ids changes nothing; with others it is refused with `later-step` (reading 8).

### 4.2 Closing a turn

A prompt with another turn id closes the open turn and opens its own; `SessionEnded` closes it with no prompt. The stopped reply is the turn's reply, captured by the `hook-stop` path. A display copy equal to it, after the witness normalisation over the bytes before the screen (reading 11), gives a witness; one that differs is kept as its own capture, by the `display-hook` path (reading 10). With no stop, the display copy is the reply, by the `display-hook` path, with no witness (reading 9). A turn with no reply writes its prompt alone (reading 18); a turn with neither writes nothing.

Before it seals anything the capturer asks the vault's idempotency map. The reply's key decides, else the prompt's (reading 12): when it is held, `on_event` returns `Written::Already` with the receipts of the batch that wrote it, writes nothing, and carries the held reply forward. Otherwise it builds the batch (section 5), seals each blob for its record (`Vault::seal_blob`), writes it with `Vault::write_capture`, folds what the log gained (section 4.4) and returns the vault's `Written::New`. Any other event returns `Written::New` with no receipt. The session changes only once the batch is written or found held: a write the vault or the fold refuses leaves the open turn, so the next event tries again. When the close was a prompt of another turn, that prompt is kept, waiting: the session's next prompt, stop, display copy, tool use or end first closes the open turn again with it, so it opens the next turn as it would have, and is refused with that close's error, the prompt still waiting, if the close is refused again. The event then returns that close's `Written`. What the event closes itself can only be the waiting prompt's turn, whose prompt that batch already holds, so it writes nothing new (`capture::an_event_after_a_refused_close_returns_the_close_s_new_batch`). A refusal of the closing prompt itself (`record`) drops it, as any refused event is dropped (W11; reading 16).

### 4.3 Keys and draws

A prompt's key is the profile's `prompt` key of its client, session id and event id, or turn id when the hook gives no event id. A reply's key is the profile's `turn` key of its client, session id, turn id and path, delivered by its event id, or else by the keyed witness hash of its bytes before the screen ([profile.md](profile.md), section 9). The capturer never sees the key file: `Vault::idem_key` makes a key under its id key, `Vault::witness_hash` the witness hash under its witness key, and `Vault::holder` names the record a held key belongs to (reading 15).

Every random value comes from the capturer's own entropy seam, 16 bytes as 32 lowercase hex for a key, in a fixed order: a session's key the first time the capturer meets the session; a turn's key the first time it meets the client's turn id; then, for each new blob record of a batch in batch order, the record's own `self` key and its 32-byte salt (reading 13). Each blob's plaintext is the salt, the keyed witness hash of the record's own bytes before the screen, its one idempotency key and its stored parts ([vault.md](vault.md), section 3.1), so the reference reproduces every record id from the vault's seed and the capturer's.

### 4.4 The clock and the fold

The capturer reads its clock once per batch it writes, and every record of a kind whose `at` takes the clock carries that reading in CER's millisecond form; a witness or check takes the deterministic `at` of the head before the batch (section 5.2; reading 14). After each batch it folds the fact log's new items into a `pneuma-state` fold, numbered from 1 in log order (reading 4), so each capture's record ids and grade are known at once (`Capturer::view`): nothing waits (spine check 6). A fold that refuses an item is `fold`, with the fold's code; the batch is in the log by then.

### 4.5 Tests

| Test | What it checks |
|---|---|
| `vectors::scripted_sessions_on_mem_log`, `..._on_sqlite_log` | W1-W12 on each log: every event's outcome, every record id each batch wrote, each turn's grade, score, counts, place, also and screen counts, and the head. |
| `capture::reingest_returns_the_original_receipts_on_mem_log`, `..._on_sqlite_log` | The spine twice: the second pass returns the first receipts, each marked a duplicate, leaves the head unchanged and makes no blob file; a turn after it names C as its previous turn. |
| `capture::each_capture_returns_its_record_ids_and_grade` | A Thin 60, B Established 120 and C Thin 48, read from the fold as each batch returns. |
| `capture::a_prompt_without_a_reply_is_written_alone_and_held_after` | A prompt with no reply, written alone; the next turn's batch; that prompt delivered again with the next is `Already`. |
| `capture::a_session_end_with_nothing_open_writes_nothing` | An unknown session's end, a tick, and a second end write nothing. |
| `capture::a_batch_the_vault_cannot_open_is_refused_and_writes_nothing` | A vault clock that never passes the last batch: `vault: clock-behind`, the head unchanged, no blob file. |
| `capture::a_closing_prompt_whose_close_is_refused_opens_the_next_turn` | A's close by B's prompt refused with `vault: clock-behind`; B's stop closes A again, with B's prompt, and is kept; the end writes B: two turns and two prompts (K11). |
| `capture::an_event_after_a_refused_close_returns_the_close_s_new_batch` | As above, but C's prompt follows B's refused one: it closes A again, a new batch, then B, whose prompt that batch holds, and returns `Written::New` with A's batch, not B's `Already`. |
| `capture::a_restarted_capturer_folds_the_log_it_finds` | A new capturer's fold equals a fold of the fact log numbered from 1. |
| `capture::the_clock_is_read_once_per_written_batch` | Three readings for the spine, none for its second delivery. |
| `capture::same_text_reads_utf8_through_the_witness_normalisation` | UTF-8 compared after the witness normalisation; other bytes compared as bytes. |
| `reads::a_second_delivery_returns_the_original_receipts_and_writes_nothing` (`pneuma-vault`) | `holder`, `idem_key` and `witness_hash` against the key file. |

## 5. The batch

### 5.1 A closed turn

`ClosedTurn` holds what its batch is built from: the client, the project's scope key, the session's key, the clock reading, the fact log's head before the batch (its seq and `received_at`), the prompt (new, with its fields, or held, by its record id), the reply (its fields, path and parts), the display copy (none, a witness, or a differing copy with its fields), the reply carried forward and the closing prompt (new or held). A captured record's fields are its `self` key, its blob's content hash, the turn's key, its labels and its screen counts.

### 5.2 Order and records

`build_batch(turn, shipped)` is pure: the same closed turn gives the same records, in this order (reading 6):

1. the prompt, if new: `prompt`, subject its own key, its `client`, `scope`, `session`, `turn`, `origin`, `labels`, `screen` and no flags;
2. the reply: `turn`, subject its own key, with `path`, `prompt` (the prompt's id, new or held, or none), `previous` (the session's reply carried forward, or none) and the same fields;
3. if the display copy matched: `witness`, subject the reply, `copy` the reply, read at the head before the batch, its `at` derived from that item's `received_at`, its `period` that item's, and no rule run ([state.md](state.md), reading 7);
4. the reply's stored default place: `place-claim` by the service, `address` the default and `also` the rest, from the place set's type list with nothing open (`Shipped::stored_default`; [place.md](place.md), section 2);
5. if the display copy differed: the copy as its own `turn` with path `display-hook`, its own default place, and a `check` of `display-differs` on the reply naming the copy, read as the witness is (foundation 3.3, "Witness");
6. if a prompt closed the turn: that prompt, if new, then `next-prompt` on the reply, naming it (foundation 3.3, "Turn close").

With no reply, the batch is the prompt alone, if new, and no closing prompt. Every record's actor is the service. The grade inputs are these facts, which the fold counts; the batch holds no grade event (reading 5). `record` when the profile refuses a record.

### 5.3 Tests

| Test | What it checks |
|---|---|
| `vectors::pure_batches` | T1-T5: each closed turn's record ids and kinds, in order. |
| `test_capture.Batch` (`tools/ref/tests`) | Every T record passes the profile check; the orders; a tool places a reply with Actions in "also"; the witness reads at the head before the batch. |

## 6. Two write batches

`pneuma-state` reads a run of log items with one `received_at` as one write batch ([state.md](state.md), reading 1), and CER gives a batch the last one's time when its clock repeats or its next reading falls in the same millisecond. Question 28's default ([decisions.md](../decisions.md), 2026-12-08 and 2026-12-14) has the vault open each batch past the last batch's `received_at`; the capturer writes each closed turn as one batch through it, and nothing else, so two captures are two write batches.

| Test | What it checks |
|---|---|
| `capture::a_repeated_reading_gives_two_write_batches` | A vault clock that gives one reading three times: the two captures' items are two runs of one `received_at` each, in order, on `MemLog` and `SqliteLog`, and the fold takes every item. |
| `capture::a_reading_in_the_same_millisecond_gives_two_write_batches` | A vault clock whose next reading falls in the last batch's millisecond: likewise. |

## 7. Refusals

| Code | When |
|---|---|
| `later-step` | A paste, a capture card, an act, a tool of a taint source, a stop, display copy or tool use of another turn id, or a second stop or display copy with other bytes: full capture's (F8). |
| `unknown-tool` | A tool kind the evidence set does not list. |
| `record` | A record the profile refuses, an attachment stored, or a part of 2^32 bytes or more. |
| `bad-body` | A body that is not the stored parts layout. |
| `vault` | The vault refused, with its code (`vault: clock-behind`). |
| `fold` | The fold refused an item the vault wrote, with its code. |

No message carries captured bytes, a key or a path.

## Cases

Every named case, one row each. A vector case covers an id when its name is the id or begins with the id and `-`.

| Case | Input | Expected |
|---|---|---|
| W1 | The spine's three turns, B with a shell tool whose input and output carry planted tokens, C closed by the session's end; then every event again | Three batches, A's next prompt in A's batch; A Thin 60 and C Thin 48 at `b1`, B Established 120 at `b1` also `b6`; B's tokens redacted with zero leftovers; the second pass `already` with the first ids |
| W2 | A stop and a display copy that differs | The reply, its place, the copy as its own `display-hook` turn, its place and a `display-differs` check |
| W3 | A display copy and no stop | The copy as the reply, by `display-hook`, with no witness |
| W4 | A prompt with no reply, closed by the next prompt | The prompt alone, then the next turn's batch |
| W5 | Prompt and stop with event ids, each delivered twice, then the session again after its end | One batch; the repeats change nothing; the session again `already` |
| W6 | Two sessions interleaved | Each session's turns and `previous` its own |
| W7 | An automated prompt and two labels | Origin `automated`, the labels as given |
| W8 | The ends of two sessions never met, and a tick | Nothing written |
| W9 | Tokens planted in the prompt, a tool's output, the reply and a differing display copy | Each record counts its own hits, with zero leftovers |
| W10 | An empty prompt and an empty reply with an empty display copy | Captured as values with a witness; the next prompt, already held, `already` at the session's end |
| W11 | A, then B's prompt while the vault's clock repeats the setting's reading for 100 readings, then B's stop and the session's end | B's prompt `vault`; B's stop closes A again with B's prompt, `new`; the end writes B, `new`; two turns |
| W12 | A file edit whose JSON input holds a private-key block as one line with `\n` escapes | One turn whose screen data is version "2" with one `private-key` redacted and no leftovers |
| R1 | A paste | `later-step` |
| R2 | A capture card | `later-step` |
| R3 | An act | `later-step` |
| R4 | A tool of a kind the evidence set does not list | `unknown-tool` |
| R5 | A `web-fetch` tool | `later-step` |
| R6 | A second stop with other bytes | `later-step` |
| R7 | A stop of another turn id | `later-step` |
| R8 | A second display copy with other bytes | `later-step` |
| P1 | Text, a JSON tool use and an empty tool result | The body |
| P2 | No parts | The empty body |
| P3 | A kind byte of 9 | `bad-body` |
| P4 | A form byte of 3 | `bad-body` |
| P5 | A length past the body's end | `bad-body` |
| P6 | A header cut short | `bad-body` |
| S1 | A bearer token in text, a secret assignment in JSON, a provider key in a tool result | Each redacted, one hit each, no leftovers |
| S2 | A placeholder assignment | Kept, no hit |
| T1 | A new prompt, a reply with a tool, a matching display copy, a previous turn and a new closing prompt | Prompt, turn, witness, place at `b1` also `b6`, prompt, next-prompt |
| T2 | A held prompt, a differing display copy and a held closing prompt | Turn, place, turn, place, check, next-prompt |
| T3 | An automated prompt and no reply | The prompt alone |
| T4 | A `display-hook` reply and no prompt | Turn and place |
| T5 | Nothing | No record |

## Claims

| Claim (foundation 3.3, 5.9, 6.1 and 7.1's F4.4) | Recomputed | Verdict |
|---|---|---|
| A second delivery returns the original receipts, creates no blob file and leaves the head unchanged (spine check 5) | `capture::reingest_*` on both logs; W1 and W5 | Confirmed |
| Three capture batches, one `commit` each, with A's next prompt in A's batch (spine check 1) | W1 on both logs; the generator asserts the first batch's kinds | Confirmed here; the spine test is F4.7's |
| As of the last seq, A Thin 60, B Established 120, C Thin 48 (spine check 2, grades and scores) | W1 in the Python fold and the Rust fold | Confirmed here; the exact products and codes (checks 2 and 3) are F4.7's |
| Every record passes the profile checker (spine check 4) | Every record the vault writes passes its checks; T records in `test_capture` | Confirmed |
| Nothing waits: each capture returns its record ids and grade (spine check 6) | `capture::each_capture_returns_its_record_ids_and_grade` | Confirmed |
| Each stream is screened before it is sealed | `capture::every_stream_is_screened_before_it_is_sealed`, W9, S1 | Confirmed |
| A private key escaped in a tool's JSON input is redacted and counted | `capture::an_escaped_private_key_in_a_file_edit_is_sealed_redacted`, W12 | Confirmed |
| A non-zero leftover is written with the record, never held (foundation 3.3, "Streams") | `capture::a_leftover_is_written_with_the_record_never_held` | Confirmed |
| B's tool input and output tokens are redacted with zero leftovers (spine check 12, its capture part) | W1's B: one `secret-assign` and one `provider-key` redacted, every leftover 0 | Confirmed here; the term-id search is F4.5's |
| Two captures under a clock that repeats a reading, and one within the same millisecond, are two write batches to `pneuma-state` | Section 6's tests on both logs | Confirmed |
| An empty reply is captured as a value | W10 | Confirmed |
| A close the vault refuses keeps its closing prompt, which opens the next turn once the close is written | W11, `capture::a_closing_prompt_whose_close_is_refused_opens_the_next_turn` | Confirmed |

## Conformance

- **Files and envelope.** `turns.json` follows the envelope in [README.md](README.md). W: `{vault_seed, capture_seed, scope, setting_at, vault_clock, capture_clock, events}` to `{steps, turns, head}`; each step `{outcome: none}`, `{outcome: new | already, records}` or `{error}`. R: the same input to an error. P: `{parts}` to `{body}`, or `{body}` to an error. S: `{streams}` to `{parts, screen}`. T: `{turn}` to `{records, ids}`.
- **Events.** `{event, session, turn, text, event_id, labels, origin, client}`, a tool's `{kind, input, output}` with `{form, text}`; `text` is plain ASCII or a `utf8_hex` carrier. A missing `labels` is all five, a missing `origin` is `person` and a missing `client` is `claude-code`.
- **The modelled vault.** The vault's seed draws the key-encryption key, then the witness key and the id key; the vault's clock gives the genesis (two lines), the six shipped sets and the setting its first three readings, and each batch the next.
- **Error codes.** `CaptureError::ALL`, in this order: `later-step`, `unknown-tool`, `record`, `bad-body`, `vault`, `fold`. The generator passes the same list from `tools/ref/capture.py`, `test_capture` checks this line against it, and `capture::names_and_codes` checks it against `CaptureError::ALL`.
- **Decimal members.** `head`, `counts`, `score`, every screen count, every seq and every `read` are decimal strings.
- **Byte for byte.** Record ids are compared as text, so every field of every record, every key and salt drawn, and every blob's content hash are compared with them.

## Ablation

None. The thin capture has no rule-like part of its own: the default place and the tool kinds are the shipped sets' ([decide.md](decide.md)), the screen's classes are [screen.md](screen.md)'s, and the batch's order and fields are fixed by the vectors record for record. The hand list below changes what cargo-mutants cannot.

## Mutants

### Hand list

Changes that cargo-mutants cannot make, each in `tools/hand_mutants.toml` with the test that must fail.

| File | Text | Replacement | Test that must fail |
|---|---|---|---|
| `crates/pneuma-capture/src/streams.rs` | leftovers scanned over the redacted bytes | over the bytes as delivered | `capture::every_stream_is_screened_before_it_is_sealed` |
| `crates/pneuma-capture/src/streams.rs` | the stored part's bytes, redacted | the bytes as delivered | `capture::every_stream_is_screened_before_it_is_sealed` |
| `crates/pneuma-capture/src/capturer.rs` | the blob's witness hash over the bytes before the screen | over the stored parts | `vectors::scripted_sessions_on_mem_log` |
| `crates/pneuma-capture/src/capturer.rs` | the witness compare of the stop with its display copy | the stop with itself | `vectors::scripted_sessions_on_mem_log` |

### cargo-mutants

`cargo mutants -p pneuma-capture` with `.cargo/mutants.toml`, on 2026-12-14:

| Crate | Mutants | Excluded | Caught | Unviable | Missed | Timed out |
|---|---|---|---|---|---|---|
| `pneuma-capture` | 121 | 0 | 76 | 45 | 0 | 0 |

The first run, of 122 mutants over an earlier draft, missed four, each a test gap and none excluded: the match guard that names a second display copy's step, replaced with `true` or `false`, which changed only the refusal's message, now checked by `capture::each_later_step_names_its_step`; and `ScreenCounts::leftover_total` returning 0 or 1, a sum nothing read, now removed. The second run gave the row above, with no exclusion for this crate. A private type of `capturer.rs` was then renamed, since `pneuma-place`'s guard reads any type named `Open` as an open set; a third run over that file alone tested its 64 mutants: 41 caught, 23 unviable, none missed and no timeouts.

## How this was checked

- `python3 -B tools/make_capture_vectors.py --check` builds every case from the reference and asserts the spine.
- `python3 -B -m unittest discover -s tools/ref/tests -t tools` runs `test_capture.py`.
- `cargo test --locked -p pneuma-capture` reproduces every vector, on `MemLog` and `SqliteLog`, in temporary folders.
- `cargo mutants -p pneuma-capture` checks for unexplained mutants.

## Readings

1. **A tool's content.** Foundation 3.3's sketch gives `ToolUse` no content and says `ToolUsed { kind }` "reports a tool call by kind, never its content", yet its "Streams" screens "each tool input and output" before sealing, and spine check 12 plants tokens in B's tool input and output. Reading, a departure from the sketch: `ToolUse` carries its input and output, each with its form; the log never holds them, and no event names them; they are stored, screened, as `tool-use` and `tool-result` parts of the turn's blob, after the reply's text, in the order the tools arrived. So the turn's declared parts include them, and its default place reads Actions (B at `b1` also `b6`).
2. **The stored parts.** The foundation says a blob holds "the redacted bytes" and a record has "declared parts", but not how a turn with several parts is laid out. Reading: section 2's layout, a kind byte, a form byte and a four-byte length per part. Recall (F4.5) reads the text view from it; `pneuma-recall` cannot depend on this crate (foundation 3.2), so it reads the same layout from this contract.
3. **Screen counts.** Reading: each part is screened on its own, so a token never spans two parts, and the record's counts are the sums over its parts; a display copy kept as its own capture counts its own.
4. **Numbering the fold.** `pneuma-state` folds each item at the seq one above its head ([state.md](state.md), reading 2), and the vault's fact log leaves out CER's genesis lines and checkpoints ([vault.md](vault.md), reading 25), so its first record is at seq 3. Reading: the capturer folds the fact log's items numbered from 1 in log order; only order and `received_at` reach a count or a grade, and the records' own `read` stays CER's seq. The spine (F4.7) and recall (F4.5) meet the same gap; a reading in the state contract that lets the fold start at the log's first record would replace this one.
5. **Grade inputs, not a grade record.** Foundation 3.3's vault paragraph lists "the grade record" among a capture batch's records, design 6 "the grade inputs", and the fold lists a grade event only for a record of an earlier write batch ([state.md](state.md), reading 40). Reading: the batch holds the facts the fold counts and no grade event; `Capturer::view` gives each capture's grade as soon as its batch is folded, and the grade events the fold lists as due are written by full capture's idle pass (F8).
6. **`build_batch`'s shape.** The sketch's `build_batch(state, t, keys) -> CaptureBatch` seals blobs, which needs the vault's entropy and keys. Reading: `build_batch(t, shipped)` returns the records, pure, and the capturer seals each blob once for its record ([vault.md](vault.md), reading 10). The thin batch reads nothing of the fold; F8's verified use adds it.
7. **One turn id.** Reading: a stop, display copy or tool use names the open turn's id; one that names another turn is a sibling or a late delivery, full capture's, and is refused with `later-step`. The open turn's id is its prompt's, else the first of its stop, display copy or tool use.
8. **Second stops and copies.** Foundation 3.3 makes every version its own record, linked as a sibling (F8). Reading: the thin capture keeps the first, takes a second with the same bytes and ids as a second delivery, and refuses one with other bytes with `later-step`.
9. **A display copy with no stop.** Reading: it is the reply, by the `display-hook` path, with no witness, since there is nothing for it to match.
10. **A display copy that differs.** Foundation 3.3 keeps it "as its own capture and named in a `check` fact". Reading: a `turn` of path `display-hook` with the reply's prompt and previous, its own stored default place, and a `check` of `display-differs` on the reply naming it, read at the head before the batch, in the reply's batch. Its key is its own path's, so it is held apart from the reply.
11. **The witness compare.** Foundation 3.3 compares "before redaction"; [match.md](match.md) normalises text. Reading: when both are UTF-8, `witness_equal` over the bytes before the screen; otherwise equal bytes.
12. **Which key decides.** The vault's `lookup` returns the receipts of the first held key. Reading: the reply's key decides, and the prompt's for a turn with no reply; when it is held, nothing is sealed or written, the held reply is carried forward, and `on_event` returns `Written::Already`. A prompt whose key is held is named in a new batch by `Vault::holder`'s record id. A prompt with no reply whose key is held, a closing prompt written in the turn before, returns `Already` at the session's end (W10).
13. **Random keys.** Profile reading: `self` and `session` keys are 32 lowercase hex. Reading: each is 16 bytes from the capturer's own entropy seam, in section 4.3's order, so a test seeds it and the reference reproduces every record. The thin capturer keeps session and turn keys in memory only: a restarted capturer mints new ones, and full capture (F8) keeps them across restarts.
14. **Times.** Reading: the capturer reads its own clock once per written batch, and every record of a kind whose `at` takes the clock carries that reading in CER's millisecond form; derived events take the deterministic `at` of the head before the batch, as the state vectors' writer does. CER sets `received_at`; the vault opens each batch past the last.
15. **The vault's reads for the capturer.** The capturer needs keys under the vault's id and witness keys, and the record a held prompt's key names, and foundation 3.3 gives it neither the key file nor a read for them. Reading: `Vault::idem_key`, `Vault::witness_hash` and `Vault::holder` ([vault.md](vault.md), section 9.2), so no key leaves the vault.
16. **Refusing later steps.** Foundation 3.3 lists the nine events; F8 handles pastes, cards, acts and taint. Reading: the thin capture refuses what it would otherwise get wrong, with `later-step` naming the step, rather than dropping it: a taint source's tool is refused, so no reply that should be tainted is written untainted. A refused event changes nothing; a key drawn before a vault refusal is spent. The owner chose on 2026-12-14 (F4 milestone review, K11) that this holds only for refusals of the event itself: when the vault or the fold refuses a close, the closing prompt is kept as the next turn's start (section 4.2), so a refusal such as `clock-behind` cannot lose the next turn. The refused close spends its keys, salts and capture-clock reading, and the retry draws its own.
17. **Labels and origin.** Design 5's provenance items "come from client data only". Reading: a turn's `labels` are the event's, as the hook delivered them; a prompt's `origin` is the event's; the client is the session's.
18. **A prompt alone.** Reading: a turn with a prompt and no reply, closed by the next prompt or the session's end, writes its prompt alone, with no `next-prompt`, which names a reply; the next turn's reply names its own prompt.
19. **What carries forward.** Reading: `previous` is the session's last reply written or found held; a prompt alone does not change it, and the session's end does not clear it.
20. **A session's end.** Reading: it closes the open turn and keeps the session's keys, so a later prompt of the same session id continues it; whether that delivery is late is F8's.

## Done when

- `python3 -B tools/make_capture_vectors.py --check` passes, so the vectors match this contract and every case id above has a vector case.
- `cargo test --locked -p pneuma-capture` passes, on `MemLog` and `SqliteLog`.
- Every hand mutant fails its test.
- `cargo mutants -p pneuma-capture` finds no missed or timed-out mutant apart from those `.cargo/mutants.toml` excludes with a reason.
- `cargo test --locked -p pneuma-synth --test spine` passes checks 1 to 6 (F4.7).
- Every reading has a default.
