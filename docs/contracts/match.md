# Match: contract

This contract fixes the byte checks design 9 keeps in plain code that a reply's use of a record and a witness rest on, part 1 of foundation section 3.3's `pneuma-match`: the compare and witness normalisations of design 5, citations by id, Unicode's default word boundaries and the words among them, and the text view of a record's parts that words and quotes read. The crate built on it is `pneuma-match`, step F3.2; quotes, part 2, are F7.1's, and this contract says nothing of them yet (section 7). It changes nothing in the design; where the two disagree, the design wins and this contract is wrong.

**Sources.** Design sections 2 ("Witness", "Record", and the plain aliases), 5 ("Witnesses", and the regrading of grades by use), 6 ("Writing": the witness is compared before redaction), 7 ("The exact half": term ids) and 9 ("What stays plain code"); foundation sections 1.2 (integers), 2.2 (vectors), 2.5 (removal), 3.2 (dependencies), 3.3 (`pneuma-match`, and `pneuma-recall`'s term normaliser), 4.2 (pure crates), 5.6 (the crate's tests), 7.1 (F3.2), 7.3 (risk 6, std's Unicode tables) and 12 (question 8, and question 10, which F4.5 takes); `docs/decisions.md`, "Defaults taken" of 2026-12-06 (question 8); [reason.md](reason.md), reading 65 (the evidence set's `compare_norm` and `witness_norm`); `rules/evidence.toml`. Unicode's `WordBreakTest.txt` for Unicode 17.0.0 (section 1.4) and UAX #29, "Unicode Text Segmentation"; RFC 8259 (JSON) and RFC 3986, section 3.1 (a URI's scheme). `unicode-segmentation` 1.13.3 from crates.io. DSS `apps/backend/backend/search/token_index.py`, `apps/backend/backend/ingestion/chunker.py`, `apps/backend/backend/ingestion/ingestion20.py`, `apps/backend/backend/fieldx_kernel/reasoned_skim.py` and `apps/backend/backend/fieldx_kernel/telemetry_invariants.py` are compared once, by hand (section 8); DSS is a source of test shapes, never of code. CER is not read: a citation's id has CER's form, `sha256:` and 64 lowercase hex digits, and nothing more of CER is used.

**Files.**

| Path | What it holds |
|---|---|
| `tools/make_match_vectors.py` | The generator. Before it writes anything it checks `WordBreakTest.txt`'s SHA-256 and first line, that each of its 1,944 test lines becomes a case and that its boundaries run from 0 to the text's length; asserts the claims of "Claims", among them the golden counts; asserts section 5's properties over every case and over 2,000 seeded random texts, pairs and JSON arrays; and asserts that removing any normalisation step, citation rule or view rule changes some case, and that every error code is some case's. Through `contract_checks`, `--check` also fails when section 2.1's table, the Ablation table or the Code table differs from the reference, or this contract does not name the file's SHA-256, its URL or the view's version. There are no checks against CER (`--cer`). |
| `tools/ref/match.py` | The reference: the normalisations with their `without` seam and the check of an evidence set's lists, citations with theirs, a JSON reader and the text view with theirs, and the reader of `WordBreakTest.txt`. Standard library only. It has no word segmenter: Python's Unicode tables are another version than 17.0.0, so the word vectors come from Unicode's file and from hand (section 1). |
| `tools/ref/tests/test_match.py` | Its unit tests, and the generator's contract checks against planted mistakes. |
| `tools/ref/unicode/WordBreakTest.txt` | Unicode's `WordBreakTest.txt` for 17.0.0, byte for byte, its copyright and licence header included (section 1.4). |
| `spikes/vectors/match/word-break.json` | U1: each test line of the file, its text and its boundaries. |
| `spikes/vectors/match/words.json` | U2-U4: a text; its word count and each word's span and text. |
| `spikes/vectors/match/normalise.json` | U5-U9: a normalisation and a text, to the normalised text and the text without each step that changes it; or a normalisation and a list of step names, to every problem with the list. |
| `spikes/vectors/match/witness.json` | U10-U11: a copy and a reply; whether they are equal, and the same without each step that changes it. |
| `spikes/vectors/match/citations.json` | U12-U14: a reply; the ids it cites, and the same without each citation rule that changes them. |
| `spikes/vectors/match/text-view.json` | U15-U23: a record's parts; the text view, its word count where the case counts words, and the view without each view rule that changes it. |
| `crates/pneuma-match/` | The crate (F3.2): section 9's shape, with `serde_json`, `thiserror` and `unicode-segmentation` as its only normal dependencies. |
| `crates/pneuma-match/tests/vectors.rs` | Every case of the six files through the crate, each `without` outcome included; every word on two neighbouring boundaries; the golden counts; the evidence set's two lists accepted. |
| `crates/pneuma-match/tests/contract.rs` | Section 2.1's table, the Ablation and Code tables against the crate's `ALL` lists, removal of every part, the view's version and the Unicode version. |
| `crates/pneuma-match/tests/props.rs` | Section 5's properties with `proptest`. |
| `crates/pneuma-match/tests/lint.rs` | Section 6's guard: clippy refuses each of std's Unicode predicates under the crate's own settings, and passes them without its `clippy.toml`. |

Every count and offset in these files is a JSON string.

## 1. Words

### 1.1 The Unicode version

Words are counted by Unicode's default word rules, UAX #29 with no dictionary (design 5), at Unicode 17.0.0: `unicode-segmentation` pinned at `=1.13.3`, whose tables are 17.0.0's (foundation 3.3). `UNICODE_VERSION` is `(17, 0, 0)`, and the crate does not build if the segmenter's own `UNICODE_VERSION` differs (section 6). std's tables play no part: the pinned toolchain's are 18.0.0's and the oldest supported compiler's 16.0.0's (foundation 7.3, risk 6), and the segmenter reads its own 17.0.0 tables whenever std's version is not 17.0.0 (foundation 3.3).

### 1.2 Boundaries

`word_breaks(text)` gives every word boundary of the text as a byte offset, in increasing order: 0, each place UAX #29's default rules break, and the text's length. An empty text has the one boundary 0. They are the ends of the segments `unicode-segmentation` gives.

### 1.3 Words

