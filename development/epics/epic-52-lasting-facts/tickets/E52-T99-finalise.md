# E52-T99 · Finalise and hand off

## Record

```record
trace = "ticket-walk/0"
subject = "task:finalise"
context = "epic-52"
goal = "Epic 52 contract and claim register. Finalise and hand off."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-52-99"
says = "The review accounts for every rule, pin, dependency and overturn condition. The receiving reviewer can reproduce the conclusions and identify any exclusions."
artifacts = [
  { path = "development/epics/epic-52-lasting-facts/findings/99-review.md" },
  { path = "development/epics/epic-52-lasting-facts/claim-register.yaml" },
  { path = "development/epics/epic-52-lasting-facts/epic-52.contract.yaml" },
  { path = "docs/decisions.md", section = "Which sources can support a lasting fact" },
  { path = "spikes/lasting-facts/tests/prompt_pairs/fact_support.rs" },
  { path = "spikes/lasting-facts/src/prompt_pairs.rs" },
  { path = "spikes/assistant-eval/src/harness/trials.rs" },
  { path = "development/epics/epic-52-lasting-facts/findings/02-rerun.md" }
]
checks = [
  { command = "cargo test --locked --manifest-path spikes/lasting-facts/Cargo.toml --test prompt_pairs --test derived --test valid_time --test lasting --test brief --test bridge", by = "local" },
  { command = "cargo test --locked --manifest-path spikes/assistant-eval/Cargo.toml --test harness", by = "local" }
]
```

## Summary

**Role** reviewer. **Depends on** [E52-T01](E52-T01-facts-proposal.md), [E52-T02](E52-T02-derived-facts.md), [E52-T03](E52-T03-valid-time.md), [E52-T04](E52-T04-lasting-class.md), [E52-T05](E52-T05-working-set.md), [E52-T06](E52-T06-paraphrase-bridge.md), [E52-T07](E52-T07-prototype-rerun.md), [E52-T08](E52-T08-prompt-pairs.md).

**Origin** Epic 52 contract and claim register. Read the [contract](../epic-52.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Each prototype has its tests and its measured effect on the Epic 47 measures, and the owner has a recorded decision on which move to the product, with the epic and version change each needs.
2. Read the linked Results at their pins. Test the overturn condition and record missing checks. Check every contract rule, named test, accepted handoff and current artifact against the candidate. Obtain a passing run for the review evidence.
3. Only then record review facts and completion through Hence. Give E14, E15, E33 and E44 the accepted prototypes, their measures and the version change each needs. The receiving reviewer accepts the handoff separately.

## Acceptance criteria

- [ ] RULE-52-99. The review accounts for every rule, pin, dependency and overturn condition. The receiving reviewer can reproduce the conclusions and identify any exclusions.

## Verification

```sh
hence query explain ready-finalise development/epics/epic-52-lasting-facts/epic-52-lasting-facts.spl
python3 -I development/tools/plan_walk.py --strict development/epics/epic-52-lasting-facts/epic-52-lasting-facts.spl
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

At `540a312`, Hence 0.7.0 derived `ready-finalise`. The [review](../findings/99-review.md) found a counterexample to CLAIM-52-01. The graded prompt loses its answer on replay without a separate transcript copy. The named test in [run 51667117557](https://github.com/Berigny/pneuma/actions/runs/51667117557) reproduces this loss. Record `prototype-breaks-evidence` and withhold closure. No prototype moves to the product. The four synthetic runs supplied no eligible fact, and the harness still needs a supersession period for the retention check. Repeat the log-only replay, correction, withdrawal and erasure tests after repair and obtain a passing run covering the review before reconsidering the handoff.
