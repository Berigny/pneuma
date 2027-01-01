# E83-T01 · Signed identity records with an instance UUID

## Record

```record
trace = "ticket-walk/0"
subject = "task:signed-identity-records"
context = "epic-83"
goal = "Owner direction of 2026-12-30. The assistant's self is signed, replayable evidence with a stable instance UUID, not a sidecar file or a model's context."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-83-01"
says = "The identity core is signed records with a stable instance UUID, a name, values, personality and operating principles, replayed from the log and attributed to its writer, not a sidecar file."
artifacts = [
  { path = "spikes/local-http-api/sealed-chat.md" },
  { path = "spikes/local-http-api/src/custody.rs" },
  { path = "spikes/local-http-api/tests/private_chat.rs" },
  { path = "spikes/local-http-api/node/test/identityRead.test.js" },
  { path = "spikes/local-http-api/node/src/server.js" },
  { path = "spikes/local-http-api/node/src/identityClient.js" },
  { path = "spikes/local-http-api/tests/capture_bridge.rs" },
  { path = "spikes/local-http-api/src/main.rs" },
  { path = "spikes/local-http-api/src/lib.rs" },
  { path = "spikes/local-http-api/src/identity.rs" },
  { path = "development/epics/epic-83-identity-core/epic-83.contract.yaml" },
  { path = "docs/design.md" },
  { path = "docs/decisions.md" }
]
checks = [
  { command = "cargo test --manifest-path spikes/local-http-api/Cargo.toml --offline --locked", by = "local" },
  { command = "node --test spikes/local-http-api/node/test/identityRead.test.js", by = "local" },
  { command = "cargo test --offline --locked --manifest-path spikes/local-http-api/Cargo.toml --features trial-read", by = "local" },
  { command = "cargo test --manifest-path spikes/local-http-api/Cargo.toml --offline --locked --features trial-read", by = "local" }
]
captured = []
```

## Summary

**Role** engineer. **Target** the signed identity record type and its instance UUID. **Depends on** the owner's decision on a new record kind and a design amendment; the spike may prototype the shape without changing shipped kinds.

## Tasks

1. Implement the decided record shapes in [design section 13](../../../../docs/design.md#13-the-identity-core): `identity/0` with instance UUID, supersedes link, writer, sponsor and fields, `anchor/0` and `anchor-withdrawal/0`.
2. Apply the P0 custody amendment in [design section 14](../../../../docs/design.md#14-the-pneumeral-roadmap-and-the-custody-amendment): identity fields and anchor values live only in sealed, erasable content storage, never as plaintext in the log, indexes or unprotected exports.
3. Replace the spike's sidecar `identity.json` with signed identity records: instance UUID, name, values, personality and operating principles.
4. Make the identity state machine explicit: exactly one genesis, named active predecessors, stale or branching writers refused, head withdrawal leaving no current identity without a signed revert event, and no implicit resurrection of an earlier self.
5. Keep identity changes retractable events rather than approval gates, and DID-shaped aliases with no network dependency.

## Acceptance criteria

- [ ] RULE-83-01. The identity core is signed records with a stable instance UUID, a name, values, personality and operating principles, replayed from the log and attributed to its writer, not a sidecar file.

## Verification

~~~sh
cargo test --offline --locked --features trial-read --manifest-path spikes/local-http-api/Cargo.toml
node --test spikes/local-http-api/node/test/identityRead.test.js
~~~

## Result

Decided on 2026-12-30 ([decisions](../../../../docs/decisions.md#model-agnostic-runtime), [design section 13](../../../../docs/design.md#13-the-identity-core)): a version chain of signed `identity/0` records with a derived read model, DID-shaped aliases, the vault owner's signer as sponsor, and no git forge as canonical store.

In the isolated bridge, the vault signer attests version and withdrawal events. A verified replay returns the instance, editable fields, author and sponsor. The first read can import a legacy profile. Subsequent reads use the log. The chat endpoint refuses an unavailable identity before inference. Local tests exercised edits, withdrawal, restart, malformed lineage and the signed history. Identity fields are inline in the test log. Withdrawal hides a version from the current read but preserves its history. Keep this trial synthetic. Restore, anchor use and adoption outside the spike require separate evidence.

### Continuity integration trial

Withdrawing the head now leaves no current version, including on restart. Withdrawing an older version leaves the active version intact. A deliberate signed replacement continues that instance without inheriting suppressed fields. Inline payloads in the legacy synthetic path still require a separate custody migration.

### Default bridge integration

New signed versions publish their value through a sealed carrier and extend the original assertion lane. An inline predecessor remains readable for compatibility. The local bridge replay tests cover the transition. See [sealed chat](../../../../spikes/local-http-api/sealed-chat.md). Local checks only. CI capture and review remain pending.
