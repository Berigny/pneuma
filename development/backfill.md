# Backfill on the owner's Mac

2026-12-08

F0 to F2 were built before these plans existed. Every F3 step has been in main since the merge `7af4f68`, and the later fixes from the review of the state work (F3.5a to F3.6), `8272ec4` to `6c87ed4`, since `64bdc67`. The F3 milestone review is recorded, and its fixes, `6975414` to `ddd7fcc`, were pushed later; the block for Epics 04 to 06 ran on 2026-12-12 at `006cf90` ([E18-T03](epics/epic-18-mac-workspace/tickets/E18-T03-backfill-done-work.md)). Hence knows a task is done only when it is completed in its plan, so the work already done is recorded once, on the owner's Mac, with the commands below. [E18-T03](epics/epic-18-mac-workspace/tickets/E18-T03-backfill-done-work.md) holds the run and its Result.

Rules for the run:

- Install Hence and validate every plan first, as [E18-T02](epics/epic-18-mac-workspace/tickets/E18-T02-hence-validation.md) asks. Record `hence --version` in [E18-T03](epics/epic-18-mac-workspace/tickets/E18-T03-backfill-done-work.md)'s Result.
- Run each block from the repository root, in this order: Epic 01, Epic 02, Epic 03, then Epics 04 to 07. A later block needs the handoffs the earlier ones record.
- Each block rests on the ticket Results it cites. Read them first, and stop if one no longer holds at the checked revision.
- Hence writes the time of recording as `:at` in each `(claims ...)` block it appends. That is the backfill time; the ticket Results keep the real dates and commits.
- Define `ready` once in the shell before the first block, as below. Each `task complete` runs only after `ready <task>` finds `ready-<task>` concluded. Hence 0.7.0 does not refuse a task that is not ready, and `hence query explain` exits 0 either way, so `ready` prints its output, looks for "is NOT concluded" and stops that line. Keep the output for the Result. If a task is not ready, complete its prerequisites first; `hence query why-not ready-<task> "$P"` names what is missing. A replay of these blocks in a scratch copy with Hence 0.7.0 on 2026-12-08 found every task ready in this order ([Epic 18, finding 02](epics/epic-18-mac-workspace/findings/02-hence-linux-run.md)).
- Do not edit a `(claims ...)` block by hand, and never delete a plan's `r-pending-` default to record a fact: assert the fact.
- Hence's CLI reference says `hence task complete` reads its agent from `HENCE_AGENT`; in Hence 0.7.0, `--agent` sets it too. Each command below sets both. After each, check that the `(claims ...)` block it appended names `agent:engineer` or `agent:reviewer`, as the command intended.
- F3 is pushed: CI run 48001745889 at `7af4f68` passed 10 of 10 jobs, and so did CI run 48066842546 at `64bdc67`, which brought the state review's later fixes. The F3 milestone review is recorded in the Results of [E04-T99](epics/epic-04-place-and-match/tickets/E04-T99-finalise.md), [E05-T99](epics/epic-05-rule-sets/tickets/E05-T99-finalise.md) and [E06-T99](epics/epic-06-decide-and-state/tickets/E06-T99-finalise.md). Complete nothing in F3 until its fixes, `6975414` to `ddd7fcc`, are pushed and CI is green on GitHub at a revision that holds them.

Define the readiness check once, in the shell that runs the blocks:

```sh
ready() { local out; out=$(hence query explain "ready-$1" "$P"); printf '%s\n' "$out"; case "$out" in *'NOT concluded'*) echo "stop: $1 is not ready"; return 1;; esac; }
```

## Epic 01, F0

