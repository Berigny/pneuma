# Finding 02 · Risk 2 retires only when F3.6 is reviewed

- **Kind** Fact from the risk register and the state crate contract.
- **Checked** 2026-12-08, pneuma at `665f331a000b2d6a1a6dbe2ff657c97d61706f1d`, and the state crate contract at `cce1f56`, past it.
- **Bears on** E06-T02 to E06-T04 and CLAIM-06-01.

## What was checked

- [docs/foundation.md](../../../../docs/foundation.md#73-risk-register), 7.3, risk 2.
- [docs/contracts/state.md](../../../../docs/contracts/state.md), "Done when", at `665f331`.
- state.md at `cce1f56`: section 12, reading 40 and its F3.6 run of 2026-12-08.

## What was found

| Source | What it says |
|---|---|
| Risk 2 | Grades do not replay: a written grade differs from a recomputed one, decay depends on when a pass ran, or a re-run writes new events. Retired in F3.5a, F3.5b and F3.6. Amend design 5 if one of its rules needs the wall clock. |
| state.md at `665f331`, "Done when" | F3.5a and F3.5b are checked. F3.6, incremental equals scratch at every seq, a second `due_events` is empty, events byte-identical across processes, shuffle and `verify_written`, is not. |
| state.md at `cce1f56` | Records T17 to T25 passing: the fold one item at a time equals `as_of` at every seq; three processes encode the same 1,455 events; `verify_written` finds exactly the planted errors. cargo-mutants over F3.6's diff gave 119 mutants, 100 caught, 19 unviable, none missed or timed out. |
| Reading 40, at `cce1f56` | Once written, events are not due again, but a second `due_events` lists more where a batch's own link event regraded its pair's records: 2 of the vectors' 1,237 seqs with events due, after which none is due. |

## Consequence

Risk 2 is retired only when F3.6 is pushed, green and reviewed. The reviewer checks reading 40 against "a second `due_events` is empty" before closing CLAIM-06-01.

## Since then

F3.6 has been in main since the merge `7af4f68`, pushed on 2026-12-08, and GitHub Actions CI run 48001745889 passed 10 of 10 jobs there; state.md's "Done when" now checks F3.6. The review of the state work led first to fixes `024c855` to `c98010e`, whose recheck was then pending. One of them, `67fb234`, wrote a relink's recount in the same write batch as its link event, and reading 40 then found a second `due_events` that listed more at 3 of the vectors' 1,292 seqs with events due, 3 of 1,325 once H48 was added (`0ba9f09`). `docs/decisions.md` recorded that a second `due_events` listed more, and that foundation 5.5 kept its wording until the plan was next amended; the contract left the wording as an open question for the owner.

Reading 40 is now resolved. Since `2f31c02`, `due_events` lists a relink's recount itself, in the same list, folded over a copy of the fold in a write batch of its own and read at the head. Once its events are written, a second `due_events` at the new head, in the same period under the same sets, lists nothing, as foundation 5.5 says. A relink and its recount are one list, read at one seq and written in one write batch; 5 of the vectors' 1,349 seqs with events due hold one (H26 seq 20, H27 seq 13, H46 seq 14, H49 seqs 29 and 30). H49, a note linked in its own write batch, came with the third round of fixes (`569af93`). `docs/decisions.md` records foundation 5.5 as holding as written ("A second list of due events", under 2026-12-08 since `1353e42`); so the idle pass (F10) writes one list per pass (state.md, reading 40). The fixes, `024c855` to `6c87ed4` in three rounds, were each rechecked, and the last recheck found nothing. The first eleven, to `c98010e`, came in with `7af4f68`; the rest, `8272ec4` to `6c87ed4`, were pushed to main at `64bdc67`, and GitHub Actions CI run 48066842546 passed 10 of 10 jobs there. The reviewer no longer weighs seqs against the wording, but risk 2 is not yet retired: it waits for the F3 milestone review and E06-T99's disposition of CLAIM-06-01.
