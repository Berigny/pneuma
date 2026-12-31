# Pneuma: design

The app is called pneuma. In Stoic physics, pneuma is the active breath that holds passive matter together and keeps a thing the same thing over time; here the evidence store is the matter. Its profile ids begin `pneuma` (section 12).

## 1. What this is

A free desktop app, like Obsidian in spirit, that keeps a signed, checkable record of a person's AI conversations. The vault stays on the person's machine: no account, no network use.

- **Copy, never retype.** Replies are copied from bytes on the machine, so the model writes once.
- **Write at once, graded.** Every capture enters the signed log at once, graded by its evidence (section 5).
- **Adaptation is inferred.** The project setting and the person's later acts count as adaptation (formerly care). No output waits for approval, not even a new category: a clearly distinct one opens on probation and stays only if use earns it, and the person may decide any category at any time (section 8).
- **Place in a category.** Categories are fixed sets of ten primes; a record's code is a product of primes anyone can re-derive.
- **MCP for models.** Recall's exact half explains every hit and abstains when nothing fits; its similarity half adds labelled neighbours.
- **Reasons on record.** Decisions with exceptions, such as which place is in force or whether a piece of evidence counts, run as versioned rules inside the app; each outcome says why and what would overturn it (section 9).
- **Reason about subjects** (phase 3). A turn's subject is walked through an open kind's eight nodes. At each pass, constraint is what the pass requires and adaptation is what can give way within it (section 2). Outside ontologies, such as OWL, SHACL and SKOS modules, take part as pinned modules. Their reasoners and validators run outside the app, and only a captured report of a run counts (sections 4 and 9).

Its evidence store (evidence/0 records, the store/0 signed log, coordinate/0 codes) is its own. The code came from CER, an earlier Rust evidence store, at commit `015d60cd`, under CER's Apache 2.0 licence and notice, and changes now only through this app's tickets. The record formats keep their ids and their bytes, so every vault and vector written before the move still reads and verifies. Unlike CER's stated use, its store/0 holds real conversations (section 12). It borrows category, movement and grade rules from DSS, an earlier Python system, also unmodified. Sections 3, 4 and 5 list the departures from DSS.

Two limits apply. A record carries few primes per category, in practice a place plus a count of verified sources. Automatic copying needs a client running local code at turn end; others get paste, a capture card or, from phase 2, import (section 6).

A pasted or imported reply is kept, labelled "saved, not yet in recall" with what would match it, until the same reply arrives by another capture path. A second paste counts as adaptation, never as that match, and a reply quoting the paste does not lift it. In the first slice nothing else reaches claude.ai or ChatGPT replies; imports come in phase 2.

## 2. Words we use

Internal terms appear only here. Everything else uses the plain alias, and a CI leak scan blocks internal terms in shipped text; code spans naming DSS or CER files and ids are exempt.

| Internal term | Plain alias | Meaning |
|---|---|---|
| Cube, ten-prime set | Category | A centre plus eight nodes; open once usable (modes from install, others by the person's decision or on probation) |
| Kernel, K0; face cube, M1-M6 | Core; Mode | Category 0, the write and recall steps; a single-medium category |
| M1 verbal, M2 visual, M3 auditory, M4 spatial, M5 olfactory, M6 behavioral | Text, Images, Sound, Motion, Measurements, Actions | The six modes, in order |
| Edge cube E1-E12, "edges"; corner cube C1-C8 | Pair; Trio | Two adjacent modes blended, a route once open; three modes blended |
| Next layer, child cube | Kind | A refinement nested in an open category |
| Edge path; centroid, mediator | Route; Centre | An allowed hop between categories; positions 0 and 1, not a node |
| Law (breath in, tree of knowledge, Daat); Grace (breath out, tree of life) | Constraint; Adaptation | Centre halves: checked evidence the bytes are the model's (constraint); the person's later acts that keep or use the record (adaptation). In the rule engine and subject walks the same words name two roles: what a pass requires, being checked premises, fixed rules and admissibility checks (constraint), and what can give way within it, being default rules, exceptions, outranking and the person's acts (adaptation). A grade's constraint item is admitted by default rules and can be defeated; only a fixed rule's conclusion over checked premises cannot ([decisions](decisions.md), 2026-12-12) |
| Breath | Centre pass | Constraint then adaptation, from a rest node to a step node |
| S1 substrate; S2 substrate | Write path; Read path | Nodes 0-3; nodes 4-7. In a subject walk, S1 and S2 name the frames those nodes carry: Origin, Distinction, Relation and Manifestation (foundational), then Variation, Regulation, Coupling and Actualisation (transformative), as in [proposed.md](proposed.md) |
| Sink; Branch; Terminal | Rest node; Step node; Exit node | Node 0, 2, 4 or 6; node 1 or 5; node 3 or 7, the only way out |
| Full rotation | Full round | All eight nodes visited since entry |
| Novelty, Uniqueness, Connection, Action, Potential, Autonomy, Context, Mastery | Arrival, Draws on a record, Source verified, Write step, Query posed, Chosen by the index, Quoted with source, Returned | The core's nodes 0-7 (section 3) |
| Factor 6 (awareness); 7 (group, linkage, unity); 8 (balance of law and grace, ethics) | Intact; Linked; Constraint-and-adaptation | The three graded factors |
| p-adic valuation v; quaternary level | Evidence count; Level | Items counted for a factor; its band, 0 to 3 |
| Display scaling; base-4 checksum | Display value, score; exact product | A level's shown number; the three multiplied (shown only); the exact values multiplied (stored) |
| 336, 336 checksum | Full score | 6 × 7 × 8, the top score, not a gate; displays may show it |
| Soil grade: gate collapse, Sand, Silt, Loam, Clay (G0-G4) | Grade: Collapsed, Thin, Disputed, Established, Durable | Set by the lowest level (section 5) |
| Route projection; epoch | Recall tier; period | Where a grade sorts in recall; the unit decay counts in |
| Print; PEO | Shown; Record | A reply on screen at capture, never logged; one evidence/0 object |
| Prime coordinate | Record code | Product of a record's walk primes; never stored |
| R × Qp, dual substrate | Two-half recall | The exact half plus the similarity half |
| Qp: p-adic, ultrametric half | Exact half | Rule-based; decides hits and abstention; every hit re-derivable |
| R: Euclidean half; embedding model | Similarity half; similarity model | On-device ranking by meaning; labelled inferred |
| Qp valuation ball; Qp distance (Q_29) | Contains at least; Shared-category depth | Divisible by p at least τ times; path slots two records share |
| Desire path; exhaustiveness | Unmet pair count; Uncovered count | Records spanning modes with no open pair; records no open category fully describes |
| MECE; exclusivity test for meanings | Distinctness test | A candidate against siblings and parent, on definition and records |
| Elephant; closure | Rule engine; rule run | The app's own engine that runs versioned rule sets over facts, and one run of it (section 9); not DSS's evaluator, the outside program of that name or DSS's "elephant.closure.v1" label |
| Strict rule; defeasible rule | Fixed rule; default rule | A rule nothing can block; a rule that holds unless an overturn condition applies |
| Defeater; superiority | Overturn condition; outranks | What blocks a default rule; which of two conflicting default rules wins |
| Strata | Stages | Rule groups run in dependency order, so results never depend on rule or fact order |
| Decision record with defeaters | Reasoned rule | A person's category decision plus what would overturn it, kept as a default rule (section 8) |
| Token prime, word prime; anchor | Term id; Anchor file | A keyed word id in its own keyspace; a checkpoint's log id, size and root, kept off the machine |
| Enrichment, during and between turns | Regrading | New evidence from a turn's verified use or from the idle pass (section 5) |
| Rest, sleep state, consolidation | Idle pass | The background pass that regrades while the app is idle; unrelated to rest nodes |
| Rewiring | Relinking | Retiring a link and adding its replacement, both as events |
| Metatron, Sofit | (not shipped) | Blocked by the leak scan |

**Witness** is a plain word here, not CER's attestation purpose `witness`, which store/0 uses to sign checkpoints and which no rule of this app counts. A witness is a matching copy of a reply that reached the app by another capture path (display-hook text, a transcript, a capture card's hash, a paste or an import). It counts as a constraint item and is stored as an ordinary evidence/0 object, never as a CER witness line, so the app never attests to its own copies. **Link** is a plain word for a relation between two records, never a route.

## 3. Categories and primes

A category is a fixed set of ten primes, and a record's code is the product of the primes its walk visits.

### Blocks of ten primes

Block b, position i holds prime P[10b+i], with P[0] = 2. Positions 0 and 1 are constraint and adaptation (the centre), 2-5 are write-path nodes 0-3, and 6-9 are read-path nodes 4-7.

- One fixed dictionary, `pneuma-lattice/0` (the lattice): 27 blocks, 270 facets, primes 2 to 1733, neutral ids `bN.p0` to `bN.p9`. Opening a category is a log claim, never a dictionary edit.
- Block order is DSS's: 0 core, 1-6 modes, 7-18 pairs, 19-26 trios; its primes are not (`macro_lattice.py`). In the lattice, the outer category on a route always has the higher primes; a hop to a kind is outward too.
- The core and modes reuse the 70 primes of the certificate profile `kernel/2`, which came from CER with the evidence store, with other meanings, so a code is read only with its dictionary. Every block, in the lattice and in each kinds dictionary, is a `multiset` family, as in `kernel/2`, since a code repeats 2, 3, 7 and 11.

### The core (block 0)

| Prime | Step | Meaning |
|---|---|---|
| 2 | Constraint | A constraint item exists |
| 3 | Adaptation | An adaptation item exists |
| 5 | Arrival | A capture arrives to be written |
| 7 | Draws on a record | Cites one earlier record, once per record cited |
| 11 | Source verified | That record verifies at write |
| 13 | Write step | Leaves the core for its place |
| 17 | Query posed | A recall query enters |
| 19 | Chosen by the index | Hits picked by fixed rules, not the calling model |
| 23 | Quoted with source | Hits returned as quoted data |
| 29 | Returned | Result or abstention delivered |

### Modes, in block order

Modes are open from install. Mode b is opposite mode b+3: Text and Motion, Images and Measurements, Sound and Actions. Opposites are never blended: a pair joins two adjacent modes, and a trio holds one mode from each opposite pair.

| Block | Mode | Covers | Constraint | Adaptation |
|---|---|---|---|---|
| 1 | Text | Words, written or transcribed | 31 | 37 |
| 2 | Images | Pictures, screenshots, diagrams | 73 | 79 |
| 3 | Sound | Recordings, music, voice as audio | 127 | 131 |
| 4 | Motion | Position and movement in space | 179 | 181 |
| 5 | Measurements | Metrics, sensor values, test reports | 233 | 239 |
| 6 | Actions | Tool calls, commands, edits | 283 | 293 |

Text gets the smallest primes because chats use it most.

### Pairs and trios

Pairs and trios are closed until opened (section 8). Constraint and adaptation are each block's first two primes (661 and 673 for Text+Actions).

- Pairs: 7 Images+Sound, 8 Images+Actions, 9 Sound+Measurements, 10 Measurements+Actions, 11 Text+Sound, 12 Text+Actions;
  13 Sound+Motion, 14 Motion+Actions, 15 Text+Images, 16 Text+Measurements, 17 Images+Motion, 18 Motion+Measurements.
- Trios: 19 Text+Images+Sound, 20 Text+Images+Actions, 21 Text+Sound+Measurements, 22 Text+Measurements+Actions, 23 Images+Sound+Motion, 24 Images+Motion+Actions, 25 Sound+Motion+Measurements, 26 Motion+Measurements+Actions.

### Kinds