`words(text)` gives the words in order, each as the byte offsets of its first byte and of the byte after its last: the segments between two neighbouring boundaries that hold a letter (the Alphabetic property) or a digit (general category N), at Unicode 17.0.0. So each Han character, kanji or hiragana is a word, a run of katakana is one, `3.14` is one, and emoji and punctuation are none (design 5; foundation 3.3). A word's offsets are into the text passed in: the caller passes the normalised text where it compares (section 2.2).

### 1.4 Unicode's test file

`tools/ref/unicode/WordBreakTest.txt` is Unicode's own test of the default word boundaries, `WordBreakTest-17.0.0.txt`, kept byte for byte with its header:

- URL: `https://www.unicode.org/Public/17.0.0/ucd/auxiliary/WordBreakTest.txt`, its published place. That host could not be reached where this step was built, so the copy was taken from the Unicode Consortium's own repository of its data files, `https://raw.githubusercontent.com/unicode-org/unicodetools/main/unicodetools/data/ucd/17.0.0/auxiliary/WordBreakTest.txt`.
- SHA-256: `1de23a75f37904abc7d206239ee8d34f8fdf0fb4ab32a7174dfbabbde25419b2`, 1,944 test lines, first line `# WordBreakTest-17.0.0.txt`, dated 2025-03-24 in its header.
- Licence: the Unicode License v3 (SPDX `Unicode-3.0`), under the terms of use its header names (`https://www.unicode.org/terms_of_use.html`). The header's copyright and terms-of-use lines stay with every copy: the text file keeps them as they are, and `word-break.json` carries them in its `about`, with `(C)` and `(R)` for the two signs, since vector text is printable ASCII. The repository's own licence is Apache-2.0, the owner's choice of 2026-12-07 (`docs/decisions.md`); this file keeps its own licence in its header (reading 11).
- `.gitattributes` marks `tools/ref/unicode/**` `-text`, so Git never changes its bytes and the SHA-256 holds on every checkout.

The generator reads each test line, hex code points with `÷` where a boundary is and `×` where none is, and writes the text and each boundary as a byte offset into its UTF-8. It refuses the file when its SHA-256 or first line differs, or when its count of test lines is not its footer's, 1,944.

### 1.5 The golden counts

Foundation 5.6's seven phrases, checked on 1.13.3: "The quick brown fox can't jump 32.3 feet, right?" is 9 words; "well-known e-mail" 4; "v1.2.3 and 3,000.50 and 1e9" 5; eight Han characters 8; "カタカナとひらがなと漢字" 9; "コーヒー" 1; "안녕하세요 세계" 2 (U2). The words of each, and of U3's and U4's texts, are written by hand from UAX #29's rules; the generator finds each word's span in order and asserts the seven counts, and the crate must give the same words.

### 1.6 Tests

- **Every test line.** `vectors::every_word_break_case`: each U1 case's boundaries are `word_breaks`'s, and every word `words` gives lies between two neighbouring boundaries.
- **The golden counts.** `vectors::the_golden_counts` and `vectors::every_words_case`: U2-U4 through `words`, spans and texts.
- **The version.** `contract::the_unicode_version_is_the_segmenters`, beside the compile-time assert.

## 2. Normalisation

### 2.1 The steps

Design 5: "Line endings are unified and runs of spaces become one before comparing", and a witness is "equal in bytes after the rule version's stated normalisation". Question 8's default (foundation 12; taken at F1.5, `docs/decisions.md`, 2026-12-06) gives the steps, and the evidence set names them in its enum `norm` ([reason.md](reason.md), reading 65). They run in this order:

| Step | What it does | Compare | Witness |
|---|---|---|---|
| `crlf-and-cr-to-lf` | each CR followed by LF is dropped, and each other CR becomes LF | yes | yes |
| `collapse-u0020` | each run of U+0020 becomes one U+0020 | yes | yes |
| `trim-u0020-lf` | U+0020 and LF are dropped at both ends, in any mix | no | yes |

Nothing else: no case folding, no NFC or NFD, so NFC and NFD forms do not match; tabs, no-break spaces and every other space stay as they are. Each step names only CR, LF and U+0020, single bytes in UTF-8 that are never part of another character's bytes, so a normalised text is the captured text with some of those bytes changed or dropped, and is never longer.

### 2.2 The compare normalisation

`normalise(text)`: the first two steps. A quote is found in the compare normalisation of the reply and of the record (F7.1), and offsets are byte offsets into the normalised UTF-8 (foundation 3.3). The two steps touch different characters, so either order gives the same text.

### 2.3 The witness normalisation

`witness_normalise(text)`: all three, the trim last, so a CR or CRLF at either end becomes LF first and is trimmed. `witness_equal(a, b)` is whether the two witness forms are equal in bytes. The caller compares before redaction (design 6) and keeps only the result.

### 2.4 The evidence set's lists

The evidence set states the two normalisations as its parameters `compare_norm` and `witness_norm`, enum lists over `norm` ([reason.md](reason.md), reading 65), so a change to either is a new rule version. `Norm::check(names)` refuses a list that is not exactly the crate's steps for that normalisation, with every problem: each name once, in list order, an unknown step (`unknown-step`) or a step the normalisation does not apply (`step-not-applied`); then each step the normalisation applies that the list leaves out (`step-not-named`), in run order. A repeated name is read once and the order of the list carries no meaning, as the set keeps an enum list's values as a set. The shipped set's two lists are accepted (`U9-evidence-set-compare`, `U9-evidence-set-witness`), and `tests/vectors.rs` reads them from `rules/evidence.toml` through the rule engine's loader, so a change to the set that the crate does not follow fails.

### 2.5 Tests

- **Every case.** `vectors::every_normalise_case` and `vectors::every_witness_case`: U5-U11 through `Norm::apply`, `Norm::without`, `Norm::check` and `witness_equal`.
- **NFC and NFD.** `vectors::nfc_and_nfd_forms_do_not_match`: U7-nfc and U7-nfd are unchanged and U11-nfc-nfd is unequal.
- **The shipped set.** `vectors::the_evidence_sets_lists_are_accepted`.

## 3. Citations

### 3.1 The form and its rules