Rests on the Results of [E01-T01](epics/epic-01-guards-and-plumbing/tickets/E01-T01-workspace-manifest.md), [E01-T02](epics/epic-01-guards-and-plumbing/tickets/E01-T02-vector-layout.md), [E01-T03](epics/epic-01-guards-and-plumbing/tickets/E01-T03-leak-scan.md), [E01-T04](epics/epic-01-guards-and-plumbing/tickets/E01-T04-scan-guards.md), [E01-T05](epics/epic-01-guards-and-plumbing/tickets/E01-T05-no-network-and-mutants.md), [E01-T06](epics/epic-01-guards-and-plumbing/tickets/E01-T06-toolchain-pin.md) and [E01-T99](epics/epic-01-guards-and-plumbing/tickets/E01-T99-finalise.md#result). `:at` is the backfill time; the Results keep the real dates. If a task is not ready, complete its prerequisites first.

```sh
P=development/epics/epic-01-guards-and-plumbing/epic-01-guards-and-plumbing.spl
ready workspace-manifest && HENCE_AGENT=engineer hence task complete workspace-manifest "$P" --agent engineer
ready vector-layout && HENCE_AGENT=engineer hence task complete vector-layout "$P" --agent engineer
ready leak-scan && HENCE_AGENT=engineer hence task complete leak-scan "$P" --agent engineer
ready scan-guards && HENCE_AGENT=engineer hence task complete scan-guards "$P" --agent engineer
ready no-network-and-mutants && HENCE_AGENT=engineer hence task complete no-network-and-mutants "$P" --agent engineer
ready toolchain-pin && HENCE_AGENT=engineer hence task complete toolchain-pin "$P" --agent engineer
hence task assert '(given contract-rules-hold)' "$P" --agent reviewer --task finalise
hence task assert '(given review-evidence-recorded)' "$P" --agent reviewer --task finalise
hence task assert '(given claim-01-01-reviewed)' "$P" --agent reviewer --task finalise
hence task assert '(given claim-01-02-reviewed)' "$P" --agent reviewer --task finalise
hence task assert '(given claim-01-03-reviewed)' "$P" --agent reviewer --task finalise
hence task assert '(given claim-01-04-reviewed)' "$P" --agent reviewer --task finalise
ready finalise && HENCE_AGENT=reviewer hence task complete finalise "$P" --agent reviewer
hence query explain epic-01-closure-ready "$P"
```

## Epic 02, F1

Rests on the Results of [E02-T01](epics/epic-02-rule-engine/tickets/E02-T01-reason-contract.md), [E02-T02](epics/epic-02-rule-engine/tickets/E02-T02-random-and-hash-vectors.md), [E02-T03](epics/epic-02-rule-engine/tickets/E02-T03-rules-loader-and-checker.md), [E02-T04](epics/epic-02-rule-engine/tickets/E02-T04-stages-and-trace.md), [E02-T05](epics/epic-02-rule-engine/tickets/E02-T05-random-cross-check.md), [E02-T06](epics/epic-02-rule-engine/tickets/E02-T06-draft-rule-sets-and-gate-a.md) and [E02-T99](epics/epic-02-rule-engine/tickets/E02-T99-finalise.md#result), and on gate A's record in [docs/decisions.md](../docs/decisions.md). `:at` is the backfill time; the Results keep the real dates. If a task is not ready, complete its prerequisites first.

```sh
P=development/epics/epic-02-rule-engine/epic-02-rule-engine.spl
hence task assert '(given epic-01-handoff-accepted)' "$P" --agent reviewer
ready reason-contract && HENCE_AGENT=engineer hence task complete reason-contract "$P" --agent engineer
ready random-and-hash-vectors && HENCE_AGENT=engineer hence task complete random-and-hash-vectors "$P" --agent engineer
ready rules-loader-and-checker && HENCE_AGENT=engineer hence task complete rules-loader-and-checker "$P" --agent engineer
ready stages-and-trace && HENCE_AGENT=engineer hence task complete stages-and-trace "$P" --agent engineer
ready random-cross-check && HENCE_AGENT=engineer hence task complete random-cross-check "$P" --agent engineer
ready draft-rule-sets-and-gate-a && HENCE_AGENT=engineer hence task complete draft-rule-sets-and-gate-a "$P" --agent engineer
hence task assert '(given gate-a-recorded)' "$P" --agent reviewer --task finalise
hence task assert '(given contract-rules-hold)' "$P" --agent reviewer --task finalise
hence task assert '(given review-evidence-recorded)' "$P" --agent reviewer --task finalise
hence task assert '(given claim-02-01-reviewed)' "$P" --agent reviewer --task finalise
hence task assert '(given claim-02-02-reviewed)' "$P" --agent reviewer --task finalise
hence task assert '(given claim-02-03-reviewed)' "$P" --agent reviewer --task finalise
ready finalise && HENCE_AGENT=reviewer hence task complete finalise "$P" --agent reviewer
hence query explain epic-02-closure-ready "$P"
```

## Epic 03, F2

Rests on the Results of [E03-T01](epics/epic-03-profile-and-grades/tickets/E03-T01-profile-contract.md), [E03-T02](epics/epic-03-profile-and-grades/tickets/E03-T02-profile-crate.md), [E03-T03](epics/epic-03-profile-and-grades/tickets/E03-T03-node-cross-check.md), [E03-T04](epics/epic-03-profile-and-grades/tickets/E03-T04-grades-contract.md), [E03-T05](epics/epic-03-profile-and-grades/tickets/E03-T05-grade-crate.md) and [E03-T99](epics/epic-03-profile-and-grades/tickets/E03-T99-finalise.md#result). `:at` is the backfill time; the Results keep the real dates. If a task is not ready, complete its prerequisites first.

```sh
P=development/epics/epic-03-profile-and-grades/epic-03-profile-and-grades.spl
hence task assert '(given epic-01-handoff-accepted)' "$P" --agent reviewer
ready profile-contract && HENCE_AGENT=engineer hence task complete profile-contract "$P" --agent engineer
ready profile-crate && HENCE_AGENT=engineer hence task complete profile-crate "$P" --agent engineer
ready node-cross-check && HENCE_AGENT=engineer hence task complete node-cross-check "$P" --agent engineer
ready grades-contract && HENCE_AGENT=engineer hence task complete grades-contract "$P" --agent engineer
ready grade-crate && HENCE_AGENT=engineer hence task complete grade-crate "$P" --agent engineer
hence task assert '(given contract-rules-hold)' "$P" --agent reviewer --task finalise
hence task assert '(given review-evidence-recorded)' "$P" --agent reviewer --task finalise
hence task assert '(given claim-03-01-reviewed)' "$P" --agent reviewer --task finalise
hence task assert '(given claim-03-02-reviewed)' "$P" --agent reviewer --task finalise
ready finalise && HENCE_AGENT=reviewer hence task complete finalise "$P" --agent reviewer
hence query explain epic-03-closure-ready "$P"
```

## Epics 04 to 07, the handoffs that hold today

Only the handoffs of Epics 01 to 03 hold, so each plan gets those it names and nothing is completed. Rests on [E01-T99](epics/epic-01-guards-and-plumbing/tickets/E01-T99-finalise.md#result), [E02-T99](epics/epic-02-rule-engine/tickets/E02-T99-finalise.md#result) and [E03-T99](epics/epic-03-profile-and-grades/tickets/E03-T99-finalise.md#result). `:at` is the backfill time; the Results keep the real dates. If a task is not ready, complete its prerequisites first.

```sh
P=development/epics/epic-04-place-and-match/epic-04-place-and-match.spl
hence task assert '(given epic-01-handoff-accepted)' "$P" --agent reviewer
hence query why-not epic-04-closure-ready "$P"

P=development/epics/epic-05-rule-sets/epic-05-rule-sets.spl
hence task assert '(given epic-02-handoff-accepted)' "$P" --agent reviewer
hence task assert '(given epic-03-handoff-accepted)' "$P" --agent reviewer
hence query why-not epic-05-closure-ready "$P"

P=development/epics/epic-06-decide-and-state/epic-06-decide-and-state.spl
hence task assert '(given epic-03-handoff-accepted)' "$P" --agent reviewer
hence query why-not epic-06-closure-ready "$P"

P=development/epics/epic-07-vault-and-spine/epic-07-vault-and-spine.spl
hence task assert '(given epic-01-handoff-accepted)' "$P" --agent reviewer
hence task assert '(given epic-03-handoff-accepted)' "$P" --agent reviewer
hence task next "$P" --agent engineer
hence query why-not epic-07-closure-ready "$P"
```

`hence task next` should offer `vault-core` ([E07-T01](epics/epic-07-vault-and-spine/tickets/E07-T01-vault-core.md), F4.1) and `secret-screen` ([E07-T04](epics/epic-07-vault-and-spine/tickets/E07-T04-secret-screen.md), F4.3). Those are new work, not backfill.

## Epics 04 to 06, once the F3 review's fixes are pushed

F3 has been in main since `7af4f68`, where CI run 48001745889 passed 10 of 10 jobs, and the state review's later fixes since `64bdc67`, where CI run 48066842546 passed 10 of 10 jobs. The milestone review of each epic is recorded in its T99 ticket. Run these only once its fixes, `6975414` to `ddd7fcc`, are pushed and CI is green on GitHub at a revision that holds them. The engineer tasks rest on the Results of [E04-T01](epics/epic-04-place-and-match/tickets/E04-T01-place-crate.md) to [E04-T03](epics/epic-04-place-and-match/tickets/E04-T03-match-part-one.md), [E05-T01](epics/epic-05-rule-sets/tickets/E05-T01-decide-reference-and-place-set.md) to [E05-T06](epics/epic-05-rule-sets/tickets/E05-T06-decay-and-six-sets.md) and [E06-T01](epics/epic-06-decide-and-state/tickets/E06-T01-decide-crate.md) to [E06-T04](epics/epic-06-decide-and-state/tickets/E06-T04-state-replay.md); the state review's fixes were rechecked after each of their three rounds, and the last recheck found nothing ([E06-T04](epics/epic-06-decide-and-state/tickets/E06-T04-state-replay.md)). This block is the only run of these commands: the Verification of E04-T99, E05-T99 and E06-T99 points here and runs only `why-not` before it, then `plan validate` and `explain` after it. `:at` is the backfill time; the Results keep the real dates. If a task is not ready, complete its prerequisites first.

```sh
P=development/epics/epic-04-place-and-match/epic-04-place-and-match.spl
ready place-crate && HENCE_AGENT=engineer hence task complete place-crate "$P" --agent engineer
ready overlap-bands && HENCE_AGENT=engineer hence task complete overlap-bands "$P" --agent engineer
ready match-part-one && HENCE_AGENT=engineer hence task complete match-part-one "$P" --agent engineer
hence task assert '(given contract-rules-hold)' "$P" --agent reviewer --task finalise
hence task assert '(given review-evidence-recorded)' "$P" --agent reviewer --task finalise
hence task assert '(given claim-04-01-reviewed)' "$P" --agent reviewer --task finalise
hence task assert '(given claim-04-02-reviewed)' "$P" --agent reviewer --task finalise
ready finalise && HENCE_AGENT=reviewer hence task complete finalise "$P" --agent reviewer
hence query explain epic-04-closure-ready "$P"

P=development/epics/epic-05-rule-sets/epic-05-rule-sets.spl
hence task assert '(given epic-04-handoff-accepted)' "$P" --agent reviewer
ready decide-reference-and-place-set && HENCE_AGENT=engineer hence task complete decide-reference-and-place-set "$P" --agent engineer
ready evidence-set && HENCE_AGENT=engineer hence task complete evidence-set "$P" --agent engineer
ready standing-set && HENCE_AGENT=engineer hence task complete standing-set "$P" --agent engineer
ready recall-set && HENCE_AGENT=engineer hence task complete recall-set "$P" --agent engineer
ready links-set && HENCE_AGENT=engineer hence task complete links-set "$P" --agent engineer
ready decay-and-six-sets && HENCE_AGENT=engineer hence task complete decay-and-six-sets "$P" --agent engineer
hence task assert '(given contract-rules-hold)' "$P" --agent reviewer --task finalise
hence task assert '(given review-evidence-recorded)' "$P" --agent reviewer --task finalise
hence task assert '(given claim-05-01-reviewed)' "$P" --agent reviewer --task finalise
ready finalise && HENCE_AGENT=reviewer hence task complete finalise "$P" --agent reviewer
hence query explain epic-05-closure-ready "$P"

P=development/epics/epic-06-decide-and-state/epic-06-decide-and-state.spl
hence task assert '(given epic-05-handoff-accepted)' "$P" --agent reviewer
ready decide-crate && HENCE_AGENT=engineer hence task complete decide-crate "$P" --agent engineer
ready state-reference-fold && HENCE_AGENT=engineer hence task complete state-reference-fold "$P" --agent engineer
ready state-fold && HENCE_AGENT=engineer hence task complete state-fold "$P" --agent engineer
ready state-replay && HENCE_AGENT=engineer hence task complete state-replay "$P" --agent engineer
hence task assert '(given contract-rules-hold)' "$P" --agent reviewer --task finalise
hence task assert '(given review-evidence-recorded)' "$P" --agent reviewer --task finalise
hence task assert '(given claim-06-01-reviewed)' "$P" --agent reviewer --task finalise
hence task assert '(given claim-06-02-reviewed)' "$P" --agent reviewer --task finalise
ready finalise && HENCE_AGENT=reviewer hence task complete finalise "$P" --agent reviewer
hence query explain epic-06-closure-ready "$P"

P=development/epics/epic-07-vault-and-spine/epic-07-vault-and-spine.spl
hence task assert '(given epic-04-handoff-accepted)' "$P" --agent reviewer
hence task assert '(given epic-06-handoff-accepted)' "$P" --agent reviewer
```

Epic 09's plan took the epic-04 handoff on 2026-12-13, so its first ticket, [E09-T01](epics/epic-09-scale-and-gate-c/tickets/E09-T01-similar-test-model.md), shows as ready; Epic 13 takes it when it starts. From then on, each handoff is asserted as its successor's first ticket starts, as [INITIATION.md](INITIATION.md) describes.