An open category has 26 kind slots (1-6 kinds, 7-18 two-kind blends, 19-26 three-kind blends), numbered by path in bijective base 26. Kinds nest at most two levels below their category, so a path is at most three deep. Each parent's slots form one dictionary, laid out like the lattice: slot s uses primes P[10s+i], 31 to 1733. It is read only under its own profile id, so its primes may repeat the lattice's.

That id names the parent by position, never by display name: `pneuma-kinds-b12/0` for block 12's kinds, `pneuma-kinds-b12-s3/0` under its slot 3. Inside a kinds dictionary, slot 3's facets are `s3.p0` to `s3.p9`, so `b` always means a lattice block. A profile id starts with a letter and holds no dot, as coordinate/0 requires; the dictionary id is the SHA-256 of the dictionary's canonical form, never its file.

### Words are never primes

A prime stands for a category, never for a word, spelling, label, id, hash, number or record. Words get keyed term ids (an HMAC of the normalised word) in their own keyspace, never in a code. Section 8 says why.

### What a record carries

The app derives one walk per record from stored inputs and the claims and events in force at a log position (seq).

1. Core: 5, a centre pass (2, 3), then per verified citation (up to 16) 7, 11 and a pass, then 13. A record cited more than once by one record counts once, here and in every count.
2. One hop from 13 to the place's category in the lattice (for a kind, its top ancestor): a mode, an open pair or an open trio. The walk never passes through a pair's modes.
3. For a kind, the walk crosses each ancestor the short way (node 0, constraint, adaptation, node 3), then hops to the next kind's node 0.
4. At the place: node 0, constraint, then adaptation.

Each category's primes go into the code of the dictionary that holds it, so a record in a kind also carries one code per kinds dictionary on its path, and each "also" entry gets codes as if it were the place.

One constraint item and one adaptation item earn every centre pass. Without both, the walk stops in the first pass (code 5 or 10), and the place enters the code once the missing item arrives. A stopped code is lawful: the record is written but collapsed, and recall skips it (section 7).

An uncited turn in Text: 5·2·3·13·41·31·37 = 18,340,530. One citation, in Text+Actions: 5·2·3·7·11·2·3·13·677·661·673 = 54,263,996,366,580.

Codes are coordinate/0 values: canonical decimal strings below 2^1024, never JSON numbers or fixed-width integers, in every layer (Rust, indexes, MCP results, the viewer's JavaScript, and exports, which carry each code by name in coordinate/0's tagged form). Each verified citation multiplies a code by 462. At its second citation the Text+Actions example passes 2^53 − 1, the largest JSON number evidence/0 accepts; beyond it, JavaScript numbers are inexact. A Text code passes 2^64 at five citations and 2^128 at twelve; a trio-26 code at three and ten. The largest, 16 citations in a kind of trio 26, has 194 bits. Indexes answer divisibility from rows of primes and counts, as coordinate/0 advises.

Queries are divisibility tests on the code of the dictionary that holds X. "Under" and "exactly at" read the place's codes, never "also" codes.

- **Under X** (X and its kinds): X's adaptation divides.
- **Exactly at X:** X's node 0 divides and its node 3 does not; every category a walk leaves has its node 3 in the code.
- **Cites at least k verified:** 11^k divides.
- **Includes mode M:** M's adaptation, or the adaptation of a pair or trio containing M, divides the lattice code or an "also" code (recall's `includes?`, section 7).

So a Text+Actions record is under Text+Actions only, but includes both Text and Actions. Views by place read the place in force, not the code.

### Who picks the place

