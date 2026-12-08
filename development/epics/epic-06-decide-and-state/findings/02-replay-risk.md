# Finding 02 · Risk 2 retires only when F3.6 lands

- **Kind** Fact from the risk register and the state crate contract.
- **Checked** 2026-12-08, pneuma at `665f331a000b2d6a1a6dbe2ff657c97d61706f1d`, and the local main's state crate contract at `cce1f56`, read only.
- **Bears on** E06-T02 to E06-T04 and CLAIM-06-01.

## What was checked

- [docs/foundation.md](../../../../docs/foundation.md#73-risk-register), 7.3, risk 2.
- [docs/contracts/state.md](../../../../docs/contracts/state.md), "Done when", in this worktree.
- The local main's state.md: section 12, reading 40 and its F3.6 run of 2026-12-08.

## What was found

| Source | What it says |
|---|---|
| Risk 2 | Grades do not replay: a written grade differs from a recomputed one, decay depends on when a pass ran, or a re-run writes new events. Retired in F3.5a, F3.5b and F3.6. Amend design 5 if one of its rules needs the wall clock. |
| This worktree's state.md, "Done when" | F3.5a and F3.5b are checked. F3.6, incremental equals scratch at every seq, a second `due_events` is empty, events byte-identical across processes, shuffle and `verify_written`, is not. |
| The local main's state.md | Records T17 to T25 passing: the fold one item at a time equals `as_of` at every seq; three processes encode the same 1,455 events; `verify_written` finds exactly the planted errors. cargo-mutants over F3.6's diff gave 119 mutants, 100 caught, 19 unviable, none missed or timed out. |
| Reading 40, on the local main | Once written, events are not due again, but a second `due_events` lists more where a batch's own link event regraded its pair's records: 2 of the vectors' 1,237 seqs with events due, after which none is due. |

## Consequence

Risk 2 is retired only when F3.6 is on this branch, pushed and green, and reviewed. The reviewer checks reading 40 against "a second `due_events` is empty" before closing CLAIM-06-01.
