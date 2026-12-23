# Spike: codes and walks

Phase 0's "Codes and walks" item (design section 10), written as a spec that tests can be built from. It fixes the lattice and kinds dictionaries, how a record's codes are derived and read, the movement rules as checks with reasons, shared depth, and the round trip of a long code. Section 7 lists every place where the design was unclear and the reading taken here. This note changes nothing in the design; where the two disagree, the design wins and this note is wrong.

**Sources.** Design sections 3 (categories and primes), 4 (movement rules), 5 (constraint and adaptation items), 7 (queries and shared depth), 10 and 12; decision D5 of 2026-12-05; CER's `spec/coordinate-0.md` at commit `015d60cd31265d56bf155ece4e653e0afcad8ed5`, called coordinate/0 below. "Design 3" means design section 3. Each rule names the design section it comes from.

**Files.**

| Path | What it holds |
|---|---|
| `tools/make_codes_walks_vectors.py` | The generator: this note's rules in Python, standard library only. `--check` fails if the committed vectors differ from a fresh run. Both modes also check its dictionaries against the evidence store's coordinate/0 vectors, kept under `evidence/test-vectors/coordinate/`. It asserts every number in section 2.5 before it writes anything. It owns the files directly in `spikes/vectors/` and those in `dictionaries/`, and its `--check` leaves other folders there to their own generators (`tools/vectors.toml`). |
| `spikes/vectors/dictionaries/pneuma-lattice-0.json` | The lattice dictionary. |
| `spikes/vectors/dictionaries/pneuma-kinds-b12-0.json`, `pneuma-kinds-b12-s3-0.json` | Two kinds dictionaries, as samples. |
| `spikes/vectors/lattice.json` | The 270 primes, the ten positions, the 27 blocks, the 74 lattice routes, and the profile and id of all 703 dictionaries. |
| `spikes/vectors/coordinate.json` | encode, decode and divides cases over these dictionaries, in the shapes of CER's own vector files. |
| `spikes/vectors/records.json` | Records, their derived walks and their codes. |
| `spikes/vectors/claims.json` | The design's worked numbers, recomputed, each confirmed or wrong. |
| `spikes/vectors/walks.json` | 115 walks with their verdicts, including every row of design 4's table. |
| `spikes/vectors/queries.json` | Design 3's four queries over the records. |
| `spikes/vectors/shared-depth.json` | Path rules, sample pairs, counts and a digest of the depth of every pair; under `path_number`, each path's number and a place's range (section 4.1); under `steps`, the steps between two paths (section 4.2). |
| `spikes/vectors/round-trip.json` | The 194-bit code in an MCP message, an export file and the double it must never become. |

Every code in these files is a JSON string. Primes are JSON numbers, as in coordinate/0 dictionaries.

## 0. Notation

