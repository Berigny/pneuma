# Recall: contract

This contract fixes the thin exact half of design 7 ("Recall") and foundation section 3.3's `pneuma-recall` as step F4.5 builds it: term normaliser v1 over the text view, keyed term ids in their own keyspace, an exact index rebuilt from the log and kept in memory, the place, includes and cites filters, the tier order with the record id last, each hit checked through the vault, abstention through the recall set, the refusals, and use facts that hold ids only. The order's other positions, the work budget, siblings, the similarity half, `get`, the brief and the views arrive with F9 (foundation 7.2). [E09-T09](../../development/epics/epic-09-scale-and-gate-c/tickets/E09-T09-snapshot-load.md) adds the thin sealed snapshot path for the load measure in F6.3. The design governs this contract.

**Sources.** Design sections 3 ("Words are never primes", the queries), 7 ("Recall": the query, steps 1 to 9, use facts) and 9 (similarity is never evidence; plain code checks, the rule engine decides); foundation sections 1.2 (integers), 2.2 (vectors), 2.5 (mutants), 3.2 (dependencies), 3.3 (`pneuma-recall`, and `pneuma-vault`'s "Hit verification"), 5.10 ("Recall"), 6.1 (spine checks 7 to 9), 7.1 (F4.5) and 12 (questions 10 and 18). [decide.md](decide.md), section 6 and readings 40 to 46, for the recall set and its batch; [match.md](match.md), sections 1 and 4, for words and the text view; [state.md](state.md) for the views a candidate is read from; [profile.md](profile.md), section 10, for the term key and the `use` kind; [vault.md](vault.md), sections 10 and 11, for the term key's accessor and `verify_hit`; `docs/decisions.md`, 2026-12-06, "Codes-and-walks readings", for the cap of 16 and the core as an unknown place. No CER code is used beyond what the vault and the profile already use.

**Files.**

| Path | What it holds |
|---|---|
| `tools/make_recall_vectors.py` | The generator. Before it writes anything it asserts what each case is for: the terms a JSON payload gives, that another key gives other ids, the rows an erasure takes out, that a lookup leaves the index's bytes as they were, each refusal, each filter, the order, the abstain reason the recall set gives, and that no use fact holds a query word. `--check` fails when a committed file differs from a fresh run or a case id below has no vector case. There are no checks against CER (`--cer`). |
| `tools/ref/recall.py` | The reference: terms of ASCII text, term ids, the index and its bytes, the refusals, the filters, the order, the answer through `tools/ref/decide.py`'s recall set, and the use record sealed through `tools/ref/profile.py`. Standard library only. |
| `spikes/vectors/recall/terms.json` | T1-T6: text views, terms and term ids. |
| `spikes/vectors/recall/index.json` | I1-I8: log items applied, the index's bytes, its saved form, lookups, and `seq-order`. |
| `spikes/vectors/recall/refusals.json` | F1-F6: the refusals of `limit` and `cites`. |
| `spikes/vectors/recall/queries.json` | Q1-Q14: candidates answered: hits and their `why`, the order, the filters, the checks, the abstain reason and `why_not`. |
| `spikes/vectors/recall/use.json` | U1-U4: use records, their ids and canonical bytes, and `bad-caller`. |
| `crates/pneuma-recall/` | The crate (F4.5), an I/O crate: it reads the vault. |
| `crates/pneuma-recall/tests/vectors.rs` | Every vector case through the crate. |
| `crates/pneuma-recall/tests/spine.rs` | The state contract's scripted spine log (H1-spine) folded, indexed and asked as spine checks 7 to 9 ask, through `recall`, with a stub verifier; the order and the limit, the caller's form, another client's scope and `not-in-step`. |
| `crates/pneuma-recall/tests/erasure.rs` | Recall of an erased record's words in a vault: the paste found, never the erased record (step F5.2). |
| `crates/pneuma-recall/tests/parts.rs` | Text outside ASCII, the codes' divisibility tests against the filters, the vault as the verifier and the text source under its term key, the Unicode version beside the pinned toolchain, and error codes. |
| `crates/pneuma-recall/tests/props.rs` | The properties of section 9 with `proptest`. |

Every seq, period, count, limit, `cites`, score, tick count and number of terms in these files is a JSON string. Term ids and key bytes are lowercase hex. The index's bytes are written as their lines, each without its LF.

## 1. Terms and term ids

### 1.1 Term normaliser v1

`terms(text)` gives the text's words by UAX #29's default rules at Unicode 17.0.0 (`pneuma_match::words`, [match.md](match.md), section 1), each lowercased by std's `str::to_lowercase`, in order and with repeats. There is no NFC or NFD, and no other change (foundation 12, question 10's default). Its version is `pneuma-terms/1`. Lowercasing reads std's tables, so `char::UNICODE_VERSION` is part of the index's identity (section 2.3); `tests/parts.rs` fails, naming both, when it differs from the value recorded beside the pinned toolchain in `rust-toolchain.toml`.

