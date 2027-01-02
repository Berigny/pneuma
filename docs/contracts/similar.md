# Similar: contract

This contract fixes the similarity half's seam of design 7 ("The similarity half") and foundation section 3.3's `pneuma-similar`: the model trait, the integer test model, whole hundredths, brute-force search with ties broken by record id, a failure that gives an empty list and a notice, and an index built beside the old one and swapped in with one rename. The real model, its runtime and its timings are deferred (foundation 11) to Epics 21 and 28; the test model stays the correctness model. Similarity is never evidence (design 9): it orders recall's `inferred[]`, and nothing that decides, counts or places can reach it. It changes nothing in the design; where the two disagree, the design wins and this contract is wrong.

**Sources.** Design sections 7 ("The similarity half"), 9 ("Similarity is never evidence") and 6 (erasure); foundation sections 1.2 (integers), 2.2 (vectors), 2.5 (mutants), 3.1 and 3.2 (a pure crate with its adapter; dependencies and guards), 3.3 (`pneuma-similar`, and the layout bullet under `pneuma-vault`), 4.2 (pure crates' lints), 5.1 (its row of the matrix), 5.10 ("Similar"), 7.1 (F6.1) and 11 (deferred). [match.md](match.md), sections 1 and 2, for the words and the compare normalisation; [scan.md](scan.md), sections 9 and 10, for the guards. No CER code is used.

**Files.**

| Path | What it holds |
|---|---|
| `tools/make_similar_vectors.py` | The generator. Before it writes anything it asserts that the reference's ASCII words agree with all 477 ASCII test lines of Unicode's `WordBreakTest.txt`, that the exact hundredths equal section 2's words taken literally on every pair it writes and on every pair of entries with three counts from 0 to 3, that a float form gives 49 on the pinned boundary L6-float-boundary, and that each search case keeps section 3's order. `--check` fails when a committed file differs from a fresh run or a case id below has no vector case. There are no checks against CER (`--cer`). |
| `tools/ref/similar.py` | The reference: words of ASCII text by UAX #29's ASCII rows, buckets, entries, the version text and its hash, exact hundredths, search, and the index file. Standard library only. |
| `spikes/vectors/similar/model.json` | L1-L8: the version, words, buckets and counts, the word limit, hundredths of pairs of counts and of texts, and the index file. |
| `spikes/vectors/similar/ties.json` | L9-L16: searches through the test model, with ties, floors, limits, notices and skipped entries. |
| `crates/pneuma-similar/` | The crate (F6.1): a pure crate outside `src/adapter/`. |
| `crates/pneuma-similar/tests/vectors.rs` | Every vector case through the crate. |
| `crates/pneuma-similar/tests/props.rs` | The properties of section 7 with `proptest`. |
| `crates/pneuma-similar/tests/folders.rs` | Build beside, swap, open, rebuild while serving, erasure in every folder, identical lists across two runs, a failing model. |
| `crates/pneuma-similar/tests/parts.rs` | Each refusal of the index file and the pointer, the folder names, `drop_lines` and the float adapter. |

Every count, limit on words and record id in these files is a JSON string. Hundredths, floors, limits of a search and buckets are small JSON numbers. Text outside printable ASCII is a `utf8_hex` carrier.

## 1. The model

### 1.1 The trait

A `SimilarityModel` has a `version()`, a `ModelVersion` that covers the model, its runtime build and its settings, and `vector(text)`, which gives the text's `Entry` or a `ModelError`. An entry is a list of whole counts adding up to at most `MAX_WORDS`, 2^24. Two models with one version give one entry to each text (foundation 3.3).

### 1.2 Words

The test model counts the words of the compare normalisation of the text: `pneuma_match::normalise`, then `pneuma_match::words` (match.md, sections 1.3 and 2.2), at Unicode 17.0.0. No case is folded: `Word`, `word` and `WORD` are three words (L2-case-kept). The compare normalisation changes no word, since it touches only CR, LF and U+0020; it is applied so that the model reads what the exact half reads.

The reference has no Unicode segmenter (match.md, section 1.4). It splits only ASCII text, by the ASCII rows of UAX #29's default rules: letters are ALetter, digits Numeric, `.` MidNumLet, `'` Single_Quote, `:` MidLetter, `,` and `;` MidNum, `_` ExtendNumLet, U+0020 WSegSpace, CR, LF, VT and FF line ends, and every other byte Other; rules WB3 to WB3d, WB5 to WB13b and WB999 apply, and no ASCII character meets the others. A word is a segment holding a letter or a digit. The generator checks the split against every ASCII test line of `WordBreakTest.txt`. The words of text outside ASCII are written by hand, from the match contract's U2 (L3).

### 1.3 Buckets and entries

A word's bucket is SHA-256 of the label `pneuma-similar-test/1`, one zero byte and the word's UTF-8 bytes, read as a big-endian number, modulo 64: the low six bits of the digest's last byte. A text's entry is 64 counts, the number of its words in each bucket, in bucket order.

### 1.4 The version

The test model's version text is `pneuma-similar-test/1 unicode=17.0.0 buckets=64 max-words=<limit>`. A version is printable ASCII, U+0020 to U+007E, and not empty. Its hash, which names the model's folder of indexes, is the lowercase hex SHA-256 of the version text (L1).

### 1.5 The limit on words

The test model refuses a text of more than its limit with `too-many-words` and takes a text of exactly the limit (L4, L5). The limit is `MAX_WORDS`, 2^24, unless a smaller one is set with `TestModel::with_max_words`, and it is part of the version. The bound keeps section 2 exact in 128-bit integers: each entry's total count is at most 2^24, and the squared norms and dot product are at most 2^48. Each side of the inequality is below 2^111.

### 1.6 Errors

| Code | `ModelError` | Meaning |
|---|---|---|
| `too-many-words` | `TooManyWords` | The text holds more words than the model's limit. |
| `unavailable` | `Unavailable` | The model or its runtime cannot run here. |

`ModelError::ALL` lists them in this order, and the generator passes the same list.

### 1.7 Tests

- **Every case.** `vectors::every_model_case`: L1-L5 through `TestModel`, `words` and `bucket`; L4's error.
- **The defaults.** `vectors::the_default_limit_and_model` and `vectors::the_error_codes_are_the_contracts`.

## 2. Hundredths

A score is `Hundredths`, a whole number from 0 to 100, the only form of similarity that other crates see. The hundredths of two entries a and b are exact: the largest h from 0 to 100 with h² · |a|² · |b|² ≤ 10,000 · (a · b)², where |a|² is the sum of a's squared counts and a · b the sum of the products of their counts in each position; a shorter entry reads as zeros past its end. When either entry has no words, the hundredths are 0, since every h meets the inequality and a text with no words is like nothing.

The crate computes h as the whole square root of ⌊10,000 · (a · b)² / (|a|² · |b|²)⌋, which is the same number: h² ≤ n / d holds for a whole h exactly when h² ≤ ⌊n / d⌋. The reference computes both and the generator holds them equal. A float form misses the boundary: (0, 1, 0, 1) against (1, 1, 0, 0) is a cosine of exactly 1/2, so 50 hundredths, where `a·b / (|a| · |b|) × 100` in 64-bit floats gives 49.999… and rounds down to 49 (L6-float-boundary, L7-float-boundary).

- **Every case.** `vectors::every_model_case`: L6 both ways round, and L7 through the model.
- **Properties.** `props::hundredths_*` (section 7).

## 3. Search

`search(q, floor, limit)` compares the query's entry with every entry of the index, with no approximate index (foundation 3.3). It keeps those with at least `floor` hundredths, orders them by hundredths descending, then by record id ascending as bytes, and gives the first `limit`. So `B` comes before `a`, and `r10` before `r9` (L9). Design 7 gives `inferred[]` a limit of 5, the crate's `LIMIT`; the floor is open (foundation 11), so both are parameters. A floor of 0 lists every entry, those at 0 included (L13).

`SimilarIndex::build(m, items)` gives the index of `(record id, text)` items through a model, with the records the model gave no entry, each with its error, in item order (L16). A record id is one or more bytes from `!` to `~`; another id, or one that two items name, refuses the whole build (`bad-id`, `repeated-id`).

- **Every case.** `vectors::every_ties_case`: L9-L16, the skipped records, and the search of the query's entry where there is no notice.
- **Properties.** `props::search_*`: the list never depends on the order the items came in, and two runs give the same list.

## 4. Failure

`query(m, text, floor, limit)` gives an `Inferred`: the list and an optional `Notice`. If the model cannot give the query an entry, the list is empty and the notice is `model-failed` with the model's error (L14). If the model's version is not the index's, the two cannot be compared: the list is empty and the notice is `model-changed` (L15). Otherwise there is no notice, though the list may be empty (L13-empty-index).

| Notice | `Notice` | When |
|---|---|---|
| `model-failed` | `ModelFailed(ModelError)` | The model gave the query no entry; `why()` gives its error. |
| `model-changed` | `ModelChanged` | The query's model version is not the index's. |

- **Every case.** `vectors::every_ties_case`: L14 and L15.
- **A model that cannot run.** `folders::a_failing_model_gives_an_empty_list_and_a_notice`: a model whose every call fails with `unavailable` gives an empty list and the notice for every query, and a build through it skips every item and still swaps in an empty index.

## 5. Folders

### 5.1 Build beside and swap

Under the similarity folder beside the vault's store (foundation 3.3, `pneuma-vault`'s layout), each index lives in a folder `<model hash>/<generation>/`, its one file `index`. The model hash is section 1.4's; the generation is a decimal from 1 with no leading zero, one past the largest generation already in the model's folder. The pointer file `current` holds the path of the index that serves, `<model hash>/<generation>`, and LF; nothing else is a pointer (`bad-pointer`).

