# E89-T01 · Individuation and continuity scenarios

## Record

```record
trace = "ticket-walk/0"
subject = "task:individuation-continuity"
context = "epic-89"
goal = "Phase C. Independently authored histories produce distinguishable, source-supported decisions, and one mature vault preserves current decisions, corrections, commitments, permissions and intentional refusals across admitted models."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-89-01"
says = "Two independently authored histories produce distinguishable, source-supported decisions where those histories are relevant, and one mature vault preserves current decisions, corrections, commitments, permissions and intentional refusals across admitted models."
artifacts = [
  { path = "development/epics/epic-89-idiosyncratic-intelligence/findings/06-behaviour.md" },
  { path = "development/epics/epic-89-idiosyncratic-intelligence/findings/individuation-vectors.json" },
  { path = "development/tools/test_individuation_vectors.py" },
  { path = "docs/decisions.md" },
  { path = "spikes/local-http-api/node/test/continuity.test.js" },
  { path = "development/epics/epic-47-assistant-eval/README.md" }
]
checks = [
  { command = "cd spikes/local-http-api/node && npm test", by = "local" },
  { command = "python3 -I -B -m unittest discover -s development/tools -p test_individuation_vectors.py -q", by = "local" }
]
captured = []
```

## Summary

**Role** engineer. **Target** the individuation and continuity scenario families. **Depends on** E86-T02, E85-T01 and the Phase A and B exit handoffs.

## Tasks

1. Give the same model and initial constitution two independently authored histories and require distinguishable, source-supported decisions where those histories are relevant.
2. Give one mature vault to several admitted models and require the same current decisions, corrections, commitments, permissions and intentional refusals.
3. Compare against a static persona prompt, a flat summary and an ungoverned full-history transcript.
4. Measure unsupported self-claims, stale-state use, missed obligations and unnecessary tone imitation separately, using the E47/E67 harnesses.

## Acceptance criteria

- [ ] RULE-89-01. Two independently authored histories produce distinguishable, source-supported decisions where those histories are relevant, and one mature vault preserves current decisions, corrections, commitments, permissions and intentional refusals across admitted models.

## Verification

```sh
HENCE_AGENT=engineer hence task complete individuation-continuity development/epics/epic-89-idiosyncratic-intelligence/epic-89-idiosyncratic-intelligence.spl --agent engineer
```

## Result

Not started. Mock-provider identity checks are fixtures only; real model families are required for the behavioural claim.

### Continuity integration trial

The [scripted comparison](../findings/06-behaviour.md) separates commitments, corrections, refusals and tone. One author supplied both histories. Independent authorship, new histories and admitted-worker observations are still required.