A reply cites a record by `record://<id>` (design 5), and a record's id is `sha256:` and 64 lowercase hex digits, so a citation is `record://sha256:<64 lowercase hex>`, matched exactly (foundation 3.3). `citations(reply)` gives the ids cited, each `sha256:<hex>`, once each, in the order of its first citation, under four rules:

- **`lowercase-hex`.** The 64 digits are `0`-`9` and `a`-`f`: an id is written in lowercase, so one upper-case digit makes no citation.
- **`ends-after-the-id`.** An ASCII letter or digit straight after the 64th digit makes no citation: a longer run of hex is no id, and the id does not end there.
- **`scheme-starts-here`.** An ASCII letter, digit, `+`, `-` or `.` straight before `record` makes another scheme's name (RFC 3986, section 3.1), so no citation.
- **`once-each`.** Each id once, at its first citation.

The scheme and `sha256:` are matched as written, in lowercase. Anything else may stand around a citation: punctuation, other scripts, a path after it. Whether a cited record verifies is a fact the caller supplies (foundation 3.3); a citation by id alone gives a link only, and the evidence set decides what counts (design 9).

A reply is input and may hold many citations, so `citations` checks a repeat against an ordered set of the ids it has found, beside the list that keeps their order: its work grows as n log n in the number of distinct ids, not as their square.

### 3.2 Tests

- **Every case.** `vectors::every_citation_case`: U12-U14 through `citations` and `citations_without`.
- **Many ids.** `props::many_distinct_citations_each_once`: 100,000 distinct citations, each written twice, are each cited once, in order, and `citations` reads the reply in under 10 seconds by the wall clock, which the test reads and the crate never does. With the ordered set it took about 0.3 seconds in a test build and 0.1 in a release build where it was written; with a search of the list found so far, about 76 and 42. So the bound fails that search in either build, and leaves a slow or busy machine room. `tools/ref/tests/test_match.py`'s `test_many_distinct_ids_each_once` checks the same of the reference, with the same ids and bound: about 0.4 seconds with its set, and 78 with a search of its list.

## 4. The text view

### 4.1 Forms

The text view is what term ids and quote spans both read (foundation 3.3). `text_view(parts)` takes a record's parts in order, each declared at capture as `Form::Text`, words written by the person or the model, or `Form::Json`, a tool's input or output declared JSON. The form is the caller's, never guessed from the text: a text part that looks like JSON stays text (`U15-json-shaped-text`).

### 4.2 The JSON a part is read as

A JSON part is read as RFC 8259 says, and nothing looser: one value, with only RFC 8259's whitespace (space, tab, LF, CR) around it and between its tokens; strings with RFC 8259's escapes only, and a surrogate escape only as half of a pair; numbers by RFC 8259's grammar; `true`, `false` and `null` in lowercase. So a byte order mark, a comment, a trailing comma in an object or an array, single quotes, `NaN`, a leading zero, a raw control character in a string, a lone surrogate escape in a value or a key, a container closed by the other kind's bracket and text after the value each make a part that does not parse (U20). There is no limit on size or nesting beyond the input's (U21, `U22-deep-nesting`), numbers are read by their grammar and never as values, so any length or exponent parses (`U22-huge-numbers`), and a key repeated in one object is read each time, in document order (`U22-repeated-key`).

### 4.3 Pieces and the join

Each text part, each string value of a JSON part and each JSON part that does not parse is one piece. A text part is its piece as captured, not normalised; a string value is decoded, its escapes unescaped; a part that does not parse is its bytes. Pieces come in part order, and within a JSON part in document order; empty pieces count too. The pieces are joined by LF, with none at either end, so no word runs across two pieces. A JSON part with no string value gives no piece (U19).

### 4.4 The view's rules

Each is a removal seam (foundation 2.5):

- **`keys-left-out`.** Object keys are structure, not pieces, as DSS found after its keys swamped its results (section 8).
- **`numbers-left-out`.** Numbers are structure, not pieces.
- **`literals-left-out`.** `true`, `false` and `null` are structure, not pieces.
- **`unescaped`.** Strings are decoded: `\n` is a line feed and `\u00e9` is U+00E9, so words are counted in what the escapes stand for.
- **`line-between-pieces`.** Pieces are joined by LF.
- **`bytes-if-unparsed`.** A part declared JSON that does not parse is one piece of its bytes; nothing is dropped without a stated rule.

### 4.5 Its version

`TEXT_VIEW_VERSION` is `pneuma-text-view/0`, part of the term index's identity (foundation 3.3): a change to anything this section says is a new version.

### 4.6 Tests

- **Every case.** `vectors::every_text_view_case`: U15-U23 through `text_view` and `text_view_without`, with the word count of the view where a case gives one, and the long and deep cases built from their repeats.

## 5. Properties

`tests/props.rs` checks them with `proptest`, 512 cases each. The generator asserts those that need no word segmenter over every case and over 2,000 seeded random texts, pairs and JSON arrays, and that U1's boundaries increase from 0 to the text's length; the word properties are the crate's alone, since the reference has no segmenter (section 1):

- Both normalisations are idempotent: normalising a normalised text changes nothing (foundation 5.6).
- The compare form holds no CR and no two U+0020 together; the witness form starts and ends with neither U+0020 nor LF; the witness form is the compare form trimmed of U+0020 and LF; neither is longer than the text.
- Witness equality is symmetric, and is equality of the witness forms.
- Word counts add across a boundary split: for any boundary b of a text, the words of the text are the words of its first b bytes, then the words of the rest, each moved by b (foundation 5.6).
- The boundaries increase from 0 to the text's length, and every word lies between two neighbouring ones.
- The text view of text parts alone is their join by LF, and of a JSON array of strings, however written, its strings joined by LF.
- Citations are lowercase ids of 64 digits, each once, in the order of its first citation.

## 6. std's Unicode predicates and the version

std's tables follow the compiler's Unicode version, so a trim, a case fold or a word test through them could change with a new release (foundation 7.3, risk 6). The crate's `clippy.toml` adds to the pure crates' lists std's Unicode predicates and case maps (foundation 3.3 and 4.2): `char::is_alphabetic`, `is_alphanumeric`, `is_control`, `is_lowercase`, `is_numeric`, `is_uppercase`, `is_whitespace`, `to_lowercase`, `to_uppercase` and `escape_debug`, and `str::to_lowercase`, `to_uppercase`, `split_whitespace`, `trim`, `trim_start`, `trim_end`, `trim_left`, `trim_right` and `escape_debug`. Its root denies `clippy::disallowed_methods`, so clippy refuses any use, and CI runs clippy with warnings denied. The crate compares only the ASCII characters it names; ASCII predicates and `trim_matches` over named characters stay allowed. `tests/lint.rs` plants each refused call in a fixture crate with the crate's root attributes and `clippy.toml` and checks that clippy refuses every one, and that without the `clippy.toml` clippy passes them.