- **`build_beside(dir, m, items)`** builds the index, creates its new folder (refusing one that is already there), writes `index` and waits until it is on disk. The index that serves is not touched, and `current` still names it.
- **`swap(dir, built)`** reads the new index back from its folder, refusing it unless its model's hash is its folder's, then writes the path to `current.next` and renames that onto `current`: one rename, so a reader finds the old pointer or the new one, never a part. It gives the index as read from disk, so an erasure between build and swap holds.
- **`open(dir)`** gives the index `current` names, or none before the first swap.

One writer at a time builds, swaps and erases. During a build or swap, a reader can keep the complete old index. Erasure requires the separate exclusion in section 5.3. No file removal is needed.

The host provides a durable parent directory. First publication can create the similarity root directly under it and must flush the parent even on a retry. A missing ancestor refuses publication. A build flushes the index file, its generation directory, the model directory and the similarity root in order. A swap flushes the staged pointer before rename and the root afterwards. On Windows, the adapter opens directories for read and write with `FILE_FLAG_BACKUP_SEMANTICS`. A failed open, flush or rename returns an error, including after a visible rename. Visibility alone cannot establish durability.

### 5.2 The index file

`index` is ASCII: the line `pneuma-similar-index/1`, the version text, then one line per entry in record id order, the id and each count after a space, every line ending in LF (L8). Reading refuses anything else as `bad-index`: no final LF, another first line, a version that is not printable ASCII, an id that is not a record id, ids out of order or repeated, a count with a leading zero or a byte that is not a digit, a count above 32 bits, or counts adding up to more than `MAX_WORDS`.

