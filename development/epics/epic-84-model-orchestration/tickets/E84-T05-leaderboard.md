# E84-T05 · Provider and full-score entries leaderboards

## Record

```record
trace = "ticket-walk/0"
subject = "task:leaderboard"
context = "epic-84"
goal = "Owner request of 2026-12-30. A provider board ranks by full-score 336 compliance, and an entries board lists the inputs and outputs that reached the full score."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-84-05"
says = "The provider board is computed from captured turns with full-score 336 compliance, and the entries board lists only the turns whose recorded grade reaches 336, with inputs and outputs."
artifacts = [
  { path = "spikes/local-http-api/node/src/leaderboard.js" },
  { path = "spikes/local-http-api/node/src/server.js" },
  { path = "spikes/local-http-api/public/app.js" },
  { path = "spikes/local-http-api/public/index.html" },
  { path = "spikes/local-http-api/public/styles.css" },
  { path = "spikes/local-http-api/node/test/leaderboard.test.js" }
]
checks = [{ command = "cd spikes/local-http-api/node && npm test", by = "local" }]
captured = []
```

## Summary

**Role** engineer. **Target** the provider and entries leaderboards. **Depends on** none.

## Tasks

1. Aggregate each provider's turns, full-score turns, compliance rate, average score and redaction count from captured turns, never hand-entered.
2. Rank deterministically by compliance rate, average score, turns and provider id.
3. List entries only where the recorded grade reaches 336 (6 × 7 × 8), with prompt, reply, provider, grade and time.
4. Expose `/api/leaderboard` and `/api/leaderboard/entries`, show both boards in settings, and persist across restarts.

## Acceptance criteria

- [ ] RULE-84-05. The provider board is computed from captured turns with full-score 336 compliance, and the entries board lists only the turns whose recorded grade reaches 336, with inputs and outputs.

## Verification

~~~sh
hence query explain ready-leaderboard development/epics/epic-84-model-orchestration/epic-84-model-orchestration.spl
cd spikes/local-http-api/node && npm test
~~~

## Result

In the spike, unclosed. `node/src/leaderboard.js` computes both boards and persists them at mode 0600. The provider board ranks by compliance rate, average score, turns and id; the entries board holds only 336 turns, newest first. `/api/leaderboard` and `/api/leaderboard/entries` expose them and settings shows the provider table and the latest entries. Three tests cover ranking, filtering, persistence, endpoints and a captured turn scored into both boards. The boards measure the recorded grade only; the wider E47/E85 quality panels remain separate evidence. No CI captures are claimed.
