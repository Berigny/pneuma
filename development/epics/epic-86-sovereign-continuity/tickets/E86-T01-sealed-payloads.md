# E86-T01 · Sealed identity and commitment payloads

## Record

```record
trace = "ticket-walk/0"
subject = "task:sealed-payloads"
context = "epic-86"
goal = "P0 of the 2026-12-31 review. Identity and anchor values live only in sealed, erasable content storage; logs, indexes and exports carry identifiers and provenance, not plaintext."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-86-01"
says = "Identity and anchor values live only in sealed, erasable content storage; logs, reasons, indexes and ordinary exports carry identifiers, digests, schema versions and provenance, never plaintext payloads."
artifacts = [
  { path = "spikes/local-http-api/src/migration.rs" },
  { path = "spikes/local-http-api/src/main.rs" },
  { path = "development/epics/epic-86-sovereign-continuity/findings/07-migration-and-chat.md" },
  { path = "spikes/local-http-api/sealed-chat.md" },
  { path = "spikes/local-http-api/src/custody.rs" },
  { path = "spikes/local-http-api/src/identity.rs" },
  { path = "spikes/local-http-api/tests/private_chat.rs" },
  { path = ".github/workflows/ci.yml" },
  { path = "spikes/local-http-api/src/anchors.rs" },
  { path = "spikes/local-http-api/README.md" },
  { path = "crates/pneuma-vault/src/vault.rs" },
  { path = "crates/pneuma-vault/src/store.rs" },
  { path = "crates/pneuma-vault/tests/common/canary.rs" },
  { path = "crates/pneuma-vault/tests/common/mod.rs" },
  { path = "spikes/local-http-api/tests/sealed_custody.rs" },
  { path = "development/epics/epic-86-sovereign-continuity/findings/03-custody.md" },
  { path = "docs/decisions.md" },
  { path = "spikes/local-http-api/src/lib.rs" },
  { path = "docs/design.md", section = "14. The Pneumeral roadmap and the custody amendment" },
  { path = "docs/pneumeral-roadmap.md" }
]
checks = [
  { command = "cargo test --manifest-path spikes/local-http-api/Cargo.toml --offline --locked", by = "local" },
  { command = "cargo test --offline --locked -p pneuma-vault --no-fail-fast", by = "local" },
  { command = "cargo test --manifest-path spikes/local-http-api/Cargo.toml --offline --locked --features trial-read", by = "local" }
]
captured = []
```

## Summary

**Role** engineer. **Target** sealed custody for identity and anchor payloads. **Depends on** E83-T01 and the owner's sealed-content format decision.

## Tasks

1. Define the sealed payload format: identifier, digest, schema version and provenance in the log; value only in erasable content storage.
2. Move identity fields and anchor text out of inline log bodies, indexes and ordinary exports.
3. Plant canaries and prove erasure across logs, blobs, indexes, snapshots, exports and supported restores.

## Acceptance criteria

- [ ] RULE-86-01. Identity and anchor values live only in sealed, erasable content storage; logs, reasons, indexes and ordinary exports carry identifiers, digests, schema versions and provenance, never plaintext payloads.

## Verification

```sh
HENCE_AGENT=engineer hence task complete sealed-payloads development/epics/epic-86-sovereign-continuity/epic-86-sovereign-continuity.spl --agent engineer
```

## Result

Not started. The current spike keeps identity fields inline in the test log, which is acceptable for synthetic data but must not become the canonical layout.

### Continuity integration trial

The [sealed custody trial](../findings/03-custody.md) exercised five canaries, erasure of the carrier, withdrawal and witnessed restore. A stale unwitnessed copy could expose all three suppressed values. This is a synthetic reuse check. No existing identity bytes changed. The isolated production carrier, atomic publication and migration remain open.

### Default bridge integration

The default bridge publishes a private automated carrier and signed descriptor in one transaction. The local checks exercise canaries, rejection before publication, lost acknowledgement, search isolation, the witnessed read and erasure. Previous plaintext and other copies remain outside this guarantee. See [sealed chat](../../../../spikes/local-http-api/sealed-chat.md). Local checks only. CI capture and review remain pending.

The offline importer creates a new sealed instance from an eligible legacy profile. Source plaintext remains. No real profiles were migrated. See the [local follow-up checks](../../epic-86-sovereign-continuity/findings/07-migration-and-chat.md). No new CI capture.