### 5.3 Erasure

`erase(dir, id)` takes the record out of every index folder (foundation 3.3; design 6): every `index` file two folders down, whatever the folders' names and whether or not one serves, is rewritten without the record's lines through `index.next` and one rename, and the number of lines taken out is returned. `drop_lines` reads any bytes, a file cut short by a crash too: an entry line goes when its first field, up to a space or the line's end, is the id; the header and version lines always stay. `drop_record` takes the record out of an index in memory.

An interrupted rewrite can leave `index.next`. While it exists, opening or swapping that generation refuses with `WouldBlock`. Retry the same erasure. Each replacement flushes the staged file before rename. Flush each generation with an index even when a previous attempt already renamed the replacement and no lines remain to remove.

The staged file protects only that generation. It can be absent before staging, between generations or after a crash. The host must exclude readers and swaps throughout erasure, discard already-open copies and complete any pending erasure from durable custody state before serving again. The adapter alone cannot enforce this. Keep it out of service until the host integration and platform recovery tests demonstrate those properties.

### 5.4 Tests

`tests/folders.rs`:

- **Build beside and swap.** A build leaves `current` and the serving index as they were; the swap changes what `open` gives; a second build of the same model takes generation 2.
- **A rebuild while serving.** A reader thread opens and searches throughout a build and a swap; every list it gets is the old one or the new one, and after the swap the new one.
- **Erasure in every folder.** A record in two generations of one model and in a second model's folder is taken out of all three, the served one included, and no file under the similarity folder holds its id afterwards; an `index.next` left by a crash is overwritten.
- **Identical lists across two runs.** Two builds of one set of items, in two folders and in two orders, give byte-identical index files and the same list for every query.

