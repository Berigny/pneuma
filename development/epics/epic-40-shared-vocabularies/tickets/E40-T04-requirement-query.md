# E40-T04 · Answer the requirement-change question

## Summary

**Role** engineer. **Target** a reproducible query and explanation across the obligation and software kinds. **Depends on** [E40-T03](E40-T03-entity-links.md).

## Tasks

1. Run the competency question at the baseline and revised snapshots. Resolve the applicable requirement, implementation revisions and checked test artifacts. Report the status and reason for each result, with references to the contributing walks.
2. Exercise draft saving, refusal of a submission missing verified evidence, the default route using an uploaded receipt, and the policy's allowed verified existing reference.
3. Distinguish a missing inventory entry from an unknown claim about an entity. Identify the declared scope and read sequence of any inventory finding.

## Acceptance criteria

- [x] RULE-40-04. The revised query identifies the checked API behavior that satisfies the revised requirement and explains the applicable constraints and adaptation.
- [x] A planted wrong-version test or unsupported link fails to establish implementation. A directional mapping used backwards yields no support.
- [x] The earlier conclusion remains available at its recorded snapshot. The revised result names the checked change and the relevant rule.
- [x] Removing support yields the expected open assertion. A missing-entry report carries its separate inventory scope.

## Verification

Run the query on the baseline, revised and missing-input fixtures. Save the results and explain which rule or checked premise accounts for each change.

```sh
P=development/epics/epic-40-shared-vocabularies/epic-40-shared-vocabularies.spl
hence query explain ready-requirement-query "$P"
HENCE_AGENT=engineer hence task complete requirement-query "$P" --agent engineer
```

## Result

Completed on 2026-12-11.

The requirement-change query is implemented as a runnable spike:

- Script: `tools/spike_epic40_query.py`
- Rule set: `spikes/epic40-query.toml`
- Finding: [05-epic40-spike.md](../findings/05-epic40-spike.md)

The spike runs the baseline, revised, wrong-version, wrong-entity and
missing-receipt snapshots through the reference rule engine and checks the
expected obligation and software outcomes. It reports `why` and `why_not` for
each conclusion and replays every derivation from its saved JSON.

```sh
P=development/epics/epic-40-shared-vocabularies/epic-40-shared-vocabularies.spl
python3 -B tools/spike_epic40_query.py
HENCE_AGENT=engineer hence task complete requirement-query "$P" --agent engineer
```
