# Findings synthesis

| Finding | Status | Consequence |
|---|---|---|
| [01 · Gate C's limits are set for the Linux runner](01-gate-c-measures.md) | Checked against the plan | E09-T03 records each measure's median and p95 against its limit; the quote check waits for Epic 13. |
| [02 · F6.1 can run beside F5](02-early-start.md) | Checked | F6.1 and F6.4 can run once Epic 04 is accepted; F6.2 and F6.3 wait for Epics 07 and 08. |
| [03 · Questions 11 and 23 are due at gate C](03-open-questions.md) | Open: not yet recorded | E09-T03 records both defaults with gate C. |

## Resolution order

1. Accept E04-T99, then build `pneuma-similar`. [E09-T01](../tickets/E09-T01-similar-test-model.md)
2. Run the model comparison spike beside the rest. [E09-T04](../tickets/E09-T04-model-comparison-spike.md)
3. Accept E07-T99, then build the generator. [E09-T02](../tickets/E09-T02-record-generator.md)
4. Accept E08-T99, then run the timings and record gate C, with questions 11 and 23. [E09-T03](../tickets/E09-T03-timings-and-gate-c.md)
5. Review the claims and hand off. [E09-T99](../tickets/E09-T99-finalise.md)

## Decisions outstanding

| Decision | Who confirms | Evidence to record |
|---|---|---|
| Keep or change the defaults of questions 11 and 23 | The owner | An entry in `docs/decisions.md`, with gate C |
| If a measure is beyond 3 times its limit: which amendment | The owner | Gate C's entry in `docs/decisions.md`; wider work stops until then |