- **P[n]** is the prime at index n, counting from P[0] = 2 (design 3, "Blocks of ten primes").
- **Positions.** Block b, position i holds P[10b + i]. Position 0 is constraint, 1 is adaptation (together the centre), 2 to 5 are write-path nodes 0 to 3, 6 to 9 are read-path nodes 4 to 7 (design 3). So node k is position k + 2.
- **Node types** (design 2, 4). Rest nodes are 0, 2, 4 and 6; step nodes are 1 and 5; exit nodes are 3 and 7. The write path is nodes 0 to 3, the read path 4 to 7.
- **Paths.** A place is a path of one to three slots: (x1) for a mode, pair or trio, (x1, x2) for a kind of it, (x1, x2, x3) for a kind of that kind, with x1 in 1 to 26 and x2, x3 in 1 to 26 (design 3, "Kinds"; design 7). The core is block 0 and is never a place.
- **Category address.** A path written as text: `b12` for (12), `b12-s3` for (12, 3), `b12-s3-s5` for (12, 3, 5); the core is `b0`. In full: `b` and a block number 0 to 26, then zero, one or two of `-s` and a slot number 1 to 26, numbers in decimal without leading zeros, nothing else (no kinds under `b0`). The whole string must match: no trailing newline, ASCII digits only. This is the same spelling as the parent part of a kinds profile id (`pneuma-kinds-b12-s3/0` holds the kinds of `b12-s3`).
- **Step.** One position of one category: the address, `.p` and the position digit, such as `b1.p2` (Text's node 0) or `b12-s3.p2` (node 0 of kind 3 of Text+Actions). A step names its dictionary, facet and prime:

  | Category | Dictionary | Facet | Prime |
  |---|---|---|---|
  | `bN` | `pneuma-lattice/0` | `bN.p<i>` | P[10N + i] |
  | `<parent>-sM` | `pneuma-kinds-<parent>/0` | `sM.p<i>` | P[10M + i] |

  For a lattice category the step text is its facet id. A prime alone names a step only in the lattice, where primes are unique; kinds dictionaries reuse primes, so walks that reach a kind are written as steps (section 7, item 9).

## 1. The dictionaries

### 1.1 Primes

The lattice uses the first 270 primes, P[0] = 2 to P[269] = 1733 (design 3). The next prime, 1741, is in no pneuma dictionary. The generator builds them by trial division and asserts the count, the ends and every prime design 3 quotes (31, 37, 41, 53, 661, 673, 677, 883 and the mode table). Confirmed.

Blocks 0 to 6 hold P[0] to P[69] = 349, the same 70 primes as CER's `kernel/2` dictionary with other meanings (design 3). The generator checks this against the `kernel-2` vector kept with the evidence store under `evidence/`. Confirmed.

### 1.2 Positions

| Position | Meaning | Core prime | Core step (design 3) |
|---|---|---|---|
| 0 | Constraint | 2 | A constraint item exists |
| 1 | Adaptation | 3 | A adaptation item exists |
| 2 | Node 0, rest | 5 | Arrival |
| 3 | Node 1, step | 7 | Draws on a record |
| 4 | Node 2, rest | 11 | Source verified |
| 5 | Node 3, exit | 13 | Write step |
| 6 | Node 4, rest | 17 | Query posed |
| 7 | Node 5, step | 19 | Chosen by the index |
| 8 | Node 6, rest | 23 | Quoted with source |
| 9 | Node 7, exit | 29 | Returned |

### 1.3 Blocks

Block order is design 3's: 0 the core, 1 to 6 the modes, 7 to 18 the pairs, 19 to 26 the trios. Mode b is opposite mode b + 3 (Text and Motion, Images and Measurements, Sound and Actions); a pair joins two modes that are not opposite, and a trio holds one mode from each opposite pair (design 3, "Modes"). The generator asserts that the lists below are exactly the 12 such pairs and the 8 such trios, and that every pair inside a trio is one of the 12.

| Block | Category | Type | Constraint | Adaptation | Node 0 | Node 3 | Node 7 |
|---|---|---|---|---|---|---|---|
| 0 | Core | core | 2 | 3 | 5 | 13 | 29 |
| 1 | Text | mode | 31 | 37 | 41 | 53 | 71 |
| 2 | Images | mode | 73 | 79 | 83 | 101 | 113 |
| 3 | Sound | mode | 127 | 131 | 137 | 151 | 173 |
| 4 | Motion | mode | 179 | 181 | 191 | 199 | 229 |
| 5 | Measurements | mode | 233 | 239 | 241 | 263 | 281 |
| 6 | Actions | mode | 283 | 293 | 307 | 317 | 349 |
| 7 | Images+Sound | pair | 353 | 359 | 367 | 383 | 409 |
| 8 | Images+Actions | pair | 419 | 421 | 431 | 443 | 463 |
| 9 | Sound+Measurements | pair | 467 | 479 | 487 | 503 | 541 |
| 10 | Measurements+Actions | pair | 547 | 557 | 563 | 577 | 601 |
| 11 | Text+Sound | pair | 607 | 613 | 617 | 641 | 659 |
| 12 | Text+Actions | pair | 661 | 673 | 677 | 701 | 733 |
| 13 | Sound+Motion | pair | 739 | 743 | 751 | 769 | 809 |
| 14 | Motion+Actions | pair | 811 | 821 | 823 | 839 | 863 |
| 15 | Text+Images | pair | 877 | 881 | 883 | 911 | 941 |
| 16 | Text+Measurements | pair | 947 | 953 | 967 | 983 | 1013 |
| 17 | Images+Motion | pair | 1019 | 1021 | 1031 | 1049 | 1069 |
| 18 | Motion+Measurements | pair | 1087 | 1091 | 1093 | 1109 | 1151 |
| 19 | Text+Images+Sound | trio | 1153 | 1163 | 1171 | 1193 | 1223 |
| 20 | Text+Images+Actions | trio | 1229 | 1231 | 1237 | 1277 | 1291 |
| 21 | Text+Sound+Measurements | trio | 1297 | 1301 | 1303 | 1321 | 1373 |
| 22 | Text+Measurements+Actions | trio | 1381 | 1399 | 1409 | 1429 | 1451 |
| 23 | Images+Sound+Motion | trio | 1453 | 1459 | 1471 | 1487 | 1511 |
| 24 | Images+Motion+Actions | trio | 1523 | 1531 | 1543 | 1559 | 1583 |
| 25 | Sound+Motion+Measurements | trio | 1597 | 1601 | 1607 | 1619 | 1657 |
| 26 | Motion+Measurements+Actions | trio | 1663 | 1667 | 1669 | 1699 | 1733 |

The core and the modes are open from install; pairs and trios are closed until opened (design 3; design 10, "First slice").

### 1.4 `pneuma-lattice/0` as a coordinate/0 dictionary

Exactly these members (coordinate/0, "Dictionary"):

- `v`: `"coordinate-dictionary/0"`.
- `profile`: `"pneuma-lattice/0"` (design 12, "Name").
- `families`: one per block, `{"name": "b<N>", "values": "multiset"}` for N = 0 to 26. Every block is a `multiset` family, as in `kernel/2`, because a code repeats 2, 3, 7 and 11 (design 3; design 12, "Codes; words; kinds"; D5). The array is sorted by name in code point order, not by number: `b0, b1, b10, b11, …, b19, b2, b20, …, b26, b3, b4, …, b9`. A numeric sort fails coordinate/0's step 5d (`family-order`).
- `facets`: 270 entries `{"id": "b<N>.p<i>", "prime": P[10N + i]}`, in ascending prime order, which is block order and then position order: `b0.p0` (2) first, `b26.p9` (1733) last. Ids are neutral (design 3): the dictionary holds no names or meanings.

**Canonical form and id.** The canonical form is RFC 8785 of that object, as coordinate/0 says ("Dictionary id"): members sorted (`facets`, `families`, `profile`, `v`; inside, `id` before `prime` and `name` before `values`), no whitespace, primes as plain integers. It is 8,552 bytes and begins `{"facets":[{"id":"b0.p0","prime":2},{"id":"b0.p1","prime":3},` and ends `{"name":"b9","values":"multiset"}],"profile":"pneuma-lattice/0","v":"coordinate-dictionary/0"}`. The id is `"sha256:"` and the lowercase hex SHA-256 of those bytes:

`sha256:23f0f24b8550ac116dc3c8500d1afddf7be6414253d4938d520a44eae06f41b2`

The id is of the canonical form, never of the file: the committed file is laid out with two-space indentation and loads to the same id.

### 1.5 Kinds dictionaries

Each category that can have kinds has one dictionary for its 26 slots, laid out like the lattice (design 3, "Kinds"):

- `profile`: `pneuma-kinds-<address>/0`, where the address is the parent's: `pneuma-kinds-b12/0` for the kinds of Text+Actions, `pneuma-kinds-b12-s3/0` for the kinds under its slot 3. Each matches coordinate/0's profile pattern (a letter first, no dot).
- `families`: `s1` to `s26`, each `multiset`, in code point order (`s1, s10, …, s19, s2, s20, …, s26, s3, …, s9`).
- `facets`: `s<M>.p<i>` at P[10M + i] for M = 1 to 26: 260 facets, primes 31 to 1733.

The parents are blocks 1 to 26 and their 676 slots, so there are 702 kinds dictionaries; there are none for the core or under a third slot (section 7, item 8). All 702 differ only in `profile`, so each has its own id. `lattice.json` lists all 703 ids; the two sample files are:

| Profile | Id |
|---|---|
| `pneuma-kinds-b12/0` | `sha256:723167d5e6c3dd54ecfef836446e96b8ca6a2b4d4dd0a95ef7cd3a22debebb4d` |
| `pneuma-kinds-b12-s3/0` | `sha256:35a47b09cbd5f658e8847fcb156fef443c51157b6526e2f77d7dd05d45e2f358` |

A kinds code is read only under its own dictionary (design 3; coordinate/0, "Tagged form"). Its primes repeat the lattice's, so the same string means different things under different dictionaries: `2279269` (137 × 127 × 131) is node 0, constraint and adaptation of kind 3 under `pneuma-kinds-b12/0`, and of Sound under the lattice (`coordinate.json`, `kind-code-under-…` cases).

### 1.6 Tests

- **T1.** The lattice file, the two sample kinds files, and every kinds dictionary built in code from the rule above, load under `evidence-coordinate` at the pinned commit with the ids in `lattice.json`. A dictionary built in code and the committed file give the same id.
- **T2.** The dictionary built in code equals the rule: 270 facets, `P[10N+i]` at `bN.p<i>`, families in code point order, all `multiset`. Blocks 0 to 6 hold the 70 primes of `kernel/2`, and the lattice id differs from `kernel/2`'s.
- **T3.** The 703 ids are distinct.

## 2. Codes

A record's code is the product of the primes its walk visits (design 3; design 2, "Record code"). A code is derived, never stored in the record or part of its id (coordinate/0, "Purpose and scope").

### 2.1 The derived walk

The app derives one walk per record from stored inputs, the claims and events in force at a log position (design 3, "What a record carries"). Inputs: the place (a path), the number k of distinct verified citations (a record cited twice by one record counts once), and whether the record has at least one constraint item and at least one adaptation item (design 5). The walk, as steps:

1. **Core.** `b0.p2` (5). Then `b0.p0` (2), `b0.p1` (3). Then, min(k, 16) times, `b0.p3` (7), `b0.p4` (11), `b0.p0` (2), `b0.p1` (3). Then `b0.p5` (13).
2. **One hop** from 13 to the path's first slot x1: a mode, an open pair or an open trio. The walk never passes through a pair's modes (design 3, item 2).
3. **Ancestors the short way.** For each ancestor of the place, from x1 down: node 0, constraint, adaptation, node 3 (`.p2`, `.p0`, `.p1`, `.p5`), then a hop to the next kind's node 0 (design 3, item 3).
4. **At the place:** node 0, constraint, adaptation (`.p2`, `.p0`, `.p1`) (design 3, item 4).

**Stopped walks.** One constraint item and one adaptation item earn every centre pass. With no constraint item the walk is `b0.p2` alone (code 5); with a constraint item and no adaptation item it is `b0.p2 b0.p0` (code 10). A stopped walk is lawful; the record is written but collapsed, and the place enters the code once the missing item arrives (design 3; design 4, rows "5" and "5 2").

**Citations above 16.** The walk holds at most 16 citation loops; a record with more verified citations has the same code as one with 16 (`records.json`, `citations-over-16`). Section 7, item 6.

**Example** (`records.json`, `kind-b12-s3`): place `b12-s3`, one citation:

`b0.p2 b0.p0 b0.p1 b0.p3 b0.p4 b0.p0 b0.p1 b0.p5 | b12.p2 b12.p0 b12.p1 b12.p5 | b12-s3.p2 b12-s3.p0 b12-s3.p1`

which is the primes 5 2 3 7 11 2 3 13 677 661 673 701, then 137 127 131 in the kinds dictionary.

### 2.2 From walk to codes

Each step's facet goes into the code of the step's dictionary (design 3: "Each category's primes go into the code of the dictionary that holds it").

- **Place codes.** A record carries one code per dictionary on its place's path, in path order: the lattice code; for a place at depth 2, also a `pneuma-kinds-b<x1>/0` code; at depth 3, also a `pneuma-kinds-b<x1>-s<x2>/0` code. A stopped record carries the same set, with every kinds code `"1"` (section 7, item 11).
- **"Also" codes.** Each "also" entry gets codes as if it were the place: the whole derived walk with that entry as the place, core part included, giving one code per dictionary on its path (design 3). Section 7, item 10. The entries are a set the person sets (design 3): a repeated entry counts once and gets one set of codes.
- **Names.** Proposed here: the place's codes are named `place` and each "also" entry's codes `also-<address>`, such as `also-b6`. Within one name the profiles differ, so (profile, name) is unique per record, as coordinate/0's index rows need ("Indexing"). Section 7, item 12.
- **Code of a list of facets.** coordinate/0's `encode` of the facets, each repeated as often as the walk visits it. The order of the list does not matter.

Kinds codes are small: the largest is at most four primes of block 26's size, 43 bits. Only the lattice code grows with citations.

### 2.3 encode, decode and divides

These are coordinate/0's operations, used unchanged through `evidence-coordinate` at the pinned commit (coordinate/0, "Operations"):

- A code is a JSON string matching `^[1-9][0-9]*$` as a whole string, below 2^1024. `"1"` is the empty code.
- `encode(dictionary, facets)` errors, in order: `P_COORDINATE_UNKNOWN_FACET` (first unknown id in list order), `P_COORDINATE_CARDINALITY`, `P_COORDINATE_RANGE`. Every pneuma family is a multiset, so `P_COORDINATE_CARDINALITY` can never arise for a pneuma dictionary.
- `decode(dictionary, code)` gives `{id, exponent}` in ascending prime order. Errors, in order: `P_COORDINATE_SYNTAX` (including a JSON number), `P_COORDINATE_RANGE`, `P_COORDINATE_UNKNOWN_FACTOR`.
- `divides(dictionary, query, code)` decodes the query, then the code; the first error is the result. A query with a factor outside the dictionary is an error, never `false`.

`coordinate.json` holds 39 cases over the pneuma dictionaries in CER's vector shapes (`{name, dictionary, facets|coordinate|query, expect|error}`, with `dictionary` a profile id). Among them: the design's two worked codes; the stopped codes; the 194-bit code; `"4"` (2², the core repeats); 1741, the prime after the lattice (`P_COORDINATE_UNKNOWN_FACTOR`); a kinds facet named in the lattice and a lattice facet named in a kinds dictionary (`P_COORDINATE_UNKNOWN_FACET`); 2^1023 and 2^1024; and the JSON number 18340530 in place of a code (`P_COORDINATE_SYNTAX`).

### 2.4 Queries

Design 3's queries are divisibility tests on the code of the dictionary that holds X. "Under" and "exactly at" read the place's codes, never "also" codes. "Any of" is the query layer's, as coordinate/0 leaves it ("What coordinate/0 does not do").

| Query | Test | Code read |
|---|---|---|
| Under X | X's adaptation divides | The place's code under X's dictionary; false if the record has none |
| Exactly at X | X's node 0 divides and X's node 3 does not | The same |
| Cites at least k verified | 11^k divides | The place's lattice code |
| Includes mode M | Any of nine cares divides: M's, and those of the four pairs and four trios that contain M | The place's lattice code and each "also" entry's lattice code |

"Exactly at" works because every category a walk leaves has its node 3 in the code, and the place's does not. `queries.json` holds 34 cases with the query codes spelled out. They include: a Text+Actions record is under Text+Actions only and includes Text and Actions (design 3); a record at `b12-s3` is under `b12` and `b12-s3` and exactly at `b12-s3`, not at `b12`; a record placed in Text with "also" Actions includes Actions and is not under Actions; stopped records are under nothing and include nothing; cites at least 17 is false for every record, even one with 20 citations (section 7, item 6).

### 2.5 The design's numbers, recomputed

Each was recomputed by the generator (`claims.json`), which fails if any is wrong.

| Claim (design 3 unless noted) | Recomputed | Verdict |
|---|---|---|
| An uncited turn in Text: 5·2·3·13·41·31·37 = 18,340,530 | 18,340,530, 25 bits, and the derived walk of place `b1`, k = 0, gives it | Confirmed |
| One citation in Text+Actions: 5·2·3·7·11·2·3·13·677·661·673 = 54,263,996,366,580 | 54,263,996,366,580, 46 bits, and the derived walk gives it | Confirmed |
| Each verified citation multiplies a code by 462 | 7·11·2·3 = 462, for every block and every count from 0 to 16 | Confirmed |
| At its second citation the Text+Actions example passes 2^53 − 1 | 1 citation: 46 bits, below; 2 citations: 25,069,966,321,359,960 (55 bits), above | Confirmed |
| A Text code passes 2^64 at five citations and 2^128 at twelve | 4: 60 bits; 5: 69 bits; 11: 122 bits; 12: 131 bits | Confirmed |
| A trio-26 code passes 2^64 at three and 2^128 at ten | 2: 59 bits; 3: 68 bits; 9: 121 bits; 10: 130 bits | Confirmed |
| The largest, 16 citations in a kind of trio 26, has 194 bits | 13207292023030205732745883381584504824830361771672278794240: 194 bits, 59 digits; the largest lattice code any place can have | Confirmed |
| Primes 2 to 1733, 27 blocks, 270 facets | The first 270 primes end at 1733 | Confirmed |
| Kinds use primes 31 to 1733 | P[10] = 31 to P[269] = 1733 | Confirmed |
| Stopped codes are 5 or 10 | `b0.p2` gives 5; `b0.p2 b0.p0` gives 10 | Confirmed |
| 18,278 valid paths (design 7) | 26 + 676 + 17,576 | Confirmed |

The 194-bit code is 5 · 2^17 · 3^17 · 7^16 · 11^16 · 13 · 1669 · 1663 · 1667 · 1699: the core with 16 citations, then block 26 the short way (node 0, constraint, adaptation, node 3). A kind at depth 3 has the same lattice code; its extra slot goes into a kinds code. The ceiling is well below coordinate/0's 2^1024.

### 2.6 Tests

- **T4.** Every case in `coordinate.json` gives its `expect` or `error` through `evidence-coordinate`, compared as canonical JSON, as CER's own vectors are.
- **T5.** For every record in `records.json`, the derived walk equals `expect.walks`, the codes equal `expect.codes` (name, profile, dictionary id and coordinate), each code decodes to its `facets`, and `check` of the walk's facets against each code is ok.
- **T6.** For every path (18,278) and every k from 0 to 20, and for each of (constraint, adaptation) = (no, either), (yes, no), (yes, yes): the codes encode, decode back to the walk's facets, and stay below 2^1024; the lattice code with 16 or more citations at `b26-s26` is the largest, with 194 bits.
- **T7.** Every case in `queries.json` gives its `expect`, computed only with `divides` on decimal strings.
- **T8.** The numbers in `claims.json` are recomputed in Rust from the derived walk, not copied.

## 3. Walks and movement rules

Movement rules decide which walks are lawful. They are plain code that names a reason for each refusal, not rules of the rule engine (design 4; design 9, "What stays plain code").

### 3.1 The checker

`check_walk(steps, open, constraint, adaptation)`:

- `steps`: a list of step strings. A walk inside the lattice may also be given as a list of primes; each prime is mapped to its lattice step, and a number that is not a lattice prime is refused with `not-in-dictionary` at its index, unless an earlier step was refused first. Both forms give the same verdict.
- `open`: addresses of the open categories besides the core and the six modes, which are always open.
- `constraint`, `adaptation`: whether the record has at least one constraint item and at least one adaptation item. One of each earns every centre pass (design 3; design 4, R2).

It gives one of:

- `{"verdict": "lawful"}`;
- `{"verdict": "lawful-stopped", "missing": "constraint" | "adaptation"}`: lawful, and the walk ends just before an unearned half (section 3.4);
- `{"verdict": "refused", "at": i, "rule": "R<n>", "reason": "<code>"}`: step i (counting from 0) is the first that breaks a rule.

Every non-empty prefix of a lawful walk is lawful; the generator asserts this for every lawful case.

### 3.2 Routes (R9)

Routes join categories, inner to outer, and a hop may follow a route only to an open category (design 4, R9; design 3):

- core to every block 1 to 26 (26 routes);
- each mode to the four pairs that contain it (24);
- each pair to the two trios that contain both its modes (24);
- each block 1 to 26 to its 26 kinds, and each depth-2 kind to its 26 kinds.

| Mode | Its pairs |
|---|---|
| 1 Text | 11, 12, 15, 16 |
| 2 Images | 7, 8, 15, 17 |
| 3 Sound | 7, 9, 11, 13 |
| 4 Motion | 13, 14, 17, 18 |
| 5 Measurements | 9, 10, 16, 18 |
| 6 Actions | 8, 10, 12, 14 |

| Pair | Its trios | Pair | Its trios | Pair | Its trios |
|---|---|---|---|---|---|
| 7 | 19, 23 | 11 | 19, 21 | 15 | 19, 20 |
| 8 | 20, 24 | 12 | 20, 22 | 16 | 21, 22 |
| 9 | 21, 25 | 13 | 23, 25 | 17 | 23, 24 |
| 10 | 22, 26 | 14 | 24, 26 | 18 | 25, 26 |

No route joins two modes, a mode to a trio, two pairs, a pair to a trio it is not in, the core to a kind, two sibling kinds, or a category to a kind two levels below it. `lattice.json` lists the 74 lattice routes as `[inner, outer]`. In the lattice the outer end always has the higher primes (design 3), but a kind's primes are often lower than its parent's, so direction comes from the route, never from comparing primes.

A hop from S to T is **outward** if a route runs from S out to T, **inward** if one runs from T out to S, and has **no route** otherwise.

### 3.3 The rules, step by step

The checker reads the steps in order. It keeps the current step, the set of nodes visited since the walk last entered the current category, and, inside a centre, the rest node the pass started from. The first step that fails a check is refused, with the first check it fails in the order below; nothing after it is read.

**The first step** (design 4, R10, R9, R11):

1. Not a valid step: `not-in-dictionary` (R11).
2. Its category is not open: `closed` (R9).
3. Not node 0 (`.p2`): `not-node-0` (R10).

The walk then stands on node 0, with node 0 visited. A walk may start at node 0 of any open category; a record walk starts at the core's (section 7, item 5). The empty walk is refused at 0 with `empty` (R10).

**Every later step:**

1. Not a valid step: `not-in-dictionary` (R11).
2. The same step as the current one: `self-loop` (R11).
3. **A hop**, when its category differs from the current one (R7, R9, R10):
   1. The current position is not an exit node (node 3 or 7): `hop-not-from-exit` (R7). This includes a hop from constraint or adaptation, since a centre is not a node (R1).
   2. No route joins the two categories: `no-route` (R9).
   3. The new category is not open: `closed` (R9).
   4. The step is not node 0: `not-node-0` (R7).
   5. The hop is inward and the current category's visited set does not hold all eight nodes: `inward-before-full-round` (R7, R8).

   The walk then stands on node 0 of the new category, and the visited set is just node 0: entering starts a new round (R10). An outward hop needs no full round (R7).
4. **A move inside the category**, by the current position:

   | Current | Allowed next | Otherwise | Rule |
   |---|---|---|---|
   | Rest node (0, 2, 4, 6) | Constraint, if the record has a constraint item | `rest-node-not-to-constraint`; with no constraint item, `constraint-unearned` | R1, R2 |
   | Constraint | Adaptation, if the record has a adaptation item | `constraint-not-to-adaptation`; with no adaptation item, `adaptation-unearned` | R1, R2 |
   | Adaptation, after a pass from node 0 or 2 | Node 1 or 3 | `adaptation-not-to-odd-node` | R3 |
   | Adaptation, after a pass from node 4 or 6 | Node 5 or 7 | `adaptation-not-to-odd-node` | R3 |
   | Node 1 | Node 2 | `step-node-not-to-next` | R4 |
   | Node 5 | Node 6 | `step-node-not-to-next` | R4 |
   | Node 3 | Node 4, always; node 0 after a full round | `down-before-full-round` for node 0 without one; `no-such-move` for anything else | R5, R6 |
   | Node 7 | Node 0 after a full round | `down-before-full-round` for node 0 without one; `no-such-move` for anything else | R6 |

   The rule's move is checked before the earned half: from a rest node, a step to adaptation is `rest-node-not-to-constraint` even when the record has no constraint item. Moving to a node adds it to the visited set; a 3 to 0 or 7 to 0 move keeps the set (R10). Constraint and adaptation are never in it (R1).

A **full round** is all eight nodes, 0 to 7, in the visited set (R8). Once a stay in a category has made one, 3 to 0, 7 to 0 and inward hops stay allowed until the walk leaves.

What each rule becomes, as a testable statement:

| Rule (design 4) | Testable statement | Reasons | Vectors |
|---|---|---|---|
| R1 | From a rest node the only move is to that category's constraint, and from constraint only to adaptation. Constraint and adaptation are not nodes: they never count toward a round, and no hop leaves them. | `rest-node-not-to-constraint`, `constraint-not-to-adaptation`, `hop-not-from-exit` | `rest-node-…`, `node-2-skips-centre`, `constraint-to-a-node`, `hop-from-constraint`, `hop-from-adaptation` |
| R2 | Entering constraint needs a constraint item and entering adaptation a adaptation item; a walk that tries is refused there, and one that ends there is lawful-stopped. | `constraint-unearned`, `adaptation-unearned` | `table-5`, `table-5-2`, `no-…`, `both-items-…` |
| R3 | After adaptation, the next step is an odd node of the path the pass started on: 1 or 3 after a pass from 0 or 2, 5 or 7 after one from 4 or 6. "Always above adaptation" holds by layout (section 7, item 3). | `adaptation-not-to-odd-node` | `adaptation-to-…`, `write-pass-to-read-node`, `read-pass-to-…`, `node-2-back-to-node-1` |
| R4 | From node 1 the only move is to node 2; from node 5, to node 6. | `step-node-not-to-next` | `node-1-…`, `node-5-…` |
| R5 | 3 to 4 is lawful in every category, with or without a full round. | none | `3-to-4-…` |
| R6 | The only moves down outside a centre are 3 to 0 and 7 to 0, each after a full round. There is no 7 to 4. A move from an exit node to anything but node 4 (from node 3), node 0 or a hop is refused. Consequence, checked by enumeration: inside one stay, every lawful 3 to 0 comes after a 7 to 0. | `down-before-full-round`, `no-such-move` | `core-3-to-0-early`, `7-to-…`, `3-to-…`, `full-round-…`, `table-3-to-0-early` |
| R7 | A hop leaves node 3 or 7 and lands on node 0. Outward needs no full round; inward needs one in the category being left. | `hop-not-from-exit`, `not-node-0`, `inward-before-full-round` | `hop-…`, `outward-hop-from-node-7`, `inward-…`, `kind-inward-before-full-round` |
| R8 | A full round is all eight nodes visited since entering the category. | (through R6 and R7) | `full-round-…`, `inward-after-full-round`, `new-round-on-entry` |
| R9 | Hops follow section 3.2's routes, and only to open categories, inward hops and kinds included; a walk starts only in an open one. | `no-route`, `closed` | `mode-to-…`, `core-to-…`, `pair-to-…`, `kind-to-…`, `block-to-…`, `inward-to-closed-pair`, `start-in-a-closed-…`, `table-closed-pair` |
| R10 | A walk starts on node 0; every entry starts a new round; 3 to 0 and 7 to 0 keep the visited set. | `empty`, `not-node-0` | `start-…`, `new-round-on-entry`, `empty` |
| R11 | Every step is a facet of a pneuma dictionary; no step repeats the step before it. Every walk ends lawful or refused with one reason. | `not-in-dictionary`, `self-loop` | `self-loop-…`, `prime-…`, `bad-step-01` to `bad-step-14`, `same-prime-other-dictionary` |

`walks.json` also holds seven `order-…` cases in which one step breaks two checks, so the order above is tested, and lists every reason with its rule under `reasons`.

### 3.4 Stopped walks

A lawful walk is **stopped** when it ends on a rest node and the record has no constraint item (`missing: constraint`), or ends on constraint and the record has no adaptation item (`missing: adaptation`). Since an unearned half cannot be entered, a stopped walk is always `b0.p2` or `b0.p2 b0.p0` for a record walk (design 4, rows "5" and "5 2"). The verdict depends on the items as well as the steps: `5` is lawful-stopped without a constraint item and plainly lawful with one, so every walk vector carries `constraint` and `adaptation`. Codes 5 and 10 mean the record is collapsed (design 3; design 5).

### 3.5 Derived walks, and the rules they never meet

Every derived walk is lawful when its place and the place's ancestors are open, and lawful-stopped when an item is missing; the generator checks every path at k = 0, 1 and 16. A derived walk climbs the core's write path (R1 to R4), hops outward from the core's node 3 (R7, R9, R10), crosses ancestors the short way, and ends on the place's adaptation. With the place open only R2 can shorten it (design 4).

So these rules, and these parts of rules, never apply to a record walk in the first slice:

- **R5, R6, R8**, and R7's inward hops: no record walk uses the read path (design 4).
- **R3's read-path half** (5 or 7) and **R4's 5 to 6**: the same.
- **R9's mode-to-pair and pair-to-trio routes**: a derived walk hops from the core straight to its top category and never passes through a pair's modes (design 3).
- **R9's core-to-pair and core-to-trio routes**: pairs and trios are closed in the first slice (design 10, "First slice").
- **R9's routes to kinds**, and the kinds dictionaries in any code: kinds arrive in phase 3 (design 10).

What does apply: R1, R2 (the only rule that shortens a record walk), R3's write-path half, R4's 1 to 2, R7's outward hop from node 3, R9's core-to-mode routes, R10 and R11. The spike also tests the rest of the placement walk rules. The Phase 3 [subject walk](subject-walk.md) specifies its reasoning transitions separately. The core's read path (17, pass, 19, 23, pass, 29) explains a recall; it is not a walk and is never logged (design 4).

### 3.6 Design 4's table as vectors

Text+Actions (`b12`) open, Text+Images (`b15`) closed, as the design says.

| Design row | Vector | Constraint, adaptation | Verdict |
|---|---|---|---|
| 5 | `table-5` | no, yes | lawful-stopped, missing constraint |
| 5 2 | `table-5-2` | yes, no | lawful-stopped, missing adaptation |
| 5 2 3 7 11 2 3 13 | `table-one-citation` | yes, yes | lawful |
| 5 2 3 7 11 2 3 7 11 2 3 13 | `table-two-citations` | yes, yes | lawful |
| 5 2 3 13 → Text 41 31 37 53 → Text+Actions 677 661 673 | `table-outward-hops` | yes, yes | lawful (a rule test, not a derived walk) |
| 5 2 3 13 → Text 41 31 37 53 41 | `table-3-to-0-early` | yes, yes | refused at 8: R6, `down-before-full-round` |
| Text 53 → Text+Images 883 | `table-closed-pair`, as `5 2 3 13 41 31 37 53 883` | yes, yes | refused at 8: R9, `closed` |

The arrows are not steps: a hop is a step whose category differs from the one before. The last row is a fragment that does not start on node 0, so the vector prefixes it with the core and Text's short way (section 7, item 4). Each case in `walks.json` carries `design_row` where it comes from the table.

### 3.7 Tests

- **T9.** Every case in `walks.json` gives its `expect` exactly, from `steps` and, where present, from `primes`. Only walks that stay in the lattice carry `primes`, since a prime names a step only there (section 0); a walk that reaches a kind has `steps` alone.
- **T10.** For every path and k from 0 to 16, the derived walk is lawful with its ancestors open, and lawful-stopped with the matching `missing` when an item is missing. With one of its pairs, trios or kinds closed, it is refused with `closed` at the hop into that category.
- **T11.** Every non-empty prefix of a lawful vector walk is lawful.
- **T12.** Every lawful walk inside the core up to 30 steps (371 walks, 17 of them ending in a 3 to 0) has a 7 to 0 before each 3 to 0.
- **T13.** Removing any one check from the checker makes at least one case in `walks.json` fail, so every rule decides something (design 9, "Lesson from DSS"). This holds for the Python reference: each of its 22 refusal and stop checks, removed in turn, fails between 1 and 14 cases.

## 4. Shared depth

Design 7 ("The exact half") and D5.

- **Paths.** A path is three integers (x1, x2, x3) with x1 in 1 to 26, x2 and x3 in 0 to 26, and x3 = 0 whenever x2 = 0; 0 means absent. A path's length is the number of non-zero slots. There are 26 + 26² + 26³ = 18,278 valid paths: 26 of length 1, 676 of length 2, 17,576 of length 3. Values that are not integers (`1.0`, `true`), lists of another length, and anything out of range are invalid (`shared-depth.json`, `validity`).
- **z.** z = x1 + x2·29 + x3·29². Every slot is below 29, so z is distinct for every valid path, from 1 to 22,646.
- **Shared depth of two paths.** For two identical paths, their length (1, 2 or 3). For two different paths, the number of leading slots they share: 0 if x1 differs, else 1 if x2 differs, else 2. Every slot after an absent one is absent, so two paths that agree up to an absent slot are identical: between different paths, the leading slots shared are never absent ones.
- **The arithmetic form.** For two different paths, shared depth is the number of times 29 divides z_a − z_b. This holds because each slot difference lies between −26 and 26 and is not 0 where the slots differ. Integers only; never floating point.

Section 5 of the design counts a shared depth of 2 or more as a shared kind; two records at the same pair have depth 1 and share no kind.

**Path order**, for the table below: x1 ascending, then x2, then x3, with 0 before 1: (1,0,0), (1,1,0), (1,1,1), …, (1,1,26), (1,2,0), …, (26,26,26). Each x1 owns 703 consecutive paths, and each (x1, x2) with x2 > 0 owns 27.

**The test over every pair (T14).** For every ordered pair (a, b) of the 18,278 paths, 334,085,284 pairs:

1. compute shared depth by leading slots, and, for a ≠ b, by the powers of 29 dividing z_a − z_b; the two must agree;
2. check symmetry: depth(a, b) = depth(b, a);
3. write the depth as one byte, rows a and columns b in path order, and hash the 334,085,284 bytes with SHA-256.

Expected (`shared-depth.json`, `table`):

- SHA-256: `464ba3f00e8656f2d09bf94dacaa54b8d915a89dd56cf143d47ccc354f228085`;
- different pairs by depth: 0: 321,235,850; 1: 12,356,604; 2: 474,552;
- identical pairs by depth: 1: 26; 2: 676; 3: 17,576.

The counts follow from the layout: 18,278² − 26·703² pairs differ in x1; 26·(703² − (1 + 26·27²)) share only x1; 26·26·(27² − 27) share x1 and x2. The generator builds every row both ways and compares them before hashing. `pairs` holds 377 sample pairs with their z values and depths, including the boundary cases (a path against its own parent, its sibling and its child; (1,0,0) against (26,26,26)).

### 4.1 A path's number

Added by E55-T01 on 2026-12-23, from the third audit's section 4.1. It changes nothing above: z and shared depth stay as they are, and nothing shipped reads the number yet.

- **The number.** A path's number is x1·29² + x2·29 + x3, that is 841·x1 + 29·x2 + x3. It is z with the weights turned round: z weighs the last slot most, the number the first. Every slot is below 29, so the number is distinct for every valid path, from 841 for (1,0,0) to 22,646 for (26,26,26), and a whole number below 2^16. Sorting by number gives path order, the slots in dictionary order with an absent slot first.
- **A place's range.** From the place's own number to that number plus 840 for a path of one slot, plus 28 for two slots, and the number alone for three. A path's number lies in a place's range exactly when the path is the place or a place under it. So a place and everything under it are one range, and the place alone is one number.
- **Where a range ends.** Just before the next place beside it would begin. Slots stop at 26 and the weights are powers of 29, so the last numbers of a range belong to no path: block 1 has 841 to 1,681, its last path (1,26,26) is 1,621, and block 2 begins at 1,682. The highest end of any range is block 26's, 22,706.
- **What it numbers.** Paths, and nothing else. No term id and no record code is ever given a place in it (design 3: words get term ids in their own keyspace). It is not design 3's "numbered by path in bijective base 26" either (section 7, item 16). What it must not be used for is in section 4.3.

| Path | Number | Range |
|---|---|---|
| (1,0,0) | 841 | 841 to 1,681 |
| (1,3,0) | 928 | 928 to 956 |
| (1,3,7) | 935 | 935 |
| (12,0,0) | 10,092 | 10,092 to 10,932 |
| (12,5,0) | 10,237 | 10,237 to 10,265 |
| (26,26,26) | 22,646 | 22,646 |

These are the audit's vectors, recomputed. `shared-depth.json` holds them and six more under `path_number`, with the counts below and a SHA-256 of the 18,278 numbers in path order, two bytes each with the high byte first: `133254108ebc688654d895642ee42240f4d3677e4a58c351027ac3acbeb3d95c`.

**The test over every pair (T16).** A place with an empty slot can hold kinds: the 26 blocks and their 676 kinds, 702 places. For each of them and each of the 18,278 paths, 12,831,156 pairs:

1. work out, slot by slot, whether the path is the place or under it: the path's leading slots are the place's present ones;
2. work out whether the path's number lies in the place's range;
3. the two must agree.

Of the pairs, 36,530 are a place with itself or a path under it: 26 × 703 + 676 × 27. The test also checks that the numbers are distinct and rise along path order, that a place of three slots has its own number as its whole range, and that z is unchanged. The generator makes the same comparison in Python before it writes the vectors, and `pneuma-depth`'s `tests/all_pairs.rs` makes it in Rust in every build: an unoptimised run takes under a second.

### 4.2 Steps between two paths

Added by E55-T02 on 2026-12-24, from the third audit's section 4.2. It changes nothing above: shared depth stays as it is, and nothing shipped reads the steps yet. `near` orders by shared depth (design 7); whether steps may follow it there is the owner's decision (E55-T04).

- **Steps.** The steps between two paths are the slots each has beyond the leading slots they share: length(a) + length(b) − 2 × shared depth. It is the number of moves from one place to the other through the place they share, each move going from a place to the one above it or to one of its kinds. Identical paths are 0 steps apart, since they share all the slots they have.
- **What it adds.** Shared depth says how much two paths share, and not how far each goes on from there. A block and one of its own kinds share depth 1. So do two kinds of kinds under different kinds of that block, cousins. Steps gives 1 for the first and 4 for the second.
- **A distance.** Steps are 0 only between a path and itself, the same both ways round, and never fewer by way of a third path. They also meet the four-point rule of a tree: split any four paths into two pairs in each of the three ways and add each split's steps; the two largest of the three sums are equal.
- **Not between blocks.** Two blocks share no slot, so their paths are as many steps apart as their lengths added, 2 for the blocks themselves and 6 at most, whichever blocks they are. Steps says nothing about which blocks are alike: which modes two blocks share is the lattice's to say (section 1.3), in E55-T05.

| a | b | Shared depth | Steps |
|---|---|---|---|
| (1,0,0) | (1,3,0) | 1 | 1 |
| (1,0,0) | (1,3,7) | 1 | 2 |
| (1,3,0) | (1,5,2) | 1 | 3 |
| (1,3,7) | (1,5,2) | 1 | 4 |
| (1,0,0) | (12,0,0) | 0 | 2 |

These are the audit's vectors, recomputed. `shared-depth.json` holds them under `steps`, with the steps of section 4's 377 sample pairs.

**Where shared depth ties.** One block has 703 paths and 246,753 pairs of different paths. All share the block, so shared depth gives 1 or 2. Steps tells them apart further:

| Shared depth | Steps | Pairs | What they are |
|---|---|---|---|
| 1 | 1 | 26 | The block and one of its kinds |
| 1 | 2 | 1,001 | The block and a kind of a kind (676); two kinds (325) |
| 1 | 3 | 16,900 | A kind and a kind of another kind |
| 1 | 4 | 219,700 | Two kinds of kinds under different kinds |
| 2 | 1 | 676 | A kind and one of its own kinds |
| 2 | 2 | 8,450 | Two kinds of one kind |

So of the 237,627 pairs at shared depth 1, 26 are 1 step apart and 219,700 are 4.

**The tests (T17).** In `pneuma-depth`'s `tests/depth.rs`:

1. every case of `steps.cases` gives its steps, both ways round, and the count made from the places themselves agrees: the places on one path's way up, itself included, that are not on the other's;
2. on every ordered pair of block 1's 703 paths, 494,209 pairs, steps are 0 only for equal paths, the same both ways round, and equal to that count;
3. on every three of those paths in order, 347,428,927 sets, going by way of the third is never shorter. This one runs in release, as T14 does: an unoptimised build takes several seconds;
4. the 494,209 steps, one byte each with rows and columns in path order, hash to the SHA-256 in `steps.one_block`, `a537b3041424ae861407c830e0ceb6de4d3d4cd85fff7869169daad41cc1e818`, and every other block has the same table;
5. the pairs of the table above are counted and compared with `steps.one_block`;
6. the four-point rule holds on 200,000 sets of four paths drawn from all 18,278 and 200,000 drawn from one block, with a fixed seed, and on every set of four of one kind's 27 paths, 531,441 of them;
7. every two blocks are 2 steps apart, and every path of block 1 is as far from every path of block 2 as their lengths added.

The generator makes checks 1, 2 and 5 in Python and builds the table of 4 before it writes the vectors. It does not make check 3 or 6, and of 7 only the blocks themselves.

### 4.3 What this arithmetic must not be used for

Added by E55-T03 on 2026-12-24, from the third audit's section 3. Three uses of the numbers above look natural and give wrong answers. Each is stated here with a case that a test recomputes (T18). Record codes stay for what section 2 uses them for: divisibility, which answers the queries of section 2.4, and verification, the `check` of a walk's facets against its code.

**1. The difference of two record codes is no distance.** A code is a product of primes, and the question it answers is whether one number divides another. Subtracting two codes mixes every prime of both. Neither the size of the difference nor how often a prime divides it says how alike two records are.

The case, with codes derived by `pneuma-codes` from the lattice:

| Record | Lattice code |
|---|---|
| Text (`b1`), one citation | 8473324860 |
| Images (`b2`), one citation | 86245138980 |
| The Text record again, at two citations | 3914676085320 |

| Pair | Difference | In primes |
|---|---|---|
| Unrelated: the Text and the Images record | 77771814120 | 2³ · 3³ · 5 · 7² · 11 · 13 · 43 · 239 |
| Related: the Text record at one and at two citations | 3906202760460 | 2² · 3² · 5 · 7 · 11 · 13 · 31 · 37 · 41 · 461 |

By size, the two unrelated records are about fifty times nearer than the record is to itself one citation later. By how often a prime divides the difference, 2, 3 and 7 each divide the unrelated pair's more often. Either reading ranks the unrelated records first. Divisibility gives the right answers: the Text record's earlier code divides its later one, and neither of the two unrelated codes divides the other.

The reason is in the walk (section 2.1). Every record with both items has the core's 5 · 2 · 3 · 13 in its code and 7 · 11 · 2 · 3 for each citation, so those primes divide the difference of any two cited records' codes, whatever the places. A citation multiplies a code by 462, so a record's own two codes differ by 461 times the earlier one, and 461 is prime: the difference gains nothing from the record being the same. And a place's primes are all odd, so the difference of two blocks' parts is even, on top of the core's 2 × 2.

The table, recomputed over every pair of the 26 blocks, 325 pairs, each block's record at one citation. For each of the core's ten primes it counts the pairs whose difference the prime divides more often than it divides either block's own difference between one and two citations:

| Prime | 2 | 3 | 5 | 7 | 11 | 13 | 17 | 19 | 23 | 29 |
|---|---|---|---|---|---|---|---|---|---|---|
| Times it divides a block's own difference | 2 | 2 | 1 | 1 | 1 | 1 | 0 | 0 | 0 | 0 |
| Pairs of blocks whose difference it divides more often | 325 | 160 | 81 | 55 | 26 | 24 | 25 | 21 | 12 | 14 |

So 2 puts every unrelated pair ahead, and each of the others some. By size, the difference of 274 of the 325 pairs is below both blocks' own.

**2. An exact product is compared only as a fraction.** A record's stored product is a fraction in lowest terms, one of 11 ([grades contract](../contracts/grades.md), section 2.1): 0/1, 1/27, 2/27, 1/9, 4/27, 2/9, 8/27, 1/3, 4/9, 2/3 and 1/1, lowest first. Two of them compare as fractions of whole numbers, n1 × d2 against n2 × d1, as `pneuma-grade`'s tests do; the grade itself is set by the lowest level and by no product (that contract's section 3).

The wrong use reduces n/d to one whole number below a power of 29, the x for which d × x − n is a multiple of that power, and compares those. Under 29^4 = 707,281 the 11 products, in the order above, become:

0, 130,978, 261,956, 392,934, 523,912, 78,587, 340,543, 471,521, 157,174, 235,761 and 1.

They stay 11 different numbers and lose their order: 26 of the 55 pairs are reversed. The full product, 1/1, becomes 1, below every product but 0/1, so a Durable record at levels (3, 3, 3) would sort below a Thin one at (1, 1, 1), whose 1/27 becomes 130,978. No other power helps: under 29, 29² and 29³ the reversed pairs number 32, 28 and 24.

**3. A path's number orders places and nothing else.** Section 4.1's number says which of two paths comes first and which paths lie under a place. It says nothing more:

- **Its differences are no distance.** (1,26,26) is 1,621 and (2,0,0) is 1,682: they differ by 61 and share nothing, 4 steps apart. (1,0,0) is 841: it differs from (1,26,26) by 780, and the two are a block and a place under it, 2 steps apart. The same 61 lies between the last path of each block and the next block, 25 times. Section 4.2's steps are the distance.
- **Counting 29s in a difference of numbers is not shared depth.** That count belongs to z. (1,0,0) and (2,0,0) share nothing, and their numbers differ by 841, which 29 divides twice. (1,3,7) and (1,3,8) share two slots, and their numbers differ by 1. From the number the count gives the trailing slots two paths share, not the leading ones: over the 987,715 pairs of different paths in two blocks it differs from the shared depth for 494,209.
- **It numbers paths.** No term id and no record is given a number in it, and no record code is compared with one.

**The tests (T18).** `pneuma-codes`' `tests/limits.rs` derives the codes of limit 1 and recomputes the case and the table, on decimal strings throughout; `pneuma-grade`'s `tests/order.rs` recomputes limit 2 from the crate's own products; `pneuma-depth`'s `tests/limits.rs` recomputes limit 3.

## 5. The round trip

Design 10: "a 194-bit code round-trips as a decimal string through MCP, the viewer's JavaScript and exports". Design 3 and AGENTS.md: codes are decimal strings in every layer, never JSON numbers or fixed-width integers.

**The code.** The lattice code of `max-kind-of-trio-26`, 13207292023030205732745883381584504824830361771672278794240 (194 bits, 59 digits), in tagged form (coordinate/0, "Tagged form"):

```json
{"profile": "pneuma-lattice/0",
 "dictionary": "sha256:23f0f24b8550ac116dc3c8500d1afddf7be6414253d4938d520a44eae06f41b2",
 "coordinate": "13207292023030205732745883381584504824830361771672278794240"}
```

**What each layer does.**

- **Rust.** Holds the code as the `String` that `evidence-coordinate` returns. No `u64`, `u128`, `i64` or `f64` anywhere a code passes, and no `serde_json` number.
- **MCP.** A JSON string member. `round-trip.json` holds a JSON-RPC result message with the tagged forms twice: in `structuredContent`, and as JSON text inside a `content` text item, as hosts that read only text content would see it. The result's shape is illustrative; design 7 fixes which tools return codes, not where.
- **Viewer JavaScript.** Reads the string with `JSON.parse`, keeps it as a string, shows it as a string, and uses `BigInt(code)` for any arithmetic. Never `Number(code)`, `parseInt` or a JSON number.
- **Export.** The tagged form under its name (section 2.2). `round-trip.json` holds a synthetic export file with two-space indentation and a final line feed. Its shape is a placeholder for the export format, which is not specified yet.

**The test (T15).** In Rust and in Node 22:

1. Encode the walk of `max-kind-of-trio-26` and get the code string above.
2. Parse `mcp_message`. At both paths in `mcp_paths`, the value is a string equal to the code. Serialize and parse again: still equal.
3. In Node, `BigInt(code).toString() === code`, the bit length is 194, and each of `bigint_checks` holds: 11^16 divides and 11^17 does not, 13 divides, trio 26's adaptation (1667) and node 3 (1699) divide, Text's adaptation (37) does not, 2^17 divides and 2^18 does not.
4. Parse `export_file`; at `export_path` the value equals the code, and decoding it under the lattice gives `facets`.
5. The number form fails as it should: `as_json_number.text` holds the code as a JSON number. evidence/0's parser refuses it with `E_NUMBER_RANGE`, coordinate/0's decode of the number gives `P_COORDINATE_SYNTAX`, and Node's `JSON.parse` turns it into the double 1.3207292023030205e+58, whose exact value differs from the code.

All five steps pass today in Node 22 against CER's JavaScript reference (section 6). The Rust side is part of the Rust tests that follow this note.

The 194-bit code is used, not the two-citation Text+Actions code, because that one happens to survive a double: 25,069,966,321,359,960 is a multiple of 8 below 2^55, so `Number` holds it exactly though it is not a safe integer. A test on that value alone would pass with the bug it is meant to catch (section 7, item 15).

## 6. How this was checked

- The generator asserts every rule and number above and builds the depth table two ways. With `--cer` and a CER checkout at the pinned commit, it also reproduces the ids of all ten of CER's valid coordinate/0 dictionaries with its own canonical form and checks the 70 shared primes. It runs in about nine seconds. Since E43-T02 there is no `--cer`: both modes run these checks on the store's vectors kept under `evidence/`, copied from CER at commit `015d60cd`.
- CER's JavaScript reference (`tools/reference/coordinate.mjs` at the pinned commit), run unchanged from a scratch script: the three dictionary files load with the listed ids; all 702 kinds dictionaries, built from the rule in JavaScript, have the ids in `lattice.json`; every `coordinate.json` case, every record code, every query and every round-trip step gives the expected result.
- `evidence-coordinate`, as a git dependency at the pinned rev in a scratch crate: the three files load with the same ids, the uncited Text walk encodes to 18340530, and the 194-bit code decodes and divides as expected. Cargo fetched the git dependency here without `net.git-fetch-with-cli`.

## 7. Ambiguities and the readings taken

1. **D5 says less than this item needs.** `docs/decisions.md` records D5 as "codes are coordinate/0 decimal strings in every layer; shared depth is tested over all 18,278 valid paths". The multiset families, the derived walk and the kinds dictionaries are in design 3 and design 12 ("Codes; words; kinds"), which D5 accepted as design v3's defaults. Reading: cite design 3, 4, 7 and 12 for those rules and D5 for the two it states.
2. **"Centre pass … to a step node" against R3.** Design 2 glosses a centre pass as "from a rest node to a step node", but R3 allows node 1 or 3 after adaptation, and every derived walk goes 5 2 3 13, from node 0 to node 3, an exit node. Reading: R3 decides; the gloss covers only the step-node case.
3. **"Always above adaptation" (R3).** Nodes are positions 2 to 9 and adaptation is position 1, and primes rise with position, so every node of a block is above its adaptation. Reading: no separate check; it holds by layout.
4. **The table's last row is a fragment.** "Text 53 → Text+Images 883" starts on node 3; under R10 a walk that starts anywhere but node 0 is refused at its first step, before the hop the row means to test. Reading: the vector prefixes it with `5 2 3 13 41 31 37`, so the hop is step 8 and is refused as `closed`.
5. **Where a walk may start.** R10 says entering at the start of a walk lands on node 0 but names no category. Reading: any open category (needed for fragments and for later walks), and a start in a closed category is `closed`, since routes reach open categories only (R9): a closed pair or a closed kind alike (`start-in-a-closed-pair`, `start-in-a-closed-kind`). Record walks always start at the core.
6. **"Up to 16" citations.** Design 3 says "per verified citation (up to 16)" and gives 194 bits as the largest code, but nothing in design 5 stops a record citing more. Reading: a cap. The walk holds min(k, 16) citation loops; extra citations still count as link items for the grade. Consequence: "cites at least k" is exact only for k up to 16, and for k of 17 or more it is false for every record. Recall refuses k above 16 with a reason rather than answering from the code. Default taken on 2026-12-06 under the owner's approval of recommended defaults (2026-12-05); the owner may change it before the first vault.
7. **Stopped against refused.** The table calls `5` and `5 2` lawful and stopped, and R2 says "an unearned half stops the walk". Reading: a walk that ends before an unearned half is lawful-stopped; one that tries to enter it is refused (`constraint-unearned`, `adaptation-unearned`). So the verdict depends on the items, and `5` with a constraint item is plainly lawful.
8. **Which categories have kinds.** "An open category has 26 kind slots" could include the core, which is category 0. Reading: no. The core is never a place (design 3, "Who picks the place"), design 7's x1 runs from 1 to 26, and R9's routes from the core go to modes, pairs and trios only. So kinds dictionaries exist for blocks 1 to 26 and their slots: 702 in all, none named `pneuma-kinds-b0…`, and none under a third slot, since paths stop at depth 3.
9. **Routes and walks inside a kinds dictionary.** Kinds are "laid out like the lattice", with slots 1 to 6 for kinds and 7 to 26 for two- and three-kind blends, which could suggest kind-to-blend routes like mode-to-pair. R9 lists only "category to its kinds". Reading: every slot is reached only from its parent; no route joins sibling slots, no hop skips a level, and no route runs from a kind to any lattice block but its parent (`kind-to-pair`). The blend layout numbers slots; which kinds a blend joins is phase 3's question. Because kinds reuse lattice primes, a walk that reaches a kind is written as steps, not primes (R11's "dictionary primes only" then means: every step is a facet of its own dictionary).
10. **What an "also" code holds.** "As if it were the place" could mean the also entry's own primes only. Reading: the whole derived walk with the entry as place, core included, so an also code reads exactly like a place code and "includes" can test it the same way. Only "also" lattice codes count for "includes": a kinds code is in another dictionary.
11. **A stopped record placed in a kind.** Its walk never reaches the kinds dictionaries. Reading: it carries every code on its path anyway, the kinds codes as `"1"`, so the set of codes depends on the place alone. `"1"` decodes to no facets and matches no "under" query; coordinate/0's indexes find it by its per-object row.
12. **Code names.** Design 3 says exports carry "each code by name in coordinate/0's tagged form" but names none, and coordinate/0 needs a name for each of a profile's several coordinates per object. Names: `place` and `also-<address>`, each holding one tagged form per dictionary on its path, in path order. This is a list per name, where coordinate/0's example has one tagged form per name; the pair (name, profile) is what is unique. The round trip depends only on the coordinate string. Default taken on 2026-12-06 under the owner's approval of recommended defaults (2026-12-05); the owner may change it before the first vault.
13. **"Exactly at" the core.** Stopped records (5 and 10) are "exactly at" the core: 5 divides and 13 does not. Harmless, since the core is never a place, but recall treats `place: core` as an unknown place rather than return stopped records. Default taken on 2026-12-06 under the owner's approval of recommended defaults (2026-12-05); the owner may change it before the first vault.
14. **Tagged-form errors.** coordinate/0 defines no codes for a tagged form whose profile does not match or whose dictionary the reader lacks; CER leaves them to its milestone M4b. Reading: until then pneuma refuses such a tagged form with its own reason and, where the coordinate fails to decode, the decode error.
15. **"Beyond it, JavaScript numbers are inexact."** Not every code above 2^53 − 1 loses digits as a double: the two-citation Text+Actions code survives exactly, being a multiple of 8 below 2^55. Reading: "not guaranteed exact". The round-trip test uses the 194-bit code, whose double is wrong, and checks that the value is a string, not only its digits.
16. **"Numbered by path in bijective base 26."** Design 3 gives no formula and nothing reads the number. Reading: slots are digits 1 to 26 with no zero digit, which is why there are 26 + 26² + 26³ paths; absent slots are 0 only in design 7's z. No code here needs a single path number. If one is wanted, reading the slots as a bijective base-26 numeral with x1 first maps the paths one to one onto 1 to 18,278. Section 4.1's number, added later for ranges, is another thing: it leaves gaps, and is no reading of this sentence.
17. **Every block a multiset.** Only the core's primes ever repeat in a derived walk, so `set` families for blocks 1 to 26 would catch a walk that repeats a place's primes. Reading: follow design 3 and D5, every block `multiset`; the walk checker and `check` against the derived walk catch that bug instead.
18. **Inward hops and open categories.** R9 says routes lead to open categories, which settles outward hops. Reading: every hop's target must be open, inward too (`inward-to-closed-pair`). Inner categories are open whenever their outer ones are (design 8's prerequisites), so this only matters for an open set that breaks them, and the checker does not check that the open set is consistent; that belongs to category claims.
19. **"Outward is always allowed" (R7).** Reading: always without a full round, but still only along a route to an open category (R9).
20. **The R6 consequence.** "3 to 0 can happen only after a 7 to 0" is read as a consequence of the full-round rule and R10's kept visited set, not a further check. T12 tests it by enumeration.

