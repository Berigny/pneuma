# E54-T04 · Seal and open the snapshot in pieces

## Record

```record
trace = "ticket-walk/0"
subject = "task:sealed-pieces"
context = "epic-54"
goal = "Third audit section 4.1 and the decision of 2026-12-22 on a load's memory. Open the snapshot without holding it sealed and opened at once."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-54-04"
says = "The snapshot is sealed in pieces of one fixed size with the vault's own cipher, each bound to its position, to the last piece and to the snapshot's header, so a missing, moved, repeated, swapped or cut-off piece is refused and the index rebuilds. The way pieces are chained is a published one, with vectors the Python reference and Rust both produce."
artifacts = [
  { path = "crates/pneuma-vault/src/idem.rs" },
  { path = "crates/pneuma-vault/src/reads.rs" },
  { path = "crates/pneuma-profile/src/lib.rs" },
  { path = "tools/ref/profile.py" },
  { path = "docs/contracts/vault.md" }
]

[[claim]]
id = "rule-54-04-peak"
says = "A load holds a stated number of pieces at once, in safe Rust. The scale job at 50,000 records reports the peak added and the load's time within the limits of E54-T02, and the open-time checks of E09-T09 are unchanged."
artifacts = [
  { path = "crates/pneuma-vault/src/reads.rs" },
  { path = "docs/contracts/synth.md" },
  { path = "docs/decisions.md" }
]
```

## Summary

**Role** engineer. **Depends on** [E54-T03](E54-T03-compact-body.md).

**Origin** Third audit section 4.1 and the decision of 2026-12-22 on a load's memory. Read the [contract](../epic-54.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Specify `pneuma-snapshot/1` in the vault contract: the header, then pieces of one fixed size, each sealed with XChaCha20-Poly1305 under the snapshot key, with the piece's number and a last-piece mark bound in. Take the chaining from a published construction and cite it. Invent none.
2. The new format is for the index's role. The idempotency map and the other derived stores keep `pneuma-snapshot/0` unless E54-T02 says otherwise. Add the new id to the profile's list of formats and to the inventory of E44-T01.
3. Decode rows as pieces arrive, so the sealed and the opened snapshot are never both held whole. A wrong piece gives no partial index.
4. Test each way a piece can be wrong: missing, moved, repeated, swapped with another snapshot's, and a snapshot cut off after a whole piece.
5. Rerun the scale job at 8,000 and 50,000 records and record the figures. No memory-mapped file: `unsafe_code` stays forbidden.

## Acceptance criteria

- [ ] RULE-54-04. The snapshot is sealed in pieces of one fixed size with the vault's own cipher, each bound to its position, to the last piece and to the snapshot's header, so a missing, moved, repeated, swapped or cut-off piece is refused and the index rebuilds. The way pieces are chained is a published one, with vectors the Python reference and Rust both produce.
- [ ] RULE-54-04-PEAK. A load holds a stated number of pieces at once, in safe Rust. The scale job at 50,000 records reports the peak added and the load's time within the limits of E54-T02, and the open-time checks of E09-T09 are unchanged.

## Verification

```sh
hence query explain ready-sealed-pieces development/epics/epic-54-snapshot-in-pieces/epic-54-snapshot-in-pieces.spl
cargo test --locked -p pneuma-vault -p pneuma-profile
python3 tools/check_vectors.py
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.

**Not built: back to the owner (2026-12-24).** The owner's go-ahead was read with one condition: a figure that shows the format would not help comes back before it is built ([decisions](../../../../docs/decisions.md#the-third-audits-epics-go-ahead)). The figures after [E54-T03](E54-T03-compact-body.md) show that.

- At 50,000 records the snapshot is now 31.3 MB and a load adds 183.8 MB at its peak, against a limit of 512 MB (run [51338185804](https://github.com/Berigny/pneuma/actions/runs/51338185804), `b89cecb`).
- The sealed bytes and their opened copy together are now 62.7 MB, a third of that peak. The rest is the open vault, the index being built and the decoder's working memory, which a sealed form read in pieces does not touch.
- Read in pieces, a load would stop holding one copy of the snapshot, or both if the rows were also decoded as they arrive: 31 to 63 MB of 184 MB at best, and the second only by giving up decoding rows on several cores.
- The cost is a second sealed format with its own way of chaining pieces, vectors in two languages, the open-time checks rewritten around a partial read, and one more format to carry forever.

Nothing of `pneuma-snapshot/1` was written. The ticket stays open for the owner to withdraw or to ask for. If a lower limit matters more than these figures suggest, the decoder's working memory is the larger part to look at first.

**The owner asked for it (2026-12-24).** Shown these figures and asked whether to withdraw the ticket or build it, the owner answered "Build" ([decisions](../../../../docs/decisions.md#five-answers-on-the-third-audits-work)). The limit on what a load may add is 256 MB from the same day.
