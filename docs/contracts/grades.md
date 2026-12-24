# Grades: contract

This contract fixes the grade of design 5 in plain code (foundation section 3.3, `pneuma-grade`): the items each factor counts, the bands that turn counts into levels, the exact product, the display values and the score, the counted grade and its recall tier, the model-written cap, the final grade after what the standing set concludes, periods and ages, the windows and the recall state, fade ticks from a grade history, and the comparison with DSS's 64-state truth table. It implements design 5 ("Levels and grades", "What each factor counts", "Example", "Change over time"), with design 7's recall tiers and design 9's split between what the rule engine decides and what plain code counts. Foundation step F2.4 writes it, with the Python reference and six vector files; F2.5 builds the crate against them. E57-T03 adds section 11 and a seventh vector file: what a record's counts still lack for a named grade, a candidate that explains and decides nothing. It changes nothing in the design; where the two disagree, the design wins and this contract is wrong.

**Sources.** Design sections 2 (the plain aliases), 5, 7 ("The query", step 4) and 9 ("What it decides", "What stays plain code"); foundation sections 1.2 (integers), 2.2 (vectors), 2.4 (time and purity), 2.5 (removal), 3.3 (`pneuma-grade`), 5.1, 5.3 (T1-T22), 7.1 (F2.4, F2.5) and 12 (question 5's eight readings); `docs/decisions.md`, 2026-12-05 (D2, D3), "Defaults taken" of 2026-12-06 (question 5's first and sixth readings, and question 3: the windows in `pneuma-rules-decay/0`) and of 2026-12-07 (question 5's other six), and the owner's decision of 2026-12-07 on question 5's sixth reading; [reason.md](reason.md) reading 47 (the standing set's `demoted` and `disputed`) and section 9; [profile.md](profile.md) section 7 (periods) and reading 10 (a grade event's `counted`, `capped` and `grade`). CER at commit `015d60cd31265d56bf155ece4e653e0afcad8ed5` only through the profile: `received_at` is CER's `Timestamp`, and a period is the profile's `period_of` of it. DSS is a source of numbers and test shapes, never of code: `packages/evidence/dss_evidence/quaternary_gradient.py:23-44` (bands, exact values, display values), `soil_grade.py:55-64` and `:129-142` (the lowest level, tiers and the cap), `promotion_decay.py:28-38` (windows) and `:344-352` (one step), `packages/ledger/dss_symbolic_ledger/chain.py:28` (the period), the truth table `docs/schemas/dss-2.0/soil-grade-truth-table-v1.json`, and the tests named in section 8.

**Files.**

| Path | What it holds |
|---|---|
| `tools/make_grades_vectors.py` | The generator. Before it writes anything it asserts every number in "Claims"; the plan's T-case outcomes; the three properties of section 9 over small inputs; that removing any final step or window rule changes some case; that every error code is some case's; and, through `contract_checks`, that section 4.4's table lists exactly the cases a stricter reading of question 5's sixth would change, that each part in "Ablation" changes the case it names, that "Conformance" lists the error codes in their order, each with a case that gives it, and that each row of "Claims" states what the build gives. It runs `rules/standing.toml` through the reference engine for every case of `final.json`, and reads `rules/decay.toml`'s windows. `--check` fails if the committed vectors differ from a fresh run or a case id below has no vector case. It has no checks against CER. For section 11 it asserts, over every count from 0 to 7 of the four and every target, that the items `needs` gives are enough, that one fewer of any part never is and that the counts are left as they were; and that section 1.1's and section 11.2's tables are the reference's. |
| `tools/ref/grades.py` | The reference: bands, the constraint-and-adaptation count, the intact count, the product, display values and score, the counted grade, the tier, the one-step demotion, the final grade with its `without` seam, the recall state and the fade ticks with theirs, and the history; and `needs`, what a record's counts still lack for a named grade, with the kinds that fill each part (section 11). Standard library only, no floating point. |
| `tools/ref/tests/test_grades.py` | Its unit tests, and the generator's contract checks against planted mistakes. |
| `spikes/vectors/grades/levels.json` | T1-T4 and T6: counts to levels; levels to the lowest level, the counted grade and the product. |
| `spikes/vectors/grades/scores.json` | T1, T7 and T8: levels to display values and the score; design 5's example as items; the score beside the tier. |
| `spikes/vectors/grades/final.json` | T5 and T15-T19, T22: a record's levels, the cap and the standing set's conclusions for it, with the facts the set read; the counted grade, the grade after the cap, the final grade and its tier, or the error. |
| `spikes/vectors/grades/windows.json` | T5, T9, T10, T20 and T22: a grade, an age and ticks to the recall state; times to periods, the age and the state. |
| `spikes/vectors/grades/ladder.json` | T5, T10-T14, T20 and T22: a grade history and runs at given periods to fade ticks and states, and the state as each period starts. |
| `spikes/vectors/grades/claims.json` | The numbers in "Claims", but for its first row's bands and exact values, which T2 and T1 of `levels.json` hold; the checks of readings 7 and 8, the windows and the standing set's hash, the demotion order (T15) and the float scan (T21). |
| `spikes/vectors/grades/needs.json` | N1-N8: counts and a target grade to the fewest more items each part needs, their total, the kinds only the person's later acts give and the grade the count then gives; the kinds that fill each part. |
| `crates/pneuma-grade/` | The crate (F2.5): section 10's shape, with no normal dependency but `thiserror`. |
| `crates/pneuma-grade/tests/vectors.rs` | Every case of the first six files through the crate; each final case's standing run through the shipped standing set over its facts; T9's times to periods through the profile; every claim recomputed, T21's scan included. |
| `crates/pneuma-grade/tests/contract.rs` | Section 1.1's table, section 3.1's grade order against `Grade::ALL` with the derived order ascending (Thin below Disputed) and `Level::ALL` ascending, the Code and Part tables, removal of every part, and section 4.4's table recomputed under the three readings. |
| `crates/pneuma-grade/tests/documents.rs` | The written numbers of section 2.3: the numbers that bullet lists, of this contract, design 5, foundation 3.3 and 5.3 and `development/INITIATION.md`, each read from the document's text and compared with what the crate gives; section 2.2 recomputed over every triple; and the report each planted mistake gives. |
| `crates/pneuma-grade/tests/needs.rs` | Section 11: every case of `needs.json` through the crate; the fewest items against a search, over every count from 0 to 7 of the four; that asking changes no count and no grade; section 11.2's table; and that no other Rust file under `crates/` or `spikes/` reads it. |
| `crates/pneuma-grade/tests/props.rs` | Section 9's properties with `proptest`, fade ticks against a count made period by period, and the widths at the ends of `i64` and `u64`. |

Every count, age, tick, period and record id in these files is a JSON string. Levels, display values, scores and tiers are small JSON numbers.

## 1. Items, counts and levels

### 1.1 Item kinds

A record's grade comes from four counts of logged items (design 5, "What each factor counts"). The rule engine's evidence set decides which uses, citations and witnesses count; plain code counts them with the record's own checks and the person's acts (design 9). `pneuma-grade` takes the four counts only; this table fixes what pneuma-state (F3.5) counts and the names the vectors give items in T7.

| Factor | Item kind | One item per | Decided by |
|---|---|---|---|
| intact | `object` | a valid evidence/0 object | plain code (a byte check) |
| intact | `hash` | bytes that match the content hash | plain code |
| intact | `decrypts` | a sealed blob that decrypts | plain code |
| intact | `provenance` | the client's own labels: client, turn id, prompt origin, model and its source, actor | plain code, from the client's data only |
| intact | `capture-path` | a named capture path | plain code |
| intact | `schema` | a profile data that passes its schema | plain code |
| linked | `previous-turn` | the turn before, in the session | plain code |
| linked | `prompt` | the prompt the turn answers | plain code |
| linked | `turn-id` | a turn id no record outside its siblings shares | plain code |
| linked | `citation` | each of the record's own verified citations | the evidence set's `citation` |
| linked | `later-citation` | each later citation of it, by id or quote, once per citing session | the evidence set's `later_citation` |
| linked | `link` | each confirmed link, once per pair | the links set's `confirmed` |
| constraint | `witness` | a matching copy by another capture path, one per path | the evidence set's `witness` |
| constraint | `quoted-citation` | each of its own verified citations that quotes a span | the evidence set's `citation` with `quote` |
| constraint | `quote-constraint` | each later reply's verified use that quotes it, once per citing session | the evidence set's `quote_constraint` |
| adaptation | `setting` | the project setting | plain code |
| adaptation | `next-prompt` | the next prompt, unless the client marks it automated | plain code |
| adaptation | `copy` | the person's copy, paste or import of it, once per record per day | plain code |
| adaptation | `reuse` | the person's opening or attaching of it, once per record per day | plain code |
| adaptation | `quoted-later-citation` | each later citation that quotes a span, once per citing session | the evidence set's `later_citation` with `quote` |

A failed object, hash, decryption or schema check sets intact to 0 (reading 8). A missing provenance label leaves that item uncounted.

### 1.2 Counts

`Counts { intact, linked, constraint, adaptation }`, each 0 to 2^32 − 1. The constraint-and-adaptation count is constraint + adaptation when both are at least 1, and 0 otherwise (design 5), so it can reach 2^33 − 2 and is held in 64 bits. The linked count has no cap at 16 (reading 7).

### 1.3 Bands

A count's level is 0 for 0; 1 for 1 or 2; 2 for 3 to 5; 3 for 6 or more (design 5's table; DSS `quaternary_gradient.py:23-28`). Counts have no sign, so DSS's "0 or less" is 0. The three levels are intact's, linked's and constraint-and-adaptation's, in that order everywhere.

