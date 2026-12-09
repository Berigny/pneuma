# Finding 04 · The F3 milestone review of place and match: five findings, all fixed

- **Kind** Fact from the F3 milestone review, its skeptics' verdicts, the fixes and their recheck.
- **Checked** 2026-12-08, pneuma at `e8cc170fc6251e6d71dbeeee6ea98d42b04f28a6`. The fixes are on main past it: `6975414` to `10b6869`, then the recheck's `65e8831` and `315b2f5`.
- **Bears on** E04-T01 to E04-T03, E04-T99, CLAIM-04-01 and CLAIM-04-02.

## What was checked

The milestone review read the whole of F3 as it stands at `e8cc170`: the code that came in between `40f663d` and `e8cc170`, without the three `pneuma-scan` commits after `65e6eb7` and without this folder. Each of the three F3 epics had three lenses: conformance, tests and guards, and determinism and safety. A tenth lens read the seams between the epics. Each lens worked in a throwaway copy at `e8cc170`.

For this epic the scope was `pneuma-place` and `pneuma-match`, their Python references, generators and vectors, and the place and match crate contracts.

- **Conformance.** All 21 steps of the CI workflow passed when run locally. Both generators' `--check` matched: place 4 files and 426 cases, match 6 files and 2,144 cases. Every crate test passed, and the match tests passed again under Rust 1.89.0. The SHA-256 of `WordBreakTest.txt` matches the copy in Unicode's own repository of its data files. The code was read against design 3 and 8 and foundation 2.5, 3.3, 5.1, 5.6 and 7.1, and the fixes of the earlier review, `69f6201` to `8069dc8`, still hold. 17 throwaway mutants were all caught. Python and Rust agreed on 50,000 random cases each of the text view, citations and both normalisations, and on about 17,000 default place, count and band cases, every removal included.
- **Tests and guards.** Every input and expected key of every vector case is read by a Rust test, and each file's case count is pinned. All 21 `placement: ...` and `matching: ...` hand mutants were killed, each by the one test it names. About 60 more throwaway mutants were killed but four: one judged equivalent, and the three citation narrowings of G03 and G04. Random cross-checks over two seeds, 8,000 place and 10,000 match cases, found no difference. The clippy lint also refuses std's Unicode predicates passed as values, and the `Open::none()` guard holds.
- **Determinism and safety.** Both crates' tests pass on the pinned toolchain and on Rust 1.89.0, whose std Unicode tables are 16.0.0's. Both generators' `--check` match under four hash seeds. Hostile inputs at two sizes took linear time. 400,000 random and mutated near-JSON text views and 50,000 citation replies found no disagreement with Python and no panic. The segmenter's ASCII fast path agrees with its full algorithm on 8.1 million ASCII strings of up to six characters.
- **Seams.** The place set's type list is built from its `<mode>_parts`. The evidence set's `compare_norm` and `witness_norm` match `pneuma-match`'s steps. The state fold's empty open list in a place batch agrees with `Open::none()`.

Each finding then went to a skeptic, who tried to refute it by reproducing it at `e8cc170` in a throwaway copy. The ten the reviewers rated should (G03, G06, G07, G09, G10, G11, G17, G18, G21 and G22) also went to a second, who tried to refute it on the merits, by the design, the plan, the contracts and AGENTS.md. Where the two disagreed on severity, the lower stood; where one refuted it (G09, G11), a third decided. All 23 findings across F3 stood. A recheck then applied each mutant the review found at `e8cc170`, at the fixed revision, and at the fixed revision with the old vectors put back.

## What was found

| Finding | Severity | Disposition |
|---|---|---|
| G01. [match.md](../../../../docs/contracts/match.md) section 1.4 still said the repository had no licence of its own, against reading 11 and the Apache-2.0 licence. Found by two lenses. | nit | Fixed in `6975414`: the sentence now says what reading 11 says. |
| G02. [place.md](../../../../docs/contracts/place.md) said the generator runs in about a second. That was true before `56a3180` made its order checks follow foundation 2.5's shuffle rule; it now takes about 4 s. | nit | Fixed in `7aca702`: "in a few seconds, most of them in section 6's order checks". |
| G03. No case put an upper-case letter beside a citation, so a crate that read only lower-case letters there passed every test. | nit | Fixed in `b7570b6` and `5399a6c`: U13-upper-case-letter-before and U13-upper-case-letter-after, the reference's tests of the same replies, and two hand mutants. With the old `citations.json`, both narrowings passed every `pneuma-match` test; with the new cases, each fails `vectors::every_citation_case` at its case. |
| G04. No case put a letter outside hex among an id's 64 digits, so a `lowercase-hex` removal seam that took any letter passed every test. | nit | Fixed in the same commits: U13-non-hex-letter and a hand mutant, killed by `vectors::every_citation_case` without `lowercase-hex`. |
| G05. place.md reading 20 gave the `Open::none()` guard's reason as "no shipped code calls the crate yet". That stopped being true when `pneuma-decide`'s `Shipped::stored_default` began to call `default_place`. The guard itself holds. | nit | Fixed in `00eff07`. The recheck found the guard test's module comment still giving the old reason: fixed in `65e8831`, recorded in place.md by `315b2f5`. |

G08 and G23, the two findings across the epics, bear on Epics 05 and 06 only. The recheck also found that [E04-T03](../tickets/E04-T03-match-part-one.md)'s Result gave match.md's counts from before the fixes; it now gives both.

The fixes change no crate source, only a case count in a test, so `cargo mutants --in-diff` found no mutant to test. The three new hand mutants are killed, and match.md now records 2,147 cases and eleven hand mutants. All 21 CI steps passed at `10b6869`.

Not findings: place.md's readings are in the crate contract, not `docs/decisions.md`, and place.md says why; RULE-04-01's reading is question 21's default, which `docs/decisions.md` records. `TypeList::new` takes time in the square of its list, but only the shipped, hash-checked list reaches it.

## Consequence

All five findings are fixed, and none is left. None changes what the crates do: three were contract text and two were gaps in the citation cases. No overturn condition of CLAIM-04-01 or CLAIM-04-02 was shown, so both are supported. The fixes are committed on main but not yet pushed, and CI on GitHub has not run on them. E04-T99 waits for that, and for the owner's Mac step.
