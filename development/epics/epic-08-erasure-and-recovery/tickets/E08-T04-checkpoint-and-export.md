# E08-T04 · F5.3 Checkpoint, anchor file and offline export

## Summary

**Role** engineer. **Target** `checkpoint`, the `pneuma-anchor/0` file, `check_anchor` and the export's additions in `pneuma-vault`, and `anchor-mismatch` in `pneuma-verify`. **Depends on** [E07-T99](../../epic-07-vault-and-spine/tickets/E07-T99-finalise.md).

## Tasks

1. Checkpoint through a `&dyn Signer`.
2. Write the `pneuma-anchor/0` file (`log_id`, `store_key`, the checkpoint object, the signature line, `size`, `head`, `root`), with a `FaultPoint` at each step of its write.
3. Build `check_anchor`: a consistency proof after growth (CER `prove.rs:317`), and a root compare at equal size.
4. Add codes by name as decimal strings and the rule-set records to the export, and the finding `anchor-mismatch`.
5. Write `spikes/vectors/vault/anchor.json` with SeedSigner, MemLog and ScriptClock, and test identical-bytes retries.

## Acceptance criteria

- [ ] RULE-08-05. The anchor file is checked after growth and at equal size, and a mismatched `log_id`, signature or root gives `anchor-mismatch`.
- [ ] RULE-08-05. Exports verify offline in a fresh process (MVP (c)).
- [ ] RULE-08-01. Zero unexplained mutants, CI is green, and the vault generator's `--check` passes.

## Verification

From the repository root, at the revision under check:

```sh
python3 -B tools/make_vault_vectors.py --check
cargo test --locked -p pneuma-vault
cargo test --locked -p pneuma-verify
cargo mutants -p pneuma-vault
```

## Notes

Step F5.3 in [foundation-steps.json](../../../../docs/foundation-steps.json). [Foundation 3.3, `pneuma-vault`](../../../../docs/foundation.md#pneuma-vault-f4-erasure-f5), "Checkpoint", "Anchor file" and "Export", and [5.8](../../../../docs/foundation.md#58-pneuma-vault), "Anchor file".

F5.3 needs only F4.2b ([E07-T03](../../epic-07-vault-and-spine/tickets/E07-T03-vault-reads.md)), so the work list lets it start before F4.7. Handoffs are whole-epic, so the plan waits for E07-T99.

Only the anchor file the person keeps detects a rebuilt store (design 5, ["Checks and limits"](../../../../docs/design.md#checks-and-limits)).

## Result

Pending. Ticket verification not run.