### 1.2 Over the text view

`record_terms(parts)` is term normaliser v1 over a record's text view (`pneuma_match::text_view`, `pneuma-text-view/0`, [match.md](match.md), section 4): a JSON tool payload gives its string values, never its keys, numbers or literals, and a payload that does not parse gives its bytes (T3).

### 1.3 Term ids

A term's id is the first 16 bytes of HMAC-SHA256 under the vault's term key ([profile.md](profile.md), section 10; `Vault::term_key()`) of `pneuma-term/1`, a zero byte and the term's UTF-8 bytes (T5, T6). `TermId` has no integer form: it is 16 bytes, written as 32 lowercase hex digits, and formatted as its hex, never as a word. A term is never a prime (design 3).

## 2. The exact index

### 2.1 What it holds

The index holds the records of the graded kinds, `turn`, `note`, `decision` and `supersession`, whose content is a blob and whose data names a `client` and a `scope` as text. Each is held under its read scope, the pair (client, scope key), with its seq, kind and, for a turn, its capture path. For each read scope and term id it holds the records of that scope with that term (I1-I3). A record with no words is held with no rows (I5). Every other record (a `use`, an inline record, a record naming no client) is not held, and its seq still counts (I3).

### 2.2 Apply

`ExactIndex::apply(item, texts)` takes the log's next item. A held kind's parts come from a `TextSource`, the record's redacted text as the vault opens it; a record the source has no parts for is held with no rows. An `erasure` drops the record its subject names and every row of it; a term only that record held goes (I4). An item at or before the last seq applied is refused with `seq-order` and changes nothing (I8). `ExactIndex::rebuild(log, at, texts, key)` applies every item up to seq `at` in order, so two rebuilds of one log give equal bytes.

### 2.3 Bytes

`ExactIndex::bytes()` writes the index as ASCII, each line ending in LF:

```text
pneuma-exact-index/0
normaliser pneuma-terms/1
text-view pneuma-text-view/0
lowercase <char::UNICODE_VERSION as major.minor.update>
seq <last seq applied>
doc <record id> <seq> <kind> <path or -> <client> <scope key>      one per record, by id
term <client> <scope key> <term id hex> <record id> ...             one per row, by scope then term id; ids by bytes
```

The byte-identical checks compare this form, which carries term ids. It is the index's text form: two indexes are equal when these bytes are.

### 2.3a The saved form

`ExactIndex::saved()` writes the same index as it is saved, also ASCII with each line ending in LF ([E54-T03](../../development/epics/epic-54-snapshot-in-pieces/tickets/E54-T03-compact-body.md)):

```text
pneuma-exact-index/1
normaliser pneuma-terms/1
text-view pneuma-text-view/0
lowercase <char::UNICODE_VERSION as major.minor.update>
seq <last seq applied>
doc <record id> <seq> <kind> <path or -> <client> <scope key>      one per record, by id; its place is its position, from 0
scope <client> <scope key>                                         one per scope that has rows, in order
term <term id hex> <place> <step> ...                              that scope's rows, by term id
```

The identity lines but the first, and the record lines, are the text form's own. A row names its records by their places among the record lines: the first record's place, then for each later record its place less the place before it, so every step is at least 1. Each number is in its one decimal form: digits only, with no leading zero but in `0` itself. A record's id is therefore written once, where the text form writes it once in its own line and again in every row that holds it. At 8,000 records of the synthetic vault the text form is 36,557,924 bytes and the saved form 7,024,392. At 50,000 they are 199,853,717 and 31,339,595 (run 51338185804).

The vault seals these bytes in pieces as `pneuma-snapshot/1` for the thin exact index ([vault.md](vault.md), section 11.4; E09-T09 used `pneuma-snapshot/0`, which is no longer read). `ExactIndex::open_snapshot` takes the pieces as the vault opens them and decodes them 64 at a time, 4 MiB of the saved form: it gathers pieces until they reach that size, decodes their whole lines, keeps the cut line at their end for the next pieces, and lets the rest go. The rows of one batch are decoded on up to eight cores and built into the index in the bytes' order, a scope at a time. A refused piece, a line that does not decode or bytes left after the last line end give no index, whatever was read before, and the index is rebuilt (`a_refused_piece_gives_no_index_whatever_was_read_before_it`, `held_bytes_are_decoded_once_they_fill_a_batch_or_the_snapshot_ends`, `a_scope_s_rows_given_twice_or_out_of_order_are_refused`; every decoding test reads its bytes through pieces of 1, 5, 7, 64 and 1,000 bytes in batches of 1, 64, 200 and all, and each must give the same index). F9.1a reuses the snapshot path with full recall. The saved form is derived: nothing but the snapshot holds it, and an index is always rebuilt from the log when the snapshot is not usable.