`UNICODE_VERSION` is asserted at compile time against `unicode_segmentation::UNICODE_VERSION`, and `tests/contract.rs` checks the same; the generator's file is the 17.0.0 file. `char::UNICODE_VERSION`, std's, is not this crate's: the term index records it beside the pinned toolchain (foundation 3.3, `pneuma-recall`).

## 7. What `pneuma-match` part 1 does not decide

- **Quotes** (F7.1): spans of at least `min_words` words found on word boundaries, `max_other`, the mirror rule, `ScopeCounter`, and one use per (reply, record). They read this part's normalisation, words and text view.
- **Whether a cited record verifies**: the caller's fact (foundation 3.3).
- **Whether a use or a witness counts**: the evidence set, from the matches plain code writes (design 9).
- **Term ids**: `pneuma-recall` (F4.5) lowercases the view's words and keys them; its normaliser is question 10's.
- **Which parts are JSON**: the capture declares each part's form; the crate takes it.
- **Refusing a set in force**: `Norm::check` names every problem with a list; whoever loads the evidence set refuses it.

## 8. The comparison with DSS

Done once, by hand, on 2026-12-07, at DSS commit `8025209cf3687068564de5b7e7c9351167d1b480`. DSS is not in this repository or its CI, so no committed test reads it.

- **`indexable_text`** (`apps/backend/backend/search/token_index.py:111-149`) takes a stored text's string values when the text, after leading whitespace, starts with `{` or `[` and parses, since keys and verse ordinals had swamped its results; foundation 3.3 borrows that finding. It differs from section 4 in five ways. It guesses the form from the text, where a part's form is declared (`U15-json-shaped-text`). It joins the values with a space, where the view joins pieces with LF. A document with no string value gives the whole text back, digits included, where the view gives no piece (`U17-array-of-numbers`). Python's `json.loads` accepts `NaN` and `Infinity` and lone surrogate escapes, and its dictionaries keep the last of a repeated key, where the view reads RFC 8259 strictly and keeps every key's value (U20, `U22-repeated-key`). Deep nesting raises `RecursionError` and falls back to the text, where the view has no depth limit (`U22-deep-nesting`).
- **A chunk's hash** (`apps/backend/backend/ingestion/ingestion20.py:434`) is taken of its text after `chunker.py:56` joined every run of Python's whitespace into one space, so tabs, line ends and no-break spaces are lost before hashing. Here the normalisations are for comparing only, name only CR, LF and U+0020 (U6), and the captured bytes are what a record keeps.
- **A grounded label** (`apps/backend/backend/fieldx_kernel/telemetry_invariants.py:617`) is stripped of all leading and trailing Python whitespace before its span is compared. The witness trims only U+0020 and LF (`U8-tabs-not-trimmed`, `U8-no-break-space-not-trimmed`).
- **`_locate_span`** (`apps/backend/backend/fieldx_kernel/reasoned_skim.py:90-101`) takes the first occurrence and gives code-point offsets. This part gives byte offsets throughout (sections 1.2 and 2.2); spans themselves are F7.1's.

## 9. The crate's shape

The crate as F3.2 builds it (foundation 3.3, with readings 3, 13, 18 and 22). Every enum has `ALL` in the order above and a `name` as the vectors and tables write it, but `MatchError`, which has `code`, its conformance code. The crate denies floats, the disallowed methods and types of its `clippy.toml` and writing to standard error at its root, as the other pure crates do.

```rust
pub const UNICODE_VERSION: (u8, u8, u8) = (17, 0, 0);
pub struct Word { pub start: usize, pub end: usize }
pub fn word_breaks(text: &str) -> impl Iterator<Item = usize> + '_;
pub fn words(text: &str) -> impl Iterator<Item = Word> + '_;
pub enum NormStep { LineEnds, Spaces, Trim }              // crlf-and-cr-to-lf, collapse-u0020, trim-u0020-lf
impl NormStep { pub fn from_name(name: &str) -> Option<NormStep>; }
pub enum Norm { Compare, Witness }
impl Norm { pub fn param(self) -> &'static str;           // "compare_norm", "witness_norm"
            pub fn steps(self) -> &'static [NormStep];
            pub fn apply(self, text: &str) -> String;
            pub fn without(self, text: &str, step: NormStep) -> String;
            pub fn check<S: AsRef<str>>(self, names: &[S]) -> Result<(), Vec<StepProblem>>; }
pub enum MatchError { UnknownStep, StepNotApplied, StepNotNamed }
pub struct StepProblem { pub error: MatchError, pub step: String }
pub fn normalise(text: &str) -> String;                    // compare normalisation
pub fn witness_normalise(text: &str) -> String;
pub fn witness_equal(a: &str, b: &str) -> bool;
pub const CITATION_PREFIX: &str = "record://sha256:";
pub enum CitationRule { LowercaseHex, EndsAfterTheId, SchemeStartsHere, OnceEach }
pub fn citations(reply: &str) -> Vec<String>;              // each id once, in order
pub fn citations_without(reply: &str, rule: CitationRule) -> Vec<String>;
pub const TEXT_VIEW_VERSION: &str = "pneuma-text-view/0";
pub enum Form { Text, Json }
impl Form { pub fn from_name(name: &str) -> Option<Form>; }
pub enum ViewRule { KeysLeftOut, NumbersLeftOut, LiteralsLeftOut, Unescaped, LineBetweenPieces,
                    BytesIfUnparsed }
pub fn text_view(parts: &[(Form, &str)]) -> String;
pub fn text_view_without(parts: &[(Form, &str)], rule: ViewRule) -> String;
```

## Cases

Every named case, one row each. A vector case covers an id when its name is the id or begins with the id and `-`.

### Words