## 8. Done when

- T1 to T15 pass in Rust against `evidence-coordinate` at the pinned commit, and T15 in Node 22 as well.
- T16 to T18, added by Epic 55 with sections 4.1 to 4.3, pass in Rust, and the generator writes T16's and T17's vectors.
- `python3 tools/make_codes_walks_vectors.py --check` passes, so the vectors match the rules in this note.
- Items 6, 12 and 13 of section 7 hold as defaults (taken 2026-12-06) unless the owner changes them; the others stand unless the design changes.
- `cargo mutants -p <crate>` finds no missed or timed-out mutant in any of the four crates, apart from those `.cargo/mutants.toml` excludes with a reason (section 9.2).

## 9. Lints and mutants

Added by foundation step F0.1 on 2026-12-06 (`docs/foundation.md`, sections 1.2, 2.5, 4.2 and 7.1). It changes no rule above.

### 9.1 Lints

The four crates are pure crates (foundation 1.2):

- They keep the workspace's floor: `unsafe_code` forbidden; `print_stdout`, `dbg_macro`, `todo` and `unwrap_used` denied.
- Each crate root denies `clippy::float_arithmetic`, `clippy::disallowed_methods` and `clippy::disallowed_types`.
- Each crate's `clippy.toml` names the std items that reach the file system, network, processes, threads and clock, after CER's `crates/evidence-coordinate/clippy.toml` at commit `015d60cd` (now `crates/pneuma-coordinate/clippy.toml`), and `std::collections::HashMap` and `HashSet`. The four files are the same.
- No library here used a float, a hash map or a named item, so the lints changed no library source. A planted use of each, and of `println!`, `unwrap`, `dbg!` and `todo!`, failed clippy.