`ExactIndex::seal_snapshot` saves an index built from the checked vault. The vault binds the applied seq, checked checkpoint, tail head and data-key inventory to the shipped rule-set hashes ([vault.md](vault.md), section 11). `ExactIndex::open_snapshot` checks the identity lines of the saved form, including its format id, the normaliser, text view and lowercase version, then reads the record lines in id order, and each scope line and the rows under it. Any other format id is not the saved form: a snapshot holding the text form, as one did before E54-T03, or the rows of one form under the id of the other, is not read and the index is rebuilt (`the_text_form_and_other_format_ids_are_not_read_as_the_saved_form`; `erasure.rs` seals the text form through the vault and gets a rebuild). Record metadata must agree with the checked facts. Scope lines come in strictly rising order, each with at least one row, and no record line follows the first of them. Within a scope the rows' term ids strictly rise. A row has at least one number, each in its one decimal form, each step at least 1, and each place it reaches is a held record of the row's own scope, so a row cannot name a record twice, out of order, of another scope or past the last record line (`snapshot_decoder_requires_canonical_document_and_posting_rows`, `a_posting_row_names_held_records_of_its_scope_by_rising_place_once_each`, `a_number_has_one_decimal_form`). The records were held in id order, so a record's place is the handle its postings name it by. The posting rows are decoded on up to eight threads, as many as the machine has cores, each row against the held records' scopes alone; they are then taken in the bytes' order, and any row that does not decode refuses the snapshot, as one thread would (E48-T03). Each scope's rows are built into its map at once. Wrong identity or malformed rows trigger a rebuild when the vault's open-time checks pass. The caller gets `Loaded` or `Rebuilt` with an index. Damage reported on open gives a vault refusal. Full verification also checks older checkpoint witness records.

### 2.4 Lookup

`ExactIndex::lookup(scope, term)` gives the records of that read scope holding the term, in id order, or none. In memory the index holds each record's id once: a posting names its records by handles given in the order records were applied, and neither a lookup nor the bytes depend on that order ([E48-T01](../../development/epics/epic-48-compact-index/tickets/E48-T01-record-handles.md); `handles::postings_by_handle_give_what_postings_by_id_gave`, `handles::records_applied_against_id_order_come_back_in_id_order`). It creates nothing: a lookup of an unknown term leaves the index's bytes as they were (I6, `props::a_lookup_leaves_the_index_as_it_was`). A term held only in another scope is unknown to the caller (I2, I6), since the scope is the first part of every key (design 7, step 1).

## 3. The query

### 3.1 The call

`recall(ix, state, verify, q, caller, now)` answers a `Query` for a `Caller`, as of the state's head, in the period of the caller's clock `now`:

- `Query { text, place?, includes?, cites?, limit }`. `limit` defaults to 20. `near`, `kinds`, `since`, `until`, `client`, `model`, `session_id` and `inferred` are F9's.
- `Caller { client, scope, session }`: a client the profile names, and the project's scope key and the session's key, each 32 lowercase hex digits. Otherwise `bad-caller`.
- It gives `Reply::Refused(refusals)`, before anything is read and with no use fact; or `Reply::Answered { answer, use_fact }`.
- `Answer { hits, abstain, why_not, unknown, checked }`: the hits in order, each with its `why`; the abstain reason when no hit survives; `why_not` (section 5.2); how many of the query's distinct terms the scope does not know; and the records checked through the vault, in the order checked.

### 3.2 Refusals

Every refusal that applies is listed, in this order (F1-F6):

