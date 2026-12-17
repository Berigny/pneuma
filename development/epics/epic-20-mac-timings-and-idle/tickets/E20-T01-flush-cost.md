# E20-T01 · Measure the full-flush cost on a Mac

## Summary

**Role** engineer. **Target** the cost per batch of `sync_durable` on the Mac, for the store's database and pneuma's own files, recorded in the Result. **Depends on** [E18-T99](../../epic-18-mac-workspace/tickets/E18-T99-finalise.md) and [E07-T99](../../epic-07-vault-and-spine/tickets/E07-T99-finalise.md); inside this plan it is a root task (`no-deps-flush-cost`).

## Tasks

1. Build the vault tests and the capture-batch timing in release mode on the Mac.
2. Time capture batches with `sync_durable` after each `commit` on `store/log.db-wal`, and on every file pneuma writes, using the counting seam.
3. Time the same batches with the flush stubbed out by the seam, to give the cost of the flush alone.
4. Check on the Mac that `sync_durable` issues `F_FULLFSYNC`, and record how it was checked.
5. Record the cost per batch with median and p95, and put question 25's choice to the owner if the cost is too high.

## Acceptance criteria

- [ ] RULE-20-02. Flush cost per batch recorded on the Mac.
- [ ] RULE-20-02. No file of the four store crates or `evidence/` changes, and `pneuma-evidence`'s `provenance` test passes.
- [ ] RULE-20-01. Medians and p95 come from release builds, with the macOS version and the revision.

## Verification

On the owner's Mac, from the repository root:

```sh
sw_vers -productVersion
git diff --exit-code "$(git merge-base origin/main HEAD)" -- crates/pneuma-evidence crates/pneuma-coordinate crates/pneuma-log crates/pneuma-store evidence
cargo test --locked -p pneuma-evidence --test provenance
cargo test --locked --release -p pneuma-vault
cargo build --locked --release -p pneuma-synth
```

Run the write timing as the `scale` job runs it ([E09-T03](../../epic-09-scale-and-gate-c/tickets/E09-T03-timings-and-gate-c.md)), once with the flush counted and once stubbed, and keep both outputs in the Result. Then `HENCE_AGENT=engineer hence task complete flush-cost development/epics/epic-20-mac-timings-and-idle/epic-20-mac-timings-and-idle.spl --agent engineer`.

## Notes

Question 25 in [foundation 12](../../../../docs/foundation.md#12-open-questions-for-the-owner), and "The cost of full flushes on a Mac" in [foundation 11](../../../../docs/foundation.md#11-deferred). The `macos` job checks the build, not the disk.

F4.2a builds `sync_durable` behind a counting seam ([E07-T02](../../epic-07-vault-and-spine/tickets/E07-T02-vault-writes.md)). This ticket reads the seam; it adds no new write path.

How to confirm `F_FULLFSYNC` on the Mac is not set in the docs. One way is to count the flush calls the seam sees and compare the timing with and without them; record the way used ([finding 01](../findings/01-mac-timings.md)).

[AGENTS.md](../../../../AGENTS.md#the-evidence-store): the evidence store is the app's own and changes only through its tickets. A full-flush option in `pneuma-store` would be such a change, keeping every byte the store writes, and is the owner's choice.

## Result

Pending. Ticket verification not run.