### 5.5 Errors outside the model

| Code | `SimilarError` | Meaning |
|---|---|---|
| `io` | `Io(kind)` | The file system refused a step. |
| `bad-id` | `BadId` | A record id is empty or holds a byte outside `!` to `~`. |
| `repeated-id` | `RepeatedId` | Two items of one build name the same record id. |
| `bad-index` | `BadIndex` | An index file is not in section 5.2's form, or its model's hash is not its folder's. |
| `bad-pointer` | `BadPointer` | `current` is not in section 5.1's form. |
| `no-generation-left` | `NoGenerationLeft` | A model folder already holds generation 4,294,967,295. |

An error names its kind only, never a record id, a path or a text.

## 6. The adapter

### 6.1 What it holds

`src/adapter/` is the one part of this pure crate that touches the outside (foundation 3.1 and 3.2; scan.md, reading 28): `disk.rs` reads and writes the index folders of section 5, and `score.rs` turns a float into hundredths. Each file allows only the lints it needs, each list with its reason; the crate root denies `clippy::float_arithmetic`, `clippy::disallowed_methods`, `clippy::disallowed_types` and `clippy::print_stderr`, and `pneuma-scan purity` reads every other file as a pure crate's.

### 6.2 Float scores

`hundredths_of_score(score)` takes a model's 32-bit float score, such as a cosine, and gives the largest whole h at most 100 × score as the float computes it, rounded down: 1 or more gives 100, and below 0 or not a number gives 0. It is the seam the real model will use (Epic 21); the test model never calls it.

### 6.3 Tests

`tests/parts.rs`: `hundredths_of_score` at 0, 0.01, 0.0099, 0.29, 0.5, 0.53 (52, as the 32-bit float computes 52.999996), 0.999, 1, 1.5, 3, infinity, a negative and not a number.

## 7. Properties

`tests/props.rs` checks them with `proptest`, 256 cases each, over entries of up to 64 counts:

- `hundredths(a, b)` equals `hundredths(b, a)`, is at most 100, is 100 for a non-empty entry against itself or a multiple of it, and equals section 2's words taken literally;
- a search's list never depends on the order of the items, and two builds give the same list and the same index file;
- an index file read back is the index written.

## Cases

Every named case, one row each. A vector case covers an id when its name is the id or begins with the id and `-`.