| Code | When |
|---|---|
| `limit-zero` | `limit` is 0. |
| `limit-above-20` | `limit` is above 20 (design 7). |
| `bad-cites` | `cites` is not a canonical decimal string: empty, a sign, a leading zero, any other character. |
| `cites-above-16` | `cites` is above 16, the most citations a walk holds (`docs/decisions.md`, 2026-12-06; question 18's default). |

A place at the core is not refused: it is an unknown place, and the query abstains `unknown-place` through the recall set with no hit (section 3.3, reading 1).

### 3.3 Filters

The filters are plain code's readings of design 3's divisibility tests, which `tests/parts.rs` checks against `pneuma_codes::Query::holds` on each record's codes:

- **A known place.** A `place` or `includes` is known when it is the address of a mode, `b1` to `b6`. Every call in the first slice passes no open pair, trio or kind, so every other category is not open; the core is never a place; and text that is no address is no category. These are decide.md's reading 42 with an empty open set, and the recall set decides `unknown_place` from the same text. An unknown place or includes matches no record (Q4, Q5, Q7-includes-unknown).
- **Under X** (`place`): X is on the path of the record's place in force, the block and its kinds down to the place, so X and its kinds; a record with no place in force is under nothing (Q6).
- **Includes mode M** (`includes`): the top block of the record's place in force, or of one of its "also" entries, holds M: the mode's block, or a pair or trio holding it (Q7). A record with no place in force includes nothing.
- **Cites at least k** (`cites`): the record holds at least k `citation` items, its verified citations, each cited record once ([state.md](state.md); design 5); the walk keeps at most 16, and k is at most 16 (Q8).

A record matches when it holds at least one of the query's known terms in the caller's scope and passes every filter given.

## 4. Order, checks and `why`

### 4.1 Candidates

The candidates are the records the query's distinct terms reach in the caller's scope through the index. Each is read from the state as of its head: its seq, kind, `matched`, write period, final grade, score, place in force with its "also" entries, its `citation` items, whether an erasure names it, and whether the person withdrew it (state contract, reading 58); its fade ticks are computed at the query's period (`pneuma_grade::ticks`). A record the index holds and the state does not is left out. A record written in a period after the query's, which a caller's clock behind the vault's gives across a period boundary, is skipped before the batch: it is not checked, and it shows in no hit, `why`, `why_not` or use fact, as if the query's terms had not reached it (reading 18). The index and the state must be at one seq, else `not-in-step`.

### 4.2 Order

The eligible matches, those that match and that no skip state holds, are ordered by recall tier, highest first (durable, established, then thin and disputed), then by record id ascending as bytes (Q2). This is the first and last position of foundation 3.3's order key; the positions between (shared depth with `near`, terms matched, rarest term, fade ticks, similarity, unused count, checkpointed first, seq) arrive with F9.1a, each between these two.

### 4.3 Checks

Each eligible match is checked in that order through the `Verifier`, for the vault `verify_hit` giving `Verified`: its entry checked at open or along the chain, its object's bytes and its blob ([vault.md](vault.md), section 11). Checking stops once `limit` records have passed (Q9); a record not checked is carried to the recall set as not verified, and is no hit. A record that fails is no hit, and when none passes the query abstains `none-verified` (Q11).

### 4.4 `why`

Each hit's `why` is a list of typed tokens through one template, joined by `; ` as one line: `under <place in force>` when it has one, `terms <n> of <m>` (the query's distinct terms it holds, of the query's distinct terms), `grade <final grade>` and `score <score>`. There is no free text and no query text. `depth` and `tie-similarity` arrive with `near` and the similarity half (F9.1a, F9.1b).

## 5. Abstention

### 5.1 The batch

Plain code checks; the recall set decides (design 9; [decide.md](decide.md), reading 40). Every candidate goes into one batch of the recall set with `in_scope` true (the index key is the scope), `matches` and `verifies` as plain code found them, its kind, path, `matched`, write period, final grade, ticks and erasure; the query carries its `place` and `includes` as given, `out_of_scope` false (the thin query names no other client or scope) and `unknown_terms` when any distinct term is unknown; `open` is empty and `now` the query's period. A hit is a record the run holds `hit` for. The abstain reason is the decision's, and the run's `has-hit` overturns every reason when a hit survives (Q3-unknown-terms-with-hit).

The set ranks `out-of-scope`, `unknown-place`, `unknown-terms`, `none-verified` and `no-match` in that order. When all five reasons apply, the decision is `out-of-scope` and the explanation includes every reason in that order ([decide.md](decide.md), L8-all-five). The all-five case supplies query scope directly to the decide batch. Q5 exercises overlapping causes within the thin query's own scope.

### 5.2 `why_not`

`why_not` lists the decision's abstain reasons in the set's order (the held one first), then each skip reason a matching candidate was skipped for, in the order of the set's enum `state` (`collapsed`, `rolled-off`, `expired`, `faded`, `unmatched-paste`, `erased`, `withdrawn`), each once (Q10). A skipped record that does not match lists nothing (Q10-skip-not-matched-not-listed). A skip reason is listed beside a hit too (Q10-skip-beside-hit), as spine check 8 asks.

## 6. Scope

The caller's read scope is its client and the project's scope key (design 7, step 1). Every lookup is keyed by it, so a record of another client or scope is never a candidate, and the thin query has no member that names another scope. A query's terms are its words by term normaliser v1, distinct, in first-occurrence order; a query with no words reaches nothing and abstains `no-match` (Q13).

## 7. Use facts

Every answered call writes one `use` record ([profile.md](profile.md)): subject the calling session, actor the service, `at` the caller's clock truncated to the millisecond, and inline content `{client, call: "recall", hits, inferred}`, `hits` the set of the hits' ids and `inferred` empty until the similarity half. It names ids, never the query's words, and is written when the query abstains too (U1-U3). A caller out of the profile's form gives `bad-caller` (U4). A refused query writes none. The caller writes the record through the vault.

## 8. Errors

`RecallError`, each with its stable code: `seq-order` (section 2.2), `not-in-step` (4.1), `bad-caller` (3.1, 7), `batch` (the recall set's builder refused the batch: a builder and plain code disagree), `decide` (the shipped sets did not load, or the run gave no decision), `vault` (the vault refused a check) and `texts` (the text source failed). A message holds codes and field names only, never a query's words or a record's text.

## 9. Properties

`tests/props.rs` checks them with `proptest`, 64 cases each:

- the index's bytes never depend on how many times it is rebuilt, and a lookup of any term, known or not, leaves them as they were;
- terms are lowercase, and a text's terms are those of its parts joined;
- an answer never depends on the order of its candidates;
- a use fact holds none of the query's words, whatever the query.

## Cases

Every named case, one row each. A vector case covers an id when its name is the id or begins with the id and `-`.

| Case | Input | Expected |
|---|---|---|
| T1 | A sentence with a contraction and a decimal | Its words, lowercased, with their ids |
| T2 | One word in four cases | Four equal terms |
| T3 | A text and a JSON payload; a payload that does not parse | The text and the payload's string values only; the payload's bytes |
| T4 | Punctuation only; no parts | No terms |
| T5 | Joined words, versions and dots | UAX #29's words |
| T6 | Two words under another key | Other ids |
| I1 | One turn with a repeated word | One row per distinct term |
| I2 | One word in three scopes, and lookups from two | A row per scope; each lookup sees its own scope only |
| I3 | A turn, a note, a decision, a supersession, a use, an inline turn, a turn naming no client, a prompt | The four graded records held, the rest not, the seq at 8 |
| I4 | An erasure of a held record, and of an unheld one | Its doc and rows gone, a shared term kept |
| I5 | A turn with no words, and one with no parts | Held with no rows |
| I6 | Lookups of unknown terms, a mixed query and another scope | Unknown terms reported, bytes as they were |
| I7 | A paste | Held with its path |
| I8 | Two items at one seq | `seq-order` |
| F1 | `limit` 0 | `limit-zero` |
| F2 | `limit` 21 | `limit-above-20` |
| F3 | `limit` 20 with `cites` 16; `limit` 1 with `cites` 0 | No refusal |
| F4 | `cites` 17, and a number past 2^64 | `cites-above-16` |
| F5 | `cites` "02", "", "+1", "two" | `bad-cites` |
| F6 | `limit` 21 and `cites` 17 | Both, in order |
| Q1 | One established match with an "also" entry | One hit, `why` under, terms, grade and score |
| Q2 | Durable, established, disputed and two thin matches | By tier, then id |
| Q3 | Unknown terms alone; one of two terms unknown beside a hit | `unknown-terms`; the hit, no abstain |
| Q4 | `place` b0, the core | `unknown-place`, no hit, nothing checked |
| Q5 | `place` a pair, a kind, past the last block; the core with an unknown term | `unknown-place`, no hit; listed before `unknown-terms` |
| Q6 | `place` b1 over b1-s3 and b2; b2 over b1; no place in force | The b1-s3 record; `no-match`; `no-match` |
| Q7 | `includes` b6 by an "also" entry; b1 by a pair's kind; b12 | The record with b6; the record in b12-s2; `unknown-place` |
| Q8 | `cites` 2 over 1, 2 and 3 citations; 16 over 20 | The two with 2 and 3; the one |
| Q9 | `limit` 2 over four matches, the first failing its check | Two hits after three checks |
| Q10 | Each skip; a skip beside a hit; a skip that does not match; a withdrawn record beside a hit, and alone | `no-match` and every skip in order; the hit with `rolled-off`; `no-match` alone; the hit with `withdrawn`, the withdrawn record never checked; `no-match` and `withdrawn` |
| Q11 | Two matches failing their checks | `none-verified` |
| Q12 | A note and a matched paste | Both hits |
| Q13 | No candidates | `no-match` |
| Q14 | A record written in the period after `now` beside a match; alone | The match alone, checked alone, no `why_not`; `no-match`, nothing checked |
| U1 | Two hits | The use record, hits in byte order |
| U2 | No hits | The use record with empty `hits` |
| U3 | A clock reading with nanoseconds | `at` truncated to the millisecond |
| U4 | A client the profile does not name; a session key out of form | `bad-caller` |

## Claims

| Claim (foundation 3.3, 5.10 and 6.1) | Recomputed | Verdict |
|---|---|---|
| Use facts name ids and never the query's words | U1-U3; `props::a_use_fact_holds_no_query_word`; `spine::check_7` | Confirmed |
| Unknown terms are reported and leave the index byte-identical | I6; `props::a_lookup_leaves_the_index_as_it_was`; `spine::check_7` | Confirmed |
| A JSON tool payload is indexed by its string values only | T3 | Confirmed |
| Refusals for `limit` above 20 and `cites` above 16 | F2, F4, F6; `spine::check_7` | Confirmed |
| A place at the core gives no hit | Q4; `spine::check_7`: it abstains `unknown-place` (reading 1) | Confirmed, as an abstention |
| Each hit is verified on read | Q9, Q11; `parts::the_vault_checks_each_hit_and_gives_the_term_key_and_texts`; `spine::check_9` | Confirmed |
| Recall of an erased record's words finds its paste copy and never the erased record (step F5.2; [vault.md](vault.md) section 15.8) | `erasure::recall_of_an_erased_record_s_words_finds_the_paste_and_never_the_record`: a hook capture and the person's paste of the same words in a vault on `MemLog`, joined by a witness event; the capture erased, its result naming the paste; the index kept in step through the tombstone equal to the index rebuilt from the log, both reaching the paste alone; the paste, as a matched candidate, the hit, checked by the vault; the erased record skipped as `erased`, and, named live, failed by the vault's check, so `none-verified` | Confirmed, with the paste's grade set as a hit's candidate (vault.md, reading 71) |
| Every abstain reason alone and combined | Q3, Q4, Q5, Q10, Q11, Q13 here, and decide.md's L7 and L8 | Confirmed, for the reasons the thin query can give: `out-of-scope` waits for F9's `client` and `session_id` |
| A different Unicode version fails with a message naming both | `parts::lowercasing_reads_the_recorded_unicode_version` | Confirmed |

## Conformance

- **Files and envelope.** Each file under `spikes/vectors/recall/` follows the envelope in [README.md](README.md). In `terms.json` a case's `input` holds `key_hex` and `parts`, each a form and a text; `expect` holds `view`, `terms` and `ids`, `view` a `utf8_hex` carrier where it holds a line end. In `index.json` `input` holds `key_hex`, `items` (each `seq`, `id`, `kind`, `data`, `blob`, and optionally `parts` and `erases`) and optionally `lookups` (each `client`, `scope` and `text`); `expect` holds `lines`, the index's bytes as its lines without their LF, `saved`, its saved form (section 2.3a) in the same way, and, with lookups, `lookups` (each a list of `terms`, each `term` and `records`, null when unknown). In `refusals.json` `input` holds `limit` and optionally `cites`, `expect` holds `refused`. In `queries.json` `input` holds `read`, `now`, `limit`, `of`, `unknown`, optionally `place`, `includes` and `cites`, `candidates` and `fails`; `expect` holds `hits` (each `record` and `why`), `abstain`, `why_not`, `unknown` and `checked`. In `use.json` `input` holds `caller`, `now` and `hits`, and `expect` holds `id` and `canonical`.
- **Error codes.** `RecallError::CODES`, section 8. The generator passes the same list, and no other code may appear in `error`.
- **Decimal members.** `limit`, `cites`, `read`, `now`, `written`, `ticks`, `score`, `citations`, `terms`, `of` and `unknown` are decimal strings, beside the envelope's seqs, counts and ids.
- **Byte for byte.** The text view, terms, term ids, the index's bytes (its lines joined, each ended by LF), the use record's id and canonical bytes.
- **Carried as hex.** A text view that holds a line end.

## Ablation

None. The rules that decide hits and abstention are the recall set's, whose removal and shuffle are decide.md's (L9 and its Ablation). What is here is plain code: a normaliser, keyed hashes, set filters, one order and a stopping count, with no rule-like part to remove (foundation 5.1).

## Mutants

### Hand list

None: the recall set's text is decide's, and its hand mutants are there.

### cargo-mutants

`cargo mutants -p pneuma-recall` with `.cargo/mutants.toml`, on 2026-12-14.

| Crate | Mutants | Excluded | Caught | Unviable | Missed | Timed out |
|---|---|---|---|---|---|---|
| `pneuma-recall` | 142 | 0 | 103 | 39 | 0 | 0 |

- **The first run**, of all 142, on a machine shared with other builds, gave 95 caught, 39 unviable, 5 missed and 3 timeouts at the automatic 44-second limit. Three misses were test gaps: `ExactIndex`'s `eq` giving `true` and its `Debug` giving nothing, which `parts::an_index_compares_and_shows_by_its_bytes_never_its_words` now asks, and the count of `citation` items with `==` turned to `!=`, which the spine's turns, citing nothing, did not reach with `cites` 16; `spine::check_7_cites_17_is_refused_with_cites_above_16` now asks `cites` 0 and 1 of B. Two were `TermId::as_bytes` giving constant bytes, which no test read; `parts::a_term_id_shows_its_hex_and_never_its_word` now compares them with the hex. The three timeouts (`limit == 0` turned to `!=` and `limit > 20` to `==` in `Query::refusals`, and the caller check's `!` deleted in `recall`) each fail the spine test at once; they ran out of time under the machine's load.
- **The second run**, on the code above with a 300-second limit, tested the 14 mutants of those functions and lines, the 8 above among them: all 14 caught. The table counts the first run's 95 caught with these 8.
- The 39 unviable mutants replace a function's result with `Default::default()` for a type that has none (`TermId`, `Filter`, `Scope`, `Seq`, `Reply`, `Answer`, `UseFact`, `ExactIndex`, `Doc`, `Form`, `RecallError`, the batch's `Value`, a `Category`), or build `order_key`'s `Reverse` in ways that do not compile.

## How this was checked

- `python3 tools/make_recall_vectors.py --check` asserts the reference's cases and that a fresh run equals the committed files.
- `python3 tools/check_vectors.py` runs every generator in the manifest.
- `cargo test --locked -p pneuma-recall` runs the vector, spine, part and property tests.
- `cargo mutants -p pneuma-recall` checks for unexplained mutants.

## Readings

1. **A place at the core abstains.** Foundation 3.3's query and 5.10 list a place at the core among the refusals, while spine check 7 has it abstain `unknown-place`, and decide.md left the choice to F4.5 (its reading 42 and "Open questions"). Reading: it is not refused first. Like any unknown place it matches no record, and the recall set abstains `unknown-place` (L7-unknown-place-core), which outranks `unknown-terms`, `none-verified` and `no-match`; nothing is checked and no hit returns (Q4, Q5). The refusals are only those of the query's own numbers, `limit` and `cites`. This departs from the refusal list of foundation 3.3 and 5.10 for the core, and keeps foundation 6.1's check 7 and the codes-and-walks default as written; the spine test (F4.7, E07-T08) checks it through the tool.
2. **The term key.** The vault keeps the term key in its key file and lent no key out. Reading: `Vault::term_key()` lends it to recall's index, and nothing writes it anywhere else ([vault.md](vault.md), section 10.1).
3. **A limit of 0.** Design 7 bounds `limit` above only. Reading: 0 is refused with `limit-zero`, since a query that may return nothing has nothing to verify and only writes a use fact.
4. **`cites` out of form.** Question 18's default makes `cites` a decimal string refused above 16. Reading: a string that is not a canonical decimal is refused with `bad-cites`, and a number too large to read is above 16.
5. **Every refusal listed.** Reading: a query is refused with every refusal that applies, in a fixed order, as decide's builders report every problem, never the first (foundation 9).
6. **Under X.** Design 7 has `place` and `includes` filter exactly, and design 3 defines "under X" and "exactly at X". Reading: `place` is "under X", X and its kinds, read from the place in force's path; in the first slice every place is a mode's block, where the two agree. "Exactly at" waits for a parameter that names it.
7. **Includes reads the place in force.** Design 3 reads M's block, or a pair or trio holding M, against the lattice code or an "also" code. Reading: the top block of the place in force or of each "also" entry, so a kind includes its block's modes; a record with no place in force includes nothing.
8. **Cites counts `citation` items.** Design 3's "cites at least k verified" counts 11 in the core's code once per verified citation. Reading: a record's verified citations are its `citation` items in the state, one per cited record, which is what the walk's citations count.
9. **When checking stops.** Foundation 3.3 checks hits on read and drops a hit that fails. Reading: hits are checked in order and checking stops once `limit` have passed, so a query never reads more objects than it returns plus those that fail; a record not checked is no hit, which the recall set reads as not verified, and is never reported as failing.
10. **The candidates.** Reading: the batch holds the records the query's terms reached in the caller's scope, all in scope; a record with no known term of the query is no candidate, so `no-match` needs no list of the scope's other records, and a query with no words reaches nothing.
11. **`why_not` beside a hit.** Spine check 8 has `why_not` list `rolled-off` while B is still returned. Reading: `why_not` lists the decision's abstain reasons, then the skip reasons of the matching records that were skipped, each once, whether or not a hit survives.
12. **The thin `why`.** Foundation 3.3 names six tokens. Reading: the thin query gives `under`, `terms`, `grade` and `score`; `terms` is `<n> of <m>` over distinct terms; `depth` and `tie-similarity` come with `near` and the similarity half.
13. **The text source.** Foundation 3.3 gives `rebuild` and `apply` a `TextSource`. Reading: a trait giving a record's parts, each a text or a JSON payload, from the redacted bytes. The blob's layout of parts is capture's (F4.4: each part a kind byte, a form byte, a 4-byte big-endian length and its bytes, in its own contract), so recall never reads a blob's layout nor depends on `pneuma-capture`, and capture does not depend on recall: the implementation over that layout arrives with the spine (F4.7, E07-T08); `MemTexts` serves tests, and `tests/parts.rs` reads a test vault's blob whole as one text. A held record the source has no parts for is held with no rows.
14. **The index's bytes.** The thin index writes the ASCII form of section 2.3. It carries the normaliser, text-view and lowercasing versions as the identity foundation 3.3 asks, and is what "byte-identical" compares. E09-T09 sealed and loaded the same bytes before Gate C; since E54-T03 the snapshot holds the saved form of section 2.3a, which decodes to an index with the same text form. F9.1a uses the snapshot path with full recall.
15. **`rebuild` takes a seq.** Reading: `rebuild(log, at, texts, key)` applies the items up to `at`, so the index and a `State::as_of` the same seq can be asked together; `recall` refuses the two at different seqs with `not-in-step`. The index needs only rising seqs, gaps allowed, so it reads the vault's fact log as it is (whose first record follows CER's genesis lines); the caller builds the index and the state from one log, the same items under the same seqs, renumbered or not, or the two are not in step.
16. **The caller's clock.** Foundation 3.3's `recall` takes `now: Period`. Reading: it takes the caller's clock reading, whose period gives the query's period and whose millisecond gives the use record's `at`, since a `use` is a clock kind ([profile.md](profile.md)).
17. **What the use fact names.** Design 7 names the client, the session and every returned id. Reading: `hits` is the hits' ids as a set; `inferred` is empty until F9.1b; a refused query writes no use fact, since it returns nothing.
18. **A record written after the caller's period.** A record's age is the query's period less its write period, and the recall set refuses a batch with a negative age (`after-read`), so one such record failed every query that reached it with `batch`. The owner chose on 2026-12-14 (F4 milestone review, K18) that recall skips such a record instead. The skip shows nowhere: the recall set's skip reasons are its own enum, and a new one would change a shipped rule set, so the record is left out of the batch before it is built, unchecked, with no hit, `why` token, `why_not` entry or use fact; a later query whose period has reached it sees it as usual (Q14).
19. **A withdrawn record** (E08-T08). Design 6 has recall, `get` and the brief skip a record the person withdrew and say so, and design 7's query, step 6, never returns a withdrawn record to a model. Reading: each candidate carries `withdrawn` from the state, and the recall set's overturn `withdrawn` keeps it from `eligible`, so it is never checked, ranked or returned, and `why_not` lists `withdrawn` after `erased` when it matches ([decide.md](decide.md), reading 91). A restore clears it from the next read: recall folds the log as it finds it, so a recall after the restore's seq serves the record again. Nothing else changes: its grade and counts are as before. `crates/pneuma-recall/tests/withdrawal.rs` and Q10-withdrawn-beside-hit and Q10-withdrawn-alone check it.

## Done when

- `python3 tools/make_recall_vectors.py --check` passes, and every case id above has a vector case.
- `cargo test --locked -p pneuma-recall` passes, the spine, parts and properties included.
- `cargo mutants -p pneuma-recall` finds no unexplained mutants.
- Every reading has a default, and reading 1 is recorded in decide.md.
- The spine test (`pneuma-synth --test spine`, E07-T08) runs checks 7 to 9 through the tool, the core's abstention included.
