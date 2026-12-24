# Handover: the fourth audit's work

2026-12-25, for the contributor who takes it on, Codex included. Start with [E52-T07](epics/epic-52-lasting-facts/tickets/E52-T07-prototype-rerun.md), then [Epic 59](epics/epic-59-order-and-fact-axes/README.md). The order and the audit's disposition are the roadmap's [section 0d](roadmap.md#0d-work-from-the-fourth-audit). The tickets record the claims; this note records nothing and closes nothing.

## What the work is for

[E47-T03's first run](epics/epic-47-assistant-eval/findings/01-first-run.md) put 1,046 questions that needed a fact to the vault. It recalled 351, against 618 for a plain window of recent turns. It never returned a retracted or erased fact, where the baselines did. The 695 misses have six causes:

| Cause | Misses | What could clear it |
|---|---|---|
| A paste that stayed Collapsed | 192 | A second copy that can check it: the owner's, [E59-T08](epics/epic-59-order-and-fact-axes/tickets/E59-T08-sources-decision.md) |
| The prompt holds the word and the reply does not | 190 | Prompts returned with replies (E52-T08, built), or prompts as sources of facts: the owner's, E59-T08 |
| Faded | 141 | Facts that last (E52-T04, built) |
| Cut by the limit of 20 hits | 93 | Recall's fuller order: [E59-T02](epics/epic-59-order-and-fact-axes/tickets/E59-T02-order-on-eval.md) measures, E15-T01 builds |
| Rolled off | 52 | Not E52-T04: it lifts no grade. Open. |
| Neither turn holds the word | 27 | A bridge from other words (E52-T06, built, with the test model only) |

The six prototypes of Epic 52 are built and tested, and none is wired into the eval. So nobody yet knows what they clear. That is the first job.

## What is on main to build on

- `spikes/assistant-eval`: the synthetic person and the harness, a workspace of its own. `src/harness.rs` scores each probe against the vault and three baselines. It calls the shipped `pneuma-recall` and does not depend on the lasting-facts spike.
- `spikes/lasting-facts`: a workspace of its own with the modules `prompt_pairs`, `derived`, `valid_time`, `lasting`, `brief` and `bridge`, each with tests in CI's `vectors` job.
- The first run's four commands and the hashes of their outputs are in section 1 of its findings. With every new switch off, those hashes must not change. That is the check that nothing shipped or measured has moved.

```sh
cargo test --manifest-path spikes/assistant-eval/Cargo.toml --locked
cargo test --manifest-path spikes/lasting-facts/Cargo.toml --locked
cargo run --release --manifest-path spikes/assistant-eval/Cargo.toml --locked --bin assistant-eval-harness -- --seed 47 --periods 92 --out s47-1y.jsonl
```

## The order of work

| Step | Ticket | Ready | Touches | Done when |
|---|---|---|---|---|
| 1 | [E52-T07](epics/epic-52-lasting-facts/tickets/E52-T07-prototype-rerun.md) | Now | The eval's harness and manifest, `findings/02-rerun.md` in Epic 52 | Each prototype runs on and off; the report gives every measure, the facts derived, each cause of a miss and the two lines |
| 2a | [E59-T02](epics/epic-59-order-and-fact-axes/tickets/E59-T02-order-on-eval.md) | Now | The eval's harness, `findings/02-order-on-eval.md` | The two word keys are measured on the four runs; `pneuma-recall` is unchanged |
| 2b | [E59-T03](epics/epic-59-order-and-fact-axes/tickets/E59-T03-axes-probes.md) | Now | The eval's generator and harness, the eval proposal | Three new kinds of probe, scored for every arm, behind a switch |
| 3 | [E59-T01](epics/epic-59-order-and-fact-axes/tickets/E59-T01-axes-decision.md) | Now, the owner's | `docs/decisions.md` | The decision is recorded |
| 4 | [E59-T04](epics/epic-59-order-and-fact-axes/tickets/E59-T04-fact-axes.md), [T05](epics/epic-59-order-and-fact-axes/tickets/E59-T05-question-to-place.md), [T06](epics/epic-59-order-and-fact-axes/tickets/E59-T06-ranges-working-set.md) | After step 3 | The lasting-facts spike, CI's `vectors` job | Each returns what a plain filter or a plain list returns, with its tests in CI |
| 5 | [E59-T08](epics/epic-59-order-and-fact-axes/tickets/E59-T08-sources-decision.md) | After step 1 closes, the owner's | `docs/decisions.md` | Three answers are recorded |
| 6 | [E59-T07](epics/epic-59-order-and-fact-axes/tickets/E59-T07-axes-measure.md) | After steps 1, 2 and 4 | The eval's harness, `findings/07-axes-measure.md` | The index is measured beside plain columns and one tree, and each projected figure is marked |
| 7 | [E52-T99](epics/epic-52-lasting-facts/tickets/E52-T99-finalise.md), [E59-T99](epics/epic-59-order-and-fact-axes/tickets/E59-T99-finalise.md) | Last | Each epic's `findings/99-review.md` | The reviews pass |

Steps 1, 2a and 2b all edit `spikes/assistant-eval/src/harness.rs`. Land step 1 first, or agree an order, and keep one ticket to a branch. Steps 4 and 6 add steps to `.github/workflows/ci.yml`, which the draft pull request 74 also changes: merge main in before adding them.

Check each plan before starting, and read the answer, a negative one included:

```sh
hence query explain ready-prototype-rerun development/epics/epic-52-lasting-facts/epic-52-lasting-facts.spl
hence query why-not ready-fact-axes development/epics/epic-59-order-and-fact-axes/epic-59-order-and-fact-axes.spl
```

## What must hold throughout

- **Epic 52's limits.** No stored byte changes. Similarity never admits a fact. A tainted, withdrawn or erased record supports nothing. Integers only. Every result can be replayed from the log.
- **Switches.** Every new behaviour is behind a switch that is off by default, in a spike. No shipped crate, rule version or tool result changes.
- **No word is dropped from matching.** A term in 75% of records still matches (MVP (i)). Crowding by common words is met by order. A new abstain rule is put to the owner and not adopted.
- **A place is never the only filter.** A question's ranges widen what is read. A wrong place must lose no fact that recall alone returns.
- **Positions are not meanings.** No word, subject or predicate is given a prime or a place in the lattice. No number stands for a set of facts, and no position is added to or subtracted from another.
- **Standing comes from the log.** Whether a fact still holds is taken from E52-T02's check and E52-T03's resolution, never from where it sits in an index.
- **Rejected, and to stay so.** A range of one path over records as a retrieval layer of its own, and the least common multiple of codes as a set.
- **Measured or not measured.** The audit's figures for the whole stack are projected. Report none of them as a result. The repository's test model says nothing about a real similarity model.

## What needs the owner

Two tickets are decisions, and no one else may assert their facts: `fact-axes-approved` (E59-T01) and `fact-sources-approved` (E59-T08). A reviewer records `prototype-rerun-approved` in Epic 59's plan once E52-T07 has closed on a passing run. Steps 4 and 6 do not start on a go-ahead given in chat: the decision goes into `docs/decisions.md` first, with its date.

## Closing a ticket

Follow [ticket records](ticket-records.md) and [initiation](INITIATION.md). A ticket closes on a CI run that passed at the tested commit: cite that run's jobs under `captured`, pin with `plan_walk.py --at <commit> --pin`, then complete the task through Hence. A run by hand goes under `checks` and supports nothing. Merge with a merge commit. Where the macOS job gets no runner, the Linux and Windows jobs decide, by the [decision of 2026-12-24](../docs/decisions.md); say so in the merge commit.

Before each commit:

```sh
python3 -I development/tools/spl_lint.py --root . development/epics/*/*.spl
python3 -I development/tools/plan_walk.py --strict --offline --no-hence development/epics/*/*.spl
cargo run -q --locked -p pneuma-scan -- leak
cargo run -q --locked -p pneuma-scan -- primes
```

## What is not known

- How many facts the prototypes derive from the eval's turns. The scripted replies name a slot ("your birthplace is …") and the closed list has six predicates, so the count may be small. If it is, say so in E52-T07 and widen the list by a ticket, not inside the rerun.
- Whether the two word keys clear the 93 cut misses, and how many of the 213 false answers on abstain probes they clear.
- Whether an index on four axes beats the same facts in plain sorted columns. The eval could not tell until E59-T03's probes exist.
- What clears the 52 misses that rolled off. No ticket owns them yet; E52-T07's report should say what it finds.

## Proposed next, after this work

A proposal for the owner, in the order suggested. None of it is decided.

1. **Finish the foundation's path to recall in full.** The first run's vault figures are partial because three things are not built: recall's full order and its similarity half ([Epic 15](epics/epic-15-recall-in-full/README.md)) and the idle pass ([Epic 16](epics/epic-16-idle-pass-and-verifier/README.md)). They wait on Gate C ([E09-T99](epics/epic-09-scale-and-gate-c/tickets/E09-T99-finalise.md)), quotes ([Epic 13](epics/epic-13-quotes/README.md)) and verified use (E14-T04, E14-T05). This is the longest chain in the plan and everything below waits on it. E15-T01 takes E59-T02's figures.
2. **Choose a real similarity model.** [Epic 21](epics/epic-21-model-and-quote-limits/README.md) compares models on labelled pairs. Until it does, the paraphrase line of 35% cannot be met or missed honestly: the test model hashes words into 64 buckets and carries no meaning.
3. **Run the eval over five years.** [E47-T04](epics/epic-47-assistant-eval/tickets/E47-T04-full-run.md) needs steps 1 and 2 and reports E59-T03's probes with the rest. [E47-T05](epics/epic-47-assistant-eval/tickets/E47-T05-eval-findings.md) then puts each option to the owner with its measured effect.
4. **Move what earned its place into the product.** Each accepted prototype goes to its owning epic by its own ticket and version change. Epic 52's handoff names E14, E15, E33 and E44 as the receivers; which prototype goes where is E52-T99's to say. A prototype that did not move a measure is dropped and the findings say so.
5. **Put it in front of people.** [Epic 51](epics/epic-51-first-users-sooner/README.md)'s trial, once its decisions are taken, with only what step 4 moved.

Beside these, and independent of them: the open decisions E49-T01, E50-T01, E51-T01, E51-T05 and E53-T01 wait for the owner, and the finalise tickets of Epics 54 to 57 wait for a reviewer.