| Case | Input | Expected |
|---|---|---|
| L1 | The test model at its default limit, and at 3 | The version text and its hash |
| L2 | ASCII texts: a sentence, versions and numbers, repeats, joined words, line ends, empty, no words, three cases of one word | Each word with its bucket, and the 64 counts |
| L3 | Katakana, hiragana and kanji; Hangul; an accented word | The hand-written words with their buckets, and the counts |
| L4 | Four words under a limit of 3 | `too-many-words` |
| L5 | Three words under a limit of 3 | The counts |
| L6 | Pairs of counts: identical, scaled, disjoint, empty, exactly one half, the float boundary, just below, unequal lengths, large counts | The hundredths, both ways round |
| L7 | Pairs of texts through the model | The hundredths |
| L8 | Three records, one with no words | The index file |
| L9 | Five records with one text, ids in no order | All at 100, by id as bytes |
| L10 | Six records at five scores, two tied | By hundredths, then id |
| L11 | Floors of 75, 100 and 1 | Entries at the floor kept, below it left out |
| L12 | Limits of 0, 2 and 5 over six entries | None, two, five |
| L13 | A query with no words, at floors 0 and 1; an empty index | All at 0, then none; none with no notice |
| L14 | A query over the limit, and one at it | An empty list and `model-failed`, why `too-many-words`; the list |
| L15 | A query through a model with another limit | An empty list and `model-changed` |
| L16 | An entry over the limit at build | Skipped with `too-many-words`; the others searched |

## Claims

| Claim (foundation 3.3) | Recomputed | Verdict |
|---|---|---|
| Hundredths are exact: the largest h with h²·\|a\|²·\|b\|² ≤ 10,000·(a·b)² | The reference's whole square root of the quotient equals the literal search on every written pair and on all 4,096 pairs of three counts from 0 to 3; L6-float-boundary is 50 where a float form gives 49 | Confirmed |
| Ties break by record id | L9: five records at 100 come in byte order of their ids | Confirmed |
| The floor and the limit of 5 are parameters | L11 and L12 | Confirmed |
| If the model cannot run, the list is empty and a notice says why | L14, L15 and `folders::a_failing_model_gives_an_empty_list_and_a_notice` | Confirmed |
| Python reproduces the test model on any machine | Over ASCII text, where its words agree with all 477 ASCII lines of `WordBreakTest.txt`; text outside ASCII needs its words given (section 1.2) | Confirmed, for ASCII words |

## Conformance

- **Files and envelope.** Each file under `spikes/vectors/similar/` follows the envelope in [README.md](README.md). In `model.json` a case's `input` holds a `text`, a `max_words`, two lists `a_counts` and `b_counts`, two texts `a` and `b`, or `entries`; its `expect` holds `version` and `hash`, `words` (each `text` and `bucket`) and `counts`, `hundredths`, or the index `file`. In `ties.json` `input` holds `entries` (each `id` and `text`), `query`, `floor`, `limit`, and optionally `max_words` and `query_max_words`; `expect` holds `hits` (each `id` and `hundredths`), and optionally `notice`, `why` and `skipped` (each `id` and `error`).
- **Error codes.** `ModelError::ALL`, section 1.6. The generator passes the same list, and no other code may appear in `error`.
- **Decimal members.** `max_words` and `query_max_words` are decimal strings, beside the envelope's counts and ids.
- **Byte for byte.** The version text, its hash and the index file.
- **Carried as hex.** Text outside printable ASCII, and the index file, which holds LF.

## Ablation

None. The model is a formula and the search one order, with no rule-like parts to remove (foundation 5.1: "Removal and shuffle: none"). Shuffling is a property instead: the list never depends on the order of the items (section 7).

## Mutants

### Hand list

None: removal has no part to remove here, and cargo-mutants reaches the formula, the order and the bounds.

### cargo-mutants

`cargo mutants -p pneuma-similar` with `.cargo/mutants.toml`, on 2026-12-13, which excludes nothing of this crate.

| Crate | Mutants | Excluded | Caught | Unviable | Missed | Timed out |
|---|---|---|---|---|---|---|
| `pneuma-similar` | 179 | 0 | 156 | 23 | 0 | 0 |