| Case | Input | Expected |
|---|---|---|
| U1 | Each of the 1,944 test lines of `WordBreakTest-17.0.0.txt` | Its boundaries, as byte offsets |
| U2 | Foundation 5.6's seven phrases | 9, 4, 5, 8, 9, 1 and 2 words, each with its span |
| U3 | A decimal; emoji; punctuation; a no-break space and an em space between letters; a tab and LF; a combining mark and its precomposed form; Thai; an abbreviation; underscores; an apostrophe; an address; halfwidth katakana; kanji, hiragana and katakana together | The words UAX #29 gives: `3.14` one, emoji and punctuation none, each Thai cluster one with no dictionary, `U.S.A` one, `snake_case_name` one, `don't` one |
| U4 | Empty; spaces and line ends only; one letter; one digit | 0, 0, 1 and 1 words |

### Normalisation

| Case | Input | Expected |
|---|---|---|
| U5 | Compare: CRLF, a lone CR, CR CR LF, LF CR, CRLF alone, two CRLF, a run of LF, spaces around CRLF, CR at both ends | Each CRLF and each lone CR one LF; a run of LF kept |
| U6 | Compare: runs of U+0020 inside, at both ends and beside LF; tabs, no-break and ideographic spaces; a space beside a tab or a no-break space; CRLF between spaces | Each run of U+0020 one; nothing else changed |
| U7 | Compare: NFC and NFD forms, mixed case, a ligature and fullwidth letters, an emoji sequence, a text already normal, empty | Unchanged, so NFC and NFD forms do not match |
| U8 | Witness: U+0020 and LF at both ends, CRLF and CR at the ends, tabs and no-break spaces at the ends, a blank text, empty, inner blank lines, inner runs of spaces | The compare form trimmed of U+0020 and LF at both ends |
| U9 | Lists of steps: the evidence set's two, read from `rules/evidence.toml`; the witness steps in run order; the trim in compare; compare without the collapse; witness without the trim; an unknown name; a name in capitals; a repeat of an accepted name, and repeats of an unknown name and of a step not applied; an empty list; every problem at once | Accepted, or every problem in order, each name once |

### Witness

| Case | Input | Expected |
|---|---|---|
| U10 | A copy and a reply equal after the witness normalisation: trimmed ends, CRLF against LF, a lone CR, a run of spaces, blank against empty, the same text, mixed ends, CRLF with trimming | Equal |
| U11 | A copy and a reply that differ inside: a letter, case, a tab for a space, a no-break space for a space, NFC against NFD, a trailing tab, LF for a space, a blank line, a leading no-break space | Not equal |

### Citations

| Case | Input | Expected |
|---|---|---|
| U12 | One citation: in a sentence, alone, in parentheses, in a link, in angle brackets, between underscores, before a path, beside other scripts, on its own line with CRLF | The id |
| U13 | Upper-case hex; one upper-case digit; 63 and 65 digits; a letter outside hex as the 64th digit; an id cut short by the end of the reply; a letter, in either case, or a digit after; a letter in either case, `-`, `+` or `.` before; the scheme or `sha256` in capitals; one slash; another algorithm; no algorithm; a bare id; a space inside; two citations run together | No citation |
| U14 | One id twice; two ids in the order 2, 1, 2; two ids with a comma between; no citation | Each id once, in the order of its first citation |

### Text view

| Case | Input | Expected |
|---|---|---|
| U15 | Text parts: one, one as captured with CRLF and spaces, two, an empty one, none, one that looks like JSON | The parts as captured, joined by LF |
| U16 | Nested objects; keys out of order; an array of objects | Their string values in document order; no key |
| U17 | An array of numbers; nested arrays; `true`, `false` and `null`; numbers beside strings | String values only |
| U18 | Escapes: `\n`, `\u00e9`, hex in capitals, a surrogate pair, the short escapes, `\r\n`, an escaped key | Decoded |
| U19 | No string value: a number, `true`, `null`, an empty object, an empty array, nested empty containers, a JSON part between two texts | No piece |
| U20 | A part declared JSON that does not parse: 39 ways, among them a trailing comma in an object and in an array, a byte order mark, lone surrogates in a value and in a key, `NaN`, a comment, a leading zero, raw control characters, a form feed or no-break space as whitespace, a missing colon or comma, an object closed by `]` and an array, empty or not, by `}`, an empty object closed by `]`, text after the value, empty | Its bytes as one piece |
| U21 | A string of 150,000 characters | Every word: 30,000 |
| U22 | A repeated key, 10,000 levels of nesting, numbers beyond any float, every whitespace, a top-level string, empty strings, an empty key and value, raw non-ASCII, a raw U+007F | Each string value and nothing more |
| U23 | A turn's parts: a text, a tool call and its result; a part that does not parse between two that do | The pieces in part order |

## Claims

Every number the design and the plan quote for this part, recomputed.

| Claim | Recomputed | Verdict |
|---|---|---|
| The golden counts, checked on 1.13.3: 9, 4, 5, 8, 9, 1 and 2 words (foundation 5.6) | the hand-written words give those counts, which the generator asserts, and `unicode-segmentation` 1.13.3 gives the same words in `tests/vectors.rs` | Confirmed |
| "Each Chinese character, kanji or hiragana counts as a word, and a run of katakana as one" (design 5) | `U2-eight-han` 8; `U2-katakana-hiragana-kanji` 9, the hiragana four words; `U2-long-vowel-mark` 1; `U3-halfwidth-katakana` 1 | Confirmed |
| "`3.14` is one word; emoji and punctuation are not words" (foundation 3.3) | `U3-decimal` 1; `U3-emoji` and `U3-punctuation` 0 | Confirmed |
| `unicode-segmentation` 1.13.3 carries Unicode 17.0.0 (foundation 3.3) | its `UNICODE_VERSION` is `(17, 0, 0)`, asserted at compile time | Confirmed |
| Word counts do not depend on the compiler (foundation 3.3) | every case and property passes under the pinned toolchain, 1.100.1, whose std tables are 18.0.0's, and under the oldest supported compiler, 1.89.0, whose are 16.0.0's | Confirmed |
| `WordBreakTest-17.0.0.txt` has 1,944 test lines (its footer) | 1,944 read, each a case, each passing | Confirmed |
| "NFC and NFD forms do not match" (foundation 12, question 8) | `U7-nfc` and `U7-nfd` unchanged; `U11-nfc-nfd` unequal | Confirmed |
| A 150,000-character string gives every word (foundation 5.6) | `U21-long-string`: 30,000 words | Confirmed |