### 1.4 Tests

- **T2.** `levels.json`: the level of each count, at 0, 1, 2, 3, 4, 5, 6, 7, 10, 16, 17, 100, 2^32 − 1 and 2^33 − 2.
- **T6.** `levels.json`: the constraint-and-adaptation count and the levels of constraint and adaptation (0, 5), (5, 0), (0, 0), (1, 1), (1, 2), (2, 1), (3, 3), (4, 5), (1, 2^32 − 1) and (2^32 − 1, 2^32 − 1).

## 2. The exact product, display values and the score

### 2.1 The rules

- Level L has the exact value L/3. The stored product is l1·l2·l3/27 in lowest terms, written `"n/d"`: `"0/1"` when any level is 0, `"1/27"` at (1, 1, 1), `"1/1"` at (3, 3, 3). Over the 64 triples there are 11 distinct products. No float is ever formed (foundation 1.2).
- Display values: intact (0, 2, 4, 6), linked (0, 2, 4, 7), constraint-and-adaptation (0, 2, 5, 8), by level.
- The score is the three display values multiplied. It is shown only: no rule reads it and no order uses it (design 5). Over the 64 triples it takes 24 values, and is the full score, 6 × 7 × 8 = 336, only at (3, 3, 3).

### 2.2 The score beside the stored product

`product` and `display::score` are computed separately, each from the three levels alone: neither reads the other's result. Over every triple of levels they relate as follows.

- **Each display value is its factor's top value times the level, divided by 3 and rounded down.** The top values are 6, 7 and 8. This holds of 2.1's table as written: DSS gives the table, not this rule, and the code holds the table.
- **The score is never above the full score, 336, times the stored product.** That number is the three values of the rule above before rounding, multiplied; the score rounds each down first. The two are equal at 40 of the 64 triples, exactly where some level is 0 or linked and constraint-and-adaptation are both 3; at the other 24 the score is lower, by 32 at most, at (3, 2, 3): 192 against 224.
- **Neither number is ordered like the grade.** The lowest level sets the grade (section 3), and the score and the product are carried beside it; the score "never sets a grade or order" (design 5). Between two triples of different counted grades, the higher grade has the higher score and the higher product, except in these pairs, where it has the lower of both: Established (2, 2, 2), with score 80 and product `"8/27"`, against Thin (1, 3, 3), (3, 1, 3) and (3, 3, 1), with scores 112, 96 and 84 and product `"1/3"`. T8 is the first of them. It needs intact at level 1, which no record's checks give (reading 8); the other two need no such level.

### 2.3 Tests

- **T1.** `levels.json` and `scores.json`: every one of the 64 triples, its lowest level, counted grade, product, display values, score and whether it is the full score; `claims.json` holds the tallies.
- **T3.** `levels.json`: the products `"1/27"`, `"1/1"` and `"0/1"`; counts (2, 4, 7), that is intact 2, linked 4 and constraint 3 with adaptation 4, give levels (1, 2, 3) and `"2/9"`; levels (1, 1, 2) give `"2/27"`.
- **T7.** `scores.json`: design 5's example, each moment as its items, to counts, levels, display values, grade and score: Thin 48, Established 120, Durable 336; a session's first turn Thin 60 after the next prompt, then Established 192.
- **T8.** `scores.json`: Thin (1, 3, 3) scores 112 and Established (2, 2, 2) scores 80, and recall, which orders by tier first (design 7), puts the Established record first.
- **The written numbers.** `tests/documents.rs` reads, from each document's text, the numbers that the tables and sentences listed here write for the crate's own tables, and compares each with what the crate gives. A window, a period or a number of days it compares with what the crate gives under `rules/decay.toml`'s windows and the profile's period. It recomputes 2.2 over every triple.
  - This contract: section 1.3; section 2.1; section 2.2; T1's count of triples, T3, T7 and T8 above, and T4 in 3.2; section 3.1; and the rows T1, T3, T6, T7 and T8 of the first case table.
  - Design 5: the levels table and the full-score sentence; the grades table, with its "Over time" column; the "Level 3 needs" column of the factor table; the example's table, from each moment's counts to its grade and score, its "within four days" and the first turn's sentence; and, in "Change over time", the period, the ages at which Thin rolls off and Disputed expires, the fade tick's multiple and the ticks that fade, the demotion order, the sentence on a record that turns thin, the record a contradiction marks, and what one copy beside one constraint item gives, with the acts it then takes and the link items it also needs.
  - Foundation 3.3: every row of the `pneuma-grade` table. Foundation 5.3: the rows T1, T3, T6, T7 and T8 of the case table, and the reading checks' mark and intact counts.
  - `development/INITIATION.md`: the bands of "Aim for the full score".

  It reads nothing else: not a reference to a section, a reading, a case, a document, a file or its lines, and no other table, row or sentence of the four documents. A table or sentence listed here that it cannot find, or that no longer reads as the test expects, fails it, with the document and what was expected there, so a rewording of one goes with a change to the test. A change to the crate's tables, the decay set's windows or the profile's period fails it the same way until the documents follow. Its second test plants one mistake at a time in a copy of the text and requires the report that names it. The "Claims" table is the generator's to recompute.

## 3. The counted grade and the recall tier

### 3.1 The rules

- The lowest level sets the counted grade: 0 Collapsed, 1 Thin, 2 Established, 3 Durable (design 5; DSS `soil_grade.py:129-142`). Over the 64 triples: 37 Collapsed, 19 Thin, 7 Established, 1 Durable. The counted grade is never Disputed.
- Grades in DSS's order, lowest first: Collapsed, Thin, Disputed, Established, Durable. One step down that order: Durable to Established, Established to Disputed, Disputed to Thin, Thin to Collapsed; Collapsed stays.
- The recall tier: Collapsed none, Thin 1, Disputed 1, Established 2, Durable 3 (design 5; DSS `soil_grade.py:58-64`).

### 3.2 Tests

- **T4.** `levels.json`: the lowest level sets the grade wherever it stands: (0, 3, 3), (3, 0, 3), (3, 3, 0), (0, 0, 0) and (1, 2, 0) are Collapsed; (1, 1, 1), (1, 2, 3), (3, 1, 2), (1, 3, 3), (3, 1, 3) and (3, 3, 1) Thin; (2, 2, 2), (2, 3, 2), (3, 2, 3), (2, 3, 3) and (3, 3, 2) Established; (3, 3, 3) Durable.

## 4. The final grade

### 4.1 What it takes

The standing set (`rules/standing.toml`, [reason.md](reason.md) reading 47) decides whether a supersession or contradiction stands and what it does: it concludes `demoted(t)`, one atom however many supersessions of `t` stand, and `disputed(t)` for a target it reads as Thin, which its conflict `superseded` blocks while `demoted(t)` holds. `pneuma-grade` takes those two conclusions and applies them; it never counts supersessions or reads a contradiction itself, so the precedence of the step over the mark is written once, in the set.

`Standing { cap, demoted, disputed }`:

- `cap`: the record is model-written and no item has been counted for it since its write (design 5, "Model-written records"). Plain code decides it.
- `demoted`, `disputed`: the standing set's conclusions for the record.

### 4.2 The steps, in order (reading 1)

1. **Counted.** The counted grade (section 3).
2. **Cap** (`FinalStep::Cap`). With `cap`, the grade is at most Thin: Established and Durable become Thin, Thin and Collapsed stay. The result is the grade after the cap.
3. **Demote** (`FinalStep::Demote`). With `demoted`, one step down from the grade after the cap.
4. **Mark** (`FinalStep::Mark`). Otherwise, with `disputed`, Disputed.

The result is `Graded { counted, capped, grade }`: the counted grade, the grade after the cap and the final grade, which are the `counted`, `capped` and `grade` of the profile's grade event ([profile.md](profile.md), reading 10). So the counted grade stays beside the capped one whatever the reading of section 4.4.

### 4.3 What is refused

`final_grade` refuses, with a `GradeError`, what the standing set and the count never give:

- `not-counted`: a counted grade of Disputed.
- `demoted-and-disputed`: both conclusions at once, which the set's conflict rules out.
- `disputed-not-thin`: `disputed` for a record whose grade after the cap is not Thin. The set reads `thin(t)` from that grade, so it never concludes it otherwise, under any reading of section 4.4.

So a step or a mark the set did not decide cannot be applied, and pneuma-grade decides no precedence of its own (reading 10).

### 4.4 Question 5's sixth reading, in one place

The plan took question 5's sixth reading as its default at F1.5 (foundation section 12; `docs/decisions.md`, 2026-12-06), and the owner chose it on 2026-12-07 (`docs/decisions.md`). **Reading 6 (the owner's decision): the cap applies before the mark**, so a capped Thin record can be marked Disputed: the standing set's `thin(t)` is the grade counted and capped (`rules/standing.toml`, `mark-disputed`).

Design 5's words allow a stricter reading: a standing contradiction "marks only a record whose lowest level is 1", and model-written records are written "no higher than thin", where Disputed sits above Thin. Read strictly, it takes one of two forms:

- **Lowest level before the cap**: the mark reads the lowest level before the cap, so `thin(t)` is the counted grade; a capped record counted Established or Durable is not marked, and one counted Thin still is.
- **The cap wins**: as in DSS (`soil_grade.py:129-142`, `test_soil_grade.py:160-162`), the cap undoes the mark, so `thin(t)` holds only for an uncapped record counted Thin, and a record still capped is never Disputed.

The owner took neither form. This section keeps them as a record, with the switch in one place.

**The switch** is that one fact, `thin(t)`, which plain code writes for the standing set from the grades `final_grade` returns beside the final one: `Graded::capped` under reading 6, `Graded::counted` under "lowest level before the cap", and `Graded::counted` with `Standing::cap` under "the cap wins". The places that write or describe it, all of them: `thin_fact` in `crates/pneuma-decide/src/standing.rs`, the Rust standing builder's one writer of `thin(t)`, which pneuma-state calls rather than writing its own: `Fold::standing` in `crates/pneuma-state/src/fold.rs` reads its standing batch through `Shipped::standing_facts` ([state.md](state.md), reading 37), and `replay` and `verify_written` in `crates/pneuma-state/src/replay.rs` read the standing conclusions of the folds they make through it and write no `thin(t)` either ([state.md](state.md), section 12), and the crate doc comment of `crates/pneuma-decide/src/lib.rs` that points to it ([decide.md](decide.md), section 9.3); `thin_fact` in `tools/make_grades_vectors.py`, and the generator's check that `T22-capped-established-marked` is Disputed; `thin_fact` in `tools/ref/decide.py`, the standing builder's one writer of `thin(t)` ([decide.md](decide.md), section 5.5), with the decide generator's check that it is `make_grades_vectors.py`'s under the three readings and its Standing case table of the decide cases a stricter reading changes, `W5-capped` and `W5-capped-thin`, and `test_thin_fact_under_the_three_readings` and `test_a_stricter_reading_drops_the_capped_mark` in `tools/ref/tests/test_decide.py`; `State._standing` in `tools/ref/state.py`, which runs `decide.decide_standing` under the reading its `Shipped` holds and writes no `thin(t)` of its own ([state.md](state.md), section 9), with the state generator's check of that section's table and `test_a_stricter_reading_drops_the_capped_mark` in `tools/ref/tests/test_state.py`; `Reading` and `thin_fact` in `crates/pneuma-grade/tests/common/mod.rs`, the crate tests' one writer of `thin(t)`, which `tests/contract.rs` runs under the three readings (checking that the vectors' grades are the first's), `tests/vectors.rs` under the first for every final case, and `tests/props.rs` under each for the supersession property; the comment that opens `each_final_standing_is_the_standing_sets_over_its_facts` in `tests/vectors.rs`; `test_the_three_readings_of_thin` and `test_the_stricter_readings_change_only_the_listed_cases` in `tools/ref/tests/test_grades.py`; the module comment of `crates/pneuma-grade/src/standing.rs` and its doc comments on `Graded::counted` and `Graded::capped`; the comment on `thin` in `rules/standing.toml`; and the sentence of [reason.md](reason.md) reading 47 that says what `thin(t)` is. The other tests that touch the cases below read their grades from the vectors, from this table or under a reading they name, so they hold under any of the three readings: `tests/contract.rs` checks DSS's case as Thin when the cap wins and Disputed under the lowest level, and `test_contract_table_drift_is_caught` changes the table's first row, whichever it is. No code in `pneuma-grade`'s source changes under either form, only those doc comments: it applies `disputed` as the set gives it, its refusals hold under all three readings, and the counted grade it returns beside the capped one is what a stricter `thin(t)` would read as a checked fact. It never computes `demoted` or `disputed` itself.

**The vector cases that change.** The generator reruns every case of `final.json` under each form and checks that this table lists exactly the cases whose final grade changes:

| Vector case | Reading 6 (chosen) | Lowest level before the cap | The cap wins |
|---|---|---|---|
| `T22-capped-established-marked` | `disputed` | `thin` | `thin` |
| `T22-capped-durable-marked` | `disputed` | `thin` | `thin` |
| `T22-capped-thin-marked` | `disputed` | `disputed` | `thin` |

The crate's test `section_4_4_lists_exactly_the_cases_a_stricter_reading_changes` recomputes this table too, from `Graded` and the shipped set, and fails if it lists other cases or other grades. Where its grade changes, a case also loses `thin(t)` from its `facts` and `disputed` from its `standing`. `T22-capped-both` loses `thin(t)` too, under both forms, but keeps its grade, since its supersession's step blocks the mark. No case of the other five files changes, since they take grades, not standing. Of the decide vectors, only the two cases [decide.md](decide.md)'s Standing case table lists change, in `spikes/vectors/decide/standing.json`; `recall.json` takes each record's final grade as given, decided after the switch, so none of its cases changes ([decide.md](decide.md), reading 51). The links set reads no grade, so none of `links.json`'s cases changes either ([decide.md](decide.md), reading 64). Nor does any case of `sets.json`: the decay set reads no grade either, and U2 moves its windows over the recall cases' facts, each record's final grade as given ([decide.md](decide.md), section 8.1). Of the state vectors, only `N2` of `H21-capped-marked` in `spikes/vectors/state/sessions.json` changes ([state.md](state.md), section 9).

`T22-capped-thin-marked` has the inputs of DSS's case at `test_soil_grade.py:160-162` (levels (1, 1, 1), the cap and a review posture), which foundation 3.3 leaves out because reading 6 marks a capped Thin record (section 8). Under "the cap wins" it takes DSS's answer, Thin, and that DSS case could be imported as it is; under "lowest level before the cap" it stays Disputed and the DSS case stays out.

### 4.5 Tests