### 9.2 Mutants

cargo-mutants 27.1.0, `cargo mutants -p <crate>` with `.cargo/mutants.toml`. Each crate's mutants meet only that crate's own tests. The last run of each crate:

| Crate | Mutants | Excluded | Caught | Unviable | Missed | Timed out |
|---|---|---|---|---|---|---|
| `pneuma-lattice` | 230 | 6 | 189 | 35 | 0 | 0 |
| `pneuma-walks` | 88 | 1 | 78 | 9 | 0 | 0 |
| `pneuma-codes` | 132 | 3 | 97 | 32 | 0 | 0 |
| `pneuma-depth` | 53 | 0 | 49 | 4 | 0 | 0 |

Foundation 2.5's baseline lists three missed mutants, all in `pneuma-walks`. Run against each crate's own tests, the first runs found more:

- **`pneuma-walks`.** The three: a display test kills the two `Display` mutants, and `Open::none` returning `Default::default()`, which is its own body, is excluded. One more mutant, which lets node 3 move to any node but 4, timed out: T12's enumeration ran 85 seconds before its count failed. T12 now fails as soon as it passes 371 walks, and the mutant is caught in 12 seconds.
- **`pneuma-lattice`.** 31 missed. 26 were in items that only the walks and codes tests read: the position predicates, `Mode::from_block` and `Mode::from_name`, the bound in `Category::block`, `Place::parse` and `Display` for `Place`, `DictionaryName::facet` and `Display` for `DictionaryName`, and `Dictionaries::is_empty` returning true. New lattice tests kill them. Five are equivalent and excluded: three in `first_primes`, a const that the tests compare with `lattice.json`; the bound in `Category::parent`; and `Dictionaries::is_empty` returning false. A sixth exclusion is a `first_primes` mutant that does not compile.
- **`pneuma-codes`.** 10 missed and 2 timed out. New tests kill six: `AsRef<str>` for `Code` (two), the two deserialisers' `expecting` messages, `Display` for `TaggedError`, and the profile filter in `FactorIndex::names`. Three were in `Code::times`' loop that stripped leading zeros, which never ran on a product that parse accepts: a code's top digit is nonzero, so only a factor of 0 gave leading zeros, and a string of zeros is refused either way. The loop is gone, the one library change of this step; `times` returns what it did for every input. A zero limb that `bit_length` would push is skipped when it finds the top limb, so that mutant is excluded. The two that timed out make the carry loop in `Code::times` endless, and they are excluded too (reading 8).
- **`pneuma-depth`.** None missed.

