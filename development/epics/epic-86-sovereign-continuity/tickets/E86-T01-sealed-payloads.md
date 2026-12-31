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
  { path = "spikes/local-http-api/src/lib.rs" },
  { path = "docs/design.md", section = "14. The Pneumeral roadmap and the custody amendment" },
  { path = "docs/pneumeral-roadmap.md" }
]
checks = [{ command = "Not run: the sealed-content format is the owner's decision", by = "local" }]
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