- **T5.** `final.json`: the cap gives Thin for (1, 1, 1), (1, 2, 3), (2, 2, 2) and (3, 3, 3) and keeps (0, 3, 3) Collapsed (DSS `test_soil_grade.py:149-158`, as shapes); with the cap lifted, the count sets the grade. The lift at age 1 is in section 5.
- **T15.** `final.json`: a standing supersession takes Durable to Established, Established to Disputed and Thin to Collapsed, and leaves Collapsed; a capped Durable record goes to Thin, then Collapsed; a counted grade of Disputed is refused. `claims.json` (`T15-order`): the step of each of the five grades.
- **T16.** `final.json`: two standing supersessions give one step; with one retracted, still one; with both retracted, the counted grade, which pneuma-state writes as `restored`; a thin maker's or a tainted maker's supersession does not stand.
- **T17.** `final.json`: B supersedes C and A supersedes B; before A's is retracted, B and C each sit one step lower; after, B is restored and C is not.
- **T18.** `final.json`: Established demoted is Disputed; with a new item that makes it Durable by count, it is Established, not Durable.
- **T19.** `final.json`: a contradiction marks Thin as Disputed; with a supersession too, Thin goes to Collapsed and Established to Disputed, the mark ignored; Established, Durable and Collapsed with a contradiction alone are unchanged, as is Thin under a thin maker's; `disputed` without `thin(t)`, or with `demoted`, is refused.
- **T22** (the final grade's part). `final.json`: a contradiction marks Thin as Disputed at write; retracted, Thin again; a model-written record with a standing contradiction is Disputed, counted Established, Durable or Thin (reading 6, section 4.4), and stays Collapsed when counted Collapsed.

## 5. Periods, ages and the recall state

### 5.1 The rules

- A period is 345,600 seconds of the store's `received_at`, floor-divided, in UTC (design 5; [profile.md](profile.md) section 7). `pneuma-grade` takes periods, never times (foundation 2.4); T9 gives the times too, so the profile's `period_of` meets these windows.
- A record's age is the current period minus its write period, from the write even after a demotion or a lift out of Collapsed (design 5). A negative age is the error `negative-age`, never 0 (foundation 2.4).
- `Windows { thin_rolloff, disputed_expiry, fade_every, fade_out }`, the parameters of `pneuma-rules-decay/0`: 1, 2, 7 and 3 (question 3's default).
- `recall_state(grade, age, ticks, windows)`: Collapsed is `never` in recall; Thin is `rolled-off` at age `thin_rolloff` or more; Disputed is `expired` at age `disputed_expiry` or more; Established is `faded` with `fade_out` ticks or more; Durable holds; otherwise `in`. The state follows from the grade, the age and the ticks alone, so a record lifted back into a grade that is in recall at its age is in again (design 5: "opening it later is a reuse that lifts it back").

### 5.2 Tests

- **T9.** `windows.json`: `received_at` 345,599.999 s is period 0 and 345,600 s is period 1, so a Thin record written 1 ms before a boundary rolls off 1 ms after it; the same at a period boundary in December 2026, with a record written at the boundary in for 4 days less 1 ms and out at 4 days, and a Disputed one written 1 ms before a boundary in until 4 days later and out 1 ms after that.
- **T10.** `windows.json`: Thin is in at age 0 and out at exactly 1; Disputed is in at 0 and 1 and out at 2 and 3; Established is in with 2 ticks and faded with 3 or 4; Durable holds with 5 ticks and at age 1,000; Collapsed is never in recall; other windows and zero windows move each edge. `ladder.json` shows the same edges over time.
- **T20.** `windows.json`: a negative age is refused for every grade, far below zero too; a record demoted to Disputed at age 5 is expired at once, and one made Thin at age 3 is rolled off at once. `ladder.json`: a run before the write is refused.
- **T22** (the windows' part). `windows.json`: Disputed is in at age 0 and 1 and expired at 2; a contradiction retracted at age 1 leaves Thin, already rolled off.
- **T5** (the lift). `windows.json` and `ladder.json`: a record lifted out of Collapsed to Thin at age 1 is already rolled off.

## 6. Fade ticks and the grade history

### 6.1 The rules

- An Established record gains a fade tick at each age that is a positive multiple of `fade_every`, if Established as that period starts (design 5), and is faded with `fade_out` ticks. "As that period starts" is the final grade from every event received before the period's first instant (reading 2).
- `History` is a record's final grade as each period starts, written as spans: (age, grade) pairs with ages strictly ascending from 0, each grade holding from the start of period write + age until the next span; the last holds for every later period (reading 12). pneuma-state builds it from the log (F3.5).
- `ticks(history, now, windows)` counts those ages up to now's age. It is a pure function of the history, whatever ran when, so a period in which no pass ran still yields its tick (design 5; foundation 9, against DSS `promotion_decay.py:213-230`). Ticks only grow; Durable ignores them; a Durable record demoted with 3 ticks already is faded at once (reading 3). A negative age is `negative-age`; a history that is empty, does not start at age 0, or repeats or reverses an age is `bad-history`.

### 6.2 The ladder

Each case of `ladder.json` gives a history, the windows, and runs: at each run's period, the record's grade as of that run, which may be the history's at that period or, after a change received in it, the history's at the next. For each run it gives the age, the ticks, the ticks new since the previous run (the first counts from 0), and the state. It also gives the series: the grade, ticks and state as each period starts, from age 0 to a given age.

The age events themselves (`fade-tick`, `rolled-off`, `expired`, `faded`) are pneuma-state's due events (F3.5), keyed by record, period and the decay set's hash, so a second run at the same seq, period and hash writes nothing (F3.6). The new ticks of two runs in one period show the part of that which is the grade crate's.

### 6.3 Tests

- **T11.** `ladder.json`: an Established record ticks at ages 7, 14 and 21, and not at 6, 8, 13, 15 or 20; it is faded at 21, not 20. Lifted to Established during age 7, it has no tick at 7. Other windows (every 5, faded at 2), a window of 0 (no tick ever), a write period before 1970, and a run at period 2^53 − 1, whose ticks are counted exactly; and the three ways a history is refused.
- **T12.** `ladder.json`: a record Durable from age 5 and demoted to Established during age 15 ticks at 21, 28 and 35 and fades at 35; demoted during age 13, it ticks at 14 and fades at 28; faded at 21, lifted to Durable, then demoted again during age 30, it is faded at once (reading 3) and ticks again at 35.
- **T13.** `ladder.json`: runs at ages 6 and 8 and none at 7: the run at 8 finds the tick of age 7; runs at ages 0 and 100 find all 14.
- **T14.** `ladder.json`: two runs in one period: the second finds no new tick and the same state, for an Established record at age 8 and a Thin one at age 1.

## 7. What `pneuma-grade` does not decide

- **Which items count**, and whether a supersession or contradiction stands: the rule engine's sets (design 9). The grade takes counts and the standing set's conclusions.
- **Counting**: pneuma-state (F3.5), from logged items only, once per their rule (section 1.1; reading 4 for the day).
- **Events**: the lineage events `written`, `promoted`, `demoted`, `restored`, `marked-disputed` and the age events, with their run stamps and keys, are pneuma-state's (F3.5, F3.6), in the profile's `grade` kind. A change that only a recount sees, such as a supersession retracted, is written by the next recount (design 5).
- **The current period**: an argument (reading 5).

## 8. The comparison with DSS's truth table

Foundation 2.2 compares DSS's 64-state truth table with this reference once, by hand, and records the result here; DSS is not in this repository or its CI, so no committed test reads it.

- **Run on 2026-12-07**, with `tools/ref/grades.py` over DSS `docs/schemas/dss-2.0/soil-grade-truth-table-v1.json` (its `states`, 64 rows, levels in the order intact, linked, constraint-and-adaptation, which design 2 maps DSS's three factors to). For every row, its grade code read through design 2's table, its lowest level, its three level values as `"n/d"`, its exact product, its flag for all three levels at 3 (the full score's condition) and its flag for the rows a review posture can carry agree with this reference: 64 of 64. Its tally is 37, 19, 7 and 1, with 11 products.
- **Its missing Disputed rows.** No row is Disputed: DSS reaches it only through a review posture, outside the table (its `rule` field, line 13); 19 rows carry the flag, exactly the Thin ones. Pneuma reaches Disputed through a standing contradiction instead, and T10 and T22 add the rows the table lacks: Disputed at write, in at age 1 and expired at 2, a contradiction retracted at age 1 leaving Thin already rolled off, and a capped record marked under reading 6.
- **Shapes imported from DSS's tests.** `test_soil_grade.py:70-106` as T4's triples; `:149-158` as T5's capped ones; `test_quaternary_gradient.py:38-56` as T2's counts, less its negative and missing ones, since counts have no sign; `:97-138` as T3's products; `:152-176` as T1; `:182-200` as T21's scan. Only inputs and expected values are taken, never code.
- **The DSS case not imported.** `test_soil_grade.py:160-162`: with levels (1, 1, 1), the cap and a review posture, DSS gives Thin, since its cap wins over the posture. Reading 6 marks a capped Thin record, so the same inputs give Disputed here (`T22-capped-thin-marked`). Section 4.4 says what would import it.

## 9. Properties

The plan's three properties (foundation 5.3), which the generator asserts over small inputs and F2.5 checks with `proptest`:

- Adding an item to any factor never lowers the counted grade (every count 0 to 7 of the four).
- A standing supersession never lowers the grade less than leaving it out would, that is, never raises the final grade: for every triple, with and without the cap and a contradiction, through the standing set.
- For a grade that does not change, the recall state is monotone in age: once out of recall, never in again (every grade, ages 0 to 59).

F2.5's `tests/props.rs` runs the three with 512 random cases each: the first over counts up to 8 and near `u32::MAX`, the second through the shipped standing set under reading 6 and both stricter readings of section 4.4, the third over random windows. It adds a fourth: over random histories and windows, `ticks` equals a count made period by period from `History::at_start`, only grows, gives 0 without `fade-tick` and every multiple without `established-at-start`. Plain tests pin the widths of reading 14 at the ends of `i64` and `u64`, and the histories `History::new` refuses.

## 10. The crate's shape

The crate as F2.5 builds it (foundation 3.3, with readings 9 to 16 and 23 to 27). Every enum has `ALL` in the order below and, apart from `Level`, a `name` as the vectors and tables write it; `GradeError` has `code`, its conformance code, and its message is that code. The crate denies floats, the disallowed methods and types of its `clippy.toml` and printing at its root, as the other pure crates do.

```rust
pub enum Level { L0, L1, L2, L3 }       impl Level { pub fn from_count(v: u64) -> Level; pub fn value(self) -> u8;
                                                     pub fn floor(self) -> u32; }      // 0, 1, 3, 6
pub struct Counts { pub intact: u32, pub linked: u32, pub constraint: u32, pub adaptation: u32 }
pub struct Levels { pub intact: Level, pub linked: Level, pub truth_and_care: Level }
impl Levels { pub fn triple(&self) -> [Level; 3]; pub fn lowest(&self) -> Level; }
pub fn truth_and_care(c: &Counts) -> u64;
pub fn levels(c: &Counts) -> Levels;
pub enum Factor { Intact, Linked, Constraint, Adaptation }
pub enum Item { Object, Hash, /* section 1.1's twenty */ QuotedLaterCitation }
impl Item { pub fn from_name(name: &str) -> Option<Item>; pub fn factor(self) -> Factor;
            pub fn persons_act(self) -> bool; }                // section 11.2
pub struct IntactChecks { pub object: bool, pub hash: bool, pub decrypts: bool, pub schema: bool,
                          pub provenance: bool, pub capture_path: bool }
pub fn intact_count(c: &IntactChecks) -> u32;                  // 0, 4, 5 or 6
pub struct Product { /* numerator and denominator, lowest terms */ }  // Display: "n/d"
pub fn product(l: &Levels) -> Product;
pub mod display { pub const FULL_SCORE: u16 = 336;
                  pub fn values(l: &Levels) -> [u8; 3]; pub fn score(l: &Levels) -> u16; }
pub enum Grade { Collapsed, Thin, Disputed, Established, Durable }   // DSS's order; Ord
impl Grade { pub fn from_name(name: &str) -> Option<Grade>; pub fn step_down(self) -> Grade; }
pub fn counted_grade(l: &Levels) -> Grade;
pub fn tier(g: Grade) -> Option<u8>;
pub struct Standing { pub cap: bool, pub demoted: bool, pub disputed: bool }
pub struct Graded { pub counted: Grade, pub capped: Grade, pub grade: Grade }
pub enum FinalStep { Cap, Demote, Mark }
pub fn final_grade(counted: Grade, s: &Standing) -> Result<Graded, GradeError>;
pub fn final_grade_without(counted: Grade, s: &Standing, step: FinalStep) -> Result<Graded, GradeError>;
pub struct Windows { pub thin_rolloff: u32, pub disputed_expiry: u32, pub fade_every: u32, pub fade_out: u32 }
pub enum WindowRule { ThinRollOff, DisputedExpiry, FadeTick, EstablishedAtStart, FadeOut }
pub enum RecallState { In, RolledOff, Expired, Faded, Never }
pub fn recall_state(g: Grade, age: i64, ticks: u64, w: &Windows) -> Result<RecallState, GradeError>;
pub fn recall_state_without(g: Grade, age: i64, ticks: u64, w: &Windows, rule: WindowRule)
    -> Result<RecallState, GradeError>;
pub struct History { /* write period and spans */ }
impl History { pub fn new(write: i64, spans: Vec<(u64, Grade)>) -> Result<History, GradeError>;
               pub fn write(&self) -> i64; pub fn spans(&self) -> &[(u64, Grade)];
               pub fn at_start(&self, age: u64) -> Grade; }
pub fn ticks(h: &History, now: i64, w: &Windows) -> Result<u64, GradeError>;
pub fn ticks_without(h: &History, now: i64, w: &Windows, rule: WindowRule) -> Result<u64, GradeError>;
pub enum GradeError { NegativeAge, BadHistory, NotCounted, DemotedAndDisputed, DisputedNotThin }
pub enum Need { Intact, Linked, Constraint, Adaptation, Either }       // section 11
impl Need { pub fn takes(self, item: Item) -> bool; }
pub struct Needs { pub intact: u32, pub linked: u32, pub constraint: u32, pub adaptation: u32, pub either: u32 }
impl Needs { pub fn of(&self, need: Need) -> u32; pub fn total(&self) -> u32;
             pub fn kinds(&self) -> Vec<Item>; pub fn persons_acts(&self) -> Vec<Item>; }
pub fn needs(c: &Counts, target: Grade) -> Result<Needs, GradeError>;
```

## 11. What a record still needs (a candidate)

`why` says what holds for a record and what would overturn it. It does not say what the record's counts lack for a higher grade. This section adds that as a candidate ([E57-T03](../../development/epics/epic-57-borrowed-patterns/tickets/E57-T03-grade-needs.md); `docs/decisions.md`, 2026-12-23, "The third audit's epics go ahead"). The idea was noticed in another tool. Nothing here was taken from it: the rule below follows from sections 1 and 3 alone.

### 11.1 The rule

`needs(counts, target)` takes a record's four counts (section 1.2) and a counted grade, and gives the fewest more items with which the count gives that grade or a higher one, in five whole numbers.

- **Each factor by itself.** The lowest level sets the grade (section 3.1), so the count gives the target exactly when each of the three levels is at least the target's: 0 for Collapsed, 1 for Thin, 2 for Established, 3 for Durable. No factor makes up for another, so the fewest items in all is the sum of each factor's fewest.
- **The floor.** A level's lowest count is 0, 1, 3 or 6 (section 1.3; `Level::floor`).
- **`intact` and `linked`.** The floor less the count, and 0 when the count is at the floor or past it.
- **`constraint` and `adaptation`.** The constraint-and-adaptation count is 0 while either half is empty (section 1.2), so an empty half needs one item of its own, which no item of the other half stands in for: each is 1 for an empty half and 0 otherwise.
- **`either`.** What the sum then still lacks: the floor, less constraint and adaptation once each is at least 1, and 0 when that is nothing or less. These items may be of either half, in any split.
- **Collapsed** as the target needs nothing, whatever the counts. **Disputed** is refused as `not-counted`: no count gives it (section 3.1), so no count is short of it.
- **The total** is the five added, 18 at most: 6, 6, 1, 1 and 4, for a record with nothing counted and Durable as the target.

It reads the counts and nothing else:

- **Not the final grade.** The model-written cap, a standing supersession and the mark (section 4) apply after the count. `needs` does not read them, so it says what the count lacks for the counted grade, never what the record's final grade will be.
- **Not a promise.** A number is how far a count is from a band. It does not say such an item can arrive. Intact's items are the record's own checks and labels (reading 8): a failed check is a verifier finding and a missing label stays missing, so a record short of intact items is not lifted by anything that happens later (design 5: such records "reach established at most").
- **Not a request.** It names kinds of logged items. It asks no model and no person to supply one, and an item counts only when the log holds it and section 1.1's rule for its kind admits it.

### 11.2 The kinds, and the person's later acts

Each part is filled by items of the kinds below, section 1.1's, in its order. Three kinds come only from the person's later acts: the next prompt, a copy and a reuse. The result names them where they can fill a part that is short (`Needs::persons_acts`). That is a label: it says where such an item comes from. Adaptation is inferred from the setting and the person's later acts, never asked for (design 5).

| Need | Filled by an item of | Of these, only the person's later acts give |
|---|---|---|
| `intact` | `object`, `hash`, `decrypts`, `provenance`, `capture-path`, `schema` | none |
| `linked` | `previous-turn`, `prompt`, `turn-id`, `citation`, `later-citation`, `link` | none |
| `constraint` | `witness`, `quoted-citation`, `quote-constraint` | none |
| `adaptation` | `setting`, `next-prompt`, `copy`, `reuse`, `quoted-later-citation` | `next-prompt`, `copy`, `reuse` |
| `either` | `witness`, `quoted-citation`, `quote-constraint`, `setting`, `next-prompt`, `copy`, `reuse`, `quoted-later-citation` | `next-prompt`, `copy`, `reuse` |

The setting is the project's, "never recorded as human" (design 5), and a later citation that quotes a span is a later captured turn's, so neither is the person's act on the record. `needs` takes counts, so it cannot tell which kinds a record already has: the setting and the next prompt are each one item at most (section 1.1), and a record that has both gains adaptation only by a copy, a reuse or a later quoting citation.

### 11.3 Outside every tool result

`needs` explains only. Until the owner's decision says otherwise:

- no grade, level, product, score, tier, recall state or fade tick reads it, and nothing in `pneuma-grade` calls it;
- no rule set, fact builder, order or hit reads it;
- no tool result, MCP response, `why` line, viewer or screen carries it.

`tests/needs.rs` holds the crate to this: over every count from 0 to 7 of the four and all five grades as the target, the counts and everything the crate derives from them are the same before and after it is asked; and no other Rust file under `crates/` or `spikes/` names `needs`, `Needs` or `Need` through this crate.

### 11.4 Tests

- **N1.** `needs.json`: a prompt graded as a reply is (`docs/decisions.md`, 2026-12-23, "Prompts are graded as replies are"), with its six checks, three links, the setting and the next prompt and no transcript copy, counts (6, 3, 0, 2): Collapsed, and one constraint item, its transcript copy, is all it needs for Thin. With it the count gives Established, since 1 + 2 is 3. For Durable it needs 3 linked items, 1 constraint item and 3 of either half. A chat's first prompt, counts (6, 2, 0, 1), needs the same one constraint item for Thin and is then Thin.
- **N2.** `needs.json`: a reply with 3 linked items, 1 constraint item and 2 adaptation items, counts (6, 3, 1, 2), is Established and needs 3 more linked items and 3 more of either half for Durable; for Established or lower, nothing.
- **N3.** `needs.json`: design 5's example. The turn as written needs one item of either half for Established, which its next prompt is; then 3 linked items and 3 of either half for Durable. A session's first turn after its next prompt needs one link for Established.
- **N4.** `needs.json`: constraint and adaptation each at 0, 1, 2, 3, 5 and 6, with intact and linked full, for Thin, Established and Durable.
- **N5.** `needs.json`: intact at 0, 4, 5 and 6 (reading 8) and linked at 0, 1, 2, 3, 5 and 6, the other counts full, for Thin, Established and Durable.
- **N6.** `needs.json`: nothing counted needs nothing for Collapsed and 18 items for Durable; counts of 2^32 − 1 need nothing; with no constraint item beside them, one.
- **N7.** `needs.json`: Disputed as the target is refused as `not-counted`.
- **N8.** `needs.json`: the table of section 11.2.
- **The fewest.** The generator checks each count against a search that tries each number of items in turn, and both halves together against every pair of numbers; then, over every count from 0 to 7 of the four and every target, that the items given are enough, that one fewer of any part never is, that the total is 0 exactly when the count already gives the target, and that a higher target never takes fewer. `tests/needs.rs` checks the total against a search over every number of items from 0 to 6 of each count, and every split of the items of either half.
- **No grade changes.** Section 11.3's two checks, and at random counts across the 32-bit width that each part is within its bound.

## Cases

Every named case, one row each. A vector case covers an id when its name is the id or begins with the id and `-`.

### Levels, values and the counted grade

| Case | What it checks | File |
|---|---|---|
| T1 | All 64 triples: grades 37, 19, 7 and 1, 11 products and the 24 scores (0, 8, 16, 20, 24, 28, 32, 40, 48, 56, 60, 64, 70, 80, 84, 96, 112, 120, 128, 140, 192, 210, 224, 336) | `levels.json`, `scores.json`, `claims.json` |
| T2 | Bands at counts 0, 1, 2, 3, 5, 6, 7, 10 and 100, and at the edges of the count types | `levels.json` |
| T3 | Products `"1/27"`, `"1/1"`, `"0/1"`; counts (2, 4, 7) give `"2/9"`; levels (1, 1, 2) give `"2/27"` | `levels.json` |
| T4 | The lowest level sets the grade in every position | `levels.json` |
| T6 | Constraint-and-adaptation: (0, 5) gives 0; (1, 1) level 1; (4, 5) level 3 | `levels.json` |
| T7 | Design 5's example: Thin 48, Established 120, Durable 336; a first turn at 60, then 192 | `scores.json` |
| T8 | Thin (1, 3, 3) scores 112 and Established (2, 2, 2) scores 80, yet recall puts the Established record first | `scores.json` |
| T21 | No `f32` or `f64` in the crate's source | `claims.json` |

### What a record still needs

| Case | What it checks | File |
|---|---|---|
| N1 | A prompt with no transcript copy needs one constraint item to leave Collapsed | `needs.json` |
| N2 | A reply with 3 linked, 1 constraint and 2 adaptation items needs 3 linked items and 3 of either half for Durable | `needs.json` |
| N3 | Design 5's example: the written turn needs one item of either half, which its next prompt is | `needs.json` |
| N4 | Constraint and adaptation at each band's ends, for each target | `needs.json` |
| N5 | Intact and linked at each band's ends, for each target | `needs.json` |
| N6 | Nothing counted needs 18 items for Durable and none for Collapsed; the widest counts need none | `needs.json` |
| N7 | Disputed as the target is refused | `needs.json` |
| N8 | The kinds that fill each need, and those only the person's later acts give | `needs.json` |

### The final grade

| Case | What it checks | File |
|---|---|---|
| T5 | The model-written cap and its lift; a record lifted out of Collapsed at age 1 is already rolled off | `final.json`, `windows.json`, `ladder.json` |
| T15 | Each grade demoted one step, once; Collapsed stays | `final.json`, `claims.json` |
| T16 | Two supersessions give one step; retracting one keeps it; retracting both restores the counted grade | `final.json` |
| T17 | B supersedes C, A supersedes B; retracting A restores B only | `final.json` |
| T18 | Demotion applies below the count | `final.json` |
| T19 | Contradiction: marks Thin as Disputed; ignored while a supersession stands; Thin with both gives Collapsed; Established with both gives Disputed; Established with a contradiction alone is unchanged | `final.json` |
| T22 | Disputed rows, which DSS's truth table lacks (section 8) | `final.json`, `windows.json`, `ladder.json` |

### Time

| Case | What it checks | File |
|---|---|---|
| T9 | 345,599.999 s is period 0 and 345,600 s period 1; a Thin record written 1 ms before a boundary rolls off 1 ms after it | `windows.json` |
| T10 | Thin is in at age 0 and out at exactly 1; Disputed is in at 1 and out at 2 | `windows.json`, `ladder.json` |
| T11 | Ticks at 7, 14 and 21; none at 6, 8, 13, 15 or 20; faded at 21, not 20 | `ladder.json` |
| T12 | Durable from age 5 and demoted to Established at age 15: ticks at 21, 28 and 35, faded at 35 | `ladder.json` |
| T13 | A period in which nothing ran still yields its tick | `ladder.json` |
| T14 | A second run at the same period finds nothing new | `ladder.json` |
| T20 | Age counts from the write period; a negative age is an error, never 0 | `windows.json`, `ladder.json` |

## Claims

Every number design 5 quotes for this part, recomputed by the generator. `claims.json` holds each, but for the first row's bands and exact values, which T2 and T1 of `levels.json` hold.

The generator's contract check reads each row's numbers from its cells and compares them with the cases of a fresh build: `claims.json`'s, T1 and T2 of `levels.json` for the first row, and T7 of `scores.json` for the example's grades. A row that states another number, or that no longer reads as its claim, fails `--check`. The build is the reference's, and the vectors hold the crate to it: `tests/vectors.rs` requires the crate's output for every case of the six files, every triple of levels in T1 among them, and recomputes every case of `claims.json`.

| Claim (design 5 unless named) | Recomputed | Verdict |
|---|---|---|
| Bands 0, 1-2, 3-5, 6 or more; exact values 0, 1/3, 2/3, 1 | `level` and `product`; the DSS comparison (section 8) | Confirmed |
| The lowest level sets the grade; over 64 triples 37, 19, 7 and 1 (foundation 3.3) | 37, 19, 7, 1 | Confirmed |
| 11 distinct products over 64 triples (foundation 3.3) | `"0/1"`, `"1/27"`, `"2/27"`, `"1/9"`, `"4/27"`, `"2/9"`, `"8/27"`, `"1/3"`, `"4/9"`, `"2/3"`, `"1/1"` | Confirmed |
| The 24 possible scores (foundation 5.3, T1) | the same 24 | Confirmed |
| The full score, 6 × 7 × 8 = 336, only when all three levels are 3 | only at (3, 3, 3) | Confirmed |
| The example: Thin 48, Established 120, Durable at the full score; a first turn Thin 60, then Established 192 | 48, 120, 336, 60, 192 | Confirmed |
| Recall tiers: none, 1, 1, 2, 3 | the same | Confirmed |
| The order Durable, Established, Disputed, Thin, Collapsed, one step in all | `T15-order` | Confirmed |
| A period is 345,600 s, four days; windows 1, 2, every 7 and 3 ticks | `rules/decay.toml`'s parameters, and the profile's period | Confirmed |
| Thin rolls off "within 4 days of its write" | 1 ms to 4 days | Confirmed |
| Disputed expires "4 to 8 days after its write" | 4 days and 1 ms to 8 days | Confirmed |
| Established leaves recall "80 to 84 days after its write if established from it" | 80 days and 1 ms to 84 days (the third tick at age 21) | Confirmed |
| Intact is 0, 4, 5 or 6 (reading 8) | those four, at levels 0, 2 and 3 | Confirmed, so intact is never level 1 |
| The linked count is not capped at 16 (reading 7) | 16, 17 and 1,000 kept, each level 3 | Confirmed |

## Conformance

- **Files and envelope.** Each file under `spikes/vectors/grades/` follows the envelope in [README.md](README.md). Grades are named `collapsed`, `thin`, `disputed`, `established` and `durable`, as the profile's grade events name them; states `in`, `rolled-off`, `expired`, `faded` and `never`; a tier is a number, or `null` for Collapsed. Levels, display values, the first record's index, scores and window parameters are JSON numbers; counts, ages, ticks, periods and milliseconds are decimal strings, an age with a sign when negative.
  - `levels.json`: `{levels}` to `{lowest, grade, product}`; `{count}` to `{level}`; `{counts: {intact, linked, constraint, adaptation}}` to `{truth_and_care_count, levels}`, with `grade` and `product` in T3.
  - `scores.json`: `{levels}` to `{display, score, full}`; `{items: {intact, linked, constraint, adaptation}}`, each a list of item kinds (section 1.1), to `{counts, levels, display, grade, score, product}`; `{records: [{levels}]}` to `{records: [{grade, score, tier}], first}`.
  - `final.json`: `{levels, standing: {cap, demoted, disputed}}`, with `target` and `facts` when the standing set gave `standing` (the facts it read, each an atom as a list of strings, and the record they name), and `counted` in place of the counted grade of `levels` in `T15-refused-disputed-counted`; to `{counted, capped, grade, tier}` or an error. A second implementation reads `levels`, `counted` and `standing`; `facts` and `target` let pneuma-decide's tests (F3.4) run the shipped standing set to the same `standing`.
  - `windows.json`: `{grade, age, ticks, windows}` to `{state, tier}` or an error; `{written, now, grade, ticks, windows}`, two CER times, to `{write_period, now_period, age, state}`.
  - `ladder.json`: `{write_period, spans: [{age, grade}], runs: [{period, grade}], series_to_age, windows}` to `{runs: [{age, ticks, new_ticks, state}], series: [{age, grade, ticks, state}]}` or an error.
  - `claims.json`: one case per claim, each with its own small shape; `T21-no-floats` names the crate's source folder and the two types its scan must not find.
  - `needs.json`: `{counts: {intact, linked, constraint, adaptation}, target}`, the target a grade's name, to `{grade, more_counts: {intact, linked, constraint, adaptation, either}, total_count, persons_acts, reached}` or an error: the counted grade now, the fewest more items of each part and in all, the kinds among those that can fill a part still short that only the person's later acts give, and the counted grade once the items are added. `N8-kinds` takes `{needs}`, the five names, to `{kinds, persons_acts}`, each a list of kinds for each need.
- **Error codes.** `GradeError::ALL`, in this order. The generator passes the five, and no other code appears.

| Code | Meaning | A case that gives it |
|---|---|---|
| `negative-age` | an age below 0, in `recall_state` or `ticks` | `T20-negative-age` |
| `bad-history` | a history that is empty, does not start at age 0, or does not strictly ascend | `T11-bad-history-empty` |
| `not-counted` | a counted grade of Disputed, or Disputed as the target of `needs` | `T15-refused-disputed-counted` |
| `demoted-and-disputed` | both conclusions at once | `T19-refused-both` |
| `disputed-not-thin` | `disputed` for a record whose grade after the cap is not Thin | `T19-refused-established-disputed` |

- **Decimal members.** `age`, `ticks` and `millis`, with their plurals and the names that end in `_` or `-` and one of them (`series_to_age`, `new_ticks`, `earliest_millis`), besides the envelope's.
- **Byte for byte.** Products as `"n/d"` strings; every other value is compared parsed.
- **Carried as text or hex.** Nothing: every input is printable ASCII.

## Ablation

Every rule-like part: an enum with `ALL`, a `*_without(part)` seam, and a case that changes when the part is removed (foundation 2.5). The generator checks each row.

| Part | `ALL` list | Seam | A case that fails without it |
|---|---|---|---|
| `cap` | `FinalStep::ALL` | `final_grade_without` | `T5-capped-2-2-2` |
| `demote` | `FinalStep::ALL` | `final_grade_without` | `T15-demoted-durable` |
| `mark` | `FinalStep::ALL` | `final_grade_without` | `T19-thin-marked` |
| `thin-roll-off` | `WindowRule::ALL` | `recall_state_without` | `T10-thin-age-1` |
| `disputed-expiry` | `WindowRule::ALL` | `recall_state_without` | `T10-disputed-age-2` |
| `fade-tick` | `WindowRule::ALL` | `ticks_without` | `T11-established-from-write` |
| `established-at-start` | `WindowRule::ALL` | `ticks_without` | `T12-durable-from-5-demoted-during-15` |
| `fade-out` | `WindowRule::ALL` | `recall_state_without` | `T10-established-ticks-3` |

## Mutants

### Hand list

The grade has no rule text of its own. The windows are `rules/decay.toml`'s parameters, which `claim-windows` pins by value and by the set's hash, and the standing set's text is reason.md's, with its own hand mutants; `claim-standing-set` pins its hash, so a change to it fails `--check` here until `final.json` is rebuilt from it.

F2.5 adds five entries to `tools/hand_mutants.toml`, named `a decay window moved by one: ...`: `thin_rolloff` 1 to 2, `disputed_expiry` 2 to 3, `fade_every` 7 to 6, `fade_out` 3 to 4 and `period_secs` 345,600 to 345,601. The crate's `every_claim_holds` must fail on each, since it reads the windows and the period from the shipped set and checks `claim-windows` and the duration claims against them.

### cargo-mutants

`cargo mutants -p pneuma-grade` with `.cargo/mutants.toml`, before the crate lands. F2.5's run, on 2026-12-07, with cargo-mutants 27.1.0, in about two and a half minutes; `.cargo/mutants.toml` excludes none of the crate's mutants.

| Crate | Mutants | Excluded | Caught | Unviable | Missed | Timed out |
|---|---|---|---|---|---|---|
| `pneuma-grade` | 146 | 0 | 127 | 19 | 0 | 0 |

## How this was checked

- `python3 tools/make_grades_vectors.py` asserts everything the Files table lists and writes 472 cases in seven files, in about a second: 314 in the first six, as F2.4 wrote them, and 158 in `needs.json`.
- `tools/ref/tests/test_grades.py` checks the reference's pieces at their edges, the generator's build, and that each contract check fails on a planted mistake.
- DSS's truth table was compared once, as section 8 records.
- F2.5: the crate's tests read every case of the six files: `tests/vectors.rs` checks each case's output and runs the shipped standing set over each `final.json` case's facts; `tests/contract.rs` checks section 1.1, section 3.1's grade order, "Conformance" and "Ablation" against the crate's `ALL` lists and errors, and recomputes section 4.4's table under the three readings through the shipped set; `tests/props.rs` runs section 9's properties.
- F2.5: `cargo mutants -p pneuma-grade` first missed three mutants, each `&&` to `||` in `intact_count`, since `claim-reading-8-intact-values` checked only the set of values; the claim's test now checks that each of the 64 check combinations gives 0 exactly when one of the four checks fails, and a rerun of the whole crate caught all three ("cargo-mutants").
- 2026-12-21: `tests/documents.rs` and the generator's check of "Claims" were added (section 2.3). Each mistake that `each_planted_mistake_is_reported` and `test_claims_table_drift_is_caught` keep was planted alone in the files on disk, failed `cargo test -p pneuma-grade --test documents` or `python3 tools/make_grades_vectors.py --check` with the report or the row its plant lists, and was put back. Each number written in digits or as a word in the tables and sentences section 2.3 lists was then changed alone, on disk: each change the test did not report was to a reference, left the sentence true of the crate, or was to a number that bullet does not list. Then, with the documents left as they are, a display value changed in `display.rs`, a band's edge in `level.rs`, each window in `rules/decay.toml` and the period in the profile's `clock.rs` each failed `tests/documents.rs`, with a problem at each listed table or sentence that writes the number, and each file was put back, byte for byte.
- E57-T03, 2026-12-23: `tests/needs.rs` reads every case of `needs.json`, finds the fewest items by search over every four counts from 0 to 7 and every counted target, and holds that asking changes no count and no grade (section 11.4). `cargo mutants --in-place -p pneuma-grade`, kept to `needs.rs` and the two functions E57-T03 adds to `level.rs`, with cargo-mutants 27.1.0: 36 mutants, 33 caught, 3 unviable, none missed and none timed out. The rest of the crate was not rerun, so the table under "cargo-mutants" stays F2.5's.

## Readings

Readings 1 to 8 are question 5's of foundation section 12, taken as defaults under the owner's approval of recommended defaults (2026-12-05): the first and sixth at F1.5, the other six on 2026-12-07 at F2.4, where this contract and its vectors rely on them (`docs/decisions.md`). The owner may change any of them before the first vault; the owner chose the sixth on 2026-12-07, and section 4.4 keeps its switch in one place. Readings 9 on are this contract's own.

1. **The final grade, in order** (question 5, reading 1). Design 5 gives the cap, the demotion step and the mark but not their order. Reading: the counted grade; then the model-written cap; then one step down if any supersession stands, a contradiction then being ignored; otherwise a contradiction marks Thin as Disputed. The standing set decides the step and the mark (reading 9), so this order is applied here and decided there (`rules/standing.toml`'s conflict `superseded`). Default taken on 2026-12-06 at F1.5.
2. **"Established as that period starts"** (reading 2). Reading: the final grade from every event received before the period's first instant; the tick event records the seq it read. A change received during a period counts from the next period's start (T11, T12).
3. **Ticks only grow** (reading 3). Reading: ticks only grow; Durable ignores them; a Durable record demoted with 3 ticks already is faded at once (`T12-faded-then-durable-then-demoted`).
4. **A day** (reading 4). Reading: `received_at` seconds divided by 86,400, in UTC, the profile's `day_of`; "once per record per day" counts with it (section 1.1). The grade takes counts, so no vector here reads a day; the profile's D cases pin it.
5. **Which period** (reading 5). Reading: events use the period of their read seq; live recall uses the caller's clock; the verifier uses the period of the seq it checks. `pneuma-grade` takes the period as an argument in every function that reads one.
6. **The cap before the mark** (reading 6). Reading: the cap applies before the mark, so a capped Thin record can be marked Disputed (T22). Default taken on 2026-12-06 at F1.5, and chosen by the owner on 2026-12-07; section 4.4 names the switch and the cases a stricter reading would change.
7. **The linked count is not capped at 16** (reading 7). Reading: every confirmed link and citation counts; the count is a 32-bit count like the others (`claim-reading-7-linked-*`).
8. **Intact is 0, 4, 5 or 6** (reading 8). Reading: a failed object, hash, decryption or schema check sets it to 0, and none of the four can be "missing", so the count is 0 or 4 plus the provenance and capture-path items present, and intact's level is 0, 2 or 3, never 1 (`claim-reading-8-intact-values`).
9. **The standing set's conclusions, not counts.** Foundation 3.3 sketches `Standing { supersessions, contradiction, capped }`, from which the final grade would decide the precedence again. Reading: `Standing { cap, demoted, disputed }`, the last two the standing set's conclusions ([reason.md](reason.md) reading 47), so the precedence is written once and `pneuma-grade` never recomputes it. `final.json` carries the facts each case's standing came from, run through the shipped set by the generator.
10. **Conclusions the set never gives are refused.** Reading: `not-counted`, `demoted-and-disputed` and `disputed-not-thin` (section 4.3). Ignoring one would decide a precedence the set did not, and applying it would let a fact builder's mistake become a grade.
11. **The counted and capped grades beside the final one.** Reading: `final_grade` returns all three, as the profile's grade event carries them ([profile.md](profile.md) reading 10), so a stricter reading of question 5's sixth can read the counted grade as a checked fact without a change here.
12. **The history as spans.** Foundation 3.3 sketches `at_period_start: Vec<Grade>`, one entry per period. Reading: spans of (age, grade), the first at age 0 holding the grade the record was written at, the last holding for every later period, so a history is as long as its changes, not its age, and a run far in the future is counted in arithmetic (`T11-far-future`). The plan's vector is the same history uncompressed.
13. **A negative age is refused everywhere.** Foundation 3.3 gives the error to `recall_state`. Reading: `ticks` refuses it too, since 0 ticks for a negative age would be the clamp foundation 2.4 forbids.
14. **The widths.** Reading: counts are 32 bits; the constraint-and-adaptation count and `Level::from_count` take 64; ages and periods are signed 64; ticks are 64 bits, since an age near the end of `i64` with a window of 1 gives more than 32 bits hold. The vectors keep every value within 2^53 − 1.
15. **Windows are total.** The decay set holds integers, and nothing bars 0. Reading: `fade_every` 0 gives no tick, since no positive age is a multiple of it; 0 for the others takes effect at age 0 or with no tick (`T10-zero-windows-*`, `T11-no-fade-window`).
16. **Ticks go on after fading.** Reading: every multiple of `fade_every` at which the record is Established as the period starts counts, before and after the third, so the count a grade event records is the history's whole count.
17. **The recall state is not sticky.** Reading: it follows from the grade, the age and the ticks alone (section 5.1), so only ticks carry a record's past: a Thin record rolled off and later lifted to Established is in again, and a faded one stays faded while Established.
18. **Item kinds.** Design 5 lists items in prose. Reading: section 1.1's names, those of the evidence set where it decides the item, so pneuma-state counts and the T7 vectors name one vocabulary.
19. **Periods from times are the profile's.** Reading: `pneuma-grade` depends on `thiserror` alone (foundation 3.2) and takes periods; T9's vectors carry times and the periods `period_of` gives, so the crate's tests can check both.
20. **Disputed demoted.** Design 5's order steps Disputed to Thin, but a final grade never reaches it, since a standing supersession blocks the mark (reading 1). Reading: the order is kept whole, `Grade::step_down` gives it, and `T15-order` pins it.
21. **Age events and runs.** Foundation 5.3's T13 and T14 are about events. Reading: the age events are pneuma-state's due events, keyed by record, period and the decay set's hash (F3.5, F3.6); the grade crate's part is that ticks and states are pure functions of the history and the period, which the ladder's runs show: the new ticks of a run after a gap, and none from a second run in one period.
22. **The order of recall.** T8 says recall puts the Established record first. Reading: design 7 orders by tier first, so the vector gives the tiers and the index recall puts first; the rest of the order is the recall contract's.
23. **Item kinds and factors in the crate.** Foundation 3.3 gives the crate counts, not items. Reading: `Item`, `Factor` and `Item::factor` are the crate's, with section 1.1's names, so pneuma-state and the T7 vectors share one vocabulary; the crate tallies nothing, and `Counts` are the caller's tallies of logged items (section 7).
24. **Intact's count in the crate.** Reading: `intact_count` turns the four checks and the two labels into reading 8's count, so pneuma-state does not restate reading 8, and `levels` bands it like any other count.
25. **The product as a type.** Reading: `Product` holds the numerator and the denominator over 27 in lowest terms, each within `u8`, and displays as `"n/d"`, so no caller divides.
26. **One part per seam.** Reading: `final_grade_without` removes one step and keeps the other two and section 4.3's refusals; without `cap`, `capped` is the counted grade. `recall_state_without` and `ticks_without` remove one window rule each and keep the rest; without `established-at-start`, every positive multiple of `fade_every` up to the age counts, whatever the grade. Each window seam reads only its own rules: `ticks` ignores the three state rules and `recall_state` the two tick rules, which `tests/contract.rs` checks.
27. **The tests run the shipped sets.** Reading: the crate depends on `thiserror` alone (reading 19); its tests also depend on `pneuma-rules`, `pneuma-profile`, `evidence-core`, `serde_json` and `proptest`, to run `rules/standing.toml` over each case's facts, read `rules/decay.toml`'s windows and period, turn T9's times into periods and read the vectors. Building those facts from a vault's records is F3.4's and F3.5's, not this crate's.
28. **The target is a counted grade.** `needs` reads counts, so its target is one of the four grades a count gives. Reading: Disputed is refused with the code a counted grade of Disputed already has, `not-counted`, and no new code is added; Collapsed is taken and needs nothing.
29. **Five parts, not three.** A factor's fewest items would be one number each. Reading: constraint-and-adaptation is given as three, since an empty half needs an item of its own and the others may be of either half; one number would hide which. Their sum is the factor's fewest.
30. **The person's acts, by kind.** Design 2 calls adaptation the person's later acts, and design 5 counts the setting and a later quoting citation with them. Reading: the label is by kind, and only `next-prompt`, `copy` and `reuse` carry it; no part is filled by the person's acts alone, so the result names the kinds and makes no claim about a whole part.
31. **Numbers, not kinds already held.** Reading: `needs` takes the four counts, as every function of this crate does (reading 23), so it cannot say which kinds a record has used up. A caller that shows it beside a record's items can; none does yet (section 11.3).

## Done when

- `python3 tools/make_grades_vectors.py --check` passes, so the vectors match this contract, every case id above has a vector case, and the tables of section 4.4, "Claims", "Ablation" and "Conformance" match the reference.
- `tests/documents.rs` passes, so the numbers section 2.3 lists are the crate's.
- F2.5: the crate's tests pass against every case of the six files, T1-T22 and the claims, with no float in its source.
- F2.5: every part in "Ablation" changes its case when removed, and `cargo mutants -p pneuma-grade` finds no missed or timed-out mutant apart from those `.cargo/mutants.toml` excludes with a reason.
- E57-T03: every case of `needs.json` passes in the crate, the fewest items agree with a search in both implementations, asking changes no count and no grade, and no other Rust file reads it.
- Every reading has a default, and question 5's eight are in `docs/decisions.md`.

## Counting and decay replay

E44-T05's integration test feeds synthetic counted items and histories to the grade functions. It compares the shipped counts with a candidate cap before later uptake, checks that repeats from a joined family count once, and exercises 1-, 4- and 7-day buckets with 2, 3 and 4 ticks. The candidate is confined to the test. The finding gives the exact products, display scores, grade distributions and boundary readings. [E44-T05 finding](../../development/epics/epic-44-replay-and-admission/findings/02-counting.md)