## Conformance

- **Files and envelope.** Each file under `spikes/vectors/match/` follows the envelope in [README.md](README.md). A text is a string, a `utf8_hex` carrier, or, for the two longest inputs, a built text `{"repeat": [[unit, times], ...]}`, each unit a text repeated `times` times, in order.
  - `word-break.json`: `{text}` to `{breaks}`, every boundary from 0 to the text's length.
  - `words.json`: `{text}` to `{word_count, words}`, each word `{start, end, text}`.
  - `normalise.json`: `{norm, text}` to `{normalised}`, with `without` naming each step whose removal changes the result and the result then; or `{norm, steps}` to `{problems: [{problem, step}]}`, every problem in section 2.4's order, `[]` when the list is accepted.
  - `witness.json`: `{a, b}` to `{equal}`, with `without` as above.
  - `citations.json`: `{reply}` to `{cited}`, with `without` as above.
  - `text-view.json`: `{parts: [{form, text}]}` to `{view}`, with `word_count` where the case counts the view's words and `without` as above.
- **Error codes.** `MatchError::ALL`, in this order. A refusal lists every problem, so the cases carry it under `expect`, never `error`.

| Code | Meaning | A case that gives it |
|---|---|---|
| `unknown-step` | the list names a step the crate does not have | `U9-unknown` |
| `step-not-applied` | the list names a step the normalisation does not apply | `U9-trim-in-compare` |
| `step-not-named` | the normalisation applies a step the list leaves out | `U9-no-collapse` |

- **Decimal members.** `start`, `end` and `breaks`, besides the envelope's: `word_count` ends in `_count`. A built text's repeat counts are decimal strings too.
- **Byte for byte.** Every text, normalised text, id and view is compared as bytes; offsets as numbers.
- **Carried as text or hex.** Any text that is not printable ASCII, so every word-break text and every text with CR, LF, a tab or a character beyond ASCII, is a `utf8_hex` carrier, since vector text is printable ASCII; a word-break carrier's note names its line.

## Ablation

Every rule-like part: an enum with `ALL`, a `*_without(part)` seam, and a case that changes when the part is removed (foundation 2.5). The generator checks each row.

| Part | `ALL` list | Seam | A case that fails without it |
|---|---|---|---|
| `crlf-and-cr-to-lf` | `NormStep::ALL` | `Norm::without` | `U5-crlf` |
| `collapse-u0020` | `NormStep::ALL` | `Norm::without` | `U6-two-spaces` |
| `trim-u0020-lf` | `NormStep::ALL` | `Norm::without` | `U8-both-ends` |
| `lowercase-hex` | `CitationRule::ALL` | `citations_without` | `U13-upper-case-hex` |
| `ends-after-the-id` | `CitationRule::ALL` | `citations_without` | `U13-65-digits` |
| `scheme-starts-here` | `CitationRule::ALL` | `citations_without` | `U13-letter-before` |
| `once-each` | `CitationRule::ALL` | `citations_without` | `U14-repeated` |
| `keys-left-out` | `ViewRule::ALL` | `text_view_without` | `U16-nested-object` |
| `numbers-left-out` | `ViewRule::ALL` | `text_view_without` | `U17-array-of-numbers` |
| `literals-left-out` | `ViewRule::ALL` | `text_view_without` | `U17-literals` |
| `unescaped` | `ViewRule::ALL` | `text_view_without` | `U18-latin-escape` |
| `line-between-pieces` | `ViewRule::ALL` | `text_view_without` | `U15-two-texts` |
| `bytes-if-unparsed` | `ViewRule::ALL` | `text_view_without` | `U20-trailing-comma` |

Word boundaries and words have no rule of this crate's to remove: they are Unicode's, checked against Unicode's file (U1), the hand-written words (U2-U4) and the hand list.

## Mutants

### Hand list

Changes that removal cannot make, each with the test that must fail (foundation 2.5). F3.2 adds the first seven to `tools/hand_mutants.toml`, the review of F3.2 the eighth, and the milestone review of F3 the three on the letters beside a citation and the digits without `lowercase-hex`, each named `matching: ...`:

| File | Text | Replacement | Test that must fail |
|---|---|---|---|
| `crates/pneuma-match/src/word.rs` | the words, `unicode_word_indices` | every segment, `split_word_bound_indices` | `vectors::the_golden_counts` |
| `crates/pneuma-match/src/norm.rs` | the trim, `[' ', '\n']` | with tab, `[' ', '\n', '\t']` | `vectors::every_normalise_case` (`U8-tabs-not-trimmed`) |
| `crates/pneuma-match/src/cite.rs` | an id's digits, `b'a'..=b'f'` | `b'a'..=b'e'` | `vectors::every_citation_case` (`U12-alone`) |
| `crates/pneuma-match/src/cite.rs` | a scheme byte, `is_ascii_alphanumeric` | a lower-case letter or a digit | `vectors::every_citation_case` (`U13-upper-case-letter-before`) |
| `crates/pneuma-match/src/cite.rs` | the byte after the id, `is_ascii_alphanumeric` | a lower-case letter or a digit | `vectors::every_citation_case` (`U13-upper-case-letter-after`) |
| `crates/pneuma-match/src/cite.rs` | an id's digits without `lowercase-hex`, `is_ascii_hexdigit` | any ASCII letter or digit | `vectors::every_citation_case` (`U13-non-hex-letter`, without `lowercase-hex`) |
| `crates/pneuma-match/src/json.rs` | RFC 8259's whitespace | with form feed | `vectors::every_text_view_case` (`U20-form-feed`) |
| `crates/pneuma-match/src/json.rs` | a number's `0`, alone | followed by digits | `vectors::every_text_view_case` (`U20-leading-zero`) |
| `crates/pneuma-match/src/json.rs` | an array closed by `]` | by `]` or `}` | `vectors::every_text_view_case` (`U20-array-closed-by-brace`) |
| `crates/pneuma-match/src/view.rs` | the join, LF | a space | `vectors::every_text_view_case` (`U15-two-texts`) |
| `rules/evidence.toml` | `compare_norm` with `collapse-u0020` | without it | `vectors::the_evidence_sets_lists_are_accepted` |

