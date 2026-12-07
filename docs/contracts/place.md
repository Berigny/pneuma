# Place: contract

This contract fixes design 3's placement in plain code (foundation section 3.3, `pneuma-place`): which mode each declared part of a turn gives under the type list, a record's default place and its "also" entries, which modes a place evidences, and the unmet pair and uncovered counts over places in force. It implements design 3 ("Modes, in block order", "Pairs and trios", "Who picks the place") and design 8 ("Step 1: eligibility", "The uncovered count"), with question 21's default (foundation section 12). The crate built on it is `pneuma-place` (F3.1); design 8's overlap bands are F3.7's and will be added to this contract then. It changes nothing in the design; where the two disagree, the design wins and this contract is wrong.

**Sources.** Design sections 2 (the plain aliases), 3 ("Modes, in block order", "Pairs and trios", "Kinds", "What a record carries", "Who picks the place"), 8 ("Step 1: eligibility", "The uncovered count"), 9 ("What it decides") and 12 (item 11); foundation sections 1.2 (integers), 2.2 (vectors), 2.5 (removal), 3.2 (dependencies), 3.3 (`pneuma-place`), 5 (the crate's row of the test table), 7.1 (F3.1), 11 (`Open` from logged decisions waits for phase 2) and 12 (question 21); `docs/decisions.md`, "Defaults taken" of 2026-12-07 (question 21); [reason.md](reason.md), section 9 and reading 41 (the place set and its type list); `crates/pneuma-walks/src/check.rs` (`Open`). DSS `apps/backend/backend/kernel/macro_lattice.py` (`resolve_macro_cube`) and `apps/backend/backend/fieldx_kernel/informational_unit.py` are compared once, by hand (section 8); DSS is a source of test shapes, never of code.

**Files.**

| Path | What it holds |
|---|---|
| `tools/make_place_vectors.py` | The generator. Before it writes anything it asserts every claim in "Claims": design 3's twelve pairs and eight trios, that the lowest open block holding a set of modes is always a smallest one, and that the place set's type list in `rules/place.toml` gives no default in Motion or Measurements; then section 5's properties over every case and 2,000 seeded random records, that removing any type rule or count rule changes some case, and that every error code is some case's. Through `contract_checks`, `--check` also fails when section 1.1's table, the Ablation table or the Code table differs from the reference. |
| `tools/ref/place.py` | The reference: declared media types, the type list and its refusals, the default place with its `without` seam, evidencing, and the unmet and uncovered flags and totals with theirs. Standard library only; the modes, pairs and trios are written from design 3's lists, not read from the crate. |
| `tools/ref/tests/test_place.py` | Its unit tests, and the generator's contract checks against planted mistakes. |
| `spikes/vectors/place/defaults.json` | P1-P12: a record's parts, an open set and a type list; the default place and its "also" entries, the place without each type rule that changes it, or the type list's refusal. |
| `spikes/vectors/place/evidences.json` | P13-P19: a place and its "also" entries; the modes it evidences. |
| `spikes/vectors/place/counts.json` | P20-P34: places in force and an open set; each record's unmet and uncovered flags, the two totals, and the same without each count rule that changes them. |
| `crates/pneuma-place/` | The crate (F3.1): section 9's shape, with `pneuma-lattice`, `pneuma-walks` and `thiserror` as its only normal dependencies. |
| `crates/pneuma-place/tests/vectors.rs` | Every case of the three files through the crate, each `without` outcome included; that the vectors' draft list is the place set's parameters, and that each of its entries gives its mode through `TypeList::mode_of`. |
| `crates/pneuma-place/tests/contract.rs` | Section 1.1's table, the Ablation and Code tables against the crate's `ALL` lists, removal of every rule, and the claim that the draft list reaches only four modes, through the crate. |
| `crates/pneuma-place/tests/props.rs` | Section 5's properties with `proptest`. |
| `crates/pneuma-place/tests/shipped.rs` | Section 6's guard: shipped code builds an `Open` only with `Open::none()`. |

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

A default place is a mode, a pair or a trio, never a kind (reading 13; P9). Its "also" entries are modes, never the place, never repeated (reading 12). The default is stored with the capture (design 3), so this rule runs once per record, at capture, with the open set then in force; shipped code passes `Open::none()` (section 6).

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

A record evidences a mode when the mode is its place, part of its place's pair or trio, or one of its "also" entries (design 3). A kind's modes are its top block's, and an "also" entry that is a pair, a trio or a kind evidences its top block's modes too, as recall's "includes mode M" reads the care of a pair or trio containing M (reading 14). Design 8 counts records that evidence modes toward a new pair or trio.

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

## 5. Properties

The generator asserts these over every case and, for the counts, over 2,000 seeded random records; `tests/props.rs` checks them with `proptest`, 512 cases each, and adds that an accepted type list gives the same modes whatever order its entries come in (reading 9):

- The default place never depends on the order of the parts (foundation 3.3; P12).
- A default evidences every mode its parts give, and its place is open.
- Under `Open::none()`, a default is a mode, with any other modes as "also" entries.
- A default whose modes hold no two opposite ones is unmet exactly when it has two or more modes and its place is a mode.
- Adding an "also" mode opposite one of the place's modes never changes whether a record is unmet.
- An unmet record is uncovered.
- The totals never depend on the order of the records.

## 6. Open sets in shipped code

In the foundation every shipped call passes `Open::none()` (foundation 3.3, `crates/pneuma-walks/src/check.rs:17`): the core and the modes are always open, and nothing opens a pair, trio or kind before phase 2. `tests/shipped.rs` reads every Rust file under `crates/*/src/` and fails when any names an item of `Open` other than `none`, `is_open` and `always_open`, so `Open::new`, `Open::parse`, `Open::default` and any later constructor alike, or names `<Open as ...>`. Only `Open`'s own definition in `pneuma-walks` is exempt, and planted text shows the guard fails (reading 20). Tests build other open sets synthetically, as these vectors do.

## 7. What `pneuma-place` does not decide

- **Which place is in force** for a record as of a seq: the place set (F3.4), from the default, a model's claims and the person's (design 9).
- **Opening a category**, and so the open set: the person, in phase 2 (design 8).
- **Where the type list comes from**: the place set's parameters, read by the caller (reading 21).

## 8. The comparison with DSS

Done once, by hand, on 2026-12-07, at DSS commit `8025209cf3687068564de5b7e7c9351167d1b480`. DSS is not in this repository or its CI, so no committed test reads it.

- **`resolve_macro_cube`** (`apps/backend/backend/kernel/macro_lattice.py:442-484`) finds the pair of two modes from the positions their coordinates share, so it can only return one of three pairs. It is right for Images+Sound, Text+Sound and Text+Images and wrong for the other nine (Images+Actions gives Images+Sound, for one), as design 3 says. This contract reads pairs and trios from design 3's lists instead.
- **DSS's defaults** (`apps/backend/backend/fieldx_kernel/informational_unit.py:247-266`): an attachment whose declared type starts with `image` gives Images, one starting with `audio` Sound, any other Text; an event record gives Actions; turns and unknown records Text. This contract keeps Images and Sound, reads the whole media type rather than its start (`P4-type-prefix`), gives Actions to tool use and its result rather than to event records (design 3), and gives other attachments no mode (reading 6).

## 9. The crate's shape

The crate as F3.1 builds it (foundation 3.3, with readings 10, 11, 19 and 22). Every enum has `ALL` in the order above and a `name` as the vectors and tables write it; `PlaceError` has `code`, its conformance code. The crate denies floats, the disallowed methods and types of its `clippy.toml` and printing at its root, as the other pure crates do.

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
| P11 | Type lists with an unknown entry (`attachment`, `Image/*`, `image`, `image/`, `*/*`, `image/**`, empty, a leading space, a parameter), a repeated one (in one list, across two, a kind), an overlapping one (in one list, each order across two), and one with every problem | Refused with every problem in reading order: `unknown-entry`, `repeated-entry`, `overlapping-entry` |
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

## Claims

Every number the design quotes for this part, recomputed by the generator.

| Claim (design 3 unless named) | Recomputed | Verdict |
|---|---|---|
| Twelve pairs, each two modes that are not opposite | design 3's twelve are exactly the 15 two-mode sets less the 3 opposite ones | Confirmed |
| Eight trios, each one mode from each opposite pair | the 2 × 2 × 2 sets are exactly design 3's eight | Confirmed |
| Mode b is opposite mode b + 3, and opposites are never blended | no pair or trio holds two opposite modes | Confirmed |
| "The smallest open pair or trio covering every mode, then the lowest block" (foundation 12, question 21) | over every set of one to three modes and every open set of the blocks holding it, the lowest open block holding it is a smallest one | Confirmed: block order already puts modes, then pairs, then trios (reading 2) |
| DSS's `resolve_macro_cube` returns the wrong pair for 9 of the 12 | by hand (section 8): right only for Images+Sound, Text+Sound and Text+Images | Confirmed |
| No default gives Motion or Measurements; defaults reach only Text, Images, Sound and Actions (design 8) | under the draft list no part of any kind or media type gives either; with design 8's prerequisite that a trio opens only after its three pairs, every default over every open set evidences exactly the modes its parts give, in blocks 1, 2, 3, 6, 7, 8, 11, 12, 15, 19 and 20 | Confirmed, given the prerequisite: with trio 22 open and pair 12 not, Text with Actions would be placed in a trio holding Measurements (`P7-text-actions-open-22`) |

## Conformance

- **Files and envelope.** Each file under `spikes/vectors/place/` follows the envelope in [README.md](README.md). A part is `{kind}` or `{kind, media_type}`; a type list is an object from list names (`text_parts` to `actions_parts`) to lists of entries; an open set is a list of addresses; a place is `{place, also}`, each an address.
  - `defaults.json`: `{parts, open, types}` to `{place, also}`, with `without` naming each type rule whose removal changes the result and the result then (`null` without `fallback`); or `{types}` to `{refused: [{problem, list, entry}]}`, every problem in reading order.
  - `evidences.json`: `{place, also}` to `{modes}`, in block order.
  - `counts.json`: `{places, open}` to `{unmet, uncovered, unmet_pair_count, uncovered_count}`, the first two one flag per record in input order, with `without` naming each count rule whose removal changes any of the four and all four then.
- **Error codes.** `PlaceError::ALL`, in this order. A refusal is an outcome with every problem, so the cases carry it under `expect`, never `error`.

| Code | Meaning | A case that gives it |
|---|---|---|
| `unknown-entry` | an entry that is no part kind but `attachment`, no `<type>/*` and no `<type>/<subtype>` in lowercase | `P11-unknown-attachment` |
| `repeated-entry` | an entry whose text came earlier, in its list or another | `P11-repeated-same-list` |
| `overlapping-entry` | an exact entry under a wildcard read earlier, or a wildcard over an exact entry read earlier | `P11-overlapping-same-list` |

- **Decimal members.** None besides the envelope's: the two totals end in `_count`.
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

## Mutants

### Hand list

Changes that removal cannot make, each with the test that must fail (foundation 2.5). F3.1 adds these to `tools/hand_mutants.toml`, named `placement: ...`:

| File | Text | Replacement | Test that must fail |
|---|---|---|---|
| `crates/pneuma-place/src/place.rs` | the fallback, `Mode::Text` | `Mode::Images` | `vectors::every_default_case` (`P6-no-parts`) |
| `crates/pneuma-place/src/place.rs` | the lowest candidate, `holding.iter().min()` | the highest, `.max()` | `vectors::every_default_case` (`P7-text-actions-open-12-20`) |
| `crates/pneuma-place/src/media.rs` | the type kept in lowercase | as written | `vectors::every_default_case` (`P4-upper`) |
| `crates/pneuma-place/src/media.rs` | trailing spaces and tabs dropped | trailing spaces only | `vectors::every_default_case` (`P4-trailing-tab`) |
| `rules/place.toml` | `actions_parts` with `tool-result` | without it | `vectors::the_draft_is_the_place_sets_list` |

`tools/hand_mutants.py placement` killed all five on 2026-12-07.

### cargo-mutants

`cargo mutants -p pneuma-place` with `.cargo/mutants.toml`, before the crate lands. F3.1 ran it over the whole crate, as the mutants workflow runs every crate each night. The first run tested 105 mutants and missed one: `TypeList::mode_of` returning `None`, which no test then read directly. `vectors::the_draft_gives_each_entry_its_mode` now reads it for a part of each kind and for three parts no entry lists; a rerun over `types.rs` caught or found unviable all 21 of its mutants. The second run, on 2026-12-07, with cargo-mutants 27.1.0, in under two minutes, over the crate as it lands, is the table's row. `.cargo/mutants.toml` excludes none of this crate's mutants, and the 15 unviable ones do not compile.

| Crate | Mutants | Excluded | Caught | Unviable | Missed | Timed out |
|---|---|---|---|---|---|---|
| `pneuma-place` | 105 | 0 | 90 | 15 | 0 | 0 |

## How this was checked

- `python3 tools/make_place_vectors.py` asserts everything the Files table lists and writes 355 cases in three files, in under a second.
- `tools/ref/tests/test_place.py` checks the reference's pieces at their edges, the generator's build, and that each contract check fails on a planted mistake.
- DSS was compared once, by hand, as section 8 records.
- F3.1: the crate's tests read every case of the three files and check every `without` outcome; `tests/contract.rs` checks section 1.1's table and the Ablation and Code tables against the crate's `ALL` lists and errors; `tests/props.rs` runs section 5's properties; `tests/shipped.rs` runs section 6's guard over the workspace and over a planted file. `tools/hand_mutants.py placement` and `cargo mutants -p pneuma-place` ran as "Mutants" records.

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
14. **Evidencing through kinds and entries.** Design 3 says a mode is evidenced when it is the place, part of its blend or an "also" entry. Reading: a kind's modes are its top block's, and an "also" entry evidences its top block's modes whatever it is, as recall's "includes mode M" divides by the care of any pair or trio containing M.
15. **Unmet, together.** Design 8 says a record is unmet "when its 'also' modes have no open pair or trio". Reading: the record's modes, its place's and its "also" modes not opposite them, must be held together by one open pair or trio; two pairs that each hold a part do not meet them (`P24-two-also-both-pairs-open`). A pair or trio is what would place the record in one category.
16. **"Also" modes opposite each other.** Design 8 leaves out "also" modes opposite the place, "since no pair or trio can hold both". Reading: the same reason leaves out any record whose modes no pair or trio can hold, two "also" modes opposite each other or four modes and more; it is never unmet (P25, P34).
17. **Uncovered at a category with kinds.** Design 8: "a category that has kinds but fits none of them". Reading: its place has an open kind one slot below it; a record that fits a kind sits at that kind. Kinds two slots below, kinds of other categories and kinds of an "also" entry change nothing (P28).
18. **Totals and flags.** Reading: the crate gives each record's flags and the two totals; design 8's per-category counts for the viewer's map, and "how many step 1 would count", wait for the viewer and the idle pass, which can sum the flags.
19. **Places in force.** Foundation 3.3 counts "over places in force as of a seq". Reading: the counts take each record's place in force as a `DefaultPlace`, the sketch's type, whoever placed it; which place is in force as of a seq is the place set's (F3.4).
20. **"Shipped calls pass `Open::none()`".** Reading: no shipped code builds any other open set (section 6), so every shipped call passes `Open::none()` or a copy of it; a test checks the sources, since no shipped code calls the crate yet.
21. **One copy of the draft list.** Reading: the crate holds no type list; its caller reads the place set's parameters. The vectors carry the list in every case, and `tests/vectors.rs` checks that their draft is `rules/place.toml`'s, so a change to the set fails until the vectors are rebuilt.
22. **The error type.** Reading: `thiserror` beside `pneuma-lattice` and `pneuma-walks`, as every library's error enum uses it (foundation 4.3).

## Done when

- `python3 tools/make_place_vectors.py --check` passes, so the vectors match this contract, every case id above has a vector case, and section 1.1's table, "Ablation" and "Conformance" match the reference.
- F3.1: the crate's tests pass against every case of the three files, the draft list is the place set's, and the guard of section 6 passes.
- F3.1: every part in "Ablation" changes its case when removed, every hand mutant fails its test, and `cargo mutants -p pneuma-place` finds no missed or timed-out mutant apart from those `.cargo/mutants.toml` excludes with a reason.
- Every reading has a default, and question 21's is in `docs/decisions.md`.
