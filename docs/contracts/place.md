# Place: contract

This contract fixes design 3's placement in plain code (foundation section 3.3, `pneuma-place`): which mode each declared part of a turn gives under the type list, a record's default place and its "also" entries, which modes a place evidences, and the unmet pair and uncovered counts over places in force. It also fixes design 8's overlap bands: which of the distinctness test's starting bands hold for a candidate category, from the records it shares with its parent and its siblings. It implements design 3 ("Modes, in block order", "Pairs and trios", "Who picks the place") and design 8 ("Step 1: eligibility", "Step 2: the distinctness test", "The uncovered count"), with question 21's default (foundation section 12). The crate built on it is `pneuma-place`: F3.1 built sections 1 to 4, and F3.7 the bands of section 5. It changes nothing in the design; where the two disagree, the design wins and this contract is wrong.

**Sources.** Design sections 2 (the plain aliases), 3 ("Modes, in block order", "Pairs and trios", "Kinds", "What a record carries", "Who picks the place"), 8 ("Step 1: eligibility", "Step 2: the distinctness test", "Step 3: four outcomes", "The uncovered count"), 9 ("What it decides"), 10 ("Phase 0", its distinctness check) and 12 (items 4 and 11); foundation sections 1.2 (integers), 2.2 (vectors), 2.5 (removal), 3.2 (dependencies), 3.3 (`pneuma-place`, its overlap bands among them), 5 (the crate's row of the test table, and 5.4's bands), 7.1 (F3.1 and F3.7), 8 (phase 0's distinctness row), 11 (`Open` from logged decisions, and the bands calibrated on real overlaps, wait for phase 2) and 12 (question 21); `docs/decisions.md`, "Defaults taken" of 2026-12-07 (question 21); [reason.md](reason.md), section 9 and reading 41 (the place set and its type list); `crates/pneuma-walks/src/check.rs` (`Open`). DSS `apps/backend/backend/kernel/macro_lattice.py` (`resolve_macro_cube`) and `apps/backend/backend/fieldx_kernel/informational_unit.py` are compared once, by hand (section 9); DSS is a source of test shapes, never of code.

**Files.**

| Path | What it holds |
|---|---|
| `tools/make_place_vectors.py` | The generator. Before it writes anything it asserts every claim in "Claims": design 3's twelve pairs and eight trios, that the lowest open block holding a set of modes is always a smallest one, that the place set's type list in `rules/place.toml` gives no default in Motion or Measurements, and that design 8's whole-count comparisons are its fractions; then section 6's properties over every case, 2,000 seeded random records and 2,000 seeded random covers, that the "same as" pair holds no other band, that removing any type rule, count rule or band rule changes some case, and that every error code is some case's. Through `contract_checks`, `--check` also fails when section 1.1's table, section 5.3's, the Ablation table, the Code table or the Band error table differs from the reference. |
| `tools/ref/place.py` | The reference: declared media types, the type list and its refusals, the default place with its `without` seam, evidencing, the unmet and uncovered flags and totals with theirs, and the overlap bands with theirs. Standard library only; the modes, pairs and trios are written from design 3's lists, not read from the crate. |
| `tools/ref/tests/test_place.py` | Its unit tests, and the generator's contract checks against planted mistakes. |
| `spikes/vectors/place/defaults.json` | P1-P12: a record's parts, an open set and a type list; the default place and its "also" entries, the place without each type rule that changes it, or the type list's refusal. |
| `spikes/vectors/place/evidences.json` | P13-P19: a place and its "also" entries; the modes it evidences. |
| `spikes/vectors/place/counts.json` | P20-P34: places in force and an open set; each record's unmet and uncovered flags, the two totals, and the same without each count rule that changes them. |
| `spikes/vectors/place/bands.json` | P35-P46: a candidate's count and the covers of its parent and siblings, from synthetic record sets for the "same as" pair; the bands that hold and the same without each band rule that changes them, or the refusal. |
| `crates/pneuma-place/` | The crate (F3.1, with the bands from F3.7): section 10's shape, with `pneuma-lattice`, `pneuma-walks` and `thiserror` as its only normal dependencies. |
| `crates/pneuma-place/tests/vectors.rs` | Every case of the four files through the crate, each `without` outcome included; that the "same as" pair's counts are its record sets' and that "same as" is its only band; that the vectors' draft list is the place set's parameters, and that each of its entries gives its mode through `TypeList::mode_of`. |
| `crates/pneuma-place/tests/contract.rs` | Section 1.1's and section 5.3's tables, the Ablation, Code and Band error tables against the crate's `ALL` lists, removal of every rule, and the claim that the draft list reaches only four modes, through the crate. |
| `crates/pneuma-place/tests/props.rs` | Section 6's properties with `proptest`. |
| `crates/pneuma-place/tests/shipped.rs` | Section 7's guard: shipped code builds an `Open` only with `Open::none()`, and names `Open` no other way. |

Every count in these files is a JSON string. Modes are named as design 3 names them (`Text` to `Actions`), and categories by their addresses (`b12`, `b12-s3`).

## 1. Parts and the type list

### 1.1 Part kinds

A record's capture declares its parts. Each part has a kind and, optionally, a declared media type (design 3, "Who picks the place"; reading 4).

| Part kind | What it is | How the type list names it |
|---|---|---|
| `text` | Words the person or the model wrote | by kind |
| `tool-use` | A tool call the model made | by kind |
| `tool-result` | What a tool returned, test output among it | by kind |
| `attachment` | A file the turn carries | by its declared media type |

A part of the first three kinds gives the mode its kind is listed under, whatever media type it declares: test output inside a tool call stays Actions (P2). An attachment gives the mode its declared media type is listed under, or none.

### 1.2 A declared media type

A declared media type is read as RFC 6838 and RFC 9110 write one (reading 5): the text before the first `;`, less trailing spaces and tabs, must be exactly a type, `/` and a subtype, each a restricted name: a letter or digit, then up to 126 letters, digits or `!#$&^_.+-`. Both are compared in lowercase, ASCII only. Anything else (a leading space, a missing or second `/`, an empty or overlong name, a character outside the set, text that is not ASCII) is malformed, and a malformed or missing media type gives no mode (P4).

### 1.3 The type list

The type list belongs to the rule version (design 3): it is the place set's parameters `text_parts`, `images_parts`, `sound_parts` and `actions_parts` ([reason.md](reason.md), reading 41), one list per mode, named `<mode>_parts` in lowercase. A list for Motion or Measurements is allowed but the draft has none (design 12, item 11; reading 8). Each entry is one of:

- a part kind other than `attachment`: `text`, `tool-use` or `tool-result`;
- `<type>/*`, every subtype of one type;
- `<type>/<subtype>`, one media type exactly;

each type and subtype a restricted name in lowercase. The draft list is `text_parts = ["text"]`, `images_parts = ["image/*"]`, `sound_parts = ["audio/*"]`, `actions_parts = ["tool-use", "tool-result"]`.

The entries are read in block order of their modes, then in list order, and each gives at most one problem, the first of these that applies (reading 9):

- `unknown-entry`: the entry is none of the three forms (`attachment`, `Image/*`, `image`, `*/*`, an empty or spaced entry, one with a parameter);
- `repeated-entry`: the same text came earlier, in this list or another;
- `overlapping-entry`: an exact entry whose type a wildcard read earlier covers, or a wildcard covering an exact entry read earlier.

A type list with any problem is refused with every problem, in reading order; nothing is placed under it (P11).

### 1.4 Tests

- **P1-P4, P10, P11** (`defaults.json`): every entry of the draft list; kinds read by kind; unlisted and missing media types; section 1.2's grammar; exact entries; every refusal.

## 2. The default place

### 2.1 The modes a record's parts give

Each part gives at most one mode (section 1). An exact entry is tried before a wildcard, though no type list holds both for one media type. The record's modes are the modes its parts give, each once.

### 2.2 The rule

Question 21's default (reading 1), in three steps:

1. **No mode.** A record none of whose parts gives one, or with no parts, is placed in Text, the fallback (reading 7; P3, P6).
2. **The lowest open block holding every mode.** The candidates are the modes, always open, and the pairs and trios the open set names. The place is the lowest-numbered candidate whose modes include every mode of the record. Block order puts the six modes before the twelve pairs and the pairs before the eight trios, so this is the smallest open category covering the modes, then the lowest block (reading 2; P7). A record in one mode is placed in that mode (reading 3).
3. **Else the first mode.** When no candidate holds them all, the place is the record's first mode in block order (Text, Images, Sound, Motion, Measurements, Actions), and every other mode is an "also" entry, in block order (P5, P8).

A default place is a mode, a pair or a trio, never a kind (reading 13; P9). Its "also" entries are modes, never the place, never repeated (reading 12). The default is stored with the capture (design 3), so this rule runs once per record, at capture, with the open set then in force; shipped code passes `Open::none()` (section 7).

### 2.3 The type rules

`TypeRule::ALL`, in this order. Each is a part of sections 1 and 2.2 that `default_place_without` removes (reading 10); the Ablation table names a case each changes.

| Rule | What it does | Without it |
|---|---|---|
| `by-kind` | A `text`, `tool-use` or `tool-result` part gives its kind's mode | such a part that declares a media type is read by it, as an attachment is |
| `media-exact` | An exact entry gives its mode | exact entries give nothing |
| `media-wildcard` | A `<type>/*` entry gives its mode | wildcards give nothing |
| `fallback` | A record with no mode is placed in Text | it has no default (`None`; reading 11) |
| `open-blend` | Open pairs and trios are candidates | only the modes are |
| `lowest-block` | The lowest of several candidates is chosen | a candidate is chosen only when it is the only one; with two or more, the first-mode form applies |
| `first-in-block-order` | The place is the first mode in block order | it is the mode the earliest part gave |
| `also-entries` | The other modes are "also" entries | there are none |

### 2.4 Tests

- **P5-P9, P12** (`defaults.json`): several parts under `Open::none()`; no mode; every set of two or three modes under every open set of the pairs and trios that hold it; sets no pair or trio holds; kinds and blends that hold only some modes; every order of one record's parts.

## 3. Evidencing a mode

A record evidences a mode when the mode is its place, part of its place's pair or trio, or one of its "also" entries (design 3). A kind's modes are its top block's, and an "also" entry that is a pair, a trio or a kind evidences its top block's modes too, as recall's "includes mode M" reads the adaptation of a pair or trio containing M (reading 14). Design 8 counts records that evidence modes toward a new pair or trio.

- **P13-P19** (`evidences.json`): each mode, pair and trio; "also" entries, opposite ones included; kinds; entries that are pairs, kinds and kinds of trios; every mode at once.

## 4. Unmet pairs and uncovered records

### 4.1 The record's modes for the counts

A place in force has the same shape as a default: a place and its "also" entries (reading 19). For the counts, its modes are its place's modes and each "also" entry's modes, less any "also" mode opposite one of the place's modes (design 3, design 8: "an 'also' mode opposite one of the place's modes never counts as unmet, since no pair or trio can hold both").

### 4.2 Unmet

A record is unmet when its modes reach past its place's, some pair or trio holds all of them, and none that does is open (reading 15). So a record whose modes no pair or trio can hold is never unmet: four modes or more, or two "also" modes opposite each other (reading 16; P25). An "also" mode opposite one of the place's modes never makes a record unmet, whatever else it holds (P22, P23).

### 4.3 Uncovered

A record is uncovered when it sits at a category that has an open kind one slot below it, since it then fits none of them (reading 17), or when it is unmet (design 8). It counts once even when both hold (P29).

### 4.4 The totals

`unmet_pairs` counts the unmet records and `uncovered` the uncovered ones, over places in force (reading 18). The per-category breakdown that design 8's map shows waits for the viewer.

### 4.5 The count rules

`CountRule::ALL`, in this order; `is_unmet_without` and `is_uncovered_without` remove one, and each total has its `_without` too.

| Rule | What it does | Without it |
|---|---|---|
| `opposite-left-out` | An "also" mode opposite a place mode is left out | it counts like any other |
| `held-by-some-blend` | Modes no pair or trio can hold are never unmet | they are unmet whenever they reach past the place |
| `open-blend-meets` | An open pair or trio holding the modes meets them | an open one meets nothing |
| `unmet-is-uncovered` | An unmet record is uncovered | only open kinds make a record uncovered |
| `unfit-kinds` | A record at a category with an open kind is uncovered | only unmet records are |

### 4.6 Tests

- **P20-P34** (`counts.json`): one mode; Text with Actions under each open set; every opposite "also" mode of every place; opposite modes beside others; two "also" modes, apart and opposite each other; pairs, trios and kinds as places and as "also" entries; open kinds at each depth; several records in two orders; none; P5's defaults counted as shipped calls count them.

## 5. Overlap bands

Design 8's distinctness test compares a candidate category with its siblings and its parent, on its definition and on the records it covers. This section is the records half: the starting bands of design 8's table, as whole-count comparisons, every one that holds (foundation 3.3). They are facts for the phase 2 distinctness rule set, built now so that phase 0's "same as" check runs on synthetic record sets (design 10: "Bills" beside "Invoices" comes out Same as). What a band suggests, comparing definitions, and the two-language case stay with that set, the person and phase 2 (section 8).

### 5.1 Covers

C is what the candidate covers: for a pair or trio, the eligible records evidencing all its modes; for a kind, the records its proposal cites (design 8). `bands` reads counts, never records: `c`, the number of records in C, and a cover for the parent and for each sibling, each the number of records that category covers (`size`) and how many of them are in C (`shared_with_c`). Which records a parent or sibling covers, and for a pair or trio which parent share counts, each of its modes in turn or their union, are the caller's, in phase 2 (design 12, item 4); each call reads one parent cover (reading 23).

A cover that shares more records than it holds, or more than C holds, is no set's. `bands` refuses it with `shared-above-size` or `shared-above-candidate`, the first before the second, whichever cover gives either, so a refusal never depends on sibling order (reading 24; P45).

### 5.2 Shares in whole counts

The bands compare whole counts, never decimals (design 8), with the counts read as above:

- **4/5 or more of A lies in B**: 5 × (the records of A in B) ≥ 4 × (the records in A), with A not empty (section 5.4). "C covers 4/5 or more of X" is 4/5 or more of X lying in C.
- **C and X share 1/5 or less of the smaller**: 5 × (the records they share) ≤ the smaller of their two counts.

Counts are 64-bit, and the crate multiplies them as 128-bit integers, so no product overflows (reading 27; P44).

### 5.3 The bands

| Band | Holds when | What design 8 then suggests |
|---|---|---|
| `same-as-parent` | C covers 4/5 or more of the parent | Same as the parent |
| `same-as` | 4/5 or more of C lies in sibling X, and C covers 4/5 or more of X | Same as X |
| `refinement-of` | 4/5 or more of C lies in sibling X, but C covers less than 4/5 of X | Refinement of X |
| `exclusive` | C and every sibling share 1/5 or less of the smaller | Mutually exclusive, if the definition agrees |

`same-as` and `refinement-of` name their sibling by its index in the list `bands` reads, from 0. When no band holds, design 8's last row applies: nothing is suggested and the person judges.

### 5.4 Empty sets

Whole counts make every comparison with an empty set hold or fail by default, since 5 × 0 ≥ 4 × 0 and 5 × 0 ≤ 0. Reading 25: an empty candidate holds no band, having no records to compare (P42); 4/5 or more of an empty set is never reached, so C never covers 4/5 of an empty parent or sibling (P43); and an empty sibling shares nothing with C, so it never stops `exclusive` (P43, P38). With no siblings at all, `exclusive` holds: no sibling shares anything with C (reading 26; P38).

### 5.5 The result

Every band that holds, in the order of section 5.3's table, and within `same-as` and within `refinement-of` in sibling order; each band once. Listing the siblings in another order gives the same bands, each index moved with its sibling, and the same refusal (section 6; reading 29; P46). For one sibling, `same-as` and `refinement-of` never both hold. `exclusive` never holds beside either while C is not empty, since 4/5 or more of C lying in X is more than 1/5 of the smaller of the two.

`bands` suggests nothing. That "same as the parent" outranks the others, that two others in conflict suggest nothing, and that a sibling lying inside C (4/5 or more of X lies in C, but less than 4/5 of C lies in X) suggests nothing are the phase 2 distinctness set's (design 8, design 9). Such a sibling holds no band here, and it stops `exclusive` (P40); whether it should be a fact of its own is design 12, item 4's, for phase 2 (reading 28).

### 5.6 The band rules

`BandRule::ALL`, in this order; `bands_without` leaves out one. The first four are design 8's starting bands; the last two are reading 25's.

| Rule | What it does | Without it |
|---|---|---|
| `same-as-parent` | `same-as-parent` holds as section 5.3 says | it never holds |
| `same-as` | `same-as` holds as section 5.3 says | it never holds |
| `refinement-of` | `refinement-of` holds as section 5.3 says | it never holds |
| `exclusive` | `exclusive` holds as section 5.3 says | it never holds |
| `no-share-of-nothing` | 4/5 or more of an empty set is never reached | 5 × 0 ≥ 4 × 0, so C covers 4/5 of an empty parent |
| `empty-candidate` | An empty candidate holds no band | its shares are compared as written, so it is `exclusive` |

The thresholds are design 8's, uncalibrated: 4/5 and 1/5, held as the crate's constants (reading 30). Moving either is a hand mutant ("Mutants").

### 5.7 Tests

- **P35-P46** (`bands.json`): each band at 4/5 or 1/5 exactly, one record short and one over, with counts that 5 does and does not divide; each share's side; two siblings that both hold, the parent beside a sibling, and two bands in conflict; a sibling lying inside C; the "same as" pair from synthetic record sets, each as the candidate; empty candidates, parents and siblings; counts up to 2^64 − 1; every refusal; several siblings in two orders.

## 6. Properties

The generator asserts these over every case and, for the counts and the bands, over 2,000 seeded random records and 2,000 seeded random covers; `tests/props.rs` checks them with `proptest`, 512 cases each, and adds that an accepted type list gives the same modes whatever order its entries come in (reading 9). Where a property is about order, the generator tries every order of up to 8 parts, records or siblings, and 2,000 seeded orders of more (foundation 2.5); `tests/props.rs` tries a seeded shuffle of each, and the reverse of the parts, records and accepted siblings:

- The default place never depends on the order of the parts (foundation 3.3; P12).
- A default evidences every mode its parts give, and its place is open.
- Under `Open::none()`, a default is a mode, with any other modes as "also" entries.
- A default whose modes hold no two opposite ones is unmet exactly when it has two or more modes and its place is a mode.
- Adding an "also" mode opposite one of the place's modes never changes whether a record is unmet.
- An unmet record is uncovered.
- The totals never depend on the order of the records.
- The bands never depend on the order of the siblings: any order gives the same bands, each index moved with its sibling, and the same refusal (foundation 3.3; P46).
- The bands come in section 5.3's order, then sibling order, each once; `same-as` and `refinement-of` never name one sibling, and neither stands beside `exclusive`.
- "Same as" is mutual: C is the same as sibling X exactly when X, as a candidate, is the same as C as its sibling.
- An empty candidate holds no band.

## 7. Open sets in shipped code

In the foundation every shipped call passes `Open::none()` (foundation 3.3, `crates/pneuma-walks/src/check.rs:17`): the core and the modes are always open, and nothing opens a pair, trio or kind before phase 2. `tests/shipped.rs` reads every Rust file under `crates/*/src/` but the evidence store's four crates, and fails when any names an item of `Open` other than `none`, `is_open` and `always_open`, so `Open::new`, `Open::parse`, `Open::default` and any later constructor alike, as `Open::` or through a qualified path, `<...Open>::`. It also fails on every other name for `Open`, since a name the text cannot follow could hide a builder: a renamed import or a trait path (`Open as`), a type alias of `Open`, and an `impl` for `Open`, whose `Self::` would build one; and on `Open`'s tuple constructor, called or passed as a function, and a struct expression of it. Only `Open`'s own definition is exempt: the struct and the `impl Open` block straight after it in `crates/pneuma-walks/src/check.rs`. The rest of that file, the walk checker among it, is read like any other. Planted text shows the guard fails on each of these forms and on an open set built inside the walk checker (reading 20). Clippy refuses `Open::new` and `Open::parse` as well, however a path names them, through an alias, a re-export, a type alias, `Self::` or a method value: both are listed in the workspace's `clippy.toml` and in every crate's own but `pneuma-walks'`, which cannot name its own crate's items, and CI's `rust` job runs clippy with warnings denied; `tests/shipped.rs` checks that the files list them. `Open::default`, which clippy cannot name, gives the same set as `Open::none()`, and the text guard refuses it by name. The evidence store's crates, copied from CER (Epic 43), are left out of both checks: they sit below `pneuma-walks` and name no crate of the app, which `tests/shipped.rs` checks, so no open set is in reach of their code, and `pneuma-log` has an enum variant of its own named `Open`. Tests build other open sets synthetically, as these vectors do, and a test that does allows the lint where it does.

## 8. What `pneuma-place` does not decide

- **Which place is in force** for a record as of a seq: the place set (F3.4), from the default, a model's claims and the person's (design 9).
- **Opening a category**, and so the open set: the person, in phase 2 (design 8).
- **Where the type list comes from**: the place set's parameters, read by the caller (reading 21).
- **What a band suggests**: the phase 2 distinctness set, from the bands and the definitions; the person decides (design 8, "Step 3: four outcomes").
- **Which records a cover counts**: the caller, in phase 2, with which parent share counts for a pair or trio (design 12, item 4; reading 23).

## 9. The comparison with DSS

Done once, by hand, on 2026-12-07, at DSS commit `8025209cf3687068564de5b7e7c9351167d1b480`. DSS is not in this repository or its CI, so no committed test reads it.

- **`resolve_macro_cube`** (`apps/backend/backend/kernel/macro_lattice.py:442-484`) finds the pair of two modes from the positions their coordinates share, so it can only return one of three pairs. It is right for Images+Sound, Text+Sound and Text+Images and wrong for the other nine (Images+Actions gives Images+Sound, for one), as design 3 says. This contract reads pairs and trios from design 3's lists instead.
- **DSS's defaults** (`apps/backend/backend/fieldx_kernel/informational_unit.py:247-266`): an attachment whose declared type starts with `image` gives Images, one starting with `audio` Sound, any other Text; an event record gives Actions; turns and unknown records Text. This contract keeps Images and Sound, reads the whole media type rather than its start (`P4-type-prefix`), gives Actions to tool use and its result rather than to event records (design 3), and gives other attachments no mode (reading 6).
- **DSS's `decision_record.py`** (`apps/backend/backend/fieldx_kernel/decision_record.py:1-30` and `:41`) checks that a person's verdict among `same_as`, `refinement_of`, `partial_overlap` and `mutually_exclusive` is complete; nothing in it counts the records two meanings share, as design 8's "Lesson from DSS" says. The bands borrow nothing from it: design 8's step 3 already names the four outcomes, and the shares are counted as design 8's table says (section 5).

## 10. The crate's shape

The crate as F3.1 builds it and F3.7 adds the bands to (foundation 3.3, with readings 10, 11, 19, 22, 24 and 31). Every enum but `Band` has `ALL` in the order above and a `name` as the vectors and tables write it; `PlaceError` and `BandError` have `code`, their conformance code, instead. `Band` has a `name` and the sibling it names, and its order is the result's. The crate denies floats, the disallowed methods and types of its `clippy.toml` and printing at its root, as the other pure crates do.

```rust
pub use pneuma_lattice::{Category, Mode, Place};
pub use pneuma_walks::Open;
pub enum PartKind { Text, ToolUse, ToolResult, Attachment }
impl PartKind { pub fn from_name(name: &str) -> Option<PartKind>; }
pub struct Part { pub kind: PartKind, pub media_type: Option<String> }
pub struct MediaType { /* type and subtype, lowercase */ }
impl MediaType { pub fn parse(text: &str) -> Option<MediaType>;
                 pub fn type_name(&self) -> &str; pub fn subtype(&self) -> &str; }
pub enum PlaceError { UnknownEntry, RepeatedEntry, OverlappingEntry }
pub struct BadEntry { pub error: PlaceError, pub mode: Mode, pub entry: String }
pub struct TypeList { /* kinds, wildcards and exact types, each to its mode */ }
impl TypeList { pub fn new<S: AsRef<str>>(lists: &BTreeMap<Mode, Vec<S>>) -> Result<TypeList, Vec<BadEntry>>;
                pub fn list_name(mode: Mode) -> String;            // "text_parts"
                pub fn list_mode(name: &str) -> Option<Mode>;
                pub fn mode_of(&self, part: &Part) -> Option<Mode>; }
pub const FALLBACK: Mode = Mode::Text;
pub struct DefaultPlace { pub place: Place, pub also: Vec<Place> }
impl DefaultPlace { pub fn of_mode(mode: Mode) -> DefaultPlace; }
pub enum TypeRule { ByKind, MediaExact, MediaWildcard, Fallback, OpenBlend, LowestBlock,
                    FirstInBlockOrder, AlsoEntries }
pub fn modes_given(parts: &[Part], types: &TypeList) -> Vec<Mode>;   // in the order the parts give them
pub fn default_place(parts: &[Part], open: &Open, types: &TypeList) -> DefaultPlace;
pub fn default_place_without(parts: &[Part], open: &Open, types: &TypeList, rule: TypeRule)
    -> Option<DefaultPlace>;
pub fn evidences(p: &DefaultPlace, m: Mode) -> bool;
pub enum CountRule { OppositeLeftOut, HeldBySomeBlend, OpenBlendMeets, UnmetIsUncovered, UnfitKinds }
pub fn is_unmet(p: &DefaultPlace, open: &Open) -> bool;
pub fn is_unmet_without(p: &DefaultPlace, open: &Open, rule: CountRule) -> bool;
pub fn is_uncovered(p: &DefaultPlace, open: &Open) -> bool;
pub fn is_uncovered_without(p: &DefaultPlace, open: &Open, rule: CountRule) -> bool;
pub fn unmet_pairs(places: &[DefaultPlace], open: &Open) -> u64;
pub fn unmet_pairs_without(places: &[DefaultPlace], open: &Open, rule: CountRule) -> u64;
pub fn uncovered(places: &[DefaultPlace], open: &Open) -> u64;
pub fn uncovered_without(places: &[DefaultPlace], open: &Open, rule: CountRule) -> u64;
pub struct Cover { pub size: u64, pub shared_with_c: u64 }               // |X| and |C ∩ X|
pub enum Band { SameAsParent, SameAs(usize), RefinementOf(usize), Exclusive }
impl Band { pub fn name(self) -> &'static str; pub fn sibling(self) -> Option<usize>; }
pub enum BandRule { SameAsParent, SameAs, RefinementOf, Exclusive, NoShareOfNothing, EmptyCandidate }
pub enum BandError { SharedAboveSize, SharedAboveCandidate }
pub fn bands(c: u64, parent: Cover, siblings: &[Cover]) -> Result<Vec<Band>, BandError>;
pub fn bands_without(c: u64, parent: Cover, siblings: &[Cover], rule: BandRule)
    -> Result<Vec<Band>, BandError>;
```

## Cases

Every named case, one row each. A vector case covers an id when its name is the id or begins with the id and `-`. Under "Expected", the draft list is section 1.3's and the synthetic list adds `application/gpx+xml` to Motion and `text/csv` to Measurements.

### Defaults

| Case | Input | Expected |
|---|---|---|
| P1 | Each entry of the draft list alone: a text, a tool use, a tool result, an `image/png` attachment, an `audio/mpeg` one | `b1`, `b6`, `b6`, `b2`, `b3` |
| P2 | A text, tool use or tool result part declaring a media type: test output as `application/xml`, an image, audio, `text/plain`, JSON, a malformed one; a tool use beside a tool result holding an image | The kind's mode every time: test output inside a tool call stays Actions |
| P3 | An attachment whose type no entry lists (PDF, `text/plain`, video, GPX, CSV) or with no type, alone and beside a part that gives a mode | Alone, `b1` by the fallback; beside another part, no mode added |
| P4 | An attachment's media type in 27 spellings: upper and mixed case, parameters with and without spaces, trailing space and tab, a suffix, every symbol a name may hold, digits, a 127-character subtype; and malformed ones: `image/*`, a leading space, no slash, an empty type or subtype, two slashes, an inner space, empty, only a parameter, 128 characters, a name starting with `-` or `+`, not ASCII, a fullwidth slash, a type with a prefix or suffix | The listed mode for each well-formed one; `b1`, by the fallback, for each malformed one |
| P5 | Several parts under `Open::none()`: Text with Actions in both orders, Text with Images, with Sound, Sound with Actions, three and four modes in two orders, Text twice | The first mode in block order, the rest as "also" entries in block order; Text twice is `b1` alone |
| P6 | No parts; only unlisted attachments; an empty type list, with one part and with every kind under every pair and trio open | `b1` |
| P7 | Every set of two or three modes a pair or trio holds, under every subset of the pairs and trios holding it with every other pair and trio open, and under only those holding it | The lowest open block holding every mode, or the first-mode form when none is open (`P7-text-actions-open-12-20`: `b12`; `-open-20-22`: `b20`) |
| P8 | Every set of two to six modes no pair or trio holds, every pair and trio open | The first-mode form |
| P9 | A kind of Text+Actions open without it, and with it; kinds of Text; pairs that each hold one of the modes; Text alone beside open pairs that hold it | Kinds are never a default; a pair or trio is chosen only when it holds every mode; Text alone stays `b1` |
| P10 | The synthetic list: GPX in two spellings, CSV, `text/plain`, CSV beside Text, an image, GPX with CSV, CSV inside a tool result, GPX beside Text with Text+Motion open (which design 3 never opens, since the two are opposite) | `b4`, `b4`, `b5`, `b1`, `b1` also `b5`, `b2`, `b4` also `b5`, `b6`, `b1` also `b4` |
| P11 | Type lists with an unknown entry (`attachment`, `Image/*`, `image`, `image/`, `*/*`, `image/**`, empty, a leading space, a parameter), a repeated one (in one list, across two, a kind), an overlapping one (in one list, each order across two), an unknown entry repeated, an overlapping entry repeated, and one with every problem | Refused with every problem in reading order: `unknown-entry`, `repeated-entry`, `overlapping-entry`, each entry giving only the first that applies, so a repeated unknown entry is `unknown-entry` twice and a repeated overlapping one `overlapping-entry`, then `repeated-entry` |
| P12 | A tool use, an image and a text in all six orders, under `Open::none()` and with `b8`, `b15` and `b20` open | `b1` also `b2`, `b6`; `b20` |

### Evidences

| Case | Input | Expected |
|---|---|---|
| P13 | Each mode as the place | That mode |
| P14 | Each pair as the place | Its two modes |
| P15 | Each trio as the place | Its three modes |
| P16 | Text also Actions; Text also Motion, opposite it; Images also Sound and Actions; Text also Text | The place's modes and every "also" mode, an opposite one included |
| P17 | A kind of a pair, a kind of a kind of a trio, a kind of a mode | Its top block's modes |
| P18 | "Also" entries that are a pair, a kind, a kind of a kind of a trio | Their top blocks' modes beside the place's |
| P19 | A trio also the three other modes; a trio also the trio opposite it | All six modes |

### Counts

| Case | Input | Expected |
|---|---|---|
| P20 | Records in one mode, under no open pair or trio and under every one | Neither unmet nor uncovered |
| P21 | Text also Actions, under none open and under `b12`, `b20`, `b22`, `b15` or `b11` | Unmet, and so uncovered, unless `b12`, `b20` or `b22` is open |
| P22 | Every place block with each mode opposite one of its modes as an "also" entry (54 records), under none open and every pair and trio open; "also" entries that are kinds of an opposite mode | Never unmet |
| P23 | Text also Motion and Images, under none open, `b15`, and `b17` with `b13` | Unmet unless `b15` is open: the opposite Motion is left out, and pairs with it never meet |
| P24 | Text also Images and Actions, under none open, `b15` with `b12`, and `b20` | Unmet unless `b20` is open: one pair or trio must hold all three |
| P25 | Text also Images and Measurements, which are opposite each other, under none open and every one | Never unmet: no pair or trio can hold them |
| P26 | A pair also a mode, under none open and the trio holding them; a pair also a kind; a trio also its three opposite modes | Unmet unless the trio is open; the kind read by its top block; the trio's opposite modes never unmet |
| P27 | A kind of Text also Actions, under none open and `b12`; a kind of a kind of Text+Actions also Images | Read by the top block: unmet unless a holding pair or trio is open |
| P28 | Open kinds one slot below the place, at the place, two slots below, of another category, of an "also" entry, at the deepest place | Uncovered only when the place itself has an open kind one slot below |
| P29 | Text also Actions with a kind of Text open | Unmet, and uncovered once |
| P30 | Six records of each sort, in two orders, with a kind of a kind of Text and `b15` open | 2 unmet, 3 uncovered, in either order |
| P31 | No records, every pair, trio and a kind of each open | 0 and 0 |
| P32 | "Also" entries inside the place, and repeated | Never unmet |
| P33 | "Also" entries that are a pair or a trio | By their modes: Text also Images+Sound is unmet unless `b19` is open; Text also trio 26 leaves out Motion and is unmet |
| P34 | P5's defaults, as shipped calls produce them, counted under `Open::none()` | Text also Actions and Text also Images are unmet; three or four modes with Sound and Actions, Text twice, and Sound also Actions are not |

### Bands

Under "Input", a sibling is written as its size and what it shares with C: "10 sharing 8". Unless the case is about the parent, the parent is large enough that C covers less than 4/5 of it.

| Case | Input | Expected |
|---|---|---|
| P35 | C inside parents of 10 sharing 8, 7, 9 and 10, of 7 sharing 6 and 5, of 13 sharing 11 and 10, each beside a sibling sharing half of C; a parent of 10 sharing 8 with no sibling; a C of 12 sharing 8 of a parent's 10 | `same-as-parent` at 8, 9 and 10 of 10, 6 of 7 and 11 of 13, never one record short; with no sibling, `exclusive` too; only the parent's share counts |
| P36 | A C of 10 beside a sibling of 10 sharing 8, 9 and 10; a C of 11 beside 10 sharing 8; a C of 10 beside 11 sharing 8; a C of 7 beside 7 sharing 6 and 5; a C of 8 inside a sibling of 10 | `same-as` at 4/5 or more both ways; one record short on C's side, no band; on the sibling's side, `refinement-of`; 5 of 7, no band |
| P37 | A C of 10 beside siblings of 11 and 40 sharing 8, 40 sharing 10 and 40 sharing 7; a C of 8 inside siblings of 10 and 11 | `refinement-of` while 4/5 or more of C lies in X and C covers less than 4/5 of X; at 4/5 of X, `same-as`; one record short of 4/5 of C, no band |
| P38 | Siblings sharing exactly 1/5 of the smaller, one under and one over, with C the smaller and with the sibling the smaller; a C of 9 sharing 1 and 2; equal sizes; disjoint; three siblings, all within and one over; no sibling; an empty sibling | `exclusive` while every sibling shares 1/5 or less of the smaller; one over, no band |
| P39 | Two siblings both `same-as`; `same-as` beside `refinement-of`; two refinements; a parent of 12 sharing 10 beside `same-as`, `refinement-of` and `exclusive` | Every band that holds, in the table's order, then sibling order |
| P40 | A sibling of 10 sharing 8 with a C of 11; a sibling of 5 wholly inside a C of 20; such a sibling beside a `same-as` sibling, and beside one C is exclusive of | No band names it, and it stops `exclusive` |
| P41 | "Bills" beside "Invoices", as synthetic record sets: Text holds r1 to r50, Invoices r1 to r10, Bills r2 to r11 and Recipes r31 to r38, each of Bills and Invoices as the candidate beside the other two kinds; two sets of five sharing four | `same-as` the other, and no other band |
| P42 | An empty candidate beside a sibling, and alone | No band |
| P43 | An empty parent; an empty sibling | `exclusive` only |
| P44 | Counts of 2^64 − 1: everything shared; the parent at exactly 4/5 and one record short; a sibling at exactly 1/5 and one over | As small counts give them: no product overflows |
| P45 | A cover sharing more than it holds, the parent and a sibling; more than C holds, each; both, in two orders; at 2^64 − 1; an empty candidate sharing a record | `shared-above-size`, else `shared-above-candidate`, whatever the order |
| P46 | Five siblings, one of each sort (`same-as`, `refinement-of`, inside C, sharing half, empty), in two orders | The same bands, each index moved with its sibling |

## Claims

Every number the design quotes for this part, recomputed by the generator.

| Claim (design 3 unless named) | Recomputed | Verdict |
|---|---|---|
| Twelve pairs, each two modes that are not opposite | design 3's twelve are exactly the 15 two-mode sets less the 3 opposite ones | Confirmed |
| Eight trios, each one mode from each opposite pair | the 2 × 2 × 2 sets are exactly design 3's eight | Confirmed |
| Mode b is opposite mode b + 3, and opposites are never blended | no pair or trio holds two opposite modes | Confirmed |
| "The smallest open pair or trio covering every mode, then the lowest block" (foundation 12, question 21) | over every set of one to three modes and every open set of the blocks holding it, the lowest open block holding it is a smallest one | Confirmed: block order already puts modes, then pairs, then trios (reading 2) |
| DSS's `resolve_macro_cube` returns the wrong pair for 9 of the 12 | by hand (section 9): right only for Images+Sound, Text+Sound and Text+Images | Confirmed |
| The bands compare whole counts, never decimals: "4/5 or more of C lies in S" means 5 × the shared count ≥ 4 × the count of C, and "1/5 or less of the smaller" 5 × shared ≤ the smaller count (design 8) | for every count from 1 to 60 and every shared count up to it, the whole-count comparisons agree with exact fractions of 4/5 and 1/5 | Confirmed |
| "Bills" beside "Invoices" comes out Same as (design 10, phase 0) | on P41's synthetic record sets, each as the candidate, `same-as` the other is the only band that holds | Confirmed for the records half; the definitions and the two-language case stay with the person and phase 2 |
| No default gives Motion or Measurements; defaults reach only Text, Images, Sound and Actions (design 8) | under the draft list no part of any kind or media type gives either; with design 8's prerequisite that a trio opens only after its three pairs, every default over every open set evidences exactly the modes its parts give, in blocks 1, 2, 3, 6, 7, 8, 11, 12, 15, 19 and 20 | Confirmed, given the prerequisite: with trio 22 open and pair 12 not, Text with Actions would be placed in a trio holding Measurements (`P7-text-actions-open-22`) |

## Conformance

- **Files and envelope.** Each file under `spikes/vectors/place/` follows the envelope in [README.md](README.md). A part is `{kind}` or `{kind, media_type}`; a type list is an object from list names (`text_parts` to `actions_parts`) to lists of entries; an open set is a list of addresses; a place is `{place, also}`, each an address.
  - `defaults.json`: `{parts, open, types}` to `{place, also}`, with `without` naming each type rule whose removal changes the result and the result then (`null` without `fallback`); or `{types}` to `{refused: [{problem, list, entry}]}`, every problem in reading order.
  - `evidences.json`: `{place, also}` to `{modes}`, in block order.
  - `counts.json`: `{places, open}` to `{unmet, uncovered, unmet_pair_count, uncovered_count}`, the first two one flag per record in input order, with `without` naming each count rule whose removal changes any of the four and all four then.
  - `bands.json`: `{c, parent, siblings}`, a cover being `{size, shared_with_c}`, to `{bands}`, each band `{band}` or `{band, sibling}` with the sibling's index as a JSON number, with `without` naming each band rule whose removal changes the bands and the bands then; or, for counts no sets can have, `error` with a band error. P41's cases add `records`, `{candidate, parent, siblings}`, the synthetic record ids the counts come from, which the tests count again.
- **Error codes.** `PlaceError::ALL`, in this order. A refusal is an outcome with every problem, so the cases carry it under `expect`, never `error`.

| Code | Meaning | A case that gives it |
|---|---|---|
| `unknown-entry` | an entry that is no part kind but `attachment`, no `<type>/*` and no `<type>/<subtype>` in lowercase | `P11-unknown-attachment` |
| `repeated-entry` | an entry whose text came earlier, in its list or another | `P11-repeated-same-list` |
| `overlapping-entry` | an exact entry under a wildcard read earlier, or a wildcard over an exact entry read earlier | `P11-overlapping-same-list` |

- **Band error codes.** `BandError::ALL`, in this order, which is also the order in which they are checked (section 5.1). Without any band rule, the same refusal.

| Band error | Meaning | A case that gives it |
|---|---|---|
| `shared-above-size` | a cover shares more records with C than it holds | `P45-parent-above-size` |
| `shared-above-candidate` | a cover shares more records with C than C holds | `P45-parent-above-candidate` |

- **Decimal members.** The two totals end in `_count`; the bands add `c` and `size`, and `shared_with_c` ends in `_c`, so every count of `bands.json` is a decimal string too. A sibling's index is a small structural value, a JSON number.
- **Byte for byte.** Addresses and mode names as strings; every other value is compared parsed.
- **Carried as text or hex.** A media type that is not printable ASCII (`P4-not-ascii`, `P4-fullwidth-slash`, `P4-trailing-tab`) is a `utf8_hex` carrier, since vector text is printable ASCII.

## Ablation

Every rule-like part: an enum with `ALL`, a `*_without(part)` seam, and a case that changes when the part is removed (foundation 2.5). The generator checks each row.

| Part | `ALL` list | Seam | A case that fails without it |
|---|---|---|---|
| `by-kind` | `TypeRule::ALL` | `default_place_without` | `P2-tool-result-image` |
| `media-exact` | `TypeRule::ALL` | `default_place_without` | `P10-gpx` |
| `media-wildcard` | `TypeRule::ALL` | `default_place_without` | `P1-image` |
| `fallback` | `TypeRule::ALL` | `default_place_without` | `P6-no-parts` |
| `open-blend` | `TypeRule::ALL` | `default_place_without` | `P7-text-actions-open-12` |
| `lowest-block` | `TypeRule::ALL` | `default_place_without` | `P7-text-actions-open-12-20` |
| `first-in-block-order` | `TypeRule::ALL` | `default_place_without` | `P5-tool-use-text` |
| `also-entries` | `TypeRule::ALL` | `default_place_without` | `P5-text-tool-use` |
| `opposite-left-out` | `CountRule::ALL` | `is_unmet_without` | `P23-opposite-beside-another-none-open` |
| `held-by-some-blend` | `CountRule::ALL` | `is_unmet_without` | `P25-also-modes-opposite-each-other` |
| `open-blend-meets` | `CountRule::ALL` | `is_unmet_without` | `P21-text-also-actions-open-12` |
| `unmet-is-uncovered` | `CountRule::ALL` | `is_uncovered_without` | `P21-text-also-actions-none-open` |
| `unfit-kinds` | `CountRule::ALL` | `is_uncovered_without` | `P28-open-kind-of-the-place` |
| `same-as-parent` | `BandRule::ALL` | `bands_without` | `P35-parent-four-fifths` |
| `same-as` | `BandRule::ALL` | `bands_without` | `P36-four-fifths-both` |
| `refinement-of` | `BandRule::ALL` | `bands_without` | `P37-candidate-at-four-fifths` |
| `exclusive` | `BandRule::ALL` | `bands_without` | `P38-candidate-smaller-one-fifth` |
| `no-share-of-nothing` | `BandRule::ALL` | `bands_without` | `P43-empty-parent` |
| `empty-candidate` | `BandRule::ALL` | `bands_without` | `P42-empty-candidate` |

## Mutants

### Hand list

Changes that removal cannot make, each with the test that must fail (foundation 2.5). F3.1 adds the first five to `tools/hand_mutants.toml`, F3.7 the next three, and the review of F3.1 and F3.7 the last two, each named `placement: ...`:

| File | Text | Replacement | Test that must fail |
|---|---|---|---|
| `crates/pneuma-place/src/place.rs` | the fallback, `Mode::Text` | `Mode::Images` | `vectors::every_default_case` (`P6-no-parts`) |
| `crates/pneuma-place/src/place.rs` | the lowest candidate, `holding.iter().min()` | the highest, `.max()` | `vectors::every_default_case` (`P7-text-actions-open-12-20`) |
| `crates/pneuma-place/src/media.rs` | the type kept in lowercase | as written | `vectors::every_default_case` (`P4-upper`) |
| `crates/pneuma-place/src/media.rs` | trailing spaces and tabs dropped | trailing spaces only | `vectors::every_default_case` (`P4-trailing-tab`) |
| `rules/place.toml` | `actions_parts` with `tool-result` | without it | `vectors::the_draft_is_the_place_sets_list` |
| `crates/pneuma-place/src/bands.rs` | 4/5, `(4, 5)` | 3/5, `(3, 5)` | `vectors::every_band_case` (`P35-parent-one-short`) |
| `crates/pneuma-place/src/bands.rs` | 1/5, `(1, 5)` | 2/5, `(2, 5)` | `vectors::every_band_case` (`P38-candidate-smaller-one-over`) |
| `crates/pneuma-place/src/bands.rs` | the smaller count, `c.min(x.size)` | the larger, `c.max(x.size)` | `vectors::every_band_case` (`P38-sibling-smaller-one-over`) |
| `crates/pneuma-place/src/types.rs` | an unknown entry, `unknown-entry` however often it comes | a repeat of one, `repeated-entry` | `vectors::every_default_case` (`P11-unknown-repeated`) |
| `crates/pneuma-place/src/types.rs` | every entry read counts as seen | only an accepted one | `vectors::every_default_case` (`P11-overlapping-repeated`) |

`tools/hand_mutants.py placement` killed the first five on 2026-12-07 at F3.1, all eight on 2026-12-07 at F3.7, and the last two on 2026-12-07 in the review's fixes.

Foundation step F3.3f adds three more on the place set's type list, so that each of its four lists has a change, each named `placement: ...` against the same pin ([decide.md](decide.md), section 8.4); `tools/hand_mutants.py placement` killed them on 2026-12-07:

| File | Text | Replacement | Test that must fail |
|---|---|---|---|
| `rules/place.toml` | `text_parts` with `text` | with `tool-use` too | `vectors::the_draft_is_the_place_sets_list` |
| `rules/place.toml` | `images_parts` with `image/*` | with `audio/*` too | `vectors::the_draft_is_the_place_sets_list` |
| `rules/place.toml` | `sound_parts` with `audio/*` | with `image/*` too | `vectors::the_draft_is_the_place_sets_list` |

### cargo-mutants

`cargo mutants -p pneuma-place` with `.cargo/mutants.toml`, before the crate lands. F3.1 ran it over the whole crate, as the mutants workflow runs every crate each night. The first run tested 105 mutants and missed one: `TypeList::mode_of` returning `None`, which no test then read directly. `vectors::the_draft_gives_each_entry_its_mode` now reads it for a part of each kind and for three parts no entry lists; a rerun over `types.rs` caught or found unviable all 21 of its mutants. The second run, on 2026-12-07, with cargo-mutants 27.1.0, in under two minutes, tested 105 mutants: 90 caught, 15 unviable, none missed. F3.7 ran it again over the whole crate, overlap bands included, on 2026-12-07 with cargo-mutants 27.1.0, in under three minutes; that run is the table's row. It missed none of the 47 mutants in `bands.rs`. `.cargo/mutants.toml` excludes none of this crate's mutants, and the 18 unviable ones do not compile; three of them are `bands.rs`'s, which return a default `Band`, a type with no default.

| Crate | Mutants | Excluded | Caught | Unviable | Missed | Timed out |
|---|---|---|---|---|---|---|
| `pneuma-place` | 152 | 0 | 134 | 18 | 0 | 0 |

## How this was checked

- `python3 tools/make_place_vectors.py` asserts everything the Files table lists and writes 426 cases in four files, in a few seconds, most of them in section 6's order checks, which follow foundation 2.5's shuffle rule.
- `tools/ref/tests/test_place.py` checks the reference's pieces at their edges, the generator's build, and that each contract check fails on a planted mistake.
- DSS was compared once, by hand, as section 9 records.
- F3.7: the crate's tests read every one of the 69 band cases, recount the "same as" pair from its record sets, and check every `without` outcome and every refusal; `tests/contract.rs` checks section 5.3's table, the Band error table and the band rules' Ablation rows; `tests/props.rs` runs the bands' properties. `tools/hand_mutants.py placement` and `cargo mutants -p pneuma-place` ran again as "Mutants" records.
- F3.1: the crate's tests read every case of the three files and check every `without` outcome; `tests/contract.rs` checks section 1.1's table and the Ablation and Code tables against the crate's `ALL` lists and errors; `tests/props.rs` runs section 6's properties; `tests/shipped.rs` runs section 7's guard over the workspace and over a planted file. `tools/hand_mutants.py placement` and `cargo mutants -p pneuma-place` ran as "Mutants" records.
- The review's fixes, on 2026-12-07: `tests/shipped.rs` runs section 7's guard over planted text with each other name for `Open` and over a planted copy of `crates/pneuma-walks/src/check.rs`, and checks that the `clippy.toml` files list `Open::new` and `Open::parse`. By hand, a module planted in `pneuma-place` that built open sets through a renamed import, a qualified path, a type alias, `Self::new` and a method value was refused by clippy at each of the five, and by the guard. Two P11 cases and two hand mutants hold the order of a type list's problems. The generator's order checks follow foundation 2.5's shuffle rule. The crate's source did not change, so cargo-mutants did not run again.
- The milestone review of F3, on 2026-12-08: two of its findings were in this contract's text. This section gave the generator's run time from before its order checks followed foundation 2.5's shuffle rule (`7aca702`), and reading 20 gave as its reason that no shipped code calls the crate, which stopped being true when F3.3's `pneuma-decide` began to call `default_place` (`00eff07`). The guard itself still holds, and `tests/shipped.rs` passes. The crate, its reference and its vectors did not change, so neither the hand list nor cargo-mutants ran again.
- The recheck of those fixes, on 2026-12-09: the module comment of `tests/shipped.rs` still gave the old reason, that no shipped code calls the crate. It now gives reading 20's (`65e8831`). Only the comment changed, so the guard's five tests pass as before and cargo-mutants over the change found no mutant to test.

## Readings

Reading 1 is question 21's of foundation section 12, taken as a default under the owner's approval of recommended defaults (2026-12-05) on 2026-12-07 at F3.1, where this contract relies on it (`docs/decisions.md`); the owner may change it before the first vault. The others are this contract's own.

1. **Several modes** (question 21). Design 3 says a turn with more than one mode "gets an open blend covering them, or else the first mode in block order, with the rest in 'also'", but not which blend when several are open. Reading: the smallest open pair or trio covering every mode of the turn, then the lowest block; else the first mode in block order with the rest in "also" (section 2.2). Default taken on 2026-12-07 at F3.1 under the owner's approval of recommended defaults (2026-12-05); the owner may change it before the first vault.
2. **The smallest is the lowest.** Reading: one comparison, the lowest open block holding every mode, since block order puts the modes, then the pairs, then the trios; the generator asserts that it always picks a smallest one ("Claims"). With design 8's prerequisite, a trio is open only with its pairs, so a turn in two modes always lands in a pair.
3. **One mode.** Reading: the search includes the modes, always open, so a record in one mode is placed in that mode, and an open pair or trio that holds it is never chosen for it (`P9-mode-beside-its-open-pair`).
4. **Part kinds.** Design 3 names text, tool use, attachments and "test output inside a tool call". Reading: four kinds, `text`, `tool-use`, `tool-result` and `attachment` (section 1.1); the first three are named by kind and never read by a media type they declare, so test output and an image a tool returns stay Actions (P2).
5. **A declared media type.** Design 3 says "declared image/*" without a grammar. Reading: RFC 6838's restricted names, with RFC 9110's parameters after `;` and its trailing whitespace dropped, compared in ASCII lowercase; anything else gives no mode (section 1.2). Reading the type's start, as DSS does, would give Images to `imagex/png` (`P4-type-prefix`).
6. **Unlisted types give no mode.** DSS gives Text to any attachment not image or audio. Reading: a part no entry lists gives no mode, so a PDF beside a tool use is placed in Actions alone (`P3-pdf-beside-tool-use`), and only a record with no mode at all falls back.
7. **The fallback.** Design 3 gives no place for a record none of whose parts gives a mode. Reading: Text, the crate's constant `FALLBACK`, as DSS defaults turns and unknown records; the place set has no parameter for it (reason.md, reading 41), so F3.3a may move it into the set.
8. **The type list's form.** Reading: one enum-list parameter per mode, named `<mode>_parts`, whose entries are kind names or `<type>/*` or `<type>/<subtype>` in lowercase; the crate takes the lists keyed by mode. A Motion or Measurements list is allowed, since design 12, item 11 asks whether a later version should read listed formats; the vectors try one under a synthetic list (P10).
9. **Refusing a type list.** Reading: every problem, each entry at most one, in reading order (section 1.3), so a list is refused whole and its first problem never hides the others. An overlap is refused rather than ordered: the place set keeps an enum list's values as a set, without order ([reason.md](reason.md), section 1.3), so a list the crate accepts must give the same modes whatever order its entries come in, and it does.
10. **Removing a type rule.** Reading: section 2.3's table. Each removal keeps the other seven; without `lowest-block`, a candidate is chosen only when it is the one open block holding the modes, so the removal changes only cases with two or more.
11. **Without the fallback.** Reading: `default_place_without` returns `None` for a record none of whose parts gives a mode, since no other place follows from the rule; `default_place` always returns a place.
12. **"Also" entries.** Reading: a default's "also" entries are modes in block order, never the place, never repeated; an empty list is written `[]`.
13. **A default is never a kind.** Reading: kinds are opened by the person in phase 3 and refine a category's meaning, which a declared type cannot show; the default reads only blocks, and open kinds change nothing (P9).
14. **Evidencing through kinds and entries.** Design 3 says a mode is evidenced when it is the place, part of its blend or an "also" entry. Reading: a kind's modes are its top block's, and an "also" entry evidences its top block's modes whatever it is, as recall's "includes mode M" divides by the adaptation of any pair or trio containing M.
15. **Unmet, together.** Design 8 says a record is unmet "when its 'also' modes have no open pair or trio". Reading: the record's modes, its place's and its "also" modes not opposite them, must be held together by one open pair or trio; two pairs that each hold a part do not meet them (`P24-two-also-both-pairs-open`). A pair or trio is what would place the record in one category.
16. **"Also" modes opposite each other.** Design 8 leaves out "also" modes opposite the place, "since no pair or trio can hold both". Reading: the same reason leaves out any record whose modes no pair or trio can hold, two "also" modes opposite each other or four modes and more; it is never unmet (P25, P34).
17. **Uncovered at a category with kinds.** Design 8: "a category that has kinds but fits none of them". Reading: its place has an open kind one slot below it; a record that fits a kind sits at that kind. Kinds two slots below, kinds of other categories and kinds of an "also" entry change nothing (P28).
18. **Totals and flags.** Reading: the crate gives each record's flags and the two totals; design 8's per-category counts for the viewer's map, and "how many step 1 would count", wait for the viewer and the idle pass, which can sum the flags.
19. **Places in force.** Foundation 3.3 counts "over places in force as of a seq". Reading: the counts take each record's place in force as a `DefaultPlace`, the sketch's type, whoever placed it; which place is in force as of a seq is the place set's (F3.4).
20. **"Shipped calls pass `Open::none()`".** Reading: no shipped code builds any other open set (section 7), so every shipped call passes `Open::none()` or a copy of it; a test checks the sources, since a shipped caller such as `pneuma-decide`'s `Shipped::stored_default` takes the open set from its own caller, and no shipped code builds any set but `Open::none()`. The test also refuses every other name for `Open`, so no alias hides a builder from it, and clippy refuses `Open::new` and `Open::parse` by path in every crate but `pneuma-walks`.
21. **One copy of the draft list.** Reading: the crate holds no type list; its caller reads the place set's parameters. The vectors carry the list in every case, and `tests/vectors.rs` checks that their draft is `rules/place.toml`'s, so a change to the set fails until the vectors are rebuilt.
22. **The error type.** Reading: `thiserror` beside `pneuma-lattice` and `pneuma-walks`, as every library's error enum uses it (foundation 4.3).

Readings 23 to 31 are F3.7's, for the overlap bands. None is a question of foundation section 12, so none is in `docs/decisions.md`; design 12, item 4 leaves the bands' calibration and the parent share of a pair or trio to phase 2.

23. **Counts, one parent per call.** Foundation 3.3's sketch reads `c`, a parent `Cover` and the siblings' `Cover`s. Design 8 gives a pair two parents and a trio three, and leaves open whether each parent's share counts in turn or their union's (design 12, item 4). Reading: `bands` reads counts only and one parent cover per call, so either answer is the caller's: a union is one cover, and "each in turn" is one call per parent. Which records a cover counts, and whether a parent holds all of C, are the caller's too; `bands` reads only the shared count, so C need not lie inside the parent (`P35-parent-candidate-not-inside`).
24. **Counts no sets can have.** The plan is silent on a cover sharing more records than it holds or than C holds. Reading: `bands` refuses it rather than read it, since a band from such counts would be a checked fact about no sets. `shared-above-size` is checked before `shared-above-candidate`, each over every cover, so the refusal is the same whatever the siblings' order (P45). A refusal is a `BandError`, so `bands` returns `Result<Vec<Band>, BandError>` where the sketch returns `Vec<Band>`; it is apart from `PlaceError`, which refuses a type list's entries.
25. **Empty sets.** Design 8's comparisons hold or fail by default when a count is 0. Reading: an empty candidate holds no band, since it has no records to compare and step 1 never makes one eligible; 4/5 or more of an empty set is never reached, so C never covers 4/5 of an empty parent or sibling; and an empty sibling shares nothing, so C is exclusive of it (section 5.4). The first and second are `BandRule`s, so removing either changes a case.
26. **No siblings.** Reading: with no siblings, "C and every sibling share 1/5 or less" holds, so `exclusive` holds: the first pair proposed has nothing to overlap (`P38-no-siblings`). Whether the definition agrees stays with the person.
27. **Integers.** Reading: counts are `u64`, as the sketch has them, and the crate multiplies them as `u128`, since 5 × a count can pass 2^64 (P44). The vectors write counts as decimal strings, as every count is (foundation 2.2).
28. **A sibling inside C.** Design 8 suggests nothing when "4/5 of a sibling lies in C but not the other way round", and design 12, item 4 asks whether to suggest anything then. Reading: the sketch's four bands stay four; such a sibling holds no band and stops `exclusive` (P40), and the phase 2 set can read it from the covers, which hold both shares. Making it a band of its own is phase 2's seam.
29. **Order and indices.** The sketch's `SameAs(usize)` and `RefinementOf(usize)` name a sibling by its index. Reading: the index is the sibling's place in the list passed in, from 0; the result is in section 5.3's order, then sibling order, each band once; and "sibling order never changes the result" means that any order gives the same bands, each index moved with its sibling (P46), and the same refusal.
30. **The thresholds.** Design 8's bands are "starting" and "uncalibrated", and design 12, item 4 calibrates them on real overlaps in phase 2. Reading: 4/5 and 1/5 are the crate's constants, not parameters; phase 2 may move them into the distinctness set's parameters as a new rule version. A hand mutant moves each by one.
31. **The band rules.** Foundation 2.5 asks for removal of every rule-like part. Reading: `BandRule::ALL` holds the four starting bands and reading 25's two empty-set rules (section 5.6); the comparisons inside a band are covered by its boundary vectors, the hand mutants and cargo-mutants.

## Done when

- `python3 tools/make_place_vectors.py --check` passes, so the vectors match this contract, every case id above has a vector case, and section 1.1's table, section 5.3's, "Ablation" and "Conformance" match the reference.
- F3.1: the crate's tests pass against every case of the three files, the draft list is the place set's, and the guard of section 7 passes.
- F3.1: every part in "Ablation" changes its case when removed, every hand mutant fails its test, and `cargo mutants -p pneuma-place` finds no missed or timed-out mutant apart from those `.cargo/mutants.toml` excludes with a reason.
- F3.7: `bands.json` passes in Python and Rust, the "same as" pair included; sibling order never changes the result; every band rule changes its case when removed, every hand mutant fails its test, and `cargo mutants -p pneuma-place` finds no missed or timed-out mutant apart from those `.cargo/mutants.toml` excludes with a reason.
- Every reading has a default, and question 21's is in `docs/decisions.md`.