`tools/hand_mutants.py matching` killed all seven on 2026-12-07 at F3.2, before and after the JSON walk's loops became counts (below), the eighth on 2026-12-07 in the review's fixes, and the last three on 2026-12-08 in the milestone review's fixes.

### cargo-mutants

`cargo mutants -p pneuma-match` with `.cargo/mutants.toml`, before the crate lands.

| Crate | Mutants | Excluded | Caught | Unviable | Missed | Timed out |
|---|---|---|---|---|---|---|
| `pneuma-match` | 180 | 0 | 176 | 4 | 0 | 0 |

The first run, on 2026-12-07 with cargo-mutants 27.1.0, missed one mutant and timed out on five. The missed one dropped the string scan's own refusal of a raw control character, which `serde_json` refuses again when it decodes the token, so the scan now leaves that to the decoder (reading 21). Four of the timeouts turned `at += 1` or `i += 1` into `*=` in the loops that skip whitespace, digits and a string's bytes, which never moved again; those loops are now counts of a run of bytes, whose mutants the vectors catch. The fifth, `at *= 1` where the walk opens an array, opened a new array at the same byte for ever, and `.cargo/mutants.toml` excluded `replace += with *= in pieces`, and with it five mutants like it that the tests catch: at a `{`, at the `}` or `]` of an empty container, at a `:`, and at a comma or closing bracket. The second run, with 179 mutants, 6 of them excluded, missed none. The review of F3.2 bounded the walk instead: every pass but the last moves past at least one byte, so `pieces` stops after the text's length and one pass more, and reads a walk that has not ended by then as a part that does not parse. The exclusion is gone. The third run, the table's row, on 2026-12-07 with cargo-mutants 27.1.0, in about three minutes, tested 180 mutants, the review's ordered set of cited ids adding one, and caught all six `*=` mutants in `pieces`; it missed none and timed out on none. The 4 unviable mutants return a default of a type with none (`NormStep`, `Form`, `Word`).

## How this was checked

- `python3 tools/make_match_vectors.py` checks Unicode's file, asserts everything the Files table lists and writes 2,147 cases in six files, in under a second.
- `tools/ref/tests/test_match.py` checks the reference's pieces at their edges, the generator's build, and that each contract check fails on a planted mistake.
- DSS was compared once, by hand, as section 8 records.
- The crate's tests read every case of the six files and check every `without` outcome; `tests/contract.rs` checks section 2.1's table and the Ablation and Code tables against the crate's `ALL` lists; `tests/props.rs` runs section 5's properties; `tests/lint.rs` runs section 6's guard. `tools/hand_mutants.py matching` and `cargo mutants -p pneuma-match` ran as "Mutants" records.
- The review's fixes, on 2026-12-07: each of the five new U20 cases, `U9-repeated-problems` and `U13-cut-short-at-end` fails a change the review planted in the crate, and passes without it; `props::many_distinct_citations_each_once` ran for more than 45 seconds before `citations` kept an ordered set, and takes under a second after; `tools/hand_mutants.py matching` killed the new hand mutant, and cargo-mutants ran again ("Mutants").
- The recheck of those fixes, on 2026-12-07: `props::many_distinct_citations_each_once` checked no time, so with `cite.rs` put back as it was before the ordered set it still passed, after 85 seconds. It now bounds the call by the wall clock (section 3.2), and with that `cite.rs` put back it failed in a test build, at 76 seconds, and in a release build, at 43; with the ordered set it passes in both. The reference's new test failed at 78 seconds with `tools/ref/match.py` put back the same way, and passes without it.
- The milestone review of F3, on 2026-12-08: section 1.4 still said the repository had no licence of its own, and now says what reading 11 says (`6975414`). No case put an upper-case letter beside a citation, or a letter outside hex among an id's 64 digits, so a crate that read a scheme byte or the byte after the id as a lower-case letter or a digit, or that took any ASCII letter or digit as an id's digit without `lowercase-hex`, passed every test. `U13-upper-case-letter-before`, `U13-upper-case-letter-after` and `U13-non-hex-letter`, with the reference's tests of the same replies, close the gap (`b7570b6`), and three hand mutants hold it (`5399a6c`). With the earlier `citations.json` put back, each of the three changes passed every test of `pneuma-match`; with the new cases each fails `vectors::every_citation_case` at its case, and `tools/hand_mutants.py` killed all three. The reference narrowed or loosened the same ways fails `--check` and `tools/ref/tests/test_match.py`. The crate's source did not change, so `cargo mutants --in-diff` over the fixes found no mutant to test.
- The vector, contract and property tests also passed under Rust 1.89.0, whose std Unicode tables are 16.0.0's, with `cargo +1.89.0 test -p pneuma-match --test vectors --test props --test contract`; CI runs them under the pinned toolchain only.

## Readings

Reading 1 is question 8's of foundation section 12, taken as a default at F1.5 and recorded in `docs/decisions.md` under 2026-12-06; this contract applies it and takes no other default of section 12. The others are this contract's own, and none is a question of section 12.

