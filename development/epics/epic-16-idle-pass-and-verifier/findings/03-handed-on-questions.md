# Finding 03 · The decide and state crate contracts hand four questions to F10

- **Kind** Fact from the crate contracts' open questions and the decision record.
- **Checked** 2026-12-08, pneuma at `665f331a000b2d6a1a6dbe2ff657c97d61706f1d`, and the state crate contract at `cce1f56`, past it.
- **Bears on** E16-T02, E16-T03, RULE-16-01, RULE-16-03 and CLAIM-16-02.

## What was checked

- The [decide crate contract](../../../../docs/contracts/decide.md#open-questions), "Open questions", and [readings](../../../../docs/contracts/decide.md#readings) 57, 59 and 61.
- The [state crate contract](../../../../docs/contracts/state.md#open-questions), "Open questions", and [reading 24](../../../../docs/contracts/state.md#readings).
- state.md at `cce1f56`, "Open questions", on reading 45. `665f331` does not hold that item.
- Question 19 in [foundation 12](../../../../docs/foundation.md#12-open-questions-for-the-owner), and its default in [docs/decisions.md](../../../../docs/decisions.md#2026-12-06), 2026-12-06.

## What was found

| Question | Left to F10, and the ticket |
|---|---|
| Which acts are a joint use (decide.md, reading 59) | Design 5's example is attaching both records to one prompt. The `copy` and `reuse` acts can name records together too. F10.2 settles which acts plain code lists, with F8's capture of acts ([E16-T02](../tickets/E16-T02-links-and-relinking.md)). |
| Relinking on first-slice data (decide.md, readings 57 and 61; question 19) | A first-slice link is supported by a quote or a joint use, never by its path, so a move retires none. Relinking shows only on synthetic kind paths until kinds arrive, and F10.2 runs N5 and N6 on those ([E16-T02](../tickets/E16-T02-links-and-relinking.md)). |
| A fall named `demoted` (state.md, reading 24) | A fall with no standing change is named `demoted`. If the verifier needs to tell it from a demotion, a new event name is a profile change at gate D ([E16-T03](../tickets/E16-T03-full-verifier.md) and [E17-T01](../../epic-17-freeze-and-hardening/tickets/E17-T01-contract-freeze-gate-d.md)). |
| An event due that the log lacks (state.md at `cce1f56`, reading 45) | None of foundation 3.3's codes names one, so `verify_written` checks only what was written, and the next pass writes what is still due. Whether `pneuma-verify` reports a due event a pass left unwritten is F10's ([E16-T03](../tickets/E16-T03-full-verifier.md)). |

## Consequence

Question 19's default was taken on 2026-12-06. A move that retires a link a quote or joint use confirmed would be a new version of the links set, and the owner would choose it. The other three are readings F10 records in `docs/decisions.md` under RULE-16-01.

## Since then

Reading 45's open question has been in main since the merge `7af4f68`, unchanged, and still leaves an event due that the log lacks to F10. The fixes after the state review add reading 40's open question: a second `due_events` lists more where a link event of the first list regrades its pair. Until the owner settles foundation 5.5's wording, F10's idle pass writes the two lists in one write batch.
