# E08-T03 · F5.2 Erasure canary, remains check and matching copies

## Summary

**Role** engineer. **Target** the erasure canary test, the remains check against the tombstone, and `erased` in `pneuma-verify`. **Depends on** [E08-T02](E08-T02-erasure-steps.md).

## Tasks

1. Capture a canary text with a paste copy, then erase the hook capture.
2. Search every file under the vault and the test's temporary folder (`log.db`, `-wal`, `-shm`, `keys`, `keys.recovery`, blobs, the snapshot, the idempotency map, the similarity folders and later exports) for the canary text, record id, content hash, blob id, salt, data key and wrapped data key.
3. Check every hit against the tombstone's classes, and fail when the tombstone omits a class a hit falls in.
4. Open the old key-file generation, run CER's `verify_store`, and recall the erased record's words.
5. Report erased records separately in the verifier, never as a finding.

## Acceptance criteria

- [ ] RULE-08-03 and RULE-08-04. MVP (e) and (k) hold on Linux.
- [ ] RULE-08-03. No file holds the canary text, salt, data key or wrapped key, and every hit of the record id, content hash or blob id lies in a class the tombstone lists.
- [ ] RULE-08-04. The paste copy is named, and recall finds it and never the erased record.
- [ ] RULE-08-03. The old generation no longer opens, and `verify_store` passes.
- [ ] RULE-08-01. Zero unexplained mutants, and CI is green.

## Verification

From the repository root, at the revision under check:

```sh
cargo test --locked -p pneuma-vault
cargo test --locked -p pneuma-verify
cargo mutants -p pneuma-verify
```

## Notes

Step F5.2 in [foundation-steps.json](../../../../docs/foundation-steps.json). [Foundation 5.8](../../../../docs/foundation.md#58-pneuma-vault), "Erasure canary" and "Matching copies", and MVP (e) and (k) in [8.2](../../../../docs/foundation.md#82-mvp-checks).

Risk 7 of foundation 7.3 lists F5.2 among its steps. The content canary over everything the vault produces is F11.2a ([E17-T02](../../epic-17-freeze-and-hardening/tickets/E17-T02-content-canary.md)).

F6.1 ([E09-T01](../../epic-09-scale-and-gate-c/tickets/E09-T01-similar-test-model.md)) tests that erasure removes entries in every similarity folder.

## Result

Pending. Ticket verification not run.
