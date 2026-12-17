# Capture: contract

This contract fixes foundation section 3.3's `pneuma-capture`: the thin capture of step F4.4, turn close in full of step F8.1a, the adaptation events of step F8.1b, the taint sources of step F8.1c, session lineage of E14-T06, and capture settings and recorded gaps of E14-T07. It covers the hook events a client delivers, each session's open turn and the four causes that close it (the next prompt, the session's end, the idle timeout and a late delivery), every version of a reply as its own record linked as a sibling, display copies, the secret screen on every stream a capture seals, the stored default place, the grade inputs, one write batch per closed turn or late delivery through the vault's idempotency lookup, each batch's copy groups, and the adaptation events: an automated prompt's origin, the person's pastes, kept out of recall until a capture by another path matches one, capture cards numbered under their chat's session id, the person's copies, reuses and attaches, and the lineage events that follow them (section 8), and the taint sources: a tool that brings outside content, a model's flag of a turn of its own session, and the person's clearing of a turn's taint (section 9), and each session's record of the parent its client reported (section 10), and the person's switch of capture on or off and the `not-captured` record of a turn a client's ids show the app did not capture (section 11). It implements design 6 ("Each write is one store/0 batch, all or nothing: the prompt if new, the turn's record ..., the witness if any, the place and the grade inputs") for the spine's turns (foundation 6.1) and for foundation 3.3's "Turn close", "Witness", "Siblings", "Late and out-of-order deliveries", "Pastes", "Capture cards", "Automated prompts" and "Provenance items", and design 7's "Taint". Verified use and unused counts (F8.2) are later steps of full capture ([E14-T01](../../development/epics/epic-14-capture-and-verified-use/tickets/E14-T01-turn-close.md), [E14-T02](../../development/epics/epic-14-capture-and-verified-use/tickets/E14-T02-adaptation-events.md) and the tickets after them). It changes nothing in the design; where the two disagree, the design wins and this contract is wrong.

**Sources.** Design sections 3 ("Who picks the place"), 5 ("Intact", "Adaptation", "Witnesses", "Capture cards") and 6; foundation sections 1.2 (integers), 2.2 (vectors), 2.5 (removal, mutants), 3.2 (dependencies), 3.3 (`pneuma-capture`, `pneuma-vault`, `pneuma-screen`, `pneuma-state`), 5.9, 6.1 (checks 1 to 6 and 12), 7.1 (F4.4, F8.1a and F8.1b), 8.2 (MVP (l) and (q)) and 12 (question 28); `docs/decisions.md`, 2026-12-08 ("One time for two batches"), 2026-12-14 (with "Readings of turn close in full") and 2026-12-15 ("Readings of adaptation events") and 2026-12-16 ("Readings of taint sources", with the hook tool names); [profile.md](profile.md) (records, keys, the deterministic `at`), [vault.md](vault.md) (batches, the idempotency map, blobs), [screen.md](screen.md), [match.md](match.md) (the witness normalisation), [place.md](place.md) and [decide.md](decide.md) (the stored default), [state.md](state.md) (write batches, the fold). The evidence store's clock seam and its millisecond form are used unchanged (`crates/pneuma-log/src/clock.rs`). Since Epic 43 the evidence store is the app's own, copied from CER at commit `015d60cd` (design 1; `NOTICE`): CER's `evidence-core`, `evidence-coordinate`, `evidence-log` and `evidence-store`, and their `evidence_*` paths, are this repository's `pneuma-evidence`, `pneuma-coordinate`, `pneuma-log` and `pneuma-store`, and CER is named only as where they came from.

**Files.**

| Path | What it holds |
|---|---|
| `tools/make_capture_vectors.py` | The generator. Before it writes anything it asserts the spine's three turns: A Thin 60 and C Thin 48 at `b1`, B Established 120 at `b1` also `b6`, three batches with A's next prompt in A's batch, B's planted tool tokens redacted with zero leftovers, and a second delivery of every event writing nothing and returning the first receipts. The grades are the Python fold's (`tools/ref/state.py`) over the records the reference writes. `--check` fails when the committed file differs from a fresh run or a case id below has no vector case. There are no checks against CER (`--cer`). |
| `tools/ref/capture.py` | The reference: `encode_body`, `decode_body`, `screen_streams`, `build_batch`, `copy_groups`, a `Capturer` over a modelled vault (its keys from its seed, its idempotency map, its log's seqs and times) with its settings and its `without` and `rule_off` seams, the adaptation events, `same_text`, `CLOSE_CAUSES`, `CAPTURE_RULES` and `CaptureError`. Standard library only, no floating point, no clock or network access. |
| `spikes/vectors/capture/turns.json` | W1-W45: scripted sessions, from their seeds, clocks and settings to every event's outcome, the record ids each batch wrote, and each turn's grade, score, counts, place, actor, flags, screen counts, whether it is tainted, whether it is withdrawn and, for a paste, whether it is matched; R1-R12: refusals; P1-P6: stored parts; S1-S2: screened streams; T1-T17: pure batches; N1-N9: copy groups; K1-K5: each client's hook tool names and their kinds. Before it writes, the generator checks that leaving out each close cause and each capture rule changes some W case. |
| `crates/pneuma-capture/` | The crate (F4.4, F8.1a, F8.1b, F8.1c): `HookEvent` and its parts, `ToolKind` and `HOOK_TOOLS`, `Capturer` and its `Settings` and `Memory`, `CloseCause`, `CaptureRule`, `build_batch`, `ClosedTurn`, `copy_groups`, the stored parts and the screen counts, `CaptureError`. The adaptation events are `src/capturer/adapt.rs`, the taint sources `src/capturer/taint.rs`; a session's start and its record are `HookEvent::SessionStarted`, `Lineage` and `NotGiven`. |
| `crates/pneuma-capture/tests/vectors.rs` | Every vector case through the crate: W on `MemLog` and on `SqliteLog`, record for record, K through `ToolKind::of_hook`, and the removal of each close cause and each capture rule. |
| `crates/pneuma-capture/tests/capture.rs` | Re-ingest on both logs, the screen on every stream, two write batches under a clock that repeats or stays in one millisecond, the clock and the fold, and the adaptation events' and taint sources' parts the vectors do not reach. |
| `crates/pneuma-vault/src/reads.rs` | Three reads for the capturer: `holder`, `idem_key` and `witness_hash` ([vault.md](vault.md), section 9.2). |

Every count, seq and record id in these files is a JSON string. Every secret-shaped input is carried as `utf8_hex`, planted from the screen vectors' synthetic tokens. The sessions are scripted and synthetic.

## 1. Events

### 1.1 The model

`HookEvent` is foundation 3.3's nine events: `PromptSubmitted(Turn)`, `ReplyStopped(Turn)`, `ReplyDisplayed(Turn)`, `PasteReceived(Paste)`, `CardCalled(Card)`, `ActTaken(Act)`, `ToolUsed(ToolUse)`, `SessionEnded(SessionRef)` and `Tick(Timestamp)`. A `SessionRef` is a `Client` (`claude-code`, `codex-cli`, `cursor`, `desktop`, `other`) and the client's session id. A `Turn` carries its session, the client's turn id, the client's own event or message id when the hook gives one, its bytes as delivered, the provenance labels the client's data gave (`actor`, `client`, `model`, `prompt-origin`, `turn-id`; design 5, "Intact") and, for a prompt, its origin (`person` or `automated`). `SessionStarted(Start)` is a fourteenth: a session's start, with the parent session its client's hook input names and how the session was made from it, `continued`, `forked` or `resumed`, or no parent (section 10). A `ToolUse` carries its session and turn id, its kind, a `ToolKind` (section 9.4), and its input and output, each with its form, text or JSON (reading 1). Ids are the client's, as bytes; hook input is unauthenticated, and nothing here takes an identity from it. The Debug form of a `Turn`, `ToolPart`, `Paste` or `Card` shows its bytes as their count only, so captured text never reaches a panic message or a log line that way.

`ReplyEdited(Turn)` is a tenth: the person's edit of a reply, as the client reports it (reading 26). `CaptureMode(SessionRef)` and `CardShown(Shown)` are an eleventh and a twelfth: the person's capture mode turned on for a chat, and the hash of the text a chat rendered for a capture card (section 8.3; reading 35). A `Paste` carries its session, the app's id for it and its bytes; a `Card` its chat's session and its text, and no provenance item (reading 41); a `Shown` its session, the card's number and a content hash; an `Act` its session, the app's id for it, its kind (`ActKind`: `attach`, `copy`, `reuse` or `taint-cleared`), the record it names and the records `with` it (reading 39). `TurnFlagged(Flag)` is a thirteenth: a model's `flag_turn`, a `Flag` carrying the model's session and the record it flags (section 9.2; reading 46).

### 1.2 What capture takes

A prompt, a stop, a person's edit, a display copy, a tool use of a kind the evidence set lists, a session's end, a tick, the adaptation events of section 8 (a paste, a chat's capture mode, a capture card, its shown hash and an act), and a model's flag (section 9). A hook tool name of no kind, or a kind the evidence set does not list, is refused with `unknown-tool` (section 9.4); an edit, a paste or an act when no person is set is refused with `record` (reading 26), as is an act or a flag naming a record the fold does not grade (readings 39 and 46), a clearing with records `with` it (reading 47), and a flag of a record that is not a turn of the flagging session, with `not-own-session` (reading 46); a refused event changes nothing (reading 16). That holds for refusals of the event itself; a close the vault or the fold refuses keeps the prompt that would have closed the turn, as section 4.2 says. A tick closes each session idle for the timeout (section 4.6).

### 1.3 Tests

| Test | What it checks |
|---|---|
| `vectors::refusals_change_nothing` | R1-R7: each refusal's code, its message opening with the code, and the log head unchanged by the refused event. |
| `vectors::refusals_change_nothing` (R4, R5, R8 to R12) | A hook tool of no kind, a flag of another session's turn or of a record the log does not hold, a clearing with no person set or with a record with it, a withdrawal or a restore with no person set, and a withdrawal of a record the log does not hold: each refused, nothing written. |
| `capture::names_and_codes` | Every client, label, origin, path, act, tool kind and capture rule name round trips; the error codes in this contract's order; a vault or fold refusal carries its code. |
| `capture::an_event_s_debug_output_holds_no_captured_bytes` | A prompt, a stop, a tool use, a paste and a card holding planted tokens: their Debug form holds none of the tokens' bytes, only counts. |

## 2. Stored parts

A capture's blob holds its redacted bytes as its declared parts (reading 2). Each part is one byte for its kind (1 `text`, 2 `tool-use`, 3 `tool-result`), one for its form (1 text, 2 JSON), its length in four bytes, big-endian, and its bytes. A prompt is one text part; a reply is its text, then each tool's input as a `tool-use` part and output as a `tool-result` part, in the order the tools arrived. An attachment is never stored by the thin capture (`record`), and a body that is not this layout is `bad-body` when read. The parts' kinds are the record's declared parts, which its stored default place reads (section 5.2).

| Test | What it checks |
|---|---|
| `vectors::stored_parts` | P1-P6: each body byte for byte, read back to its parts, and each refusal. |
| `capture::an_attachment_is_never_stored` | `encode_body` of an attachment is `record`. |

## 3. The screen on every stream

Each part is screened on its own before it is stored: `pneuma-screen`'s `redact` to a fixed point, then `leftovers` over what `redact` returned. The record's profile data counts both by class, summed over its parts, with the screen's version: `screen: {version, redacted, leftovers}`, each count a decimal string. The version is the screen's `VERSION`, "2" since screen v2 ([screen.md](screen.md), section 5), which reads a JSON string's decoded value too, so a tool input's escaped private key is redacted and counted (W12). A leftover count above zero is written with the record, never held (foundation 3.3, "Streams"). The streams are the prompt, the reply's text, each tool's input and output, a display copy kept as its own capture, the closing prompt, a paste and a card's text (section 8).

The witness compare and the reply's key read the bytes before the screen (section 4.2); nothing else does, and only the blob's redacted parts and the keyed witness hash reach the disk.

| Test | What it checks |
|---|---|
| `vectors::screened_streams` | S1-S2: the redacted parts and the counts. |
| `capture::an_escaped_private_key_in_a_file_edit_is_sealed_redacted` | A file edit's JSON input holding a private-key block with `\n` escapes: the stored input holds no key body, is still JSON with `new_string` `[redacted:private-key]`, and the turn's screen data is version "2" with one `private-key` and no leftovers. |
| `capture::every_stream_is_screened_before_it_is_sealed` | Tokens planted in a prompt, a reply, a tool's input and output, a differing display copy and a closing prompt: every blob opens, holds no planted token, has zero leftovers and counts its own hits. |
| `capture::a_leftover_is_written_with_the_record_never_held` | A reply holding a provider-key shape too short to redact: the turn is written when the session ends, its profile data counts one `provider-key` leftover, and its blob keeps the shape. |

## 4. The capturer

### 4.1 Open turns

`Capturer::new(vault, shipped, scope, entropy, clock)` keeps, for each session, its key, its turns' keys by the client's turn id, its open turn (its prompt and the stops, edits, display copies and tool uses that arrived, in arrival order), the version carried forward as `previous`, and what it keeps of each closed turn (reading 28). `Capturer::with_settings` sets the idle timeout and the person's id (section 4.6, reading 26). The open turn's id is its prompt's, else its first arrival's. A prompt that names the open turn's id is kept if the turn had none, and otherwise is a second delivery that changes nothing. A stop or edit equal in bytes and ids to one that arrived, a display copy equal to one that arrived, and a tool use equal to one that arrived are second deliveries that change nothing; any other is kept (reading 8). An event that names a turn already closed is a late delivery (section 4.5). Any other stop, edit, display copy or tool use that names another turn id closes the open turn as a prompt would, with no closing prompt, and opens its own (reading 7).

### 4.2 Closing a turn

A prompt with another turn id closes the open turn and opens its own; `SessionEnded` closes it with no prompt; so does the idle timeout (section 4.6). The turn's versions are its stops and edits, in arrival order, each by the `hook-stop` path; with neither, its display copies, one per text after the witness normalisation, by the `display-hook` path (readings 9 and 25). Each version is its own record naming the turn's prompt, with the turn's key: the versions are siblings (foundation 3.3, "Siblings"; reading 23). The last version is carried forward: the closing prompt's `next-prompt` names it, and it is the next turn's `previous`. Each tool use goes with the version that arrived after it; those after the last version go with the last (reading 27). With stops or edits, a display copy equal to a version, after the witness normalisation over the bytes before the screen (reading 11), is that version's witness: the last equal version that arrived before it, else the first after it. One equal to none is kept as its own capture, by the `display-hook` path, named in a `display-differs` check on the carried version (reading 10). A version equal to an earlier version of the turn is witnessed by it, so the two are one copy group (section 7; reading 24). A turn with no version writes its prompt alone (reading 18); a turn with neither writes nothing.

Before it seals anything the capturer asks the vault's idempotency map. Each version's and copy's key decides for it, and the prompt's for a turn with no version (reading 12): when every version is held and no copy is new, `on_event` returns `Written::Already` with the receipts of the batch that wrote the last, writes nothing, and carries the held version forward. Otherwise it builds the batch of what is new (section 5), naming held versions by `Vault::holder`'s record id, seals each blob for its record (`Vault::seal_blob`), writes it with `Vault::write_capture`, folds what the log gained (section 4.4) and returns the vault's `Written::New`. Any other event returns `Written::New` with no receipt. The session changes only once the batch is written or found held: a write the vault or the fold refuses leaves the open turn, so the next event tries again. When the close was a prompt of another turn, that prompt is kept, waiting: the session's next prompt, stop, edit, display copy, tool use or end first closes the open turn again with it, so it opens the next turn as it would have, and is refused with that close's error, the prompt still waiting, if the close is refused again. The event then returns that close's `Written`. What the event closes itself can only be the waiting prompt's turn, whose prompt that batch already holds, so it writes nothing new (`capture::an_event_after_a_refused_close_returns_the_close_s_new_batch`). A refusal of the closing prompt itself (`record`) drops it, as any refused event is dropped (W11; reading 16).

### 4.3 Keys and draws

A prompt's key is the profile's `prompt` key of its client, session id and event id, or turn id when the hook gives no event id. A reply's key is the profile's `turn` key of its client, session id, turn id and path, delivered by its event id, or else by the keyed witness hash of its bytes before the screen ([profile.md](profile.md), section 9). The capturer never sees the key file: `Vault::idem_key` makes a key under its id key, `Vault::witness_hash` the witness hash under its witness key, and `Vault::holder` names the record a held key belongs to (reading 15).

Every random value comes from the capturer's own entropy seam, 16 bytes as 32 lowercase hex for a key, in a fixed order: a session's key the first time the capturer meets the session; a turn's key the first time it meets the client's turn id; then, for each new blob record of a batch in batch order, the record's own `self` key and its 32-byte salt (reading 13). Each blob's plaintext is the salt, the keyed witness hash of the record's own bytes before the screen, its one idempotency key and its stored parts ([vault.md](vault.md), section 3.1), so the reference reproduces every record id from the vault's seed and the capturer's.

### 4.4 The clock and the fold

The capturer reads its clock once per batch it writes, and every record of a kind whose `at` takes the clock carries that reading in CER's millisecond form; a witness or check takes the deterministic `at` of the head before the batch (section 5.2; reading 14). A tick reads no clock: it carries its own time (section 4.6). After each batch it folds the fact log's new items into a `pneuma-state` fold, each at its own CER seq (reading 30), so each capture's record ids and grade are known at once (`Capturer::view`): nothing waits (spine check 6). A fold that refuses an item is `fold`, with the fold's code; the batch is in the log by then.

### 4.5 Late deliveries

A stop, edit, display copy, tool use or prompt that names a turn already closed is a late delivery (foundation 3.3, "Late and out-of-order deliveries"). It is written at once as its own capture, in a batch of its own; the batch that closed the turn is never reopened. When the session's end or the idle timeout closed the turn, the record is flagged `late`, and CER sets its `received_at` at ingest; when the next prompt closed it, it is not flagged, since it is a version the client sent out of order or a rewind (reading 21). By what it is:

- A stop or edit is a version of the turn, naming the turn's prompt, with the turn's key. When the turn had no version, it is the turn's reply: it takes the tool uses that waited with the turn, its `previous` is the turn's own, it is carried forward if the turn is the session's last closed one, and when a prompt closed the turn that prompt, if new, and its `next-prompt` on the version are in its batch, so a stop delivered after its next prompt is closed at once with that prompt's next-prompt (reading 22). Otherwise it is a sibling, carried forward by nothing; one equal to an earlier version is witnessed by it.
- A display copy equal to a version is that version's witness, written alone, if the version has none yet; equal to a copy kept before, it changes nothing; otherwise it is its own capture, with a `display-differs` check on the turn's carried version. With no version yet, it is the turn's reply, as a stop would be.
- A tool use waits with the turn for its reply, and is stored with it; it writes nothing.
- A prompt of a turn that had none is written alone.

A late delivery whose key is held returns `Written::Already` with the batch's receipts and writes nothing.

### 4.6 The idle timeout

The idle timeout is a setting, in milliseconds (`Settings::idle_ms`), never a rule input; with none set, no tick closes a turn (reading 20). The capturer reads no clock for it: a `Tick(t)` carries its time. The first tick after a session's last event marks when it was last heard; every event of the session clears that mark. At each tick, in the order of the clients' names in section 1.1 then the session ids' bytes, each session with an open turn or a waiting prompt that was last heard the timeout or more before the tick's time is closed: the waiting prompt's close first, then the open turn, with no closing prompt. The tick returns every receipt of the batches it wrote or found held, `Written::New` when any was written and `Written::Already` otherwise.

### 4.7 Close causes

`CloseCause::ALL` is the four, in this order; `CloseCause::name` gives each name and `from_name` reads it.

| Cause | What closes | Flags a later delivery `late` |
|---|---|---|
| `next-prompt` | A prompt, or another event, of a new turn id | No |
| `session-end` | `SessionEnded` | Yes |
| `idle-timeout` | A tick the timeout after the session was last heard | Yes |
| `late` | Each delivery for a turn already closed, written at once | |

`Capturer::without(cause)` is the removal seam of foundation 2.5: the event that would close by the cause changes nothing. The reference's `Capturer(..., without=cause)` is the same.

### 4.8 Tests

| Test | What it checks |
|---|---|
| `vectors::scripted_sessions_on_mem_log`, `..._on_sqlite_log` | W1-W30 on each log: every event's outcome, every record id each batch wrote, each turn's grade, score, counts, place, also, actor, flags and screen counts, and the head. W22 delivers every event of W14 to W19 twice and writes each once. |
| `vectors::leaving_out_any_close_cause_fails_a_vector` | For each of `CloseCause::ALL`, a capturer `without` it gives some W case another outcome, record or grade. |
| `capture::a_tick_without_an_idle_timeout_closes_nothing` | With no timeout set, ticks an hour apart write nothing; the end writes the turn. |
| `capture::a_person_s_id_is_checked` | `with_settings` refuses a person's id that is not `human:` and 32 lowercase hex, with `record`. |
| `capture::an_edit_with_no_person_is_refused` | An edit with no person set is `record` (R6). |
| `capture::a_tick_before_the_timeout_closes_nothing_and_at_it_closes` | With a one-second timeout, ticks at sub-second times: one 999 ms after the first tick closes nothing, one 1000 ms after closes the turn, and a later tick writes nothing. |
| `capture::a_display_copy_witnesses_the_last_equal_version_before_it` | Two equal versions, then a display copy: the copy witnesses the second, which the first witnesses as its twin. |
| `capture::a_held_reply_with_a_new_copy_writes_the_copy_and_no_next_prompt` | A turn closed again whose reply is held and whose differing display copy is new: the copy, its place and its check, and no next-prompt. |
| `capture::a_late_prompt_is_written_alone_and_flagged` | A prompt after the end for a turn that had none: written alone and flagged `late`; again, it writes nothing and the end finds it held. |
| `capture::a_late_display_copy_of_a_second_version_is_its_witness` | After the end, a display copy equal to the second of two versions: that version's witness, alone. |
| `capture::a_rewind_of_a_turn_opened_again_writes_no_next_prompt` | A turn opened again by its own prompt and closed alone by the next: a later stop of it is a sibling with no next-prompt. |
| `capture::reingest_returns_the_original_receipts_on_mem_log`, `..._on_sqlite_log` | The spine twice: the second pass returns the first receipts, each marked a duplicate, leaves the head unchanged and makes no blob file; a turn after it names C as its previous turn. |
| `capture::each_capture_returns_its_record_ids_and_grade` | A Thin 60, B Established 120 and C Thin 48, read from the fold as each batch returns. |
| `capture::a_prompt_without_a_reply_is_written_alone_and_held_after` | A prompt with no reply, written alone; the next turn's batch; that prompt delivered again with the next is `Already`. |
| `capture::a_session_end_with_nothing_open_writes_nothing` | An unknown session's end, a tick, and a second end write nothing. |
| `capture::close_cause_names_round_trip` | Each close cause's name, in the order of section 4.7's table. |
| `capture::a_batch_the_vault_cannot_open_is_refused_and_writes_nothing` | A vault clock that never passes the last batch: `vault: clock-behind`, the head unchanged, no blob file. |
| `capture::a_closing_prompt_whose_close_is_refused_opens_the_next_turn` | A's close by B's prompt refused with `vault: clock-behind`; B's stop closes A again, with B's prompt, and is kept; the end writes B: two turns and two prompts (K11). |
| `capture::an_event_after_a_refused_close_returns_the_close_s_new_batch` | As above, but C's prompt follows B's refused one: it closes A again, a new batch, then B, whose prompt that batch holds, and returns `Written::New` with A's batch, not B's `Already`. |
| `capture::a_restarted_capturer_folds_the_log_it_finds` | A new capturer's fold equals a fold of the fact log numbered from 1. |
| `capture::the_clock_is_read_once_per_written_batch` | Three readings for the spine, none for its second delivery. |
| `capture::same_text_reads_utf8_through_the_witness_normalisation` | UTF-8 compared after the witness normalisation; other bytes compared as bytes. |
| `capture::an_erased_reply_delivered_again_is_marked_erased_in_memory`, `..._on_disk` | A turn whose prompt and stop carry event ids, closed by the session's end; its reply erased with the stop's key kept; the stop again, through a capturer resumed after the erasure, is `Erased` with its original receipts, each a duplicate, and the head unchanged (reading 43). |
| `capture::a_capturer_kept_across_an_erasure_names_no_erased_record_in_memory`, `..._on_disk` | Reading 57: a person's turn whose reply the next prompt closes, and a card; the capturer detached, the reply and the card erased, the capturer resumed; the open turn closed by its stop and the session's end, a paste of the erased reply's text (no witness), the erased card's shown hash (nothing written) and a second card: no record written names the reply or the card. Another session's two live versions are kept: the one already shown takes no second witness, the other's display copy is its witness, and a paste of its text joins it. |
| `reads::a_second_delivery_returns_the_original_receipts_and_writes_nothing` (`pneuma-vault`) | `holder`, `idem_key` and `witness_hash` against the key file. |

## 5. The batch

### 5.1 A closed turn

`ClosedTurn` holds what its batch is built from: the client, the project's scope key, the session's key, the clock reading, the fact log's head before the batch (its seq and `received_at`), the prompt (new, with its fields, or held, by its record id), the new versions (each with its fields, path, parts and, for the person's edit, the person's id), the differing display copies (likewise), the witness events as (subject, copy) pairs, each a ref to the batch's own version `i` or to a held record, the version carried forward (a ref), the reply carried forward from the turn before, and the closing prompt (new or held). A captured record's fields are its `self` key, its blob's content hash, the turn's key, its labels, its screen counts and whether it is late.

### 5.2 Order and records

`build_batch(turn, shipped)` is pure: the same closed turn gives the same records, in this order (reading 6):

1. the prompt, if new: `prompt`, subject its own key, its `client`, `scope`, `session`, `turn`, `origin`, `labels`, `screen` and `flags`, `["late"]` for a late delivery and otherwise none;
2. each version, in order: `turn`, subject its own key, with `path`, `prompt` (the prompt's id, new or held, or none), `previous` (the session's reply carried forward, or none) and the same fields, its actor the person for an edit and otherwise the service; then each `witness` whose subject it is, `copy` the version named, read at the head before the batch, its `at` derived from that item's `received_at`, its `period` that item's, and no rule run ([state.md](state.md), reading 7); then its stored default place: `place-claim` by the service, `address` the default and `also` the rest, from the place set's type list with nothing open (`Shipped::stored_default`; [place.md](place.md), section 2);
3. each witness whose subject is a held record, read as above;
4. each differing display copy as its own `turn` with path `display-hook`, its own default place, and a `check` of `display-differs` on the carried version naming the copy, read as the witness is (foundation 3.3, "Witness");
5. if a prompt closed the turn: that prompt, if new, then `next-prompt` on the carried version, naming it (foundation 3.3, "Turn close").

With no version, copy or witness, the batch is the prompt alone, if new. The grade inputs are these facts, which the fold counts; the batch holds no grade event (reading 5). `record` when the profile refuses a record, a ref names a version not yet in the batch, a copy has no carried version, or a closing prompt's carried version is not the batch's own.

### 5.3 Tests

| Test | What it checks |
|---|---|
| `vectors::pure_batches` | T1-T13: each closed turn's record ids and kinds, in order, or its error. |
| `test_capture.Batch` (`tools/ref/tests`) | Every T record passes the profile check; the orders; a tool places a reply with Actions in "also"; the witness reads at the head before the batch. |

## 6. Two write batches

`pneuma-state` reads a run of log items with one `received_at` as one write batch ([state.md](state.md), reading 1), and CER gives a batch the last one's time when its clock repeats or its next reading falls in the same millisecond. Question 28's default ([decisions.md](../decisions.md), 2026-12-08 and 2026-12-14) has the vault open each batch past the last batch's `received_at`; the capturer writes each closed turn as one batch through it, and nothing else, so two captures are two write batches.

| Test | What it checks |
|---|---|
| `capture::a_repeated_reading_gives_two_write_batches` | A vault clock that gives one reading three times: the two captures' items are two runs of one `received_at` each, in order, on `MemLog` and `SqliteLog`, and the fold takes every item. |
| `capture::a_reading_in_the_same_millisecond_gives_two_write_batches` | A vault clock whose next reading falls in the last batch's millisecond: likewise. |

## 7. Copy groups

`copy_groups(items, batch)` lists the copy groups of the batch whose record ids are `batch`, from the log `items` through the batch's last item (decide contract, readings 74 and 80): the turns the witness events join. A display witness, a turn's own, joins nothing; a witness after the batch's last item joins nothing; a turn erased before the batch's first item is left out. Each group that holds a turn of the batch and another turn is listed, in the order of the batch's first turn in it, as record ids in log order. A group past `COPY_GROUP` (128) turns is cut as the decide contract's reference cuts it: every turn of the batch's own, the two earliest of the log's of each capture path, then the earliest others, 128 at most (`cut`). When the batch's own turns and those two of each path pass 128, it is `copy-group` (reading 29). Capture lists the groups; verified use (F8.2) reads them into the evidence batch.

| Test | What it checks |
|---|---|
| `vectors::copy_groups_of_a_batch` | N1-N9: each batch's groups, or its error. |
| `capture::a_batch_s_copy_groups_are_read_from_the_log` | W17 on `MemLog`: the third version's batch lists the first and third versions as one group. |

## 8. Adaptation events

The adaptation events (F8.1b) close no turn, settle no waiting prompt and clear no idle mark: each is written at once, in a batch of its own, or writes nothing.

### 8.1 Automated prompts

A prompt's origin is the event's, `person` or `automated` (reading 17); the record's actor is the service, as for every hook capture. The fold counts a `next-prompt` as adaptation only when the prompt that closed the turn has the origin `person`, so a turn closed by an automated prompt gains nothing from it (MVP (l); reading 31; W23).

### 8.2 Pastes

`PasteReceived(Paste)` needs the person's id (`Settings::person`), else `record`. The paste is written at once as a `turn` of the path `paste`, its actor the person, with no prompt, no previous turn and no provenance item, its text one stored part, screened as every stream is; its key is the profile's `turn` key of its client, session id, the app's id for the paste and the path, delivered by the keyed witness hash of its bytes (reading 32). Its batch is the turn, a witness if it joins a record, and its stored default place (T14). It meets the session as a turn of its own and changes nothing else of it.

The capturer keeps, for each text by its text hash, the latest paste of it and the latest capture of it by another path (reading 34). A paste whose text a capture by another path holds joins the latest such capture, by a `witness` whose subject is the paste and whose copy is the capture: the match, which is a witness and a copy. Otherwise, a paste whose text an earlier paste holds joins the latest such paste the same way: the person's copy, which the fold counts as adaptation and never as a witness, since both turns have the path `paste` (decide contract, `same_path` and `repeat_path`; reading 42). A new version of a reply by the stop or display hook, or a capture card, whose text no capture by another path held before it joins the latest paste of its text, by a witness with the capture as subject (reading 33). Until a paste is in a copy group with a turn of another path, the fold keeps it out of recall (`unmatched-paste`; state contract, section 5.2; decide contract, L5). A display copy kept as its own capture joins no paste.

### 8.3 Capture cards

`CaptureMode(SessionRef)` mints the chat's session id, a key from the capturer's entropy, and writes alone a `setting` whose subject is a `scope` keyed by that id, by the service, at the capture clock, with `{client, applies-to: chat, capture: on, session: [id]}`; the chat's cards are numbered again from the first (reading 35). A chat met first by a card has a session id no setting names.

`CardCalled(Card)` writes the card at once as a `turn` of the path `card` by the service, under the chat's session id, with a turn key of its own drawn for it, no prompt and no provenance item; its previous turn is the session's card before it, if any; its key is the profile's `turn` key of its client, session id, its number under the session as a decimal and the path, delivered by the keyed witness hash of its bytes (T15; reading 37). It joins an equal paste as a capture by another path does (section 8.2). The capturer keeps the keyed hash of the content hash of its bytes.

`CardShown(Shown)` carries the content hash of the text the chat rendered for card `n` of its session. When it equals what the capturer keeps of that card and the card has no witness yet, it writes alone the card's `witness`, its subject and copy the card, read at the head before the batch; any other hash, a second one, a number not met or a session not met writes nothing (reading 38). The fold grades a card Collapsed at write, since it counts no witness and no `previous-turn`, `turn-id` or setting item until a chat setting names its session; once both are logged it is Thin (state contract, reading 15; W27).

### 8.4 Acts

`ActTaken(Act)` needs the person's id, else `record`, and every record it names, its own and those `with` it, must be graded by the capturer's fold, else `record`. It writes an `act` at once, alone: subject the record, its actor the person, at the capture clock, with `{act, with}`, `with` as a set. The app's id for the act keys it in the capturer's memory: a second delivery returns `Written::Already` with the first receipts and writes nothing. The fold counts each kind once per record per UTC day: a copy as `copy`, an attach as `attach` for each record it names, and a reuse as `open` on a day with no attach of that record (state contract, section 4.2; reading 39; W28).

A `withdraw` or a `restore` is the person's withdrawal of a record from what is served, and its undoing (design 6, "Withdrawal and erasure"; reading 51). Each names one record with none `with` it, else `record`; of a record the vault erased, `erased`; a withdrawal of a record already withdrawn is `already-withdrawn`, and a restore of one not withdrawn `not-withdrawn`, each read from the fold's `withdrawn` as of the head. Each is written alone and followed by no lineage event, since it changes no grade (state contract, reading 58). With no person set either is `record`, so no model's hook, flag or tool withdraws or restores (R11). A withdrawal reaches its record alone: `Capturer::on_act`, which takes the act as `on_event` does, returns `Acted`, its `Written` and, for a withdrawal written or held already, the record's matching copies ([vault.md](vault.md), section 15.2) that the fold still serves, neither withdrawn nor erased, in id order, so the app can offer to withdraw each; none is withdrawn with it (reading 58). Any other act lists none. W38, W39 and W45.

### 8.5 Lineage events

After a batch with an act, or with a witness that joins a paste or a capture of an earlier batch, the capturer folds the batch, takes the events `State::due_events` lists at the head's period, keeps the `grade` events whose inline `event` is `written`, `promoted`, `demoted`, `marked-disputed` or `restored` and whose subject is a record the batch named, and writes them as one batch of their own (state contract, reading 40): a copy, reuse or attach, or a paste's match, that raises a record's grade is followed by its lineage event (MVP (q), its write side; reading 40). The event returns the receipts of both batches, `Written::New`; a second delivery of the first returns both, `Written::Already`. An act or match that raises no grade writes no lineage event. Age events, even when due for a record the batch named, are left to the idle pass (W30).

### 8.6 Provenance items

A turn's provenance items are the event's labels, which the client's data gives (reading 17); a paste and a card carry none, since what the person types and what a model passes are never provenance items (reading 41).

### 8.7 Capture rules

`CaptureRule::ALL` is the six parts of this section, the three of section 9, the one of section 10 and the two of section 11 a removal test leaves out, in this order; `CaptureRule::name` gives each name and `from_name` reads it.

| Rule | What it does | Without it |
|---|---|---|
| `automated` | A prompt's origin is the event's | Every prompt is written with origin `person` |
| `paste-match` | A paste and a capture of its text by another path join | No such witness is written |
| `paste-repeat` | A paste joins the earlier paste of its text | No such witness is written |
| `card-chain` | A card names the card before it | A card has no previous turn |
| `card-witness` | A card's shown hash, equal to its text's, is its witness | No shown hash writes anything |
| `lineage` | The lineage events due for the records a batch named follow it | None is written |
| `taint-read` | A tool of a taint source writes its session's taint event (section 9.1) | No such event is written |
| `flag` | A model's flag of a turn of its own session writes its taint event (section 9.2) | No flag writes anything |
| `clear` | The person's clearing of a turn's taint is written (section 9.3) | No clearing writes anything |
| `parent` | A session's record names the parent its start reported (section 10) | Every session's record says `not-given` |
| `gap` | A turn whose client names a turn before it the capturer never met writes a `not-captured` record (section 11) | No gap is written |
| `capture-off` | While the project's capture is off, a turn's hook events and an off chat's cards write nothing (section 11) | They are captured as if capture were on |

`Capturer::without_rule(rule)` is the removal seam of foundation 2.5; the reference's `Capturer(..., rule_off=rule)` is the same.

### 8.8 Tests

| Test | What it checks |
|---|---|
| `vectors::scripted_sessions_on_mem_log`, `..._on_sqlite_log` | W23-W30 as section 4.8 says: the automated prompt, pastes before and after their capture, a second paste, cards and their shown hashes, acts across two UTC days, every event of W24 to W26 and W28 delivered twice, and a copy thirty days later that writes no age event. |
| `vectors::leaving_out_any_capture_rule_fails_a_vector` | For each of `CaptureRule::ALL`, a capturer without it gives the W cases the rule's row names another outcome, record or grade: `automated` W23, `paste-match` W25 and W26 (a paste after its capture, and a capture after its pastes), `paste-repeat` W26, `card-chain` and `card-witness` W27, `lineage` W24 and W28; the generator checks the same. |
| `capture::a_paste_or_an_act_needs_the_person` | With no person set, a paste and an act are `record`. |
| `capture::a_card_is_written_by_the_service_with_no_provenance_item` | A card: a turn of the path `card` by the service, its labels empty, and its place. |
| `capture::a_shown_hash_of_no_card_writes_nothing` | A shown hash before any card, of card 0, 2 or 2^64 - 1, writes nothing; of card 1, its witness alone. |
| `capture::capture_mode_mints_the_chat_s_session_id` | Each capture mode writes a setting naming a new session id, which the next card carries; after a second, the cards are numbered again. |
| `capture::a_withdrawal_is_appended_and_changes_no_earlier_byte_in_memory`, `_on_disk` | A withdrawal, then a restore, each by the person: one `act` naming the record alone, written alone and appended, with every earlier log line, blob, key file and map row unchanged; neither turn's grade, counts, items, history, place, links or taint moves; the view's `withdrawn` follows the act; the blob still opens live. |
| `capture::a_withdrawal_or_restore_is_the_person_s_alone_and_of_a_live_record` | With no person set, a withdrawal and a restore are `record` and write nothing; with one, an unknown record or a record `with` it is `record`, a restore of a record not withdrawn `not-withdrawn`, a withdrawal again by its own id `already`, by another `already-withdrawn`; once the vault erases them, either act of either turn is `erased`. |
| `capture::a_withdrawal_lists_its_matching_copies_and_withdraws_none` | Reading 58: a reply, its edit and a paste of its text; the reply's withdrawal through `on_act` lists the edit and the paste, writes one act and withdraws neither; their own withdrawals list none; a restore lists nothing. |
| `capture::an_act_and_its_lineage_event_read_at_cer_seqs` | An act by the person, then its lineage event, which reads at the act's CER seq; the fold's head is the event's seq; the act again returns both receipts. |
| `capture::a_restart_finds_a_paste_and_its_lineage_event_held` | A paste and the capture that matches it: the capture's batch is followed by the paste's lineage event; the paste again is held; a restarted capturer finds the capture held. |
| `test_capture.Adaptation` (`tools/ref/tests`) | The rules' names in this table, the removal of each, the automated prompt's counts, a paste out of recall until matched, a card Thin once witnessed and resolved, a shown hash of another text, and an act of an unknown kind. |

## 9. Taint sources

Design 7 taints the turns made after reading outside content, and lets a model flag suspected injected content in a turn of its own session. Each taint source writes a `taint` event of the session at once, alone, so every reply of the session closed after it is tainted to the session's end, and no reply closed before it (decide contract, section 4.2). Only the person's clearing lifts a turn's taint.

### 9.1 A tool of a taint source

`ToolUsed(ToolUse)` of a kind the evidence set's `taint_sources` lists, `web-fetch`, `web-search` and `outside-tool` as shipped, is kept with its turn as any tool use is (reading 27), and writes a `taint` event at once, in a batch of its own after any batch its arrival closed: subject the session's key (`session`), by the service, at the capture clock, with `{source, record}`, `source` the kind and `record` empty. A tool use of a kind the list leaves out writes no taint event. The capturer keeps the keyed witness hash of each such tool use's turn id, kind, input and output, never the content: a second delivery writes nothing and, when its arrival closed nothing, returns `Written::Already` with the first receipts. A tool use for a turn already closed taints the session as one of the open turn does (reading 44). The list is a parameter of the evidence set, whose hash covers it: a changed list is a new version of the set, and the shipped sets refuse to load a text whose hash is not the one compiled in (`capture::a_changed_taint_list_is_a_new_rule_version`; decide contract, V12).

### 9.2 A model's flag

`TurnFlagged(Flag)` is a model's `flag_turn` on a turn of its own session. Its record must be graded in the capturer's fold, else `record`, and its session's key must be the session the capturer keeps for the flag's `SessionRef`, else `not-own-session`, the `why_not` the tool returns. It writes a `taint` event at once, alone: subject the session's key, by the service, at the capture clock, with `{source: flag, record: [the turn]}`. The fold taints the flagged turn and every later turn of the session (decide contract, reading 88). A second flag of the turn by its session writes nothing and returns `Written::Already` with the first receipts. A flag only adds taint: it writes no grade event and clears no taint (reading 46).

### 9.3 The person's clearing

The person clears a turn's taint by an act of kind `taint-cleared` (section 8.4): it needs the person's id, else `record`, names the turn alone, with no record `with` it, else `record`, and is written as every act is, keyed by the app's id for it. The evidence set reads it as an overturn condition on that turn's taint (decide contract, reading 89): the turn is untainted at the next recount, and the turns its session made after it stay tainted. No event a model can send writes it, and a flag never clears taint (reading 47).

### 9.4 Hook tool names

`ToolKind` is the evidence set's enum `tool`, six kinds in its order: `web-fetch`, `web-search`, `outside-tool`, `shell`, `file-read` and `file-edit`, checked against the shipped set by `capture::the_tool_kinds_are_the_evidence_set_s_enum`. `ToolKind::of_hook(client, name)` maps a client's hook tool name to its kind: the entry of `HOOK_TOOLS` for the client and name; for any client, a tool of an MCP server, named `mcp__<server>__<tool>` with neither part empty, is `outside-tool`, except pneuma's own server's (`pneuma`), whose tools read the vault and have no kind; for the client `other`, a kind's own name. Any other name is `unknown-tool`, so the evidence set's list is never read for a kind it does not know (reading 45; `docs/decisions.md`, 2026-12-16):

| Client | Hook tool names | Kind |
|---|---|---|
| `claude-code` | `WebFetch` | `web-fetch` |
| `claude-code` | `WebSearch` | `web-search` |
| `claude-code` | `Bash`, `BashOutput`, `KillShell` | `shell` |
| `claude-code` | `Read`, `Grep`, `Glob`, `LS`, `NotebookRead` | `file-read` |
| `claude-code` | `Edit`, `MultiEdit`, `Write`, `NotebookEdit` | `file-edit` |
| `codex-cli` | `web_search` | `web-search` |
| `codex-cli` | `shell`, `local_shell` | `shell` |
| `codex-cli` | `view_image` | `file-read` |
| `codex-cli` | `apply_patch` | `file-edit` |
| `cursor` | `web_search` | `web-search` |
| `cursor` | `run_terminal_cmd` | `shell` |
| `cursor` | `read_file`, `list_dir`, `grep_search`, `file_search`, `codebase_search` | `file-read` |
| `cursor` | `edit_file`, `search_replace`, `delete_file` | `file-edit` |
| `desktop` | `web_fetch` | `web-fetch` |
| `desktop` | `web_search` | `web-search` |
| `desktop` | `repl` | `shell` |
| any | `mcp__<server>__<tool>`, the server not `pneuma` | `outside-tool` |
| `other` | a kind's own name | that kind |

### 9.5 Capture rules and tests

The three parts of this section are capture rules (section 8.7): `taint-read`, `flag` and `clear`.

| Test | What it checks |
|---|---|
| `vectors::scripted_sessions_on_mem_log`, `..._on_sqlite_log` | W31: a web fetch before a reply taints it and the session's next reply, not another session's; the same read after a reply taints the next and every later one, never the earlier. W32: a shell, a file read and a file edit taint nothing. W33: a flag of a session's second turn taints it and the third, not the first or another session's; again, `already`; a flag of another session's turn, either way, `not-own-session`; no grade moves. W34: the person clears the first of two tainted turns; the second stays tainted; again, `already`; with a record `with` it, `record`. W35: every event of W31, W33 and W34 delivered twice. |
| `vectors::hook_tool_names` | K1-K5: each client's names, MCP tools, pneuma's own and names of no kind. |
| `vectors::leaving_out_any_capture_rule_fails_a_vector` | `taint-read` changes W31, `flag` W33, `clear` W34. |
| `capture::the_tool_kinds_are_the_evidence_set_s_enum` | `ToolKind::ALL` is the shipped set's enum `tool`, every `HOOK_TOOLS` entry maps to its kind, an MCP tool to `outside-tool` and pneuma's own to `unknown-tool`. |
| `capture::a_taint_source_s_tool_writes_its_taint_at_once` | The taint event's subject, actor and inline; a second delivery `already`; another read, by its output or by its parts' forms alone, its own taint event; the other three kinds write nothing; the reply closed after it tainted, under the event's session key. |
| `capture::a_second_read_returns_the_close_it_settles` | A second delivery whose arrival closes a turn the vault refused before returns that close, and writes no second taint event. |
| `capture::a_changed_taint_list_is_a_new_rule_version` | The evidence text with `shell` added to the list is `other-hash` at load, its hash another. |
| `capture::a_flag_names_a_turn_of_its_own_session` | `not-own-session` for another session's turn and for a session never met; `record` for an unknown record; the flag `already` again; the turn tainted, its grade unchanged. |
| `capture::a_clearing_is_the_person_s_act_alone` | With no person set, `record` and nothing written; with a record `with` it, `record`; the person's clearing lifts the turn's taint. |
| `test_capture.Taint` (`tools/ref/tests`) | The same over the reference: the kinds and names, W31 to W34's taint, and a changed list's digest. |

## 10. Session lineage

Design 6 records a session's parent "when a client's hook input names the session a new one was forked, resumed or continued from"; design 9 calls that a reported fact, and the rule checker treats a reported fact as inferred ([reason.md](reason.md), reading 73).

- **A start.** `HookEvent::SessionStarted` takes the session's parent, if its client names one, with how the session was made from it. It writes nothing and returns no receipt. The first start of a session holds; a later one, and any start after the session's first capture, changes nothing. A client that gives no start event is a session whose parent was not given.
- **The record.** A session's first hook capture, the first batch with a new prompt, reply or display copy of the session that a hook delivered, writes the session's record last in its batch, after the next-prompt event: a `session` record ([profile.md](profile.md), reading 37), its subject the session's own key, by the service at the capture clock, its inline `{client, how, parent, why-not}`. A paste, a card, a witness alone, an act and a taint event are no hook capture and write none. A capture mode's new session id is a new session, whose next hook capture writes its record.
- **Its parent.** `how` is the relation the start reported, or `not-given` when it named no parent. `parent` holds the parent's key when the capturer wrote the parent session's record before, so a session the app never captured is never a parent. A parent the client named that is treated as not given has an empty `parent` and says why in `why-not`: `never-captured`, the capturer wrote no record of it, or `loop`, the chain of parents the starts report comes back to a session it passed, the session itself among them. A parent of another client's session of the same id is not the parent.
- **What it reads.** The client's ids name the parent; the record keeps only keys. The capturer keeps the starts in memory, as it keeps sessions (reading 36): a capturer started again has met no parent, so a fork it then captures says `never-captured`. No reported fact is evidence for a grade: the state fold reads the records to key each citing session's count by its family ([state.md](state.md), reading 57), and plain code, not a rule, computes the family.

| Test | What it checks |
|---|---|
| `vectors::scripted_sessions_on_mem_log`, `..._on_sqlite_log` | W36-a-fork: each session's record last in the batch of its first hook capture and in no later one; the fork names its parent's key; a session with no start says `not-given`. W36-a-resume: a resume names its parent; the first start holds over a later one. W36-an-unknown-parent: a parent never met, or met only by its start, and another client's session of the same id, each `never-captured`. W36-a-loop: two sessions naming each other, and one naming itself, each `loop`. W37: W36-a-fork and W36-a-loop delivered twice. |
| `vectors::pure_batches` | T16 and T17: the session's record after the next prompt, with a parent and with none. |
| `vectors::leaving_out_any_capture_rule_fails_a_vector` | `parent` changes W36. |
| `capture::a_session_s_first_capture_writes_its_parent` | A start writes nothing; the record goes last in the first batch; a start after the first capture changes nothing; a detached capturer keeps the starts it met; the parent's key; the names of `How` and `NotGiven`. |
| `capture::without_the_parent_rule_no_parent_is_given` | Without `parent`, every record says `not-given`. |
| `capture::a_capture_mode_s_new_session_id_gets_its_own_record` | After a capture mode mints a session's new id, its next hook capture, a late display copy, writes the new id's record. |
| `test_capture.Lineage` (`tools/ref/tests`) | The same over the reference. |

## 11. Capture settings and recorded gaps

Design 6, "Gaps are recorded": turning capture on or off for a project or a chat is an event, and when a client's turn or prompt ids, or its transcript, show turns the app did not capture, turn close writes a `not-captured` event naming the gap and its likely cause. Nothing is inferred from a gap, and recall never reads it as an abstention.

- **A switch.** `HookEvent::CaptureSwitched` carries a `Switch`: what it applies to, the project's hooks of a client or one chat, and whether capture is on. The project's switch writes a `setting` of the capturer's scope, by the service at the capture clock, its inline `{client, applies-to: project, capture, session: []}`, replacing the project's latest setting of the scope, which the capturer reads from the log as it folds, so `prev` is its id. A chat's on is its capture mode (section 8.3): a new session id, minted. A chat's off writes a `setting` of the chat's scope, `{client, applies-to: chat, capture: off, session: [key]}`, replacing the setting that minted the key. A switch to the state already in force writes nothing; so does a chat's off before its capture mode. `capture-on` and `capture-off` are these settings, read by `capture`: no new kind (reading 52).
- **While off.** With the project's capture off, a prompt, a stop, an edit, a display copy and a tool use write nothing and are not met: their turn is a gap. A session's end still closes what was open before the off. Pastes, cards, acts, flags, starts and ticks are not hook events of a turn and are taken. A card of a chat whose capture is off writes nothing. With no project setting of the scope in the log, capture is on (reading 53).
- **What a client gives.** `Turn::prior` is what the event gives of the turn before this one in its session: `Prior::NotGiven`, `Prior::First` for the session's first turn, or `Prior::Turn(id)`. The first event of a turn that gives it decides it. A client that gives none can show no gap: its session's record says `gaps: hidden`, and `visible` once any event of the session gave it ([profile.md](profile.md), reading 39).
- **A gap.** At a turn's first close by its batch, the turn's events named a turn before it that the capturer never met in its session: the batch writes a `not-captured` record first, its subject the session's key, by the service at the batch's clock, its inline `{client, cause, after, before}`: `before` the turn's key, `after` the key of the session's turn met before it, empty when none. A turn written late, from the hook spool (E23-T02) or after its turn closed, is met when it arrives, so a turn naming it after that shows no gap. The turn named is never written: the record keeps keys only (reading 54).
- **Its cause.** Kept when the turn is first met: `capture-off` when the project's capture was off since the session's turn before it was met; else `hook-lost` when the capturer had met the session before; else, for a session the capturer first meets at this turn, `app-not-running` when the log held no prompt or turn when the capturer started and capture was never off, and `unknown` otherwise, as after a restart, when the capturer cannot tell a turn it missed from one an earlier run captured (reading 55). `GapCause::ALL` gives the four in that order.
- **It counts nothing.** The state fold reads no `not-captured` record ([state.md](state.md), reading 59): no grade, count or recall result moves, and a gap is never read as an abstention (reading 56).

| Test | What it checks |
|---|---|
| `vectors::scripted_sessions_on_mem_log`, `..._on_sqlite_log` | W40-a-project-off-then-on: the off and the on each a setting replacing the one before; a second off and the turn's events while off write nothing; the next turn writes a `capture-off` gap first in its batch, after the turn before the off; the session's `gaps` visible. W40-a-chat-off: a chat's off replaces the setting that minted its key; a second off and a card while off write nothing; the mode again mints a new key. W41-a-skipped-turn: a turn naming a turn never met writes a `hook-lost` gap; a turn naming a met turn out of order writes none. W41-a-session-met-late: a session first met at a turn naming one before it, `app-not-running`, after nothing; a session whose first turn says it is the first, none. W41-a-turn-opened-by-its-stop: the stop that opens the turn gives the turn before. W42-spooled-turns: turns delivered late after the idle timeout, in order, no gap. W42-a-late-reply: a reply after its turn closed, no gap. W43-a-client-with-no-ids: no gap, and `gaps: hidden`. W44: W40-a-project-off-then-on, W41-a-skipped-turn and W42-spooled-turns delivered twice. The generator checks that each case without its priors writes no gap and the same turns, grades, scores and counts. |
| `vectors::pure_batches` | T18 and T19: the gap's record first, before a turn's prompt, and before a session's first prompt with its record. |
| `vectors::leaving_out_any_capture_rule_fails_a_vector` | `gap` changes W40 and W41; `capture-off` changes W40. |
| `capture::a_restarted_capturer_writes_an_unknown_gap` | A capturer started again over a log with captures, meeting a turn naming one it never met: `unknown`, after nothing. |
| `capture::a_gap_changes_no_grade_or_count` | RULE-14-08: a script with a skipped turn and a switch off and on, with and without priors, gives every turn the same counts, levels, score and grades; with priors, a `hook-lost` and a `capture-off` gap. |
| `capture::a_switch_to_the_state_in_force_writes_nothing` | A switch to the state in force, a chat's off before its mode or after its off, and a turn's events and end while off, write nothing; each setting replaces the one before. |
| `capture::without_the_gap_rules_nothing_is_dropped_or_recorded` | Without `gap`, no gap; without `capture-off`, the turn while off is captured. |
| `capture::gap_cause_names_round_trip` | The four causes' names, in order, and `Prior::is_given`. |
| `capture::the_first_event_that_gives_the_turn_before_decides_it` | A prompt that gives no turn before, then its stops: the first that gives one decides the gap. |
| `capture::a_gap_met_after_an_off_says_capture_off` | Without `capture-off`, a turn met after an off, naming one never met: `capture-off`. |
| `gaps::a_gap_changes_no_recall_result_on_mem_log`, `..._on_sqlite_log` (`pneuma-synth`) | RULE-14-08: `three-turns` with its first turn said to be the first and a gap before each later turn gives every recall the same result and every capture the same turn, grade and score. |
| `test_capture.Gaps` (`tools/ref/tests`) | The same over the reference. |

## 12. Refusals

| Code | When |
|---|---|
| `unknown-tool` | A hook tool name of no kind, or a kind the evidence set does not list (section 9.4). |
| `record` | A record the profile refuses, an attachment stored, a part of 2^32 bytes or more, a batch whose refs do not hold (section 5.2), a person's id that is not one, an edit, a paste or an act with no person set, an act or a flag naming a record the fold does not grade, or a clearing, withdrawal or restore with records `with` it. |
| `bad-body` | A body that is not the stored parts layout. |
| `vault` | The vault refused, with its code (`vault: clock-behind`). |
| `fold` | The fold refused an item the vault wrote, with its code. |
| `copy-group` | A copy group's own turns and the two earliest of the log's of each path pass 128 (section 7). |
| `not-own-session` | A model's flag of a record that is not a turn of its own session (section 9.2). |
| `erased` | A withdrawal or a restore of a record the vault erased (section 8.4). |
| `already-withdrawn` | A withdrawal, by a new id, of a record already withdrawn (section 8.4). |
| `not-withdrawn` | A restore of a record not withdrawn (section 8.4). |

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
| W13 | A turn with a matching display copy, ticks before and at the five-minute timeout, the stop again, then a second turn closed by ticks | The tick a timeout after the first tick past the last event closes each turn, with its witness and no next prompt; the stop again `already`; the second turn's previous is the first |
| W14 | A prompt closed by the timeout, the next prompt, then a tool use and a stop of the first turn, the stop again, and the next turn | The prompt alone; the next prompt waits; the stop, with its tool, `new` at once, flagged `late`, with that prompt and its next-prompt; the stop again `already`; the next turn's previous is the late stop |
| W15 | A turn closed by the session's end, then a stop, a display copy equal to the first reply, one that differs, each again, and a tool use | The stop a sibling flagged `late`; the equal copy its witness alone; the differing copy its own late capture with a `display-differs` check on the reply; each repeat and the tool use write nothing |
| W16 | A prompt, the next prompt, then the first turn's tool use, stop and display copy | The first prompt alone; the stop closed at once, not flagged, with the next prompt and its next-prompt in its batch; the copy its witness, alone |
| W17 | Three stops, the third equal to the first after the witness normalisation, each display copy after its stop, a tool use before each of the first two, a stop again, then the next turn | Three siblings with the turn's prompt and key, each with its tool and witness; the third witnessed by the first, which `copy_groups` lists as one group; the last carried forward |
| W18 | A stop of a turn already answered and closed by its next prompt | A sibling written at once, not flagged, with no next-prompt, carried forward by nothing |
| W19 | A stop, its display copy and the person's edit, then the next turn and a later edit of the first | The edit a version written by the person and carried forward; the later edit a sibling by the person |
| W20 | A stop of a new turn id, then that turn's prompt | The open turn closed with no closing prompt; the new turn's prompt its own |
| W21 | Three display copies and no stop, the second equal to the first after the witness normalisation | Two versions by `display-hook`, the tool with the first |
| W22 | Every event of W14 to W19 delivered twice in a row | The base case's log and grades; each second delivery `none` or `already` |
| W23 | Four turns, the third's prompt automated | The automated prompt written by the service with origin `automated`; the turn it closes counts no next-prompt item, Thin with one adaptation item; the turns a person's prompt closes count it |
| W24 | A paste, then a turn whose reply is its text, another turn, a third whose reply is the text again, the paste again, and a second paste of it | The paste by the person, a `paste` turn with no prompt, previous or provenance item, Collapsed and unmatched; the first hook capture joins it, followed by the paste's `written` lineage event; the third turn joins nothing, since a capture of the text came before it; the paste again `already`; the second paste joins the latest capture, the third turn, followed by its lineage event; both pastes matched |
| W25 | A turn, then a paste of its text with two spaces and a line end, the same text again, and another text | The first paste joins the capture, followed by its lineage event; the second joins it with no lineage event, since a copy counts once per record per day; the other text unmatched |
| W26 | Two pastes of one text, then a turn whose reply is it | The second paste joins the first, followed by the first's lineage event, and both stay unmatched: a copy, never a witness; the capture joins the second, and both pastes are matched |
| W27 | A chat's capture mode, two cards and their shown hashes (one of another text), a shown hash again and of a card not met; a card of another chat, shown, then that chat's capture mode and a card | The setting names a new session id; each card Collapsed at write, the second naming the first; the first card's shown hash its witness, Thin; the others write nothing; the other chat's card, witnessed but unresolved, stays Collapsed; its mode mints a new id for its next card |
| W28 | Three turns, then the person's acts: a copy of the second, a paste of its text, the copy again, two reuses of the third, an attach of the first `with` the third, and copies of the third that day and the next, under a capture clock that crosses a UTC day | Each act by the person; the copy followed by the second turn's `written` event, and the paste that matches it by `promoted`, to Established; the copy again `already`; the first reuse followed by the third turn's `written`; the second reuse only the act; the attach followed by `written` for the first turn and nothing for the third, whose reuse that day it holds; each copy only the act, the next day's counting again |
| W29 | Every event of W24, W25, W26 and W28 delivered twice in a row | The base case's log and grades; each second delivery `none` or `already` |
| W30 | A turn lifted to Established by a copy and a paste of it, then copied again thirty days later | The later copy writes the act alone: the fade tick the fold lists as due for the turn is an age event, left to the idle pass |
| W31 | W31-a-read-before-a-reply: a web fetch, then the reply, another session's turn, and the session's next turn. W31-a-read-after-a-reply: a reply, then a web search in the next turn, and a third turn | The fetch's `taint` event written at once, alone; its reply and the session's next tainted, the other session's not. The search's event after the first reply's batch: the first untainted, the second and third tainted |
| W32 | A shell, a file read and a file edit, then the reply | No taint event; the reply untainted |
| W33 | Three turns of one session and one of another, then a flag of the second turn, the flag again, a flag of the other session's turn and the other session's flag of the first turn | The flag's `taint` event names the turn: the second and third tainted, the first and the other session's not; the flag again `already`; the last two `not-own-session`; every grade as with no flag |
| W34 | A web fetch, its reply and the next turn, then the person's clearing of the first reply, again, and a clearing `with` the second | The clearing an act by the person, followed by the turn's lineage event; the first reply untainted, the second still tainted; again `already`; with a record, `record` |
| W35 | Every event of W31, W33 and W34 delivered twice in a row | The base case's log and taints; each second delivery `none` or `already`, or refused again as the first was |
| W36 | W36-a-fork: a session with no start, then a fork of it, each captured. W36-a-resume: a start with no parent, a resume of it started twice, and a fresh session. W36-an-unknown-parent: a session continued from one never met, a fork of one met only by its start, then that one, and another client's fork of an id this client captured. W36-a-loop: two sessions naming each other and one naming itself | Each session's record last in the batch of its first hook capture, none later; `forked` and `resumed` name the parent's key; no start is `not-given`; the first start holds; the unknown parents `never-captured`, the loops `loop`, each with no parent key |
| W37 | Every event of W36-a-fork and W36-a-loop delivered twice in a row | The base case's log; each second delivery `none` or `already` |
| W38 | Two turns, then the person's withdrawal of the first, again by its id, by another id, a restore of the second, a withdrawal of the first `with` the second, the first's restore and its withdrawal again | Each written act by the person, naming the first turn alone, `withdraw`, `restore`, `withdraw`, written alone with no lineage event; again `already`; by another id `already-withdrawn`; the second's restore `not-withdrawn`; with a record, `record`; every turn's grade, score, counts and place as with no act; the log of the same turns with no act a prefix of it; the first turn withdrawn at the end, the second not |
| W39 | Every event of W38 delivered twice in a row | The base case's log; each second delivery `none` or `already`, or refused again as the first was |
| W40 | W40-a-project-off-then-on: a turn, the project's capture off twice, a turn while off, capture on, a turn naming the missed one. W40-a-chat-off: a chat's mode, a card, its off twice, a card while off, its mode again and a card | Two settings, each replacing the one before; the turn while off writes nothing; a `capture-off` gap first in the next turn's batch. The chat's off replaces the setting that minted its key; the card while off writes nothing; the mode again mints a new key |
| W41 | W41-a-skipped-turn: a turn naming one never met, then one naming a met turn. W41-a-session-met-late: a session first met at a turn naming one before it, and one whose first turn says it is the first. W41-a-turn-opened-by-its-stop: a turn whose stop comes before its prompt | A `hook-lost` gap after the turn met before; none for the met turn. `app-not-running` after nothing; none for the first. A `hook-lost` gap in the batch of the turn the stop opened |
| W42 | W42-spooled-turns: turns delivered late, after the idle timeout, in order. W42-a-late-reply: a reply after the next prompt closed its turn | No gap |
| W43 | A client that gives no turn before | No gap; the session's record says `gaps: hidden` |
| W44 | Every event of W40-a-project-off-then-on, W41-a-skipped-turn and W42-spooled-turns delivered twice in a row | The base case's log; each second delivery `none` or `already` |
| W45 | A reply, its edit and a paste of its text; the person withdraws the reply, again by its id, then the paste, then the edit, then restores the reply | The reply's withdrawal lists the edit and the paste, its matching copies, and withdraws neither; again `already`, listing them again; the paste's and the edit's withdrawals list none, since the reply each matches is withdrawn; the restore lists nothing |
| R1 | A paste with no person set | `record` |
| R2 | An act of a record the log does not hold | `record` |
| R3 | An act with no person set | `record` |
| R4 | A tool by a hook name of no kind, `TodoWrite` | `unknown-tool` |
| R5 | A model's flag of another session's turn | `not-own-session` |
| R6 | An edit with no person set | `record` |
| R7 | An attach `with` a record the log does not hold | `record` |
| R8 | A flag of a record the log does not hold | `record` |
| R9 | A clearing with no person set: a model's attempt to clear writes nothing | `record` |
| R10 | A clearing `with` another record | `record` |
| R11 | A withdrawal or a restore with no person set: a model's attempt writes nothing | `record` |
| R12 | A withdrawal of a record the log does not hold | `record` |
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
| T6 | Two versions, the second witnessed by the first, and a new closing prompt | Turn, witness, place, turn, witness, place, prompt, next-prompt on the second |
| T7 | A late edit by the person, witnessed by a held version | Turn by the person flagged `late`, witness, place |
| T8 | A witness of a held version, alone | The witness |
| T9 | A late display copy and a held carried version | Turn flagged `late`, place, check |
| T10 | A late prompt | The prompt flagged `late` |
| T11 | A closing prompt with a held carried version | `record` |
| T12 | A copy with no carried version | `record` |
| T13 | A witness of a version not yet in the batch | `record` |
| T14 | A paste by the person, joining a held record | Turn by the person, witness, place |
| T15 | A card naming the card before it | Turn by the service with no provenance item, place |
| T16 | A turn with a new prompt and a closing prompt, the session's first capture, a fork of a known parent | Prompt, turn, place, prompt, next prompt, then the session's record naming the parent |
| T17 | A prompt alone, the session's first capture, a resume of a parent never captured | Prompt, then the session's record: `resumed`, no parent, `never-captured` |
| T18 | A turn with a gap before it | The `not-captured` record, then the prompt, turn and place |
| T19 | A prompt alone, the session's first capture, with a gap before it | The `not-captured` record, the prompt, then the session's record with `gaps: visible` |
| N1 | A display witness | No group |
| N2 | Two equal versions in one batch | One group of both |
| N3 | A late version equal to the first | One group of both |
| N4 | A turn equal to 70 pastes and 70 imports | Cut to 128: the turn, every paste, the first 57 imports |
| N5 | 127 own turns and two pastes before | `copy-group` |
| N6 | A group whose first turn was erased before the batch | The other two |
| N7 | A witness of the batch's turn after the batch | No group |
| N8 | Two groups | In the order of the batch's turns |
| N9 | A turn erased in the batch, not before it | Kept in its group |
| K1 | `claude-code`'s hook tool names, seven MCP-like names (another server's tool, one whose tool holds a separator, pneuma's own, pneuma's with no tool, one with no server, a server with no tool part, a prefix of one underscore) and names of no kind | Each name's kind, or `unknown-tool` |
| K2 | `codex-cli`'s hook tool names, seven MCP-like names (another server's tool, one whose tool holds a separator, pneuma's own, pneuma's with no tool, one with no server, a server with no tool part, a prefix of one underscore) and names of no kind | Each name's kind, or `unknown-tool` |
| K3 | `cursor`'s hook tool names, seven MCP-like names (another server's tool, one whose tool holds a separator, pneuma's own, pneuma's with no tool, one with no server, a server with no tool part, a prefix of one underscore) and names of no kind | Each name's kind, or `unknown-tool` |
| K4 | `desktop`'s hook tool names, seven MCP-like names (another server's tool, one whose tool holds a separator, pneuma's own, pneuma's with no tool, one with no server, a server with no tool part, a prefix of one underscore) and names of no kind | Each name's kind, or `unknown-tool` |
| K5 | `other`'s hook tool names, the six kinds' own names, and two other clients' names, seven MCP-like names (another server's tool, one whose tool holds a separator, pneuma's own, pneuma's with no tool, one with no server, a server with no tool part, a prefix of one underscore) and names of no kind | Each name's kind, or `unknown-tool` |