1. **The normalisations** (question 8). Design 5 unifies line endings and collapses runs of spaces, and leaves the witness's "stated normalisation" to the rule version. Reading: section 2.1's three steps, and nothing else, so NFC and NFD forms do not match; the evidence set states them ([reason.md](reason.md), reading 65). Default taken on 2026-12-06 at F1.5 under the owner's approval of recommended defaults (2026-12-05); the owner may change it before the first vault.
2. **"Spaces" is U+0020.** Design 5 says "runs of spaces become one". Reading: U+0020 only, as question 8's default says; a tab, a no-break space or an ideographic space is another character a quote must match, and a run of U+0020 with a tab inside is two runs (`U6-space-tab-space`).
3. **The witness trim comes last.** Reading: CR and CRLF become LF before the trim, so a copy whose only difference is a CRLF at its end is equal (`U10-crlf-and-trim`); only U+0020 and LF are trimmed, so a tab or no-break space at an end is kept (U8). `Norm::steps` runs the steps in `NormStep::ALL`'s order whatever order the set lists them in.
4. **Checking a set's lists.** Reason.md reading 65 has the crate refuse a set that names a step it lacks or leaves out one it applies. Reading: a name it lacks is `unknown-step`; a name of a step it has but the normalisation does not apply, such as the trim in `compare_norm`, is `step-not-applied`; a step left out is `step-not-named`; names are compared as written, so one in capitals is unknown; a repeat is read once (section 2.4). The crate returns every problem; refusing the set is its loader's (section 7).
5. **A refusal is an outcome.** Reading: `Norm::check` returns every problem, so the vectors carry problems under `expect`, as place's type list does, and `MatchError` holds the three codes.
6. **The version is asserted at compile time.** Foundation 3.3 says "a test asserts the version". Reading: a `const` assert in the crate root, so no build with other tables exists, and a test of the same, so the claim is visible among the tests.
7. **Boundaries beside words.** The sketch has `words` only. Reading: `word_breaks` too, the segment ends `unicode-segmentation` gives, so the vectors can check every test line of Unicode's file, which states boundaries, not words; and every word lies between two neighbouring boundaries, which ties `unicode_word_indices`, with its own fast path for ASCII, to the same rules.
8. **What makes a segment a word.** Foundation 3.3 says "segments that contain a letter or digit". Reading: the segmenter's own test, the Alphabetic property or general category N at Unicode 17.0.0, so a superscript digit or a Roman numeral counts as a digit; no table of this crate's is involved.
9. **Byte offsets into the text given.** Reading: `Word` holds byte offsets into the text passed to `words`, so the caller that compares passes the normalised text, and a span maps back to captured bytes through section 2.1's single-byte steps.
10. **Where Unicode's file lives.** Reading: `tools/ref/unicode/`, beside the reference that reads it, not under `spikes/vectors/`, whose `--check` refuses files its generator does not write; its bytes are kept with its header, and `.gitattributes` keeps Git from changing them (section 1.4).
11. **Unicode's licence.** Reading: the file is kept with its header and its JSON copy carries the header's copyright and terms-of-use lines; this contract names the Unicode License v3. The repository's own licence is Apache-2.0, the owner's choice of 2026-12-07 (`docs/decisions.md`); the test file keeps its own licence in its header, and no other licence file or field is added for it.
12. **Where the copy came from.** Unicode's published URL could not be reached where this step was built. Reading: the copy from the Unicode Consortium's own repository of its data files, pinned by its SHA-256 and checked by the generator on every run; anyone can compare it with the published file at the URL section 1.4 records.
13. **A citation's id.** Design 5 writes `record://<id>`. Reading: `<id>` is the record's id as written, `sha256:` and 64 lowercase hex, so the prefix is `record://sha256:` in lowercase and the result is the id, `sha256:<hex>`.
14. **Where a citation ends.** Reading: an ASCII letter or digit after the 64th digit refuses it (`ends-after-the-id`), since a run of 65 hex digits is no id; any other character ends it, a non-ASCII letter included, which no id holds.
15. **Where a citation starts.** Reading: an ASCII letter, digit, `+`, `-` or `.` straight before `record` refuses it (`scheme-starts-here`), as it would be part of another scheme's name; two citations written with nothing between them are therefore both refused (`U13-run-together`).
16. **Upper-case hex.** Foundation 5.6: "upper-case hex refused". Reading: one upper-case digit refuses the whole citation, rather than reading it as the lowercase id, since the id is matched exactly.
17. **Order of citations.** Reading: the order of first citation, each id once, as the sketch's "deduplicated, in order" says; `citations_without(once-each)` keeps every citation in order.
18. **The form is declared.** Reading: `Form` comes from the capture; the crate never guesses JSON from a text (section 4.1).
19. **Strict JSON.** Foundation 3.3 says "a part declared JSON that does not parse". Reading: RFC 8259 exactly, with no extension (section 4.2); a part a looser reader would accept is kept as its bytes, so nothing is lost.
20. **Literals.** The plan leaves out keys and numbers as structure. Reading: `true`, `false` and `null` too, as they are no string value; each is a rule of its own, so removing it shows.
21. **No depth limit, numbers never evaluated, every repeated key.** Reading: the crate walks the JSON with its own stack and lets `serde_json` decode each string alone, its escapes and surrogate pairs, and refuse a raw control character in it. `serde_json`'s own `Value` stops at 128 levels of nesting, keeps one value of a repeated key, and reads every number as a value, which a pure crate with no floats does not need; the walk reads numbers by their grammar and keeps each repeated key's value in document order (U22).
22. **Pieces.** Reading: each text part, string value and unparsed part is one piece, empty ones included (`U22-empty-strings`), joined by LF with none at either end; a JSON part with no string value gives none, so it adds no LF. A text part is kept as captured, CR included: the view is what words read, and the normalisation is the comparer's.
23. **Escapes are decoded before words.** Foundation 5.6. Reading: `\r\n` in a string becomes CR LF in the view (`U18-crlf-escape-kept`), not normalised; a lone surrogate escape makes the part unparsed, as no character stands for it.
24. **The view's version.** Reading: `pneuma-text-view/0`, a name and a number; F4.5 puts it in the term index's identity.
25. **Dependencies.** Foundation 3.2 lists `unicode-segmentation`, `serde_json` and `thiserror`. Reading: all three, `unicode-segmentation` pinned with `=` in the workspace, and `pneuma-rules` and `proptest` for the tests only.
26. **std's predicates.** Foundation 3.3 names five. Reading: every std method whose answer comes from std's Unicode tables and that the crate could reach for, nineteen in all (section 6), each refused by clippy and planted in `tests/lint.rs`.

## Done when

- `python3 tools/make_match_vectors.py --check` passes, so the vectors match this contract, every case id above has a vector case, Unicode's file is the one section 1.4 records, and section 2.1's table, "Ablation" and "Conformance" match the reference.
- Every `WordBreakTest.txt` case passes through the crate; the golden counts and the text-view vectors hold; the Unicode version is asserted; std's Unicode predicates are refused by lint.
- Every part in "Ablation" changes its case when removed, every hand mutant fails its test, and `cargo mutants -p pneuma-match` finds no missed or timed-out mutant apart from those `.cargo/mutants.toml` excludes with a reason.
- Every reading has a default, and question 8's is in `docs/decisions.md`.
