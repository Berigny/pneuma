# E88-T99 · Worker-independence exit gate

## Record

```record
trace = "ticket-walk/0"
subject = "task:finalise"
context = "epic-88"
goal = "Run the Phase B gate: A → B → C with overflow, restart, correction, withdrawal, unavailable providers and network loss, plus quality-adjusted cost comparison."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-88-99"
says = "The Phase B gate runs A → B → C with overflow, restart, correction, withdrawal, unavailable providers and network loss, and compares automatic selection with cheapest, fixed high-quality and manual workers by quality-adjusted cost per successful outcome."
artifacts = [
  { path = "development/epics/epic-88-canonical-continuity-packet/epic-88.contract.yaml" },
  { path = "docs/pneumeral-roadmap.md" }
]
checks = [{ command = "Not run: waits for E88-T01 to T03", by = "local" }]
captured = []
```

## Summary

**Role** reviewer. **Target** the Phase B exit gate. **Depends on** E88-T01 to T03.

## Tasks

1. Run A → B → C with at least one local and one remote-capable adapter, introducing overflow, restart, correction, source withdrawal, unavailable providers and network loss.
2. Require state, policy and provenance to remain intact even when tone varies; unknown cost, stale evidence or unavailable authority fails closed with no silent fallback after disclosure.
3. Compare automatic selection with cheapest, fixed high-quality and manual selection by quality-adjusted cost per successful outcome, and report local-task share and unnecessary disclosure separately.

## Acceptance criteria

- [ ] RULE-88-99. The Phase B gate runs A → B → C with overflow, restart, correction, withdrawal, unavailable providers and network loss, and compares automatic selection with cheapest, fixed high-quality and manual workers by quality-adjusted cost per successful outcome.

## Verification

```sh
HENCE_AGENT=reviewer hence task complete finalise development/epics/epic-88-canonical-continuity-packet/epic-88-canonical-continuity-packet.spl --agent reviewer
```

## Result

Not started.