- **The first run**, on a machine under a load average near 100, gave 150 caught, 23 unviable and 6 timeouts at the automatic 34-second limit. One was a test gap: `is_empty` giving `true` passed every test, since only empty indexes were asked; `parts::an_index_file_round_trips` now asks a full one. The other five each fail a test at once; they ran out of time because a failing property shrank at length under load, so `tests/props.rs` now stops shrinking after 64 steps. Those six rerun with a 300-second limit were all caught.
- **The second run**, on the code above, is the table's.
- The 23 unviable mutants replace a function's result with `Default::default()` for a type that has no default: `Hundredths`, `ModelVersion`, `SimilarIndex`, `Inferred`, `Folder`, `Built` and `SimilarError`.

## How this was checked

- `python3 tools/make_similar_vectors.py --check` asserts the reference against `WordBreakTest.txt` and the literal hundredths, and the order of every search case.
- `python3 tools/check_vectors.py` runs every generator in the manifest.
- `cargo test --locked -p pneuma-similar` runs the vector, property, folder and part tests.
- `cargo run --locked -p pneuma-scan -- deps` finds no path from a crate that decides, counts or places to this one (scan.md, S35), and `purity` reads every file outside the adapter as a pure crate's.
- `cargo mutants -p pneuma-similar` checks for unexplained mutants.

## Readings

1. **The normalised word.** Foundation 3.3 says each "normalised word" goes to a bucket, and that Python reproduces the model on any machine. Term normaliser v1 lowercases with std's tables, which move with the compiler and differ from Python's. Reading: the words of `pneuma-match`'s compare normalisation, with no case folded, so the model needs no Unicode table but the segmenter's pinned 17.0.0 one; the reference splits ASCII text and is given the words of other text (section 1.2).
2. **Modulo 64.** Reading: the digest as a big-endian number, so the low six bits of its last byte.
3. **An entry with no words.** The inequality holds for every h when |a|² or |b|² is 0. Reading: 0 hundredths, so a text with no words is like nothing.
4. **A bound on words.** Exact hundredths need a bound for 128-bit integers. Reading: an entry adds up to at most 2^24; the test model refuses more words with `too-many-words`, its one way to fail; the limit can be set lower, and is part of the version.
5. **A model whose version differs.** Reading: a query through another model version is refused with the notice `model-changed`, since its entries and the index's cannot be compared; the idle pass rebuilds the index under the new model.
6. **A skipped record.** Reading: a build skips a record the model gives no entry and lists it, rather than failing, so one long record never stops a rebuild; recall never lists it in `inferred[]`.
7. **The folders.** Foundation 3.3 names `similarity/<model hash>/` and a `current` pointer, and has the idle pass rebuild under one model. Reading: one folder per generation inside the model's folder, `current` naming `<model hash>/<generation>`; a generation is one past the largest, so a build never writes into the folder that serves.
8. **Old folders.** Reading: they stay. The old index serves until the rename and a reader keeps it whole; no removal is needed, and erasure reaches every folder. Pruning old generations is left to a later step, which takes the delete guard's mark.
9. **What the adapter holds.** Foundation 3.1 lets the adapter read the model's files and use floats; foundation 3.3 gives `build_beside` and `swap` a folder. Reading: the adapter is the crate's one boundary with the outside, so it holds the folder reads and writes and the float score; the names, the file's bytes, the order and the model stay pure, and tested without a disk.
10. **`swap` gives the index.** The sketch's `swap` gives nothing. Reading: it gives the index read back from the folder it switched to, so the caller serves exactly what `current` names.

## Done when

- `python3 tools/make_similar_vectors.py --check` passes, and every case id above has a vector case.
- `cargo test --locked -p pneuma-similar` passes, the properties, folders and parts included.
- `cargo run --locked -p pneuma-scan -- deps` and `purity` find nothing.
- `cargo mutants -p pneuma-similar` finds no unexplained mutants.
- Every reading has a default.