### 9.3 Readings

1. **Unwrap in test helpers.** The root `clippy.toml` sets `allow-unwrap-in-tests`, as foundation 4.2 says, but clippy counts only `#[test]` functions and `#[cfg(test)]` code as tests, not the helper functions of an integration test. Reading: an integration test file whose helpers unwrap allows `clippy::unwrap_used` at its top, with that reason; libraries keep it denied.
2. **Tests read files and run programs.** A crate's `clippy.toml` applies to all its targets, while the crate-root deny reaches the library only, so a test's use of a named item warns, and CI's `-D warnings` fails it. Reading: a test file that reads vectors, or runs Node, rustc or cargo, allows the list it needs in that file, with the reason: `disallowed_methods`, and `disallowed_types` for `Command`. Every other test file keeps both, hash maps included.
3. **One `clippy.toml` for every pure crate.** CER's reasons name its crate. Reading: reasons that name no crate, so the same file goes into each pure crate, later ones included.
4. **Each crate's own tests.** cargo-mutants can test a crate's mutants against the whole workspace. Reading: no (`test_workspace = false`). A crate's own tests must catch its mutants, so `pneuma-lattice` gained tests for items that only the walks and codes tests had read.
5. **A test that runs long under a mutant.** A mutant that the suite catches only after the tool's timeout is reported as a timeout, not caught. Reading: an enumeration stops as soon as it passes its expected count (T12), so the suite fails fast.
6. **cargo-deny in CI.** Foundation 4.3 runs cargo-deny 0.22.3 "through its published workflow step", but that step's newest release (`EmbarkStudios/cargo-deny-action` v2.1.5) runs 0.22.2. Reading: the `deny` job downloads the 0.22.3 release binary and checks it against the SHA-256 published with it, so CI runs the version local checks use.
7. **The `msrv` job and the manifest.** Reading: the job first checks that `Cargo.toml` still declares `rust-version = "1.89"`, so raising it without the job fails instead of checking a version the workspace no longer names.
8. **Endless mutants.** A mutant that makes a loop endless can only time out, and one whose loop allocates fills memory first: the two in `Code::times` grew past 7 GB in the first run. Reading: such a mutant is excluded with the reason that it is endless. The local runs also capped each process's address space (`ulimit -v`), so a loop that allocates would abort before memory runs out; no mutant in the last runs was caught that way. How the nightly job counts a timeout is F0.5's to set.
9. **Code that a mutant shows cannot matter.** Reading: when a survivor shows code that changes no result, and removing it changes nothing a caller can see, the code goes; otherwise the mutant is excluded as equivalent, with its reason.
