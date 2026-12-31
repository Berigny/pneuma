# E84-T04 · PII pseudonymisation and rebuild at the provider boundary

## Record

```record
trace = "ticket-walk/0"
subject = "task:pii-redaction"
context = "epic-84"
goal = "Owner request of 2026-12-30. PII is pseudonymised before external inference and rebuilt locally before display and capture."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-84-04"
says = "External providers receive only HMAC-pseudonymised PII, with the key and map held locally; replies are rebuilt with the original values before display and capture, and unmatched tokens stay redacted."
artifacts = [
  { path = "spikes/local-http-api/node/src/privateFile.js" },
  { path = "spikes/local-http-api/node/test/privateFile.js" },
  { path = "spikes/local-http-api/node/src/pii.js" },
  { path = "spikes/local-http-api/node/src/redactingProvider.js" },
  { path = "spikes/local-http-api/node/src/server.js" },
  { path = "spikes/local-http-api/node/test/pii.test.js" }
]
checks = [{ command = "cd spikes/local-http-api/node && npm test", by = "local" }]
captured = []
```

## Summary

**Role** engineer. **Target** deterministic PII pseudonymisation at the provider boundary. **Depends on** none.

## Tasks

1. Hold an HMAC key and token map locally with owner-only permissions; the standalone vault keeps its deterministic mapping. For provider calls, [T08](E84-T08-provider-continuity.md) now scopes mapping and rebuild to one call to avoid correlation and cross-request disclosure.
2. Redact prompts, rules, identity fields, prior summaries and recalled records for external providers; local providers are untouched.
3. Rebuild replies with the original values before display and capture; an unmatched token stays redacted.
4. Report redaction counts per turn without logging values, and record that pattern and dictionary detection is not a complete PII guarantee.

## Acceptance criteria

- [ ] RULE-84-04. External providers receive only HMAC-pseudonymised PII, with the key and map held locally; replies are rebuilt with the original values before display and capture, and unmatched tokens stay redacted.

## Verification

~~~sh
hence query explain ready-pii-redaction development/epics/epic-84-model-orchestration/epic-84-model-orchestration.spl
cd spikes/local-http-api/node && npm test
~~~

## Result

In the spike, unclosed. `node/src/pii.js` holds the HMAC key and map at mode 0600 outside the repository, tokenizes email, phone, secret and registered-term classes deterministically, and restores replies with unknown tokens left redacted. `node/src/redactingProvider.js` decorates external providers only; `mock` and `ollama` bypass. Five tests prove determinism, permissions, roundtrip, no PII in any provider field, rebuild in UI and ledger, and the local bypass. Detection is plain code over listed classes and registered terms, not a complete PII guarantee. No CI captures are claimed.

The local integration also checked concurrent first opens. Three independent workers agreed on the same pseudonym from an empty directory. The persistent key is published only after private creation and a complete write, using a local filesystem that supports hard links. New files use an owner-only Windows access list or mode 0600. Existing file permissions are unchanged. The controlled memory trial instead uses a fresh in-memory map per response. These local observations carry no CI pin.