Placement applies at once and is an inference, one place per record. By default text gives Text, tool use Actions, an attachment declared image/* Images and one declared audio/* Sound; test output inside a tool call stays Actions. DSS defaults text and attachments the same way but gives Actions only to its event records. The type list belongs to the rule version. No default gives Motion or Measurements (section 12, item 11), so their records come only from the person's own placements (section 8).

A turn with more than one mode gets an open blend covering them, or else the first mode in block order, with the rest in "also". Blends come from the lists above, never from DSS's `resolve_macro_cube`, which returns the wrong pair for 9 of the 12. An "also" mode opposite one of the place's modes never counts as unmet (section 8). The default place is stored with the capture, so opening a category later moves no record.

A model may claim places for its own session's records the same way; in the first slice, modes only. These never count toward a new category (section 8). The person may move one or several records to a target they pick, and set "also" entries. Each counts as placed by the person and wins over a model's claim and the default; the rule engine decides which claim is in force (section 9). The app never fills in a target from a model's claim or asks the person to confirm one. Labels say "placed by default", "placed by a model" or "placed by you".

A record evidences a mode when the mode is its place, part of its place's blend, or one of its "also" entries.

## 4. Movement rules

Movement rules decide which walks are lawful. They are plain code that names a reason for each refusal, not rules of the rule engine (section 9). The Source column says where each rule comes from.

| Rule | In plain words | Source |
|---|---|---|
| R1 | A centre is not a node. A rest node moves only through its own centre: in to constraint (the lowest prime), then out to adaptation. | DSS, this design |
| R2 | Each half is earned: constraint needs a constraint item, adaptation needs an adaptation item (section 5). An unearned half stops the walk. | This design |
| R3 | After adaptation, step to an odd node of the same path (1 or 3, or 5 or 7), always above adaptation. | DSS |
| R4 | 1 goes to 2; 5 goes to 6. | DSS |
| R5 | 3 to 4, from writing to reading, is always allowed. | DSS, this design |
| R6 | Apart from steps through a centre, the only moves down are 3 to 0 and 7 to 0, each after a full round. The read path is reached only by 3 to 4 and left for the write path only by 7 to 0, so 3 to 0 can happen only after a 7 to 0. | This design |
| R7 | A hop leaves an exit node, follows a route and lands on node 0. Outward is along R9's routes, inward the reverse. Outward is always allowed; inward needs a full round. | This design |
| R8 | A full round is all eight nodes visited since entering. | This design |
| R9 | Routes, to open categories only: core to every mode, pair and trio; mode to its pairs; pair to its trios; category to its kinds. No route joins two modes. | This design |
| R10 | Entering a category, at the start of a walk or by a hop, lands on node 0 and starts a new round. A 3 to 0 or 7 to 0 move keeps the nodes already visited. | This design |
| R11 | No self-loops; dictionary primes only; lawful or refused with a reason. | This design |

Departures from DSS: hops may use an open pair, not only the core; 3 to 0 and 7 to 0 need a full round; there is no 7 to 4 move; entry is node 0, not the centre; earned halves replace DSS's on/off switch for the centre; and self-loops and primes outside the dictionary are refused, where DSS lets both through.

Section 3's record walks climb the core's write path and hop outward only, so, with the place open, only R2 can shorten one. R5, R6's moves down, R7's inward hops and R8 serve walks that use the read path. The core's read path (17, pass, 19, 23, pass, 29) explains a recall (section 7); it is not a walk and is never logged.

### Subject walks

In phase 3, the harness infers a candidate subject and goal from a turn's prompt. It traces claims about that subject using the node positions of an open kind. Each pass through O (constraint) and X (adaptation) records the checked premises, applicable requirements and result of any default or exception, in the roles section 2 gives those words. Missing evidence leaves the relevant claim open and the inquiry can continue. Section 9 governs which claims a later rule can use.

For a descriptive goal, the foundational frame asks about Origin, Distinction, Relation and Manifestation at nodes 0–3. For a transition goal, the transformative frame continues with Variation, Regulation, Coupling and Actualisation at nodes 4–7. Use the [subject walk contract](contracts/subject-walk.md) for these transitions. The ordered trace has its own version and stays separate from the record's placement codes, where node 3 has a role in “exactly at”.

Each claim ends with one of six statuses: strictly established, defeasibly warranted, refuted, unresolved, defeated or unknown. Only a derivation from checked premises through fixed rules is strictly established.

Terms from outside ontologies enter through a kind profile. The profile maps their predicates to node positions, never to primes or codes. A mapping set carries support only in the direction and at the strength its review allows. Their tools' captured reports are checked premises at O. Defaults, exceptions and outranking stay at X. The [ontology contract](contracts/ontology.md) fixes how.

The tests assume Text+Actions open and Text+Images closed.

| Walk (test case) | Verdict |
|---|---|
| 5 | Lawful, stopped: no constraint item; the record is collapsed |
| 5 2 | Lawful, stopped: no adaptation item; the record is collapsed |
| 5 2 3 7 11 2 3 13 | Lawful: one verified citation |
| 5 2 3 7 11 2 3 7 11 2 3 13 | Lawful: two citations; node 2 returns to node 1 through the centre |
| 5 2 3 13 → Text 41 31 37 53 → Text+Actions 677 661 673 | Lawful: outward hops; a rule test, not a derived code (section 3) |
| 5 2 3 13 → Text 41 31 37 53 41 | Refused: 3 to 0 before a full round |
| Text 53 → Text+Images 883 | Refused: that pair is closed |

## 5. The grade

Every record carries a grade counted from its evidence, which sets its recall tier and how long it stays. It is never a gate: every capture is written. The rule engine decides which items count and whether a supersession stands (section 9); plain code counts them.

### Levels and grades

Each factor counts evidence items, v (in DSS, its prime's exponent), and v's band gives a level (`packages/evidence/dss_evidence/quaternary_gradient.py`: `V_BANDS`, `LEVEL_VALUES`, `DISPLAY_SCALING`).

| Evidence count v | Level | Exact value | Display: intact, linked, constraint-and-adaptation |
|---|---|---|---|
| 0 or less | 0 | 0 | 0, 0, 0 |
| 1-2 | 1 | 1/3 | 2, 2, 2 |
| 3-5 | 2 | 2/3 | 4, 4, 5 |
| 6 or more | 3 | 1 | 6, 7, 8 |

Level values are exact fractions, never floats; the record stores their product. The score, the display values multiplied, is shown only and never sets a grade or order; it is full (6 × 7 × 8) only when all three levels are 3.

The lowest level sets the grade, so no factor makes up for another (`derive_soil_grade` in `packages/evidence/dss_evidence/soil_grade.py`). As in DSS, the grade alone sets recall tier and retention.

| Lowest level | Grade | Recall tier | Over time |
|---|---|---|---|
| 0 | Collapsed | None: kept for audit, never recalled | Waits for new evidence |
| 1 | Thin | 1 | Rolls off once one period old, within 4 days of its write |
| 1, while a standing contradiction names it | Disputed | 1 | Expires once over one period old, 4 to 8 days after its write |
| 2 | Established | 2 | A fade tick every seventh period; leaves recall after three (proposed), 80 to 84 days after its write if established from it |
| 3 | Durable | 3 | Holds |

Disputed is DSS's review posture (`review_posture=True`). In DSS's order it sits above thin and lasts one period longer, so a contradiction keeps a thin record in recall one period more.

### What each factor counts

This counting is the first rule version, locked in phase 0 (section 12, item 1). Every item is a logged fact anyone can recount.

| Factor | One item per | Level 3 needs |
|---|---|---|
| Intact | Check passed: valid object; bytes match hash; decrypts; provenance (client, turn id, prompt origin, model and its source, actor), all from the client's own data, never typed by the person or passed by a model; capture path named; schema valid | All six |
| Linked | Link resolved: previous turn; prompt; unique turn id; each verified citation; each later citation; each confirmed link, once per pair | Six |
| Constraint-and-adaptation | Constraint: each witness, one per capture path; each verified citation that quotes a span; each later reply's verified use that quotes it (below). Adaptation: below | Six, one per half at least |

A failed object, hash, decrypt or schema check sets intact to 0 and is a verifier finding. A missing provenance label leaves that item uncounted, so pastes, capture cards and model-written records that no hook ties to their turn reach established at most. A turn id is unique when no record outside its siblings shares its client, session and turn id. Constraint-and-adaptation adds the halves but is 0 if either is empty.

**Witnesses.** A witness (section 2) is a copy of the same reply that came by another capture path, before or after it, equal in bytes after the rule version's stated normalisation. A repeat by the same path is never constraint: a second paste is the person's copy (adaptation), a repeated capture a sibling. So an unmatched paste or import starts collapsed, labelled "saved, not yet in recall" with what would match it, and a reply quoting or citing it adds no constraint item to it. A paste that matches a reply captured by another path counts for that reply both ways: a witness (constraint) and the person's copy (adaptation). A bare paste has no links, so after a match the idle pass folds the copies and recall shows the other one. The viewer labels every collapsed record with the factor at 0 and what would lift it.

**First turns.** A turn with no previous turn, such as a session's first, has only two link items, its prompt and turn id, unless it cites a record. So it starts thin at best, whatever its constraint and adaptation. A later citation or a confirmed link lifts it; a next prompt or a reuse alone does not.

**Capture cards.** A card has no prompt and no provenance. The app numbers each chat's cards under the session id it minted for that chat, so each links to the one before as its previous turn; the relayed id adds links, never constraint (section 6). A card is collapsed at write and thin once its witness arrives and its session id resolves. It is a capture, not model-written.

**Model-written records**, from `record_note`, `record_decision` and `record_supersession`, are written no higher than thin, as DSS caps ingested records (`cap_at_g1`, in its ingestion pipeline). Once an item is counted for one after its write, its count sets its grade.

Adaptation is inferred, never asked for per output. It counts these logged acts:

- the project setting, labelled "by your setting" and never recorded as human (capture mode is a chat's setting);
- the next prompt, unless the client marks it automated;
- a copy: the person copies the record in the app, or pastes or imports it (the app's own capture is not one);
- a reuse: the person opens the record in the app or attaches it to a prompt;
- a later citation that quotes a span.

A later citation counts once per citing session and only from a captured, untainted turn; one by id alone adds a link item only. A session forked, resumed or continued from another counts with it as one citing session (section 6). Citations in model-written records and a model's recall or `get` calls add none. Other repeats count once per record per day.

### Example

An uncited Claude Code turn is captured by hook. Constraint 1 is its display witness; adaptation 1 is the project setting.

| Moment | Intact (count: display) | Linked | Constraint-and-adaptation | Grade, score |
|---|---|---|---|---|
| Written at idle timeout or session end | 6: 6 | 3: 4 | 1 + 1: 2 | Thin, 48 |
| The person's next prompt | 6: 6 | 3: 4 | 1 + 2: 5 | Established, 120 |
| Three later captured turns, in three sessions, recall and quote it | 6: 6 | 6: 7 | 4 + 5: 8 | Durable, full score |

When the next prompt closes the turn, both share one batch, so the record is written established. Without one it rolls off within four days; opening it later is a reuse that lifts it back. A session's first turn, one link short, is thin (60) after the next prompt and established (192) after the three quoting turns.

### Change over time

Grades change only through lineage events, appended records naming the record they change (`packages/evidence/dss_evidence/promotion_decay.py`), written by a capture, a verified use or the idle pass.

- **Promotion:** new evidence lifts the counted grade.
- **Decay:** a period is 345,600 seconds, four days, as in DSS (`packages/ledger/dss_symbolic_ledger/chain.py`). A period's number is the seconds from 1 January 1970 UTC to the store's `received_at`, divided by 345,600 and rounded down; the clock is never store/0's count of writer openings. A record's age is the current period's number minus its write's (DSS's `Decay.apply`). Thin records roll off at age 1 and disputed ones expire at age 2 (DSS's `POLICY_VERSIONS["v1.0.0"]`). An established record gains a fade tick at each age that is a multiple of 7, if established as that period starts, and leaves recall after three (proposed). Ticks follow from the log, as if DSS's decay ran every period, so a period with no run loses none. Durable records hold.
- **Demotion:** a standing supersession drops its target one grade in DSS's order: durable, established, disputed, thin, collapsed. The record stays intact, the viewer names what superseded it, and the step applies below whatever the count gives, so later evidence never undoes it. Several standing supersessions drop a record one grade in all, as DSS's `Demotion.apply` steps from the target's own grade.

Age counts from the write even after a demotion or a lift out of collapsed. So a record that turns thin at age 1 or more is already rolled off, and a demotion takes a thin record, or an established one over one period old, out of recall at once. These windows are first rule-version defaults, recalibrated later by replaying the log under a new version. A record that leaves recall keeps its content until erased.

A standing contradiction makes a thin target disputed, as a DSS review claim does: it marks only a record whose lowest level is 1. It never demotes an established or durable record; recall shows it beside the hit.

**When a supersession or contradiction stands.** It is written at once at its grade and shows in lineage beside its target, but changes no grade until it stands. It stands while the record making it is untainted and established or better by count, even after fading out of recall, until the person retracts it. The test reads that record's own count as of the previous seq, before any demotion, so a replay cannot flip it.

For a model-written one, the test counts as adaptation only the person's own acts on it: copying it or attaching it to a prompt. The project setting, the next prompt, opening it and later citations do not count toward its standing. One copy beside one constraint item gives constraint-and-adaptation 2, level 1, so it takes two such acts (a copy and an attach, or acts on different days, since repeats count once per record per day) or more constraint. It also needs three link items: its verified citations and, when a hook ties it to its turn, that turn's prompt and turn id.

Being superseded does not cancel a record's own supersessions: if B supersedes C and A supersedes B, B and C each sit one grade lower, and retracting A restores B alone. When a supersession or contradiction stops standing, the next recount writes an event restoring the counted grade.

The app follows the rest of these DSS files but leaves out:

- the thin cap at write for captures (it keeps it for model-written records) and the one-step promotion rule;
- for durable records: the six elevation proofs, the full-score precondition, the one-period wait, the velocity cap, the cost budget and cost events;
- making a demoted record uncitable;
- losing a fade tick when no run falls in its period.

### Regrading during and between turns

Grades also move with use: during a turn by verified use, between turns by the idle pass. Every change is a new event with its reason, never an edit, so a record's history shows why its grade moved; inference only proposes (section 9).

**During a turn.** Recall and `get` write a use fact naming the records they returned (section 7). At turn close the app checks the captured reply against the session's use facts since its prompt (for a capture card, since its previous turn), in the reply's write batch. A turn that receives a tainted record is tainted too (section 7).

A reply uses a returned record when it cites the record's id (`record://<id>`) and the record verifies, or when it quotes a span of it. Line endings are unified and runs of spaces become one before comparing. A quote counts when the span has at least 12 words, appears in exactly one record returned in the turn, and is found in fewer than three other records in the read scope. Words are counted by Unicode's default word rules (UAX #29, with no dictionary): each Chinese character, kanji or hiragana counts as a word, and a run of katakana as one. A shorter quote adds nothing beyond a cited id.

A use that quotes a span adds a link item and a constraint item to both records; a use by id alone adds one link item to each, nothing more. Either counts once per citing session, and only from a captured, untainted reply. For the reply, these are its verified citations, so its code gains 7 and 11 (section 3); for the used record, a later citation, which also counts as adaptation when it quotes a span.

**Returned but unused.** A hit the session's captured reply does not use changes no grade. It adds one to the record's unused count, at most once per session, and a later verified use resets it to 0. A return with no captured reply counts as neither, and a record only in `inferred[]` gets no count. Recall sorts by the count only after similarity rounded down to steps of 0.01 (section 7), so it can only move a record down among near ties.

The quote limits are first rule-version defaults, checked in phase 0 by hand-labelling at least 300 reply and record pairs; the 0.01 step is proposed and calibrated there too (section 12, item 8).

**Between turns: the idle pass.** The idle pass regrades the vault in the background. It starts after a set time with no capture, MCP call or viewer change, and daily at a time the person picks, or at the next idle start if the computer slept through it (section 12, item 9). It writes through the one ingester, so a capture waits at most for one idle-pass batch already being written; then the pass pauses. It checkpoints once per run, at the end, since a checkpoint hashes the whole log.

Each run takes records in log order and does five things:

1. **Folds siblings.** A fold event names one reply's versions and the one carried forward. Recall shows that version and lists the others under it; none is deleted.
2. **Proposes links** between records that share a category path, were used in the same turn, or are similarity neighbours.
3. **Re-counts evidence** for each changed record and writes the promotions, fade ticks, roll-offs and demotions that follow. Recall applies counted evidence and decay itself, as of the current period; it waits on the idle pass only for folds and confirmed links.
4. **Updates the uncovered count** for section 8's map and candidates.
5. **Rebuilds the similarity index** beside the old one when the similarity model changes. The old index, and the old model that embeds queries for it, serve recall until the new one is complete; then both swap in one step.

**Confirming links.** A proposed link counts only once the rule engine confirms it on a checked fact (section 9):

- a shared-category depth of 2 or more (section 7), that is, a shared kind;
- a verified quote or citation between the two records;
- the person's own later use of both together, such as attaching both to one prompt.

A confirmed link adds one link item to each record, once per pair. A shared mode alone confirms nothing, since most records share one.

**Relinking.** When the person moves a record, the idle pass retires the links its old category path confirmed, adds those its new one confirms and re-counts both records, each as an event.

**Reproducible.** On the same log seq, rule version, similarity model version and period, the idle pass writes the same events, and a re-run writes nothing new (section 9). A pass keeps the seq and period it started at until it finishes, across runs; records written meanwhile wait for the next pass. Once similarity proposes links (phase 2), the run report lists the pairs and model version, and a re-run reads them from the log.

**Budgets and safety.** The idle pass never opens a category; it may only raise a candidate (section 8). It never counts a model-written record's citation toward the cited record, or a tainted record as evidence, and never deletes content. Each run has a time budget and a write cap and writes whole batches. These and the batch size are settings measured in phase 0, never rule inputs: they decide where a run stops, never what an event says. A run that stops early resumes at the next idle time. If no run has finished in a day, the scheduled run writes between captures instead of pausing (proposed), so steady capture cannot starve it. The viewer shows the last run report: the seq and period it ran as of, its counts, what it left undone and why it stopped.

**Where this comes from.** As in CER's note `docs/enrichment.md`, use counts only from recorded uses, never routine reads, and background passes run at a stated log position, within budgets, with a run report. Unlike it, recall writes a use fact, a verified use can raise a recall tier, similarity and joint use may propose links, and the person's copying or attaching, never an approval, lets a model's supersession stand. DSS instead tagged every retrieved record, used or not, and up to 12 neighbours with the turn's words (`orchestrator.py`). Section 11 says how the rules limit the feedback loop.

### Checks and limits

A record stores its grade inputs and written grade. A verifier recomputes every grade, decay and demotion as of any seq, re-running the rule set each event names (section 9); a mismatch is a finding naming the factor or rule.

Grades resist accidental or third-party edits, not someone who controls the device; only an off-machine anchor file detects a rebuilt store. A full score means "a faithful copy, well linked, checked and used", never "correct".

## 6. Capture, writing and shown

Every capture is copied from bytes on the machine and written to the signed log at once, at its grade.

### Writing

In phase 3 the harness can propose the subject, goal and assertions during the turn. Turn close saves the structured input and derives the subject trace through the same ingester from checked facts at a named log position. The trace can record open claims and can finish without holding up capture or the reply. See the [subject walk contract](contracts/subject-walk.md).

Each write is one store/0 batch, all or nothing: the prompt if new, the turn's record (its sealed blob sits beside the log, written first), the witness if any, the place and the grade inputs. One ingester holds the store lease; hook input is labelled unauthenticated.

Hook turns are written at turn close: a new prompt id, session end or an idle timeout (a setting). A closing prompt goes in the same batch, as the turn's next-prompt event. Capture cards are written when the tool call arrives.

**Session lineage.** When a client's hook input names the session a new one was forked, resumed or continued from, the app records that parent. A session and the sessions descended from it form one family, and section 5's once-per-citing-session counts are per family, so a fork's copied history cannot count the same use twice. Where the client names no parent, each session counts alone and its record says the parent was not given.

**Gaps are recorded.** Turning capture on or off for a project or a chat is an event. When a client's turn or prompt ids, or its transcript, show turns the app did not capture, turn close writes a `not-captured` event naming the gap and its likely cause: capture off, the app not running, or a hook lost. Lineage and `session://` show the gap. Nothing is inferred from it, and recall never reads it as an abstention.

Every version of a reply (repeated Stops, rewinds, edits, alternate versions in an export) is its own record, linked as a sibling. The version carried forward gains the next prompt, so the others sit lower. A person's edit is a new record with the person as actor.

The secret screen, a local scan for keys, tokens and passwords, redacts hits before writing, and the record says plainly that it was redacted. The witness is compared before redaction, so a match still counts.

**Withdrawal and erasure.** The person's everyday way to take a record out of use is to withdraw it. A withdrawal is an appended event naming the record; nothing is changed or removed. A withdrawn record keeps its blob, its grade history and its lineage. Recall, `get` and the brief skip it and say it was withdrawn, and lineage shows it beside its withdrawal. The person may restore it by a later event, and the restore holds from the next read. Withdrawing and restoring are the person's acts alone; a model can do neither. A withdrawal changes what is served, not what was written: the record's own grade and the counts it gave stay as they were. Erasure is the rare act for content that must not remain, such as a captured secret or a request to delete someone's data.

Checkpoints come once per idle-pass run (section 5); the person may also export an anchor file. Erasure destroys the blob key, re-wraps the key file, and deletes blobs, index rows and similarity index entries. It rebuilds both indexes and the write-ahead log, appends a tombstone and lists what remains. The current anchor file lists erasure tombstones and the person's withdrawal and restore acts, and the erase screen offers a fresh anchor file. The key and anchor formats and their compatibility are listed in [section 12](#versioned-readers-and-bounds). A vault restored from a backup made before an erasure is behind such an anchor: on opening it, the app re-applies each listed erasure from its tombstone, writes an event saying so, and only then reads. A backup restored without a later anchor file cannot be checked, and the app says so.

### Shown

Shown is the client's display of a reply at capture. No shown event is logged: the display text is stored only as the witness, and opening a record later is a reuse.

In Claude Code the display hook's text is the witness. If it differs from Stop's text, both are written as siblings without the witness item, and the difference is marked. A capture card's witness is the hash of what it rendered (below).

### Copy per client

Each client gets the most automatic copy path it supports.

| Client | How | Effort | Writes once | Ships |
|---|---|---|---|---|
| Claude Code | Plugin hooks: prompt, displayed text (witness), tool use, Stop's message, model | Install; opt in per project | Yes | First slice |
| Desktop sessions on the computer | Same plugin; cloud-run chats reported as not captured | Install; opt in | Partly | First slice, if its spike passes |
| Codex CLI, Cursor | Stop or response hooks, by turn or generation id; transcript as witness | Hooks once | Yes | Phase 2 |
| Desktop chat (local server) | Capture card, else paste | Capture mode per chat | Partly | First slice; cards if their phase 0 test passes |
| claude.ai, ChatGPT | Paste box and hotkey; import (alternate versions become siblings) | Paste or import | Yes | Paste first slice; import phase 2 |
| Desktop on a third-party provider | Import the session audit log | Run the import | Yes | Phase 2 |
| LM Studio, Open WebUI, Gemini CLI | Paste, import, filter or hook (untested) | Varies | Yes | Paste first slice; others later |

Claude Code is documented, Codex confirmed in source, others unconfirmed.

**Pastes are kept.** A paste, by box or hotkey, is written at once as "saved, not yet in recall" (section 5), with what would match it for that client: its hook capture, transcript or capture card where it has one; for claude.ai and ChatGPT, an import from phase 2. Another paste never matches it.

### Write tools

Models write through these tools, and every write lands at once. Each result carries a short `why`, plus `why_not` codes when refused or not counted (section 9).

- The person runs `/capture-mode` to turn capture on for one chat. The app logs the chat's setting and gives the chat a new session id.
- `capture_answer {session_id, text, place?}` returns `{capture_id, why, why_not?}` (MCP Apps hosts, after /capture-mode).
  1. The model calls it once, with the answer and the chat's session id.
  2. The app writes the record as that session's next turn, numbered in log order. With no constraint item yet, it starts collapsed.
  3. The card renders the text the host passed it as the tool input, never text fetched back from the app, and sends its hash through the app-only `card_shown`. A match is the witness, a constraint item.
  4. The card shows the grade; there is nothing to press. Without a hash, the record stays collapsed.

  A local server sees neither the person's prompt nor the host's chat or message ids, so the session id and turn number are the app's own; phase 0 records whether hosts pass theirs. When the session id resolves to a logged setting, the turn number counts as a unique turn id, the turn before as the previous turn and the setting as adaptation, so a card reaches thin once its witness arrives. The relayed id adds links, never constraint. Otherwise the card stays collapsed (`why_not: session-unknown`). The server cannot tell a regenerated reply from a new turn.

  A `capture_answer` record counts as a capture, not as model-written: it is the answer as shown, witnessed by its rendered hash.
- `place {target: current | own-session record, category, also?}` returns `{claim_id, state: in_force | same_as_default | outranked | refused, why, why_not?}`, labelled "placed by a model". The person's claim outranks it (section 3).
- `flag_turn {record, reason}` returns `{flag_id, why}`. A model flags one of its own session's turns as suspected injected content. The flag taints that session from the flagged turn on, as a tool read would (section 7). It never clears taint, lowers a grade or touches another session's records, so an injected flag can at most stop its own session's uses from counting.
- `record_note`, `record_decision` and `record_supersession` cite records by quoted span or by id. They are written as the model's, at once and no higher than thin, as DSS caps ingested records (section 5). Only a verified quoted span adds a constraint item to the note itself; an id alone adds it a link item only, and the cited record gains nothing (section 5). A note may mark a citation `contradicts`. A supersession or contradiction acts on its target only while it stands (section 5).

## 7. Recall

Recall has two halves: an exact half filters and orders by rule; a similarity half ranks within that result and adds labelled neighbours. Both indexes are encrypted and rebuildable from the log.

### The exact half

The exact half is deterministic: every hit can be re-derived, and it abstains with a reason when nothing matches. Only the exact half, with the rule engine (section 9), decides hits and abstention. Codes follow coordinate/0's indexing rules; words are keyed by term id, with no plaintext vocabulary.

- **Contains at least:** "under X", "exactly at X", "includes mode M" and "cites at least k" are section 3's divisibility tests.
- **Shared-category depth:** a path is the place's block x1 (1-26) and up to two kind slots x2 and x3 (each 1-26, or 0 when absent; x3 is 0 whenever x2 is). It is coded z = x1 + x2·29 + x3·29². For two different paths, the number of times 29 divides z_a − z_b is the shared depth: the number of leading slots they share (0, 1 or 2). Identical paths share all the slots they have (1, 2 or 3). Integers only. A phase 0 test checks every pair of the 18,278 valid paths.

### The similarity half

The similarity half is inferential: an on-device similarity model, shipped inside the app, ranks records by closeness of meaning, on the CPU. Phase 0 chooses the model in its timing spike. The lead candidate, multilingual-e5-small (MIT licence, 384 numbers per entry), adds about 470 MB at 32-bit precision, or perhaps 120 MB in an 8-bit form not yet measured. The model version also covers its runtime build and settings.

Search compares the query with every entry, with no approximate index, and breaks ties by record id. The model's own floating-point run can differ slightly between processors, so the same query, index and model version give the same answer on the same machine, not across machines; so the idle pass logs its proposals, and a re-run reads them from the log (section 5). New records enter the index as they are written.

Its results are always labelled inferred and never change a record, place or grade; similarity is never evidence, and its scores never enter a rule (section 9). It may propose a link to the idle pass, which counts only once a deterministic check confirms it (section 5).

### The query

The query tool returns exact hits and labelled neighbours separately.

`recall {query, place?, includes?, near?, kinds?, since?, until?, client?, model?, session_id?, inferred?, limit ≤ 20}` returns `{hits[], inferred[], abstain?, notice, why_not?}`. `includes?` names a mode. `inferred?` defaults to true; false turns off step 7.

1. Search the caller's read scope (default: same client and project), skipping collapsed, rolled-off, expired and faded records, each for a stated reason.
2. Look up term ids without allocating; report unknown terms. Every known term can match, whatever its document frequency.
3. `place` and `includes` filter exactly; `near` orders by shared depth.
4. Order by recall tier, highest first; within a tier by depth (with `near`), terms matched, rarest term, fewer fade ticks.
5. Then by similarity rounded down to steps of 0.01 (a default, set in phase 0), lower unused count (section 5), checkpointed first, newest.
6. Verify hits against the newest checkpoint, newer hits by the hash chain from it; drop failures; never return erased or withdrawn records to models.
7. List up to 5 similarity neighbours beyond the exact result in `inferred[]`, above a floor phase 0 sets; never in `hits`, and never a tainted record.
8. If no hit survives, abstain, even if `inferred[]` has entries. `abstain` names the first reason that applies, in a proposed order (section 12, item 5): out-of-scope, unknown-place, unknown-terms, none-verified, no-match. `why_not` lists every reason that applied. If `inferred[]` has entries, `notice` gives the reason and says: "No record matched. inferred[] lists similar records; they are not hits."
9. Write the use fact (below).

Steps 1, 2 and 6 apply to `inferred[]` too. Each hit carries a short `why`, for example:

> Under Text (37 divides); shares Text → Invoices (depth 2); words invoice, vat (2 of 3); established, score 120; similarity broke a tie (inferred).

Quotes carry "verified means unaltered since recording, not correct"; inferred neighbours carry "similar; not evidence". Record codes in any tool result are decimal strings (section 3).

**Taint.** Turns made after reading outside content are tainted: labelled and kept out of `brief://`; their uses and citations add nothing to other records, and they are never category evidence. A turn that receives a tainted record in `hits[]` or from `get` is tainted too, as is every record the model then writes. Returned text comes back as quoted data, with its taint label. A model's `flag_turn` taints its own session from the flagged turn (section 6). Only the person can clear a turn's taint. Clearing is the person's act and an overturn condition on that taint (section 9), so the turn's uses count from the next recount; clearing one turn leaves the taint it passed on until each receiving turn is cleared too.

Other tools: `get`, `history`, `lineage`, `verify`, `places`; resources `record://`, `session://`, `brief://`, `map://places`. `get` can return a record that is not in recall, with its `why_not`.

### Use facts

Each recall or `get` call writes one use fact, which feeds regrading. It names the calling client and session and every record id returned, `inferred[]` included, never the query text. The call itself adds nothing to any grade (section 5). In a Desktop chat the session is the one /capture-mode gave, when the model passes its id.

A returned record that the session's captured, untainted reply then quotes or cites, verified, is a verified use, which adds items to both records as section 5 says. This holds for a record returned only in `inferred[]` too: the verified quote, not similarity, is the evidence. A hit the reply does not use changes no grade; it only raises the record's unused count (section 5).

## 8. How a new category earns primes

Pairs, trios and kinds open under one rule: recurrence makes a candidate eligible, distinctness warrants primes, and either the person decides or use does. A candidate that is clearly mutually exclusive opens without the person, on probation, and stays only if its use beats the categories already open; every other outcome is the person's to pick. Nothing waits for the person, and the person's act outranks every rule here. Budgets keep openings rare. [Proposed growth](proposed-growth.md), accepted on 2026-12-13, gives the reasons and sources. Category claims come in phase 2 and kinds in phase 3; from then the rule engine checks eligibility, makes the distinctness suggestion and holds each decision's overturn condition (section 9).

Every category carries a **definition** (at most 280 characters), a **scope note** (in and out) and **aliases** (other words for it). All are sealed and shreddable.

### Step 1: eligibility

The app refuses a proposal, with every reason that applies, unless the position is valid and closed and the threshold, screen and budget pass. Prerequisites must be open: a trio needs its three pairs; a kind needs its parent open for 14 days.

| Candidate | Evidence needed (person-tunable) |
|---|---|
| Pair | 6 records evidencing both modes; 3 sessions; 2 days |
| Trio | 7 records evidencing all three modes; 3 sessions; 2 days |
| Kind of X | 8 established or durable records in X that the proposal cites; 4 sessions; 3 days |

Evidencing a mode is defined in section 3. Only evidence a model cannot write counts: established or better, captured rather than model-written, untainted, from sessions other than the proposing one (any, for an idle-pass candidate), and placed by default or by the person, "also" entries and moves of several records included. Meeting the threshold opens nothing.

Defaults reach only Text, Images, Sound and Actions (section 3), so every pair and trio with Motion or Measurements needs the person's own placements.

### Step 2: the distinctness test

The candidate is compared with its siblings and parent, on its definition and the records it covers, never on its name.

| Candidate | Siblings | Parent |
|---|---|---|
| Pair | Other open or pending pairs | Its two modes |
| Trio | Other open or pending trios | Its three pairs |
| Kind of X | X's other open or pending kinds | X |

- **Definition.** The person sees the candidate's definition and scope beside each sibling's and the parent's. Does one already capture it, and does a pair or trio mean more than "these modes at once"? The same idea in other words or languages is one meaning.
- **Records.** C is what the candidate covers: eligible records evidencing all its modes, or a kind's cited records. S is what a sibling covers. The app shows the shares both ways and how much of the parent C covers; for a pair or trio, which parent share counts is still open (section 12, item 4).

The bands compare whole counts, never decimals: "4/5 or more of C lies in S" means 5 × |C ∩ S| ≥ 4 × |C|.

| Starting band (uncalibrated) | Suggests |
|---|---|
| C covers 4/5 or more of the parent | Same as the parent |
| 4/5 or more of C lies in sibling X, and C covers 4/5 or more of X | Same as X |
| 4/5 or more of C lies in sibling X, but C covers less than 4/5 of X | Refinement of X |
| C and every sibling share 1/5 or less of the smaller (5 × shared ≤ the smaller count) | Mutually exclusive, if the definition agrees |
| Anything else | Nothing; the person judges |

The app shows every band that holds. Same as the parent outranks the others. When two others conflict, or 4/5 of a sibling lies in C but not the other way round, it suggests nothing (section 9). The person always decides.

### Step 3: four outcomes

| Outcome | Result | New primes |
|---|---|---|
| Same as X | Its words become aliases of X | None |
| Refinement of X | A kind nested in X, at a free slot | That slot's |
| Partial overlap | No new category; records carry the existing ones together: one place plus "also" entries, each with its own named code | None |
| Mutually exclusive | Opens at its fixed position | That position's |

While pending, a proposal holds no records and claims no position. Writes never wait for it, and other clients never see it.

### Step 4: a reasoned rule

Each decision is logged as an evidence/0 record on the changed category, with what would overturn it, and the rule engine keeps it as a default rule with that overturn condition. For example: "Text+Actions is distinct: no sibling definition captures it; at most 1 in 9 of its records lies in any sibling. Overturn if 4/5 of its records come to lie in one sibling." The idle pass re-checks these conditions as records arrive and tells the person when one holds; the notice changes nothing by itself.

Reopening is a new decision, and positions are never renumbered or reused. A category later found to overlap is retired, its records pointing to the survivor, or made an alias of it.

### Opening on probation

A candidate opens on probation when all of these hold:

1. It passes step 1's eligibility, unchanged.
2. Its records pass step 2's test as mutually exclusive under stricter automatic bands, in whole counts: at most 1/9 of the smaller count shared with every sibling (9 × shared ≤ the smaller); covering at most 3/5 of its parent (5 × |C| ≤ 3 × |parent|); and holding at least twice step 1's record count.
3. No standing overturn condition names an earlier candidate over the same records.
4. The period's budget for automatic openings is not spent.

Same as, refinement and partial overlap still need the person, and so do pairs and trios with Motion or Measurements, which defaults never reach. A model drafts the definition, scope note and aliases. They are sealed and shreddable like every definition, but they are a label, not evidence, and the person may edit them at any time.

A probationary category takes its position or slot at once, as a default rule, "this category stands", with the overturn conditions below. Its records keep their place in the parent as well; retiring it moves them back by an event, and its slot stays dormant, never reused. Probation lasts 7 periods. With too little to judge at the end it is extended once, then retired.

### Leaving probation by use

A category exists to bring the right records nearer, so that they are used more and move toward the full score. Every count comes from logged facts, in whole numbers.

- **Paired use.** In each recall that returns both a probationary record and a record sharing only the parent, plain code counts which one the captured, untainted reply verifiably used, once per citing session. Both answer the same query, so the comparison controls for how hard it was. The category passes when its share beats the parent-only share by 6 to 5 (5 × used_k × returned_p ≥ 6 × used_p × returned_k), over at least 20 such recalls.
- **Agreement across sessions.** Each session with a paired recall votes once: for the category when its own counts meet 6:5, against it otherwise. A forked, resumed or continued session votes with its parent (section 6). Of n votes, at least 4, with k for it: 3 × k ≥ 2 × n agrees to keep it, 3 × k ≤ n agrees against it, and anything between is too little to judge. None, a third, two-thirds and all are the only thresholds. Each category's votes are its own sessions', never composed from its parent's.
- **Movement.** The share of its records whose lowest level rose in the window is no lower than the share among the parent's other records.
- **The person's acts.** Placements into it count for it and moves out of it against it. A claim, rename, merge or retirement by the person ends probation either way.
- **The semantic assessment.** A pinned evaluation asks whether the definition restates a sibling's, and whether, given the definition, held-out members can be picked from among sibling records. The app runs no model for it: a client's model answers through an MCP tool, in a turn a hook captures, and the answers are counted as a captured report (section 9). It can only retire a category, never open or keep one.

It is kept when paired use, agreement and movement pass and no overturn condition holds. It is retired when paired use or movement fails, the sessions agree against it, or the assessment defeats it. Either outcome is an event naming the counts, the rule version and the model version. A kept category keeps its overturn conditions, and the idle pass raises it again if paired use later falls below parity.

### Saturation

A category is saturated when the records it gains stop adding anything. A gained record adds something when, by the window's end, a captured reply verifiably used it, its lowest level rose, or it began a new branch of the category's record tree. Of g records gained, at or above a floor, with a adding nothing: saturated when 3 × a ≥ 2 × g, clear when 3 × a ≤ g, unchanged in between. A parent with all six kind slots open or dormant is full. Each change of mark is an event naming its counts and rule version; the mark sets no grade, order or score.

- Under a saturated category the idle pass raises the record tree's eligible branches as candidate kinds first. With none, the category is exhausted rather than too broad, and the pass raises nothing there until the mark clears.
- Under a full parent or at the third level, growth goes to siblings elsewhere, never deeper.
- A saturated category's record count counts toward nothing: not toward keeping it, its parent's paired use or a budget. A probationary one saturated at its window's end is judged as it stands, never extended.
- Opening or retiring a category moves no record's level or score, since no level item counts a placement (section 5). Placement alone cannot pass the movement test, and the full score means the same however far the categories grow.

### Candidates from the record tree

Models and the idle pass propose. The idle pass also builds a record tree under each open category: an ultrametric clustering of its eligible records over their term ids, linear in the record count, with no seed and no floats, ties broken by record id, such as Baire-metric clustering. It is derived, rebuilt from the log, and erasure removes a record from it. Each branch that passes step 1 is a candidate defined by its record set, never by its words, and goes through the same steps as a model's proposal.

The order in which the tree reads a record's terms decides where it splits. Term ids are keyed hashes, so their own order means nothing. The rule version names the order and how ties break, ending with the term id. One order, taken at a named log position, holds throughout a measuring window, so a new record cannot move the branches a saturation mark counts. Working out the order is part of the tree's cost, within a limit the rule version states.

### The uncovered count

A record is uncovered when it sits at a category that has kinds but fits none of them. It is also uncovered when its "also" modes have no open pair or trio (the unmet pair count). An "also" mode opposite one of the place's modes never counts as unmet, since no pair or trio can hold both; a kind of either mode is how such records gain a closer category.

The viewer's map, never `map://places`, shows unmet pair counts per closed pair or trio and uncovered counts per parent, with how many step 1 would count. A rising count signals a search for a new category through steps 1-4. The idle pass keeps the counts current and may raise a candidate, never open one (section 5); only the rule engine opens one, on probation.

### Category tools

Models propose categories through three tools. Opening or retiring one is the person's act, in the app, or the rule engine's under probation (above); a model never opens one.

- `open_category {address, name ≤ 40, definition ≤ 280, scope {in, out}, aliases[], evidence[], counter_examples?[], closest?[], claimed_outcome, node_names?}` returns `{proposal_id, state: pending | refused, why, why_not?}`.
  - `closest` lists siblings the model compared; `claimed_outcome` is exclusive, refinement_of X, same_as X or partial_overlap.
  - Counts, thresholds and overlaps stay in the app; models see outcomes through `places`.
  - `why_not` lists every refusal that applies: invalid_position, already_open, prerequisite_not_open, not_eligible, name_in_use (a display clash only), screen_hit, budget, cooldown. These are the eligibility rule's overturn conditions.
- `rename_category {address, name, reason}`: display name only. A new definition is a new proposal.
- `retract_category {address, reason}`: withdraws the model's own pending proposal.

Budgets per vault: 1 proposal a day, 3 pending, 2 renames in 30 days, a 30-day cooldown after retraction, 12 categories beyond the modes. Caps: 26 slots per parent, depth 3. Idle categories turn dormant after 90 days, never removed. What the 12 counts, what dormancy changes and whether a refusal uses budget are still open (section 12, item 10).

### Rule for builders

The repository's agent instructions state this rule, and CI enforces it.

> A prime stands for a category, never for a word, label, id, hash or record. A new prime needs a distinct candidate, and either a person's decision or a probation it survives by use. If you are about to map words to primes, stop and ask.

### Lesson from DSS

DSS gave every word its own prime, in first-seen order, and until December 2026 tested new categories by name only. Measured: 20 of 23 hand-built synonym, inflection and translation pairs shared no prime among their content words, and on one archived ledger shared-prime retrieval equalled keyword overlap in 206 of 206 queries. The same word had different primes across stores, and a name-only test let "hearing" open beside `auditory`.

So this design keeps words out of primes and tests meaning before granting any.

## 9. How decisions are made: the rule engine

Some decisions have exceptions, a precedence or a later reason to undo them. The app writes these as versioned rules, so every outcome says why and what would overturn it.

### What it is

The rule engine is a Rust library (a crate) in the app's repository. It depends on nothing in the evidence store, calls no outside program, reads facts derived from the log and writes ordinary evidence/0 events through the one ingester.

- **Facts** are typed values ("the person placed record r in Images at seq n"), never parsed text.
- A **fixed rule** holds whenever its facts hold. A **default rule** holds unless an **overturn condition** applies. Anything that must be blockable is a default rule.
- Each rule set declares which conclusions conflict, such as two places for one record. Of two conflicting default rules, one may **outrank** the other; if neither does, the outcome is "undecided", with both reasons.
- Rules run in stages, each after the rules it reads from, so results never depend on rule or fact order. The rule checker in CI rejects rules that depend on each other in a loop.
- Hitting a limit is an error event, never a silent stop.
- A run can say of each rule that it fired, which overturn condition blocked it, which facts were missing or which rule outranked it: "why" and "why not".

Rule text is plain TOML, a simple settings-file format, an estimated 150-300 lines, with 900-1,500 lines of Rust beyond section 10's other sizes.

### What it decides

| Decision | Facts it reads | Outcome | Section |
|---|---|---|---|
| Which place is in force | Default place; a model's claim on its own session's record; the person's claims and retractions; open categories | One place, labelled by source; the person outranks a model, a model the default, and each source's later claim its earlier one | 3, 6 |
| Which evidence counts | Quote and id matches; verify results; matching copies by path; taint; author; what is already counted | Items admitted, or refused with a reason (tainted, not captured, model-written, already counted, same capture path, unmatched paste); an id alone gives a link only | 5 |
| Whether a supersession or contradiction stands | The maker's own count before demotion, at the previous seq (for a model-written one, adaptation only from the person's own acts on it); taint; retraction | Stands or not; Disputed; one-grade demotion; restored at recount | 5 |
| Recall eligibility and abstention | Record states (say, rolled off or unmatched paste); scope; unknown terms or place; verified hits | Recalled or skipped with a reason; abstain reasons, in an order still to decide (section 12, item 5) | 7 |
| Link confirmation and relinking | Proposed pairs; a shared kind; a verified quote between them; the person's joint use; taint | Link added or retired, naming the confirming or missing fact | 5 |
| Category eligibility (phase 2) | Section 8's step 1 checks and counts | Pending, or refused with every reason; refusal codes are the overturn conditions | 8 |
| Distinctness suggestion (phase 2) | Overlap bands | One suggestion or none; the person decides | 8 |
| A reasoned rule (phase 2) | The person's decision; later overlaps and siblings | A notice when its overturn condition holds; nothing else changes | 8 |
| Opening on probation (phase 2) | Eligibility; the automatic bands; standing overturn conditions; the budget | Opened on probation, or left for the person with every reason | 8 |
| Leaving probation (phase 2) | Paired use; votes by session; movement; the person's acts; a captured semantic report | Kept, extended once or retired, naming the counts and versions | 8 |
| Saturation (phase 2) | Records gained and what each added; open and dormant slots | Saturated, clear or full; steers the idle pass only | 8 |
| Subject assertions (phase 3) | Saved harness proposals; checked evidence; applicability and constraints for the subject and context | Status and derivation for each assertion, with prior results linked on revision | [Subject walk contract](contracts/subject-walk.md) |
| External ontology traversal (phase 3) | Pinned modules; curated mapping sets and their review; admitted tool reports | A fixed or default rule per traversable mapping, or none with a reason; admitted facts, scoped missing entries and inapplicable classes | [Ontology contract](contracts/ontology.md) |

The first five ship in the first slice. Hints to models on what to try next wait for phase 2 and a test showing models use them; they are never a gate.

### What stays plain code

Hashes, signatures, encryption and erasure; byte checks (matching copies, quote spans, schemas); levels, level bands, the score and the lowest-level rule; record codes, divisibility and shared-category depth; movement rules, record walk derivation and subject walk transition checks; similarity scoring and ranking; recall ordering; counting and period arithmetic; the secret screen and leak scan; idle-pass scheduling and budgets.

These have no exceptions or precedence. They produce the facts rules read; rules never compute them.

### How a decision is recorded and replayed

- **Rule sets are data**, compiled into the binary or person-tuned (section 8), and written once to the vault as an ordinary record, `pneuma-rules-<name>/<n>`, with its hash. A set runs under the engine it names. All six shipped sets name `pneuma-reason/0` and retain their ids and hashes. Elsewhere, "the rule version" means the rule sets in force.
- **Conflicts and requests for a check.** Either engine can read the explicit `undecided:<conflict>` key of an earlier stage. Under `pneuma-reason/1`, `unknown:<predicate>` and `unresolved:<predicate>` read the status of a registered claim at a completed earlier stage. They can conclude requests for a check. Claims, counted conclusions and overturn conditions cannot read these statuses or requests. This engine also accepts the reported facts described below. [Reason contract](contracts/reason.md)
- **Thresholds**, such as the 12-word quote, the decay windows and the eligibility counts, are parameters of a rule set version. Tuning one makes a new version.
- **Each event a run writes** carries the seq its facts were read at, the rule set id and hash, the engine id, the period age counts to and, if it read an inferred fact, the similarity model's name and version.
- **A re-run writes nothing new.** A run is keyed by subject, rule set hash and seq. Age-dependent events (fade ticks, roll-offs, expiry) are plain-code events outside rule runs, keyed by record, period and the hash of the rule set holding their windows. Events keep the conclusion and the ids of the rules and overturn conditions involved; `lineage` and `verify` recompute the trace.
- **The verifier replays** the named rule set on the facts at the event's seq. A mismatch is a finding naming the rule.
- **A new rule version is its own event.** Old events stay valid under their own version; the idle pass re-runs under the new one within its budgets.
- **What tools show.** Each MCP result carries a short `why`, and refused, abstained or not-counted results add `why_not` codes; full reasons come only through `lineage` and `verify`. The viewer shows "why" and "what would overturn it".

### Inference proposes, determinism confirms

**Checked facts** come from plain code over the log: byte and hash matches, verify results, counts, ages, taint and the person's acts. **Inferred facts** come from models and the similarity half, such as a neighbour, a model's place claim or the claims in a model-written record. Each is labelled with its source and model version.

**Reported facts** come from a client's hook input that the app cannot check: a session id, a turn or prompt id, a parent session or the model's name. They key and link records, as the once-per-citing-session count does, but no rule concludes an evidence item from them alone, and tools show the model's name as reported by the client, never as attested. A fact a client did not give is recorded as not given, never filled in.

**Tool reports.** The app runs no outside tool. A report from a reasoner, validator or test runner is checked only when a hook or CI capture of a run the person or CI started brings it in, with the tool's name and version and the hashes of its pinned inputs and output; plain code checks those bytes and hashes. A report a model ran, wrote, quoted or pasted is inferred. An admitted report is overturned when a pinned input changes, its tool version is withdrawn, or a later report from the same tool on the same inputs disagrees ([decisions](decisions.md), 2026-12-12; [ontology contract](contracts/ontology.md)).

- No rule whose facts are all inferred may conclude an evidence item, a confirmed link, a hit, eligibility, a band or an opening. The rule checker rejects such a rule, and a test case checks it.
- Similarity scores never enter a rule; they only order results. Nor do a model's claimed outcome, counts or overlaps: the app computes its own.
- No model output overrides a rule's conclusion. A rule opens a category only on probation, under section 8's automatic bands, and retires one only when probation fails; every other opening and retirement is the person's act, and the person's act outranks both.
- Overturn conditions read only evidence a model cannot write, so injected content cannot trip them; checks on a model's own proposal (section 8's refusal codes) can only refuse that proposal. The one exception is section 8's semantic assessment, a captured model report from an untainted turn: it can only retire a category, which moves no level, so the most injected content can do through it is return records to their parent.

### Lesson from DSS

DSS has an engine of this kind, and it decides almost nothing. Its evaluator gates new categories, which no archived record shows, and sends the model advice that DSS's own navigation never acts on. Of the 3,602 rule sets its archived ledgers record with chat turns, ingested records and one metadata revision, only the revision's holds a default rule, and none holds an overturn condition. Its storage backend for an outside engine sends it no rules and is off by default; the app does not depend on it. Its results also depend on rule order.

So here every rule and overturn condition must change some outcome, shown by tests that remove each one. Shuffle tests and fixed cases with known answers (conformance tests) catch order and logic bugs, and each decision has one rule set for every caller. The app takes DSS's idea, not its code or label. Sections 10, 11 and 12 list the tests, the risks and what is still open.

## 10. Build phases

Phase 0 locks the rules every record depends on and runs spikes; then a macOS first slice ships and the app widens.

### Phase 0: decisions, contract, spikes

- **Lock order.** Before any vault: the profile ids (fixed: pneuma, section 12) and section 5's counting, decay and quote rules (items 1, 2 and 8), whose numbers ship as first rule-version defaults, recalibrated later by replaying the log. Item 9's numbers are settings measured here; item 3's model is chosen in the timing spike; items 5 and 7 are settled before the first slice; items 4 and 10 wait for phase 2, and item 11 can follow as a new rule version. Every spike that writes to an evidence store uses synthetic data: scripted chats in throwaway projects.
- **Codes and walks.** Dictionaries load under the evidence store's loader, whose behaviour the vectors it passed at CER commit `015d60cd` fix, and codes encode, decode and divide as coordinate/0 says; a 194-bit code round-trips as a decimal string through MCP, the viewer's JavaScript and exports. Movement rules and walks, stopped walks included; shared depth over every pair of the 18,278 valid paths.
- **Grades.** Band boundaries, witness disagreement, a cited record erased, promotion, decay and demotion as of each seq; a session's first and last turns and a single-turn session; a middle turn citing three verified records; a record cited twice; a citation by id alone; a repeated paste, then a match by another path.
- **Supersession and taint.** A chain of three versions with the newest retracted; two supersessions of one record; a contradiction of a thin and of an established record; a model-written supersession that stands only after the person's own acts; a tainted hit tainting its turn and staying out of `inferred[]`.
- **Regrading.** A verified use, an unused return, a place correction that relinks, and an idle-pass re-run that writes nothing new.
- **The rule engine** (section 9). Shuffled rules and facts; removing each rule and overturn condition; outranking, and "undecided" without it; a why-not for a missing fact; a link retired after a move; a rule on inferred facts alone rejected; a limit that ends in an error event.
- **Distinctness.** "Bills" beside "Invoices" comes out Same as; one passage in two languages lands once; a word-to-prime map fails CI.
- **Clients.** Claude Code and Desktop: displayed-versus-Stop byte equality, hook latency, automated prompts, repeated Stops, rewinds. Which clients keep attached files, and their declared types. A reply from claude.ai's or ChatGPT's copy button matches the same reply in that client's export; what the hotkey reads.
- **Capture cards.** A local view can call the server, and a restatement eval reaches 95% single-write; otherwise paste. What a tool call carries in each host, and whether hosts pass chat and message ids.
- **Spikes on a synthetic 50,000-record vault.** Both recall halves timed. Two or three similarity models (lead: multilingual-e5-small) compared on build and query time, added size, the `inferred[]` floor and identical lists across two runs on one machine. On a Mac, the idle pass: a batch, a checkpoint, the index rebuild rate, a full re-count after a rule-version change, and a day's run with a capture every second, measuring how long a capture waits.
- **Quote limits**, by hand-labelling at least 300 reply and record pairs (section 12, item 8).
- Security (erasure canary, key restore, hostile markdown, injection) and platform checks (the Rust MCP library, protocol revisions, signing).

### First slice

macOS, one signed binary, one ingester, and a viewer whose only changes are place claims (one record or several, and "also" entries), retractions, withdrawals and erasure. Core and modes open; pairs and trios closed, with uncovered counts on the map. Capture by the Claude Code plugin; Desktop sessions and Desktop chat capture cards, each if its phase 0 test passes; and paste, kept as "saved, not yet in recall" until another capture path matches it; imports come in phase 2.

The slice ships grades, places, both recall halves, crypto-shredding, the anchor file, a keychain signer, redaction, taint labels and the leak scan. Viewer: timeline, record with its why and what would overturn it, siblings, map, move or correct a place, retract a supersession or contradiction, withdraw or restore a record, erase a secret, export, and the last idle-pass run report.

The slice's rule sets are section 9's first five. Regrading ships too: verified use during turns, and the idle pass, which folds siblings, proposes links from shared use, re-counts grades, updates uncovered counts and rebuilds the similarity index. Similarity-proposed links wait for phase 2, and links confirmed by a shared kind for phase 3.

### MVP checks

(a) A Claude Code decision is recalled in Claude Desktop, verified. (b) A supersession shows in lineage beside its target, demotes it only while it stands, and its retraction restores the target at the next recount. (c) Exports verify offline.

(d) A hand-edited log fails verify; recall abstains. (e) Erasure removes content; the chain verifies. (f) No network connections.

(g) A verifier recomputes every code and grade. (h) Hooks add no model output. (i) Recall abstains on no match and matches a term in 75% of records.

(j) Place corrections leave turns untouched. (k) Erasure leaves only listed traces. (l) Automated prompts are never recorded as human.

(m) Tainted turns stay out of `brief://`. (n) No term id is a category prime. (o) Similarity results are labelled inferred and change no record, place or grade.

(p) Every capture is in the signed log at its grade with no person action. (q) A later next prompt, copy or reuse raises the grade by a lineage event. (r) On one machine, the same query, index and model return the same inferred list.

(s) A verified quote adds link and constraint items to both records; a citation by id alone adds a link item only; an unused return changes no grade. (t) An idle-pass re-run on the same log, rules and model writes nothing new. (u) Every regrade and relink is an event, so the history shows why a grade moved.

(v) A recall that abstains while `inferred[]` has entries returns an empty `hits[]`, its abstain reason and the notice. (w) A tainted record whose text asks the model to supersede, cite or propose, returned into a session that read no outside content, taints that turn: it changes no other record's grade or links, counts as no category evidence, and any supersession it writes does not stand.

(x) Every regrade, place and refusal event names its rule set and version. (y) Shuffling rules and facts changes no conclusion.

**Worth its weight.** Before phase 2, scripted synthetic chats in throwaway projects run each task three ways: with pneuma, with the client's built-in memory and project instructions, and with a plain Markdown memory server. The record states, against a criterion written before the run, whether the right earlier decision was recalled, a superseded one avoided and an erased item kept gone, and what each cost in tokens and steps. If pneuma does not beat the plain server on superseded and erased items, the owner revisits the first slice's scope before phase 2.

### Sizes

These are estimates in lines of Rust, for the first slice unless marked.

- Exact half 700-1,200; similarity half 400-700, plus the model runtime (not yet sized) and the similarity model, about 470 MB at 32-bit, perhaps 120 MB in an 8-bit form (not measured).
- Capture writer 300-500; capture witness and turn close 300-450; grade and its events 400-600.
- The rule engine 900-1,500 net, after the grade and place-claim logic it replaces, and the category-claim logic in phase 2 (about 1,300-2,100 in all); rule text 150-300 lines.
- Category claims (phase 2) 600-1,000; the distinctness test is not yet sized.
- MCP server and capture card view 400-700, plus 250-350 JavaScript.
- Glue over the evidence store and keychain signer, 300-500 each; erasure 250-400; movement rules, topology and walk, 200-300 each.
- Dictionaries, place claims, screen, leak scan and offline check, 120-350 each.
- Verified use and use facts 250-400; the idle pass 500-800, until the phase 0 spike measures it.

The first slice adds about 6,200-10,900 lines of Rust, plus 250-350 JavaScript, 150-300 lines of rule text, the model runtime and the similarity model.

### Built with its own logic

The app's own development is planned and checked with the logic the app ships ([ticket records](../development/ticket-records.md)):

- Every epic plan, written for the planning tool Hence, also runs as a rule set on the app's rule engine, and the two must agree.
- Each ticket is walked as a subject. At O are the plan's requirements and pinned, checked artifacts. At X are the defaults that work is done, which a changed artifact, a dispute or an upstream block overturns.
- A ticket's status is derived, never written. A check run by hand or by a model supports nothing. A claim is strictly established only by a CI run that GitHub's own record confirms passed at the pinned commit.
- CI writes a report of each job's tests, with the toolchain and the hashes of the vectors they read. A captured claim names its test, and plain code checks that the test passed in the cited job's report, not only that the job passed.
- Each claim's status says what would change it: a warranted claim names the capture that would establish it and the overturn conditions that would defeat it.
- Each ticket's record is graded with section 5's bands and lowest-level rule. Intact counts its checks passed, linked the rules, sections, decisions and later tickets it connects to, and constraint-and-adaptation its CI captures and its uptake: the merge, completion, handoff and later work. The full score is the aim for every ticket, counted and never written ([development/INITIATION.md](../development/INITIATION.md)).
- Every ticket opens with its record and closes by pinning it (AGENTS.md, "Tickets").

### What a conformance claim covers

The BCP-2026 draft, a protocol for keeping state in model runtimes within bounds, rates a deployment from 1 to 4 on impact, action authority, dependency and state sensitivity, and owes the controls of the highest rating. Read that way, the vault rates impact 2 (a person's own record, which they can correct), action authority 1 (it acts on nothing outside the vault), dependency 2 and state sensitivity 3 (it holds real conversations). So it owes the third level's controls: lineage across sessions and restores, consistency checks, and recovery that reconciles rather than guesses. Section 6's session lineage, recorded gaps and erasure re-applied after a restore are those controls.

A claim that pneuma passes its checks names the build, the rule versions, the vectors' hashes and the CI run. It lists any check not run as not run, and says nothing about whether a model's words are true ([decisions](decisions.md), 2026-12-12).

### Later phases

- Phase 2: model-proposed pairs and trios, with the rule engine's eligibility, distinctness suggestion and reasoned rules; openings on probation, the record tree and saturation marks; Codex, Cursor, Gemini CLI; claude.ai, ChatGPT and third-party audit-log imports; Windows and Linux; a Markdown mirror; similarity-proposed links in the idle pass; hints to models on what to try next, only if a test shows models use them.
- Phase 3 adds kinds, which open and leave probation under the same rule, subject walks with replayable evidence and revision, inline record cards, and links confirmed by a shared kind. A [follow-on epic](../development/epics/epic-40-shared-vocabularies/README.md) uses versioned profiles, shared vocabulary and checked entity references across kinds. [External ontology modules](../development/epics/epic-41-external-ontologies/README.md) add pinned modules, curated mapping sets and captured tool reports, with replay from pinned bytes and no outside program or network in the app.
- Phase 4: a relay for capture cards in claude.ai and ChatGPT.
- Phase 5: sync with a merge rule for claims made on different machines; external checkpoint signing; key rotation.

## 11. Risks

These are the known ways the design can fail or mislead.

- Capture cards may fail the restatement eval, and cloud-run chats cannot be captured locally. Unless the host passes its own ids, a card's links depend on a session id the model relays.
- Inferred adaptation shows use, not agreement, and unmarked automated prompts can raise grades: hooks cannot always tell them from the person's.
- The display-hook witness is untested; it narrows forgery of unauthenticated hook input but does not close it.
- Decay windows are DSS's, not tuned for chats, until a replay recalibrates them. Age counts period numbers, so a thin record written just before a boundary rolls off within seconds, and after two days on average. A faded established record stays out of recall when reused, unless it reaches durable.
- Regrading can feed itself: a use raises a grade, the grade raises the recall tier, and a higher tier brings more returns. Only a verified use from a captured, untainted reply counts, once per citing session; a citation by id alone adds a link item only; an unused return never raises a grade or rank, and similarity never counts.
- A model that quotes every hit makes each one used, but adds at most one use per record per session, and its own recall adds nothing. Its notes, decisions and supersessions start no higher than thin, yet later evidence can lift them; a supersession that comes to stand demotes its target until the person retracts it.
- A capture can wait for one idle-pass batch, and a checkpoint re-hashes the whole log, so its cost grows with the vault; the batch size stays a starting value until the phase 0 spike sets it. Steady capture could starve the pass; the proposed daily fallback writes between captures. A confirmed link can still be wrong; relinking keeps every change and its reason.
- Inferred lists match only on one machine, and the similarity model adds about 470 MB. It can surface near-misses, and its index entries can reveal content.
- The rule engine can fail as DSS's did, through rules that decide nothing and silent order or logic bugs, and in other ways: inferred facts reaching counted conclusions, a new rule version moving grades the person has seen, reasons that leak content or cost model tokens, overturn conditions steered by injected content, and two copies of one rule drifting apart. Section 9's tests and guards answer each; idle-pass budgets pace re-runs after a version change.
- Backups made before an erasure still hold content. Restoring one alongside a later anchor file re-applies the erasure (section 6); restoring one without it cannot be detected. Encryption cannot stop someone controlling the device.
- The secret screen can miss a secret in an unfamiliar format, and recall can then pass it to another client's model; erasure removes it from the vault only.
- The app sets aside store/0's synthetic-or-public-data rule, as CER stated it, for its own vault, without what CER's real-data gate (milestone `M5`) adds: keys bound to people, trusted time, copies off the machine, privacy operations and legal review; only the anchor file the person keeps detects a rebuilt store.
- Injected content can steer a model's claims and proposals; taint labels, which pass to any turn that receives a tainted record, and the person's corrections reduce this.
- The distinctness bands are uncalibrated, and people judge definitions differently; reasoned rules keep judgements reopenable. Automatic openings could clutter the map with categories nobody wanted; stricter bands, a budget, probation by use and the person's outranking act bound this.
- **Verified use may undercount.** It counts exact spans and ids only. If replies mostly paraphrase, the exact half stays sparse and probation's counts thin; item 2's labelling measures this.
- Screening cannot reliably catch personal data in names or definitions; sealing is the backstop.
- Sync can fork claims made offline.
- **A client's reported ids can be wrong or missing.** A session's parent, turn ids and the model's name come from hook input the app cannot check. A missing parent makes a fork count as its own session; a wrong id can hide or invent a gap. Reported facts key and link records but never admit evidence alone (section 9).
- **A model can flag turns so they stop counting.** `flag_turn` reaches only the model's own session and only adds taint, so at worst it stops that session's uses from counting, and the person can clear it.
- **"Constraint" can be misread as "cannot be defeated".** Constraint names what a pass requires, and a constraint item in the grade is admitted through default rules, so it can be defeated. Only a fixed rule's conclusion over checked premises cannot. Section 2 and the subject walk contract state both roles.
- **An outside ontology can claim more than it should.** The routes are a mapping read against its direction, a mapping made by lexical or similarity matching, an inconsistent module, or an upper ontology treated as a rival hierarchy. Traversal follows each mapping's direction and review. Similarity-made mappings support nothing, inconsistent modules are refused when admitted, and projections name node positions only.
- **An outside tool's report can be forged or pasted.** Only a captured run with pinned hashes counts. A changed input, a withdrawn tool version or a later disagreeing report overturns it. Capture depends on hooks or CI the person sets up; without them, tool reports only propose checks.

## 12. Decided and still to decide

Most decisions are made; nine items remain.

### Decided

| Decision | Chosen |
|---|---|
| Movement | Section 4: entry at node 0; earned passes; record walks hop outward only |
| Joining modes | Pairs, which become routes; opposite modes never blend |
| Approvals | None per output; adaptation is inferred from the setting and later acts |
| Writing | At once, at its grade; hooks opt in per project; a secret-screen hit is redacted and said so |
| Grade and decay | DSS's bands, levels, display values, lowest-level rule and decay, as lineage events (section 5); recalibrated by replay; nothing deleted until erased |
| Regrading | Section 5: verified use during turns, the idle pass between them; similarity proposes, the rule engine confirms |
| The rule engine | Section 9; first slice for placement, evidence, standing, recall eligibility and links; categories from phase 2 |
| Model-written records; supersession and contradiction | Section 5: written no higher than thin; stand on the maker's own count, with only the person's own acts as adaptation for a model's; several drop a target one grade in all; a contradiction only marks a thin record disputed |
| Taint; first turns; reply versions | Section 7's taint passes to receiving turns; a model may flag its own session's turns, and only the person clears taint (2026-12-12); first turns start thin at best; versions are siblings |
| Pastes; capture cards | Pastes kept, matched only by another capture path; cards are captures, in the first slice if their phase 0 test passes (sections 5, 6) |
| Placement | Section 3: labelled by source; the person's claim wins; models claim modes only in the first slice |
| Recall | Section 7: the exact half decides hits; the similarity half is labelled, the same on one machine, never evidence |
| Codes; words; kinds | coordinate/0 decimal strings in every layer, every block a multiset family; words never primes; kinds in their parent's own dictionary (section 3) |
| Category growth | Section 8: models and the record tree propose, the app checks; a clearly distinct candidate opens on probation and stays by use and agreement across sessions, the person picks every other outcome and outranks every rule, never by name (2026-12-13) |
| CER | Its evidence store taken into the app at commit `015d60cd` (owner's decision, 2026-12-16), with CER's licence and notice, and now the app's own; record formats and their bytes unchanged; store/0's synthetic-or-public-data rule lifted for this vault as the app's own departure; the lattice and its rules are the app's own |
| Subject walks | Phase 3; typed claims and versioned traces over kind nodes, replayed from recorded inputs, with six statuses (section 4) |
| Constraint and adaptation | Two roles, one name (2026-12-12). In the logic, constraint is what a pass requires and adaptation is what can give way within it. In the grade, they are the checked evidence and the person's later acts. Only a fixed rule's conclusion over checked premises is beyond defeat |
| Outside tools' reports | Captured runs only (2026-12-12): the app runs no outside tool; a report counts only through a hook or CI capture with pinned hashes; one a model ran, wrote or pasted proposes a check |
| External ontologies | Phase 3; native pinned modules, curated mapping sets and admitted reports. Traversal is fixed only for a reviewed exact or local-to-broader mapping, default while unreviewed, and absent otherwise. Inconsistent modules are refused ([ontology contract](contracts/ontology.md)) |
| Building | Plans run on the app's own rule engine beside Hence and must agree; a ticket's closure is a derived status (section 10) |
| Sessions and gaps | Forks, resumes and continuations named by the client count with their parent as one citing session; capture on and off and uncaptured turns are events (section 6, 2026-12-12) |
| Erasure after a restore | The anchor file lists tombstones; a vault behind it re-applies each erasure before reading (section 6, 2026-12-12) |
| Reported facts | A client's ids and model name are reported, not checked: they key and link, never admit evidence alone (section 9, 2026-12-12) |
| Conformance claims | Name the build, rule versions, vector hashes and CI run, list what was not run, and owe the controls of the vault's rating (section 10, 2026-12-12) |
| Name | Pneuma, for the app and its repository. Profile ids: `pneuma/0`, `pneuma-lattice/0`, the kinds ids such as `pneuma-kinds-b12/0`, `pneuma-rules-<name>/<n>` and the engine ids below. Ids follow coordinate/0's spelling (a letter first, then lowercase letters, digits and hyphens, then /version with no leading zeros, and no dots). The fixed profile id `pneuma/0` keys the profile data in every record and is hashed into every record id |

### Versioned readers and bounds

| Area | Versions | What they fix |
| --- | --- | --- |
| Rule engine | `pneuma-reason/0`, `pneuma-reason/1` | The set's engine selects its evaluation semantics for replay. The engine id is part of the set's hash. Both versions expose undecided keys. Requests for checks, claim status premises and reported facts belong to the second version. [Reason contract](contracts/reason.md) |
| Vault keys | `pneuma-keys/0`, `pneuma-keys/1` | Read both. A new vault seals its store-key seed in `/1`. A rotation of a legacy file without a store seed writes `/0` again. The id is authenticated with the generation. [Vault contract §4](contracts/vault.md#4-the-key-file-pneuma-keys1-and-0) |
| Vault anchor | `pneuma-anchor/0`, `pneuma-anchor/1`, `pneuma-anchor/2` | Read all three and write `/2`. The first has the signed checkpoint without either list. The second adds erasure tombstones with proofs. The third adds the person's withdrawal and restore acts with proofs. An old file supplies only the lists its version defines. [Vault contract §§14 and 17](contracts/vault.md#14-checkpoints-and-the-anchor-file) |
| Index snapshot | `pneuma-snapshot/0`, `pneuma-snapshot/1` | The idempotency map and the other derived stores are sealed whole as `/0`. The exact index is sealed in 64 KiB pieces as `/1` and read a piece at a time; a `/0` file in its place is stale and the index rebuilds from the log. Each id is authenticated with the role and the seq. [Vault contract §§9.3 and 11.4](contracts/vault.md#114-the-index-snapshot-in-pieces-pneuma-snapshot1) |
| Similarity | `pneuma-similar-test/1`, `pneuma-similar-index/1` | The test model counts words in 64 buckets up to `2^24` words per entry. It scores in whole hundredths, rounds down and orders by score descending then by record id ascending as bytes. Limit `5` for labelled neighbours in recall. [Similarity contract §§1–3](contracts/similar.md) |
| Secret screen | `2` | Six classes cover private keys, provider keys, URL userinfo, bearer values, JWTs and secret assignments. The grammar's shell variables, angle-bracket placeholders and dummy words are excluded where applicable. Commit hashes, SHA-256 hashes and record citations are kept. Capture records the version and per-class counts. [Screen contract §§1–3](contracts/screen.md) |

The key, anchor and snapshot readers refuse unknown format ids. These versions describe the vault's own files and leave the evidence store's `evidence/0`, `store/0` and `coordinate/0` layouts as specified in section 1.

### Still to decide

1. **Counting checks.** Check section 5's counting by replay, synthetic until real chats exist: the share of records at each grade at write, after one period and after 30 days, for first, middle and last turns. May a reply's own verified citations make it durable at write? Three quoting citations and a next prompt do.
2. **Decay calibration.** On real chats collected under a rule version with the longest candidate setting, replay periods of 1, 4 and 7 days with 2, 3 and 4 fade ticks, and keep the shortest setting under which at least 95% of the records later replies cite were still in recall; that becomes a new rule version. From the same chats, the person labels at least 200 pairs of a reply and a record it was returned, as reused verbatim, cited by id, paraphrased or not used, committing only the counts. If paraphrase is more than half of the reuse, a plain-code reuse check, such as an ordered run of rare term ids, becomes a design question before phase 2 closes; similarity never counts.
3. **The similarity model.** Pick it in the phase 0 spike: multilingual-e5-small (MIT licence, 384 numbers per entry) against paraphrase-multilingual-MiniLM-L12-v2. Set the `inferred[]` floor, and whether an 8-bit form will do.
4. **Distinctness bands.** In phase 2, on real overlaps: confirm 4/5 and 1/5; for a pair or trio, count each parent's share in turn or their union's; say whether to suggest anything when a sibling lies inside the candidate. Calibrate too the automatic bands (1/9, 3/5, twice the count), the 6:5 use margin, the 20-recall and 4-session floors, the 7-period window and the saturation window and floor; the thirds stay fixed.
5. **Abstain reasons.** Their order (proposed: out-of-scope, unknown-place, unknown-terms, none-verified, no-match).
6. **Name.** Decided: pneuma (table above).
7. **Clearing taint.** Decided: the person may clear it, and that act is an overturn condition on the taint (section 7).
8. **Quote limits.** Calibrate the 12 words and the skip for spans found in three or more other records, by hand-labelling at least 300 reply and record pairs; zero false uses bounds the rate below 1% at 95% confidence. Calibrate the 0.01 similarity step too.
9. **Idle-pass settings.** From the phase 0 spike: the idle time and daily run (proposed: 15 idle minutes, and daily at a time the person picks), batch size, each run's time budget and write cap, the daily fallback, and the turn-close idle timeout for hook turns (section 6).
10. **Category budgets** (phase 2). Does the 12 count categories ever opened or open now, kinds included? Does a retired, aliased, dormant or probation-retired category free a place, how large is the period's budget for automatic openings, and what else does dormancy change? Does a refusal or an idle-pass candidate use the daily budget? Does the cooldown cover one address or the vault? May the person tune budgets?
11. **Motion and Measurements formats.** Should defaults read listed formats, such as GPX or GeoJSON as Motion and JUnit XML as Measurements? Until then only placements reach them.


## 13. The identity core

Decided 2026-12-30. Pneumeral is a standalone, long-lived assistant: its identity and state live in this suite, and inference is a pluggable component. The assistant's self is evidence, not a sidecar file or a model's context.

### Records

| Record | What it carries |
| --- | --- |
| `identity/0` | The instance UUID, a `supersedes` link to the previous version or null, the writer, the sponsor, and the fields: name, values, personality and operating principles. Current identity is the latest version not withdrawn, folded by log seq. |
| `anchor/0` | An instance, a class (fact, preference or relationship), text, a source record and a grade. Sourcing follows the lasting-facts source rules; a model-written anchor is a model-written record (section 5). |
| `anchor-withdrawal/0` | The anchor withdrawn and why. A tainted, withdrawn or erased anchor supports nothing, on replay as on first read. |

The read model of who the assistant is now is derived and rebuildable, never canonical. Identity changes are retractable events, not approvals (section 12).

### Identifiers and the sponsor

Identifiers are DID-shaped aliases with no network dependency: `did:pneuma:local:<32 lowercase hex>` for the instance, the existing `human:` id for the person, `agent:` for a model worker and the client ids for surfaces. The vault owner's signer sponsors the identity's genesis and every identity change. A model may propose an anchor but never sponsor one. A model worker is admitted by a registry record naming its eval baseline, when it passed and the sponsor. If a hosted alias is ever wanted, the account service's DID ([auth.md](auth.md)) maps to the instance by signed challenge; no wallet and no DID the person brings.

### No forge as canonical store

No git forge holds canonical identity or vault state. A signed mirror for backup, audit or exchange (Epic 53) is optional and always subordinate to erasure (section 6): a mirror is never the only copy, and an anchor file's erasures are re-applied on restore. The versioned, immutable, signed ledger is the one in this document.

## 14. The Pneumeral roadmap and the custody amendment

The strategic direction is [docs/pneumeral-roadmap.md](pneumeral-roadmap.md): portable evidence → continuity → individuation → operator neutrality → decentralised value creation. Each phase has its own exit gate; no later phase may weaken an earlier guarantee.

**Custody amendment for identity and anchor payloads (P0).** Identity fields and anchor values must not live in plaintext in the immutable log, reasons, indexes or unprotected exports. The log proves the event; sealed, erasable content storage holds the value. Withdrawal remains an event; erasure crypto-shreds the payload and prevents every projection from reviving it. Identity and anchor canaries must not survive in any readable location, including stale backups and restores.

The identity state machine must be explicit: exactly one genesis per instance; every later version names its active predecessor; stale or branching writers are undecided or refused, never last-writer-wins; withdrawing the active head leaves no current identity unless a signed revert event exists; withdrawing a historical version does not rewrite the chain; a break, duplicate genesis, unknown instance or conflicting live heads blocks identity-dependent inference; cross-device concurrency has its own merge rule.

The minimum recovery bundle is a matching ciphertext copy or sealed exchange, recovery keys and generations, an independently retained current checkpoint or anchor witness, tombstone and withdrawal information, and the schema and semantic versions needed to replay it. A recovery key alone is not a backup.

Canonical continuity packets (Phase B) carry the instance and read position, identity version, current sourced claims, session prefix and next turn, task, permitted capabilities and context budget. Adapters render them deterministically into provider formats; equivalent canonical state, not identical provider wire format, is the portability invariant.