## Claims

| Claim (foundation 3.3, 5.9, 6.1, 7.1's F4.4, F8.1a, F8.1b and F8.1c, 8.2, E14-T06 and E14-T07) | Recomputed | Verdict |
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
| A turn closes by the next prompt, the session's end or the idle timeout, a setting; the closing prompt is in the same batch as the next-prompt event (F8.1a) | W1, W13, W14, W16; the removal test over `CloseCause::ALL` | Confirmed |
| Every version from repeated stops, rewinds and edits is its own record linked as a sibling; the last before the next prompt is carried forward; the person's edit is written by the person | W17, W18, W19, T6, T7 | Confirmed |
| A display copy equal to the stopped reply is a witness; one that differs is its own capture named in a `check` | W2, W15, W17, W21 | Confirmed |
| A stop after its next prompt is closed at once with that prompt's next-prompt in its batch | W14, W16 | Confirmed |
| A delivery for an ended session or an idle-closed turn is its own capture flagged `late`; a written batch is never reopened | W14, W15, T7, T9, T10 | Confirmed |
| Every event delivered twice writes once | W1, W5, W13, W22, W29 | Confirmed |
| Each batch's copy groups are listed from the log, a group past 128 cut | N1-N9, W17 | Confirmed |
| An automated prompt has a non-person actor and adds no adaptation (MVP (l)) | W23 on both logs; `test_capture.Adaptation` | Confirmed |
| A paste is kept as saved, not yet in recall, until a capture by another path matches it; the match is a witness and a copy; a second paste counts as adaptation, never as a witness (F8.1b) | W24, W25, W26; the synth scenario `pastes-and-siblings` | Confirmed |
| The session id is minted per chat; cards are numbered under it, each linking to the one before; a card is Collapsed at write and Thin once its witness arrives and its session id resolves | W27, T15, `capture::capture_mode_mints_the_chat_s_session_id` | Confirmed |
| Copy, reuse and attach count once per record per UTC day, and each that raises a grade is followed by a lineage event, and by no age event (MVP (q), its write side) | W28, W24, W30, `capture::an_act_and_its_lineage_event_read_at_cer_seqs` | Confirmed |
| Provenance items come from client data only | W24 and W27 (no item on a paste or card), T14, T15, `capture::a_card_is_written_by_the_service_with_no_provenance_item` | Confirmed |
| Leaving out any capture rule changes some vector | `vectors::leaving_out_any_capture_rule_fails_a_vector`; the generator | Confirmed |
| A read of a taint source taints every reply of its session closed after it, to the session's end, and none before; a kind not in the list taints nothing (F8.1c) | W31, W32, `capture::a_taint_source_s_tool_writes_its_taint_at_once` | Confirmed |
| A changed taint list is a new rule version whose hash changes | `capture::a_changed_taint_list_is_a_new_rule_version`; decide V12 | Confirmed |
| A model's flag taints only its own session, from the flagged turn, and never clears taint or lowers a grade | W33, R5, `capture::a_flag_names_a_turn_of_its_own_session` | Confirmed |
| The person's clearing lifts a turn's taint at the next recount, in a new version of the evidence set; no model act clears | W34, R9, decide V3-cleared and its variants | Confirmed |
| A session's first hook capture writes its parent as its client reported it, with how; with none, `not-given`; a parent never captured, or a looping chain, is not given and says why (E14-T06) | W36, W37, T16, T17, `capture::a_session_s_first_capture_writes_its_parent` | Confirmed |
| Turning capture off or on for a project or a chat writes a setting; while off, a turn's hook events write nothing (E14-T07) | W40, W44, `capture::a_switch_to_the_state_in_force_writes_nothing` | Confirmed |
| A turn whose client's ids show a turn not captured writes `not-captured` with the session, the span and a cause; turns written late make no gap; a client with no ids makes none and its session says gaps are hidden (RULE-14-08) | W40 to W44, T18, T19, `capture::a_restarted_capturer_writes_an_unknown_gap` | Confirmed on both logs; CI has not run |
| A gap changes no grade, count or recall result (RULE-14-08) | `capture::a_gap_changes_no_grade_or_count`, `gaps::a_gap_changes_no_recall_result_*`, the generator's check of W40 to W43 | Confirmed |

## Conformance

- **Files and envelope.** `turns.json` follows the envelope in [README.md](README.md). W: `{vault_seed, capture_seed, scope, setting_at, vault_clock, capture_clock, events}`, with `idle_ms` (a decimal string) and `person` when set, to `{steps, turns, head}`; each step `{outcome: none}`, `{outcome: new | already, records}` or `{error}`; each turn its `actor`, `flags` and `tainted` with its grade. R: the same input to an error. K: `{client, names}` to `{kinds}`, each a kind or `{error}`. P: `{parts}` to `{body}`, or `{body}` to an error. S: `{streams}` to `{parts, screen}`. T: `{turn}`, with `versions`, `copies`, `witnesses`, `carried`, `lineage` with `gaps`, `gap` and refs `{in: i}` or `{held: id}`, to `{records, ids}` or an error. N: `{entries, batch}`, each entry `{seq, id, kind}` with a turn's `path`, a witness's `subject` and `copy` or an erasure's `subject`, to `{groups}` or an error.
- **Events.** `{event, session, turn, text, event_id, labels, origin, client}`, a tool's `{kind, input, output}` with `{form, text}`, or `{hook, input, output}` by the hook's tool name, a tick's `{time}`, a paste's `{id, text}`, a card's `{text}`, a shown hash's `{card, hash}`, an act's `{event_id, act, record, with}`, a flag's `{record}`, a start's `{parent: {id, how}}` when its client names one, a switch's `{applies-to, capture}`, and a turn event's `prior`, absent when not given, `[]` for the session's first turn, or `[id]`; `event` is `prompt`, `stop`, `edit`, `display`, `tool`, `end`, `tick`, `paste`, `mode`, `card`, `shown`, `act`, `flag`, `start` or `switch`; an act's and a flag's records are ids the generator resolved from the run before it; `text` is plain ASCII or a `utf8_hex` carrier. A missing `labels` is all five, a missing `origin` is `person` and a missing `client` is `claude-code`.
- **The modelled vault.** The vault's seed draws the key-encryption key, then the witness key and the id key; the vault's clock gives the genesis (two lines), the six shipped sets and the setting its first three readings, and each batch the next.
- **Error codes.** `CaptureError::ALL`, in this order: `unknown-tool`, `record`, `bad-body`, `vault`, `fold`, `copy-group`, `not-own-session`, `erased`, `already-withdrawn`, `not-withdrawn`. The generator passes the same list from `tools/ref/capture.py`, `test_capture` checks this line against it, and `capture::names_and_codes` checks it against `CaptureError::ALL`.
- **Decimal members.** `head`, `counts`, `score`, `idle_ms`, a shown hash's `card`, every screen count, every seq and every `read` are decimal strings.
- **Byte for byte.** Record ids are compared as text, so every field of every record, every key and salt drawn, and every blob's content hash are compared with them.

## Ablation

The close causes (section 4.7) and the capture rules (section 8.7) are the removable parts: `vectors::leaving_out_any_close_cause_fails_a_vector`, `vectors::leaving_out_any_capture_rule_fails_a_vector` and the generator's own check show that leaving out any of them changes some W case. Beyond them capture has no rule-like part of its own: the default place and the tool kinds are the shipped sets' ([decide.md](decide.md)), the screen's classes are [screen.md](screen.md)'s, and the batch's order and fields are fixed by the vectors record for record. The hand list below changes what cargo-mutants cannot.

## Mutants

### Hand list

Changes that cargo-mutants cannot make, each in `tools/hand_mutants.toml` with the test that must fail.

| File | Text | Replacement | Test that must fail |
|---|---|---|---|
| `crates/pneuma-capture/src/streams.rs` | leftovers scanned over the redacted bytes | over the bytes as delivered | `capture::every_stream_is_screened_before_it_is_sealed` |
| `crates/pneuma-capture/src/streams.rs` | the stored part's bytes, redacted | the bytes as delivered | `capture::every_stream_is_screened_before_it_is_sealed` |
| `crates/pneuma-capture/src/capturer.rs` | the blob's witness hash over the bytes before the screen | over the stored parts | `vectors::scripted_sessions_on_mem_log` |
| `crates/pneuma-capture/src/capturer.rs` | the witness compare of each version's text hash with a display copy's | each version's with itself | `vectors::scripted_sessions_on_mem_log` |
| `crates/pneuma-capture/src/capturer.rs` | a text hash over the witness-normalised text | over the text as delivered | `vectors::scripted_sessions_on_mem_log` |
| `crates/pneuma-capture/src/capturer/adapt.rs` | a paste's actor, the person | the service | `vectors::scripted_sessions_on_mem_log` |
| `crates/pneuma-capture/src/capturer/adapt.rs` | a card's path, `card` | `paste` | `vectors::scripted_sessions_on_mem_log` |
| `crates/pneuma-capture/src/capturer/adapt.rs` | a chat setting's `applies-to`, `chat` | `project` | `vectors::scripted_sessions_on_mem_log` |
| `crates/pneuma-capture/src/capturer/adapt.rs` | an act's check of the records `with` it | of its own record alone | `vectors::refusals_change_nothing` |
| `crates/pneuma-capture/src/capturer/adapt.rs` | `written` among the lineage events | `faded` | `vectors::scripted_sessions_on_mem_log` |
| `crates/pneuma-capture/src/capturer/gaps.rs` | a switch's `capture`, `on` or `off` | `on` | `vectors::scripted_sessions_on_mem_log` |
| `crates/pneuma-capture/src/capturer/gaps.rs` | a gap's `after`, the key of the turn met before it | none | `vectors::scripted_sessions_on_mem_log` |

### cargo-mutants

`cargo mutants -p pneuma-capture` with `.cargo/mutants.toml`, on 2026-12-14:

| Crate | Mutants | Excluded | Caught | Unviable | Missed | Timed out |
|---|---|---|---|---|---|---|
| `pneuma-capture` | 121 | 0 | 76 | 45 | 0 | 0 |

The first run, of 122 mutants over an earlier draft, missed four, each a test gap and none excluded: the match guard that names a second display copy's step, replaced with `true` or `false`, which changed only the refusal's message, now checked by `capture::each_later_step_names_its_step`; and `ScreenCounts::leftover_total` returning 0 or 1, a sum nothing read, now removed. The second run gave the row above, with no exclusion for this crate. A private type of `capturer.rs` was then renamed, since `pneuma-place`'s guard reads any type named `Open` as an open set; a third run over that file alone tested its 64 mutants: 41 caught, 23 unviable, none missed and no timeouts.

At F8.1a, on 2026-12-15, `cargo mutants --in-diff` over the change to `src/`, with `-j 1`:

| Crate | Mutants | Excluded | Caught | Unviable | Missed | Timed out |
|---|---|---|---|---|---|---|
| `pneuma-capture` (turn close, first run) | 169 | 0 | 119 | 38 | 12 | 0 |
| `pneuma-capture` (the twelve's functions, second run) | 40 | 1 | 40 | 0 | 0 | 0 |

The twelve misses, each closed: seven were test gaps, now tested (a display copy matching the last equal version before it; a held reply with a new copy and a closing prompt; a late prompt; a rewind of a turn opened again; ticks at sub-second times; and vectors N7 and N9 for a witness after the batch and an erasure in it). Four were equivalent code, now removed: the dedupe of equal display copies on arrival, which the close does again; the closing-prompt test in `opened_by`, which is always met; the dedupe of a closed turn's versions, which changes no lookup; and the test that a group's turn not the batch's own is before it, which a batch as one run of the log makes always true. One is excluded in `.cargo/mutants.toml` as equivalent: `<` with `<=` in `Capturer::close`, since a version and a display copy are never the same arrival. The second run tested every mutant of the functions the twelve were in.

At F8.1b, on 2026-12-16, `cargo mutants --in-diff` over the change to `crates/` (`pneuma-capture` and `pneuma-synth`), with `-j 1`:

| Run | Mutants | Excluded | Caught | Unviable | Missed | Timed out |
|---|---|---|---|---|---|---|
| Adaptation events, first run, stopped at 50 when its output folder was removed | 50 of 90 | 0 | 22 | 25 | 3 | 0 |
| Adaptation events, second run, after the first's three were closed | 90 | 0 | 57 | 32 | 1 | 0 |
| `lineage` and `lineage_event`, third run, after the fourth was closed | 8 | 0 | 8 | 0 | 0 | 0 |

The four misses, each a test gap, closed, none excluded: the `paste-match` arm of `paste` and of `paste_of` deleted, which the removal test did not see while any one case changed, now held to the cases each rule's removal must change, W25 for a paste after its capture and W26 for a capture after its pastes (section 8.8); `||` for `&&` in `paste_of`, by which a later capture of a pasted text joined the paste, now W24's third turn; and `lineage_event` replaced with `true`, by which a due age event was written after an act, now W30.

At F8.1c, on 2026-12-16, `cargo mutants --in-diff` over the change to the sources of `crates/` (`pneuma-capture`, `pneuma-decide`, `pneuma-state` and `pneuma-synth`), with `-j 2`:

| Run | Mutants | Excluded | Caught | Unviable | Missed | Timed out |
|---|---|---|---|---|---|---|
| Taint sources, first run | 116 | 0 | 81 | 22 | 13 | 0 |
| The thirteen's functions, second run | 43 | 0 | 41 | 2 | 0 | 0 |

The thirteen misses, each a test gap, closed, none excluded. In `pneuma-capture`, five: the guard by which a second delivery returns the close its arrival settled, replaced with `true`, now `capture::a_second_read_returns_the_close_it_settles`; and the tool hash replaced with the default and its form names with three constant values, by which another read of a session, or one read's parts in the other forms, wrote no taint event of its own, now `capture::a_taint_source_s_tool_writes_its_taint_at_once`. In `pneuma-decide`, one: `>` with `>=` in the taint reader, by which a flag whose `from` is its own seq was refused, now a near miss of D28 ([decide.md](decide.md)). In `pneuma-state`, seven: `<=` with `>` where a flag taints from the flagged turn, and the fold's clearings replaced with five constant lists or read past the batch's seq, which no state vector told apart, now H54-flagged-turn and H55-cleared-turn ([state.md](state.md)).

At E14-T06, on 2026-12-16, `cargo mutants --in-diff` over the change to the sources of `crates/` (`pneuma-capture`, `pneuma-decide`, `pneuma-profile`, `pneuma-rules`, `pneuma-state` and `pneuma-synth`), with `-j 2`:

| Run | Mutants | Excluded | Caught | Unviable | Missed | Timed out |
|---|---|---|---|---|---|---|
| Session lineage, first run | 100 | 0 | 64 | 35 | 1 | 0 |
| `Capturer::hooked`, second run, after the miss was closed | 7 | 0 | 6 | 1 | 0 | 0 |
| The reported fact's load guard, made a line of its own after the first run | 12 | 0 | 11 | 1 | 0 | 0 |

The one miss, a test gap, closed, none excluded: `!` deleted before `t.copies.is_empty()` in `hooked`, which no test saw because every first hook capture in the tests held a new prompt or reply; a capture mode's new session id whose next hook capture is a late display copy is now `capture::a_capture_mode_s_new_session_id_gets_its_own_record`. The two hand mutants of reading 73 ([reason.md](reason.md), "Mutants") are killed.

At E14-T07, on 2026-12-16, `cargo mutants --in-diff` over the change to the sources of `crates/` (`pneuma-capture`, `pneuma-profile` and `pneuma-synth`), with `-j 2`:

| Run | Mutants | Excluded | Caught | Unviable | Missed | Timed out |
|---|---|---|---|---|---|---|
| Capture settings and recorded gaps, first run | 80 | 0 | 50 | 26 | 4 | 0 |
| `Project::read`, `Capturer::notice` and `hook_event`, second run, after the four were closed | 30 | 0 | 29 | 1 | 0 | 0 |

The four misses, none excluded. Three were test gaps: `!` deleted where a later event of a turn fills in the turn before when its first gave none, now `capture::the_first_event_that_gives_the_turn_before_decides_it`; `!` deleted where an off is counted, which counts the ons instead and differs only when a turn is met while capture is off, now `capture::a_gap_met_after_an_off_says_capture_off` without the `capture-off` rule; and the synth runner's arm that reads `prior: []` as the session's first turn, now given to `three-turns`' first turn in `gaps`. One, `||` with `&&` in `Project::read`'s guard, differed only for a project setting of another scope, which a test vault does not take; the guard is now two lines, each of whose mutants changes W40.

## How this was checked

- `python3 -B tools/make_capture_vectors.py --check` builds every case from the reference and asserts the spine.
- `python3 -B -m unittest discover -s tools/ref/tests -t tools` runs `test_capture.py`.
- `cargo test --locked -p pneuma-capture` reproduces every vector, on `MemLog` and `SqliteLog`, in temporary folders.
- `cargo mutants -p pneuma-capture` checks for unexplained mutants.

## Readings

1. **A tool's content.** Foundation 3.3's sketch gives `ToolUse` no content and says `ToolUsed { kind }` "reports a tool call by kind, never its content", yet its "Streams" screens "each tool input and output" before sealing, and spine check 12 plants tokens in B's tool input and output. Reading, a departure from the sketch: `ToolUse` carries its input and output, each with its form; the log never holds them, and no event names them; they are stored, screened, as `tool-use` and `tool-result` parts of the turn's blob, after the reply's text, in the order the tools arrived. So the turn's declared parts include them, and its default place reads Actions (B at `b1` also `b6`).
2. **The stored parts.** The foundation says a blob holds "the redacted bytes" and a record has "declared parts", but not how a turn with several parts is laid out. Reading: section 2's layout, a kind byte, a form byte and a four-byte length per part. Recall (F4.5) reads the text view from it; `pneuma-recall` cannot depend on this crate (foundation 3.2), so it reads the same layout from this contract.
3. **Screen counts.** Reading: each part is screened on its own, so a token never spans two parts, and the record's counts are the sums over its parts; a display copy kept as its own capture counts its own.
4. **Numbering the fold.** Replaced by reading 30 at F8.1b. `pneuma-state` folds each item at the seq one above its head ([state.md](state.md), reading 2), and the vault's fact log leaves out CER's genesis lines and checkpoints ([vault.md](vault.md), reading 25), so its first record is at seq 3. Reading: the capturer folds the fact log's items numbered from 1 in log order; only order and `received_at` reach a count or a grade, and the records' own `read` stays CER's seq. The spine (F4.7) and recall (F4.5) meet the same gap; a reading in the state contract that lets the fold start at the log's first record would replace this one.
5. **Grade inputs, not a grade record.** Foundation 3.3's vault paragraph lists "the grade record" among a capture batch's records, design 6 "the grade inputs", and the fold lists a grade event only for a record of an earlier write batch ([state.md](state.md), reading 40). Reading: the batch holds the facts the fold counts and no grade event; `Capturer::view` gives each capture's grade as soon as its batch is folded, and the grade events the fold lists as due are written by full capture's idle pass (F8).
6. **`build_batch`'s shape.** The sketch's `build_batch(state, t, keys) -> CaptureBatch` seals blobs, which needs the vault's entropy and keys. Reading: `build_batch(t, shipped)` returns the records, pure, and the capturer seals each blob once for its record ([vault.md](vault.md), reading 10). The thin batch reads nothing of the fold; F8's verified use adds it.
7. **Turn ids.** The thin capture refused a stop, display copy or tool use of another turn id. Reading, at F8.1a: one that names a turn the session already closed is a late delivery (section 4.5); one that names a turn not yet met closes the open turn as a prompt would, with no closing prompt, and opens its own, since the client has moved on and its prompt may come later (W20). The open turn's id is its prompt's, else its first arrival's.
8. **Second deliveries.** Foundation 3.3 makes every version its own record, linked as a sibling. Reading: within the open turn, a stop or edit equal in bytes and ids to one that arrived, a display copy equal in bytes and ids to one that arrived, and a tool use equal to one that arrived are second deliveries and change nothing; any other is kept. A delivery after the turn closed is a second delivery when its key is held (`Already`), or, for a display copy, when it equals a copy or witness the turn already has (`none`). So every event delivered twice writes once (W22).
9. **A display copy with no stop.** Reading: with no stop or edit, each display copy that differs from the others after the witness normalisation is a version of the reply, by the `display-hook` path, with no witness, since there is nothing for it to match (W3, W21).
10. **A display copy that differs.** Foundation 3.3 keeps it "as its own capture and named in a `check` fact". Reading: a `turn` of path `display-hook` with the turn's prompt and previous, its own stored default place, and a `check` of `display-differs` on the carried version naming it, read at the head before the batch, in the turn's batch, or in its own batch when it arrives late. Its key is its own path's, so it is held apart from the versions.
11. **The witness compare.** Foundation 3.3 compares "before redaction"; [match.md](match.md) normalises text. Reading: when both are UTF-8, `witness_equal` over the bytes before the screen; otherwise equal bytes.
12. **Which key decides.** The vault's `lookup` returns the receipts of the first held key. Reading: each version's and copy's own key decides for it, and the prompt's for a turn with no reply; when every version is held and no copy is new, nothing is sealed or written, the held last version is carried forward, and `on_event` returns `Written::Already` with the receipts of the batch that wrote it. Otherwise the batch writes what is new and names what is held by its record id. A prompt whose key is held is named in a new batch by `Vault::holder`'s record id. A prompt with no reply whose key is held, a closing prompt written in the turn before, returns `Already` at the session's end (W10).
13. **Random keys.** Profile reading: `self` and `session` keys are 32 lowercase hex. Reading: each is 16 bytes from the capturer's own entropy seam, in section 4.3's order, so a test seeds it and the reference reproduces every record. The thin capturer keeps session and turn keys in memory only: a restarted capturer mints new ones, and full capture (F8) keeps them across restarts.
14. **Times.** Reading: the capturer reads its own clock once per written batch, and every record of a kind whose `at` takes the clock carries that reading in CER's millisecond form; derived events take the deterministic `at` of the head before the batch, as the state vectors' writer does. CER sets `received_at`; the vault opens each batch past the last.
15. **The vault's reads for the capturer.** The capturer needs keys under the vault's id and witness keys, and the record a held prompt's key names, and foundation 3.3 gives it neither the key file nor a read for them. Reading: `Vault::idem_key`, `Vault::witness_hash` and `Vault::holder` ([vault.md](vault.md), section 9.2), so no key leaves the vault.
16. **Refusing later steps.** Replaced in part by reading 44 at F8.1c, which takes the taint source's tool and drops `later-step`; the rest holds. Foundation 3.3 lists the nine events; F8 handles pastes, cards, acts and taint. At F8.1b pastes, cards and acts are taken (section 8), and only a taint source's tool is refused with `later-step`. Reading: the thin capture refuses what it would otherwise get wrong, with `later-step` naming the step, rather than dropping it: a taint source's tool is refused, so no reply that should be tainted is written untainted. A refused event changes nothing; a key drawn before a vault refusal is spent. The owner chose on 2026-12-14 (F4 milestone review, K11) that this holds only for refusals of the event itself: when the vault or the fold refuses a close, the closing prompt is kept as the next turn's start (section 4.2), so a refusal such as `clock-behind` cannot lose the next turn. The refused close spends its keys, salts and capture-clock reading, and the retry draws its own.
17. **Labels and origin.** Design 5's provenance items "come from client data only". Reading: a turn's `labels` are the event's, as the hook delivered them; a prompt's `origin` is the event's; the client is the session's.
18. **A prompt alone.** Reading: a turn with a prompt and no reply, closed by the next prompt or the session's end, writes its prompt alone, with no `next-prompt`, which names a reply; the next turn's reply names its own prompt.
19. **What carries forward.** Reading: `previous` is the session's last reply written or found held; a prompt alone does not change it, and the session's end does not clear it.
20. **A session's end and the idle timeout.** Reading: the end closes the open turn and keeps the session's keys, so a later prompt of a new turn id of the same session continues it, and an event of a turn it closed is late (section 4.5). Foundation 3.3 names an idle timeout and gives it no value or clock. Reading: it is a setting in milliseconds, with no default, so a capturer with none set closes no turn by time (`capture::a_tick_without_an_idle_timeout_closes_nothing`); the vectors use five minutes. It reads the ticks' own times, not the capture clock, so a test scripts it: the first tick after a session's last event marks when it was last heard, and the session closes at the first tick the timeout or more after that (W13). Measuring from the first tick, not from the event, keeps hook events free of a time of their own.
21. **What is late.** Foundation 3.3 flags `late` "a delivery for an ended session or an idle-closed turn". Reading: a delivery for a turn the session's end or the idle timeout closed is flagged; one for a turn the next prompt closed is not, since the session was live: it is a rewind or a delivery out of order. Either is written at once in a batch of its own, and the batch that closed the turn is never reopened. A late record's `received_at` is CER's at ingest, as every record's is.
22. **A stop after its next prompt.** Foundation 3.3 keeps "per session the prompts that arrived before the stop they close". Reading: the prompt that closed a turn with no reply is kept with that turn; when the turn's first version arrives, it is closed at once, and its batch holds that prompt, if new, and the `next-prompt` event naming the version. The prompt also opened the next turn as usual, so the next turn's batch names it as held (W14, W16). Tool uses that arrived for the turn wait with it and are stored with that version.
23. **Siblings.** Foundation 3.3 links every version as a sibling. Reading: siblings are versions with the same turn key and prompt ([state.md](state.md), reading 16); no event links them. Each is its own record with its own key and default place. The version carried forward is the last to arrive before the turn closed; a version that arrives after it, the rewind, is carried forward by nothing, unless it is the turn's first.
24. **Equal versions.** Reading: a new version equal to an earlier version of the same turn, after the witness normalisation, gets a `witness` with the new version as subject and the earlier as copy, so the fold counts them as one copy group rather than as two independent writes (W17).
25. **Display versions.** Reading: with no stop, display copies equal to one another after the witness normalisation are one version, the first; with a stop, a display copy matches the last equal version that arrived before it, else the first after it, so a copy shown after a regenerated reply witnesses that reply (W17).
26. **The person's edit.** Foundation 3.3 writes the person's edit "as a new record with a `human` actor" and gives no hook event for it. Reading: `HookEvent::ReplyEdited` carries it as a stop does, and its actor is the person's id from the capturer's settings (`Settings::person`, `human:` and 32 lowercase hex), since hook input is unauthenticated and nothing takes an identity from it. With no person set, an edit is refused with `record` (R6). An edit is a version like a stop, by the `hook-stop` path; one equal in bytes and ids to a stop is a second delivery of it.
27. **Tool uses and versions.** Reading: each tool use is stored with the version that arrived after it, and those after the last version with the last; a turn with no version keeps its tool uses for a late reply. A tool use delivered after its turn's reply is written changes nothing.
28. **What is kept of a closed turn.** Reading: the capturer keeps, in memory, for each closed turn: its cause, its prompt's and versions' record ids, the version carried forward, a closing prompt that waits for a reply, the tool uses that wait, and for each version and kept copy a text hash, the keyed witness hash of its witness-normalised text (of its bytes when they are not UTF-8), so it compares later copies without keeping any text. Like the keys (reading 13), it does not survive a restart; a late delivery after a restart is met as a new turn id.
29. **The copy-group cut.** The decide contract cuts a copy group at `COPY_GROUP` (128) and refuses the batch when its own turns and the two earliest of each path pass it. Reading: capture lists each batch's groups from the log, with the same cut, and refuses with `copy-group` when that check fails; it writes nothing for them, since the groups are read from the witness events the log already holds, and verified use (F8.2) carries them into the evidence batch.
30. **Folding at CER seqs.** State reading 54 lets the fold take any seq after its head, the gaps being CER's own lines. Reading, replacing reading 4 at F8.1b: the capturer folds each fact log item at its own CER seq, so the lineage events it lists read at the seq they name (section 8.5), and a restarted capturer's fold equals one built by hand from the log (`capture::a_restarted_capturer_folds_the_log_it_finds`). Order and `received_at` were all that reached a count or a grade, so no W1-W22 vector changed.
31. **An automated prompt's actor.** Foundation 3.3 gives an automated prompt "a non-person actor and no care" (MVP (l)). Every hook capture's record is written by the service (profile reading 8), so the person's prompts are too. Reading: the non-person actor is the prompt's `origin`, `automated`, the client's own report (reading 17); the fold already counts `next-prompt` only from a prompt of origin `person` (state contract, section 4.2), so the capturer's part is to carry the origin as the event gives it. Without the `automated` rule it is written `person`, and W23 fails.
32. **A paste's event and key.** Foundation 3.3's sketch gives `Paste` no id. Reading: the app's paste box gives each paste an id of its own, which the turn key is minted for and which keys the paste with the path `paste` and the keyed witness hash of its bytes, so a paste delivered again is `Already` and a second paste of the same text, with its own id, is a new record. A paste needs the person's id as its actor (profile reading 8), so with none set it is `record` (R1). It is written at once, alone, since nothing closes it, and it changes nothing of the session's turns: no turn names it as previous, and it settles no waiting prompt.
33. **Which capture matches a paste.** Foundation 3.3 keeps a paste "until a capture by another path matches". Reading: equal after the witness normalisation (reading 11); a paste joins the latest capture of its text by another path written before it, else the latest paste of it; a new version of a reply, or a card, joins the latest paste of its text only while no capture by another path holds that text, so each text's pastes and captures form one copy group joined by a chain of witnesses, and the fold reads `matched` and the copies from the group (state contract, reading 11). A display copy kept as its own capture joins nothing: it is named in a `display-differs` check, and it is not the reply.
34. **The copy index.** Reading: the capturer keeps, in memory, for each text hash (reading 28) the latest paste and the latest capture by another path, and never the text. Like the keys (reading 13), it does not survive a restart, so a paste before a restart and its capture after it stay apart, and that paste stays out of recall; keeping the index across a restart is left to the step that keeps the keys.
35. **A chat's session id.** Design 6 mints the session id per chat at `/capture-mode` and has a capture card's session "resolve" through a chat setting; foundation 3.3 gives no event for the mode. Reading: `HookEvent::CaptureMode` mints the id and writes the chat setting alone. A setting replaces its `prev` within its subject and lane, and the vault refuses a `prev` that is not the lane's heads, so each chat setting has a subject of its own: a `scope` keyed by the session id it names. A second mode for the chat mints a new id, and its cards are numbered again from 1 under it (W27).
36. **Memory between loans of the vault.** The capturer holds the vault while it lives, and the synth runner lends the vault to recall and the idle pass between captures. Reading: `Capturer::detach` gives the vault back and keeps the rest as `Memory`, and `Capturer::resume` takes it again and folds what the log gained, so a run's sessions, open turns and copy index outlive a recall step (synth reading 5); records the vault erased meanwhile are forgotten (reading 57).
37. **A card's record.** Reading: a card is a `turn` of the path `card` by the service, since the model calls it, with a turn key drawn for each card, no prompt, no provenance item, and as its previous turn the card before it under the session; its idempotency key names its number under the session. The fold, not the capturer, decides when its session resolves (state contract, reading 15), so a card is Collapsed at write.
38. **A card's shown hash.** Design 6 counts "a capture card's hash" as a witness; foundation 3.3 gives no event for it. Reading: `HookEvent::CardShown` carries the card's number and the content hash of the text the chat rendered; the capturer keeps the keyed witness hash of each card's own content hash, so it compares the two without keeping the text. An equal hash writes the card's witness of itself, once, as a display copy's does; another writes nothing, since a hash is not a capture the capturer could keep.
39. **The person's acts.** Foundation 3.3's `Act` names a record and a kind as text. Reading: the kind is `ActKind` (`attach`, `copy`, `reuse`, the act schema's names, and `taint-cleared` from F8.1c, reading 47); the event carries the app's id for it, which keys a second delivery in memory, and the records `with` it, written as a set; every record it names must be graded in the capturer's fold, else `record` (R2, R7), so no act names a record the log does not hold. The fold counts the once-per-record-per-UTC-day rule (state contract, reading 11), so the capturer writes every act, and a second the same day changes no count.
40. **Lineage events at capture.** Reading 5 left grade events to the idle pass; MVP (q) asks that a copy or reuse raise the grade "by a lineage event". Reading, at F8.1b: after an act, or a batch whose witness joins a paste or a capture of an earlier batch, the capturer writes the lineage events the fold lists as due for the records it named, in a batch of its own after it (state reading 40), and returns both batches' receipts. It writes no age event and no event of another record, which the idle pass writes. A batch found held returns the receipts of the lineage events written after it, so a second delivery returns what the first did.
41. **Provenance items.** Design 5 takes provenance items "from client data only, never typed by the person or passed by a model". Reading: a turn's items are the hook event's labels (reading 17); `Paste` and `Card` carry no labels member, so a paste, which the person typed or chose, and a card, whose text a model passed, have none, and no item comes from a turn's text.
42. **A second paste.** Design 5: "Another paste never matches it." Reading: capture writes the second paste's witness of the first, as for any copy, and the evidence set refuses a witness between two turns of one path (`same_path`), so the fold counts it as the person's copy, adaptation, never as a constraint item, and both pastes stay unmatched (W26).
43. **A re-delivery after erasure.** Foundation question 26's default returns "the original receipt marked erased", and the capturer looks a delivery's keys up before it builds a batch (vault contract, reading 56). Reading: a batch found held under a key whose record a tombstone names returns `Written::Erased` with its receipts and writes nothing; any other held batch returns `Already`. A key built from the witness hash was dropped by the erasure, so such a re-delivery is not found held and writes a new record. `capture::an_erased_reply_delivered_again_is_marked_erased_in_memory` and `_on_disk` check it. Added at F5.1b.
44. **A taint source at capture.** Foundation 3.3 has `ToolUsed { kind }` report a tool call by kind, and the decide contract has capture write one taint event per use of a listed kind (decide contract, reading 19). Reading, at F8.1c: the tool use is kept with its turn as before (reading 27), and its taint event is written at once, in a batch of its own, after any batch the tool's arrival closed, so the session is tainted from that seq on: every reply closed after it, the open turn's included, and none closed before (W31). Its subject is the session key the capturer keeps, which every turn of the session carries, its actor the service and its `at` the capture clock (reading 14); its inline names no record. A second delivery, known by the keyed witness hash of the turn id, the kind, and each part's form and bytes, each with its length, writes nothing; like the other memory of reading 28 it does not survive a restart, and a re-delivery after one writes a second taint event of the same session, which taints nothing more. A tool use for a closed turn is late (reading 27) and still taints, since the session read the content. `later-step` is gone: no event is refused as a later step.
45. **Hook tool names.** Foundation 3.3 reports a tool by kind, and the decide contract left which hook tool is which kind to F8.1c ("Open questions"). Reading: `ToolUse` carries a `ToolKind`, and `ToolKind::of_hook` maps each client's hook tool names by section 9.4's table, which `docs/decisions.md` records under 2026-12-16. A web fetch or search brings outside content; a tool of another MCP server is an outside tool, since its output comes from outside the person's project; pneuma's own tools read the vault, and recall writes the `received` taint a tainted record passes on (design 7), so they have no kind here. The shell, a file read and a file edit read or write the person's own project (decide contract, reading 19). A name the table does not list is `unknown-tool`, so a new client tool is refused until the table names it, never read as a kind it is not; the client `other` reports the kinds by their own names. The names are each client's as of this step; a client that renames a tool needs a new table entry, which is a change to this contract.
46. **A model's flag.** Design 7 lets a model flag suspected injected content in its own session's turn; the plan's `flag_turn` is the tool. Reading: `HookEvent::TurnFlagged(Flag)` carries the model's session and the turn; the capturer refuses a record its fold does not grade (`record`, R8) and one whose session key is not the one it keeps for the flag's session, or a session it has never met, with `not-own-session` (R5, W33), the code the tool returns as its `why_not`. The taint event names the turn, and the decide contract taints from that turn on, the turn included (decide contract, reading 88). A flag writes no grade event and no act, so it cannot lower a grade except through the taint it adds, and it never clears taint; W33 checks every turn's grade is as with no flag. A second flag of the turn by its session is held in memory, as an act's id is.
47. **The person's clearing.** Design 12, item 7, left clearing taint to decide; the decide contract's reading 17 took the default that the person's act would be an overturn condition on the taint in a new version of the set. Reading: the act schema gains the kind `taint-cleared` ([profile.md](profile.md), reading 36), written as any act by the person, its subject the turn, with no record `with` it (`record`, R10, W34), keyed by the app's id. It needs the person's id, so with no person set it is `record` (R9): no model act writes it, and nothing else a model sends clears taint. It counts no adaptation (state contract, reading 55). Clearing one turn lifts that turn's taint at the next recount and leaves the taint its session's later turns carry (W34; decide contract, reading 89).
48. **A session's start** (E14-T06). Design 6 records the parent "when a client's hook input names the session a new one was forked, resumed or continued from", and foundation 3.3's events had no start. Reading: a fourteenth event, `SessionStarted`, carries the parent the client names and how; it writes nothing on its own, and the first start of a session holds, so a client that starts a session again (a compaction, say) cannot change the parent its record names. A client that gives no start, or no parent in it, is a session whose parent was not given. Which clients give a parent is recorded in [decisions.md](../decisions.md), 2026-12-16: none of those the app captures from names one in its hook input today, so every session's record says `not-given` until one does, and nothing here invents a parent from a client's other fields.
49. **Where the record goes** (E14-T06). The ticket writes the parent "with the session's first captured turn". Reading: a 23rd profile kind, `session`, so no other kind's schema or record id changes ([profile.md](profile.md), reading 37), written last in the batch of the session's first hook capture: a new prompt, reply or display copy a hook delivered, so a batch that writes a prompt alone carries it too. It goes last so every reference a batch's records make to its first record, and every receipt a test reads by position, stays as it was. A paste, a card and the person's acts are no hook capture: their sessions are the app's own, and no client reports their parent.
50. **A parent never captured, and a loop** (E14-T06). The ticket treats "a parent session that was never captured, or a chain that loops" as not given, with a reason. Reading: the record keeps the relation the client reported in `how` and the reason in `why-not`, and leaves `parent` empty, so a reader sees that a parent was named and why it does not count. A parent is captured when the capturer wrote its record before, in this run; a loop is a chain of the starts the capturer met that comes back to a session it passed, the session itself among them. The capturer cannot write a loop of parent keys, since a parent's record comes first; the state fold walks the chain again for a log written otherwise ([state.md](state.md), reading 57).
51. **A withdrawal and a restore** (E08-T08). Design 6 makes withdrawing a record the person's everyday act, "an appended event naming the record", undone by a later restore, "the person's acts alone; a model can do neither" (owner's decision, 2026-12-16). Reading: each is `ActTaken(Act)` of kind `withdraw` or `restore`, an act like a clearing (reading 47; profile reading 38), so it needs the person's id, which only the person's app sets, and names one record with none `with` it. It is written alone, in a write batch of its own appended to the log, and changes no earlier entry, blob, key file or map row; a withdrawn record keeps its blob, its grade history and its lineage. It writes no lineage event: the fold counts neither act (state contract, reading 58), so nothing becomes due. A withdrawal or a restore of an erased record is refused `erased`, since nothing is left to serve and erasure already keeps it from recall; a withdrawal of a withdrawn record is `already-withdrawn`, and a restore of one not withdrawn `not-withdrawn`, so the log holds no act that changes nothing, and each refusal names what the person would otherwise not see. These are read from the fold as of the head, so they hold across a restart, unlike the memory of an act's id (reading 28), which holds a second delivery. The spike's MCP server lists no tool that withdraws or restores, so no model's call can write either. W38, W39, R11, R12.

52. **Capture on and off** (E14-T07). Design 6: "Turning capture on or off for a project or a chat is an event", and the ticket names them `capture-on` and `capture-off`; the profile's settings are `setting` records, `{client, applies-to, capture, session}`. Reading: the two events are `setting` records whose `capture` is `off` or `on`, so no new kind; the project's replaces the latest project setting of the scope, as the profile's `replaces` lane asks, and a chat's off replaces the setting that minted its key. A chat's on is its capture mode, which mints a new key, since a chat's settings name one key each (section 8.3). The switch comes from the person's app; a switch to the state in force writes nothing, so a second delivery writes once.
53. **What off drops** (E14-T07). Design 6 has capture off "for a chat or a project" but does not say what the hooks then deliver. Reading: the hooks may still fire, so the capturer drops a turn's hook events while the project's capture is off, before they open or close anything, and they are not met, so the turn after shows the gap; the session's end is still taken, so a turn open before the off is written. A paste, a card, an act, a flag, a start and a tick are the app's own or carry no turn, and are taken; a card of a chat whose capture is off is dropped. A turn open when capture goes off is written when it closes, with what arrived before the off. The owner may prefer the hooks themselves to stop; the capturer's drop holds either way.
54. **Where a gap is found** (E14-T07). Design 6 has turn close write the gap. Reading: at the first close of the turn whose ids show it, in that turn's batch and first, so its clock and its batch are the turn's, and every reference a batch's records make stays a position after it. A gap is found from what the client gives of the turn before each turn, its prompt id chain or its transcript, as `Turn::prior`; the capturer keeps the turn ids it met in memory, as it keeps sessions (reading 36). A spooled turn is met in order when the spool drains, which E23-T02 does before live events, so it shows no gap; one that arrives after the turn naming it has closed cannot take back the gap, which a later turn's batch never reopens. A turn of tool uses only writes no gap, since it writes no batch of its own.
55. **The likely cause** (E14-T07). Design 6 names three likely causes, "capture off, the app not running, or a hook lost", and the ticket adds `unknown`. Reading: four, read by plain code from what the capturer knows: `capture-off` when the project's capture went off since the turn before was met; `hook-lost` when the capturer met the session and was running with capture on; for a session first met at a turn naming one before it, `app-not-running` when the log held no capture at start and capture never went off, and `unknown` otherwise, since a capturer started again does not know the turns an earlier run met. A cause is a likely one, not a finding: nothing reads it as evidence.
56. **A gap counts nothing** (E14-T07). Design 6: "Nothing is inferred from it, and recall never reads it as an abstention." Reading: the state fold reads no `not-captured` record ([state.md](state.md), reading 59), and a switch only as the setting it is, so a gap changes no grade, count or recall result, which `capture::a_gap_changes_no_grade_or_count`, the generator's check of W40 to W43 and the `pneuma-synth` test `gaps` show. A gap is never a negative vote and never a missed use.
57. **A capturer kept across an erasure** (E08-T99, the F5 milestone review's L03, decided by the owner on 2026-12-16). Reading 36 kept the copy index unchanged across a loan of the vault, so a capturer detached while the person erased a reply joined a later paste of its text to the erased reply by a witness, and the grade event that followed named it, though the vault's witness row was gone (vault 15.2) and the copy groups leave an erased turn out. Reading: `Capturer::resume`, after it folds what the log gained, forgets each record the vault erased, as a capturer started afresh never met it: the copy index's capture or paste, and an entry left with neither; each session's previous turn; each closed turn's prompt, previous turn, carried record, versions and witnessed versions; and each card, which keeps its number, takes no witness and is no later card's previous. So nothing the capturer writes after names an erased record; a receipt returned for a delivery held already still may, marked `Erased` (reading 43). The reference has no detached capturer, so it does not change, and no vector does.
58. **A withdrawal's copies** (E08-T99, the F5 milestone review's L05, decided by the owner on 2026-12-16). Reading 51 wrote a withdrawal against its record alone, so a sibling version or a record a witness joins to it, holding the same text, stayed served, and nothing told the app so, where an erasure lists its copies in its tombstone (vault 15.2). Reading: a withdrawal lists its record's matching copies, by the vault's `matching_copies`, that the fold grades and serves, neither withdrawn nor erased, in id order, for the app to offer to withdraw each; it withdraws none of them, so each stays the person's act. `on_event` returns the act's `Written` as before, and `Capturer::on_act` returns `Acted` with the copies; a step of the vectors for a withdrawal carries `copies`. The reference's vault keeps each blob record's keyed witness hash, as the vault's map does, to list the same copies; it erases nothing, so none is left out as erased there.

## Done when

- `python3 -B tools/make_capture_vectors.py --check` passes, so the vectors match this contract and every case id above has a vector case.
- `cargo test --locked -p pneuma-capture` passes, on `MemLog` and `SqliteLog`.
- Every hand mutant fails its test.
- `cargo mutants -p pneuma-capture` finds no missed or timed-out mutant apart from those `.cargo/mutants.toml` excludes with a reason.
- `cargo test --locked -p pneuma-synth --test spine` passes checks 1 to 6 (F4.7).
- `cargo test --locked -p pneuma-synth --test pastes` passes `pastes-and-siblings` on `MemLog` and `SqliteLog` (F8.1b).
- Every reading has a default.
