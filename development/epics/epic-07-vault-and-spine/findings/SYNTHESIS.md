# Findings synthesis

| Finding | Status | Consequence |
|---|---|---|
| [01 · F4.1 and F4.3 have their prerequisites met now](01-startable-steps.md) | Checked | E07-T01 and E07-T04 can start once the epic-01 and epic-03 handoffs are asserted; the rest waits for Epics 04 and 06. |
| [02 · Questions 10, 14, 18, 24 and 25, and reading 42, are due in F4](02-open-questions.md) | Open: no default recorded yet | Four tickets record the five defaults in `docs/decisions.md`, or the owner's choice. E07-T06 also settles reading 42 in decide.md and the spine test. |
| [03 · CER's SqliteLog is one writer under a lease](03-single-writer.md) | Checked against the plan | E07-T02 and E07-T03 test fault points, the counting seam and both crash cases on both log kinds. |

## Resolution order

1. Assert the epic-01 and epic-03 handoffs ([backfill.md](../../../backfill.md)), then build F4.1 and F4.3. [E07-T01](../tickets/E07-T01-vault-core.md) · [E07-T04](../tickets/E07-T04-secret-screen.md)
2. Once E06-T99 is accepted, build the vault's writes and reads, taking the defaults of questions 25 and 28. [E07-T02](../tickets/E07-T02-vault-writes.md) · [E07-T03](../tickets/E07-T03-vault-reads.md)
3. Once E04-T99 is accepted too, build thin capture, recall and verify, taking questions 10, 18 and 24. [E07-T05](../tickets/E07-T05-thin-capture.md) · [E07-T06](../tickets/E07-T06-thin-recall.md) · [E07-T07](../tickets/E07-T07-thin-verify.md)
4. Run the spine on both log kinds. [E07-T08](../tickets/E07-T08-three-turns-spine.md)
5. Review the claims and hand off. [E07-T99](../tickets/E07-T99-finalise.md)

## Decisions outstanding

| Decision | Who confirms | Evidence to record |
|---|---|---|
| Keep or change the defaults of questions 10, 14, 18, 24 and 25 | The owner | An entry in `docs/decisions.md` for each, at its step |
| Reading 42: a place at the core refused before the search, or abstained with `unknown-place` | F4.5's engineer; the owner, if spine check 7 changes | The choice in decide.md's open questions and in the spine test; a refusal changes spine check 7 with it |
| Question 25's alternative: a CER option for the full-flush pragma | The owner | A new CER pin recorded in `docs/decisions.md`; until then CER is unchanged |
| Question 28's alternative: a batch marker in the profile, fixed at gate D (F11.1) | The owner, before the profile freezes | An entry in `docs/decisions.md`; it removes the batch-time criteria of E07-T02 and E07-T05 |
| Accept the epic-04 and epic-06 handoffs | The reviewer | The Results of E04-T99 and E06-T99, linked from E07-T02 |
