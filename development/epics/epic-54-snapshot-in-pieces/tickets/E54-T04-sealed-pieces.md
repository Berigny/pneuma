# E54-T04 · Seal and open the snapshot in pieces

## Record

```record
trace = "ticket-walk/0"
subject = "task:sealed-pieces"
context = "epic-54"
goal = "Third audit section 4.1 and the decision of 2026-12-22 on a load's memory. Open the snapshot without holding it sealed and opened at once."
commit = "ed47ad14095c57b1f99e9ad0a200196391c3ca0d"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-54-04"
says = "The snapshot is sealed in pieces of one fixed size with the vault's own cipher, each bound to its position, to the last piece and to the snapshot's header, so a missing, moved, repeated, swapped or cut-off piece is refused and the index rebuilds. The way pieces are chained is a published one, with vectors the Python reference and Rust both produce."
artifacts = [
  { path = "crates/pneuma-vault/src/pieces.rs", sha256 = "39f6b80a1eae0bd6d8c39e967c78d69fb72bb137ef2b2bcfb307a8bc5bed8019" },
  { path = "crates/pneuma-vault/src/reads.rs", sha256 = "fd35d1c7f0e700c9e8b28faa44027150abb66e3830fc66c40afb71fb9b44ab21" },
  { path = "crates/pneuma-vault/tests/vectors.rs", sha256 = "61b5d93736839e8e1f7c770b59aa3db11e2770cf2259296c295b4e3ee8bae7bb" },
  { path = "crates/pneuma-vault/tests/reads.rs", sha256 = "7b6fc429c1c8b3b9a7209ef560f6f177b4edb2ea92702b9e956e47ae07e7837a" },
  { path = "tools/ref/vault.py", sha256 = "3180af56b5b679503e96f66de35827109492ab7f7ae1ed70c7e76bc130215b28" },
  { path = "tools/make_vault_vectors.py", sha256 = "39ca33cc76cc9a9cbc71a768c8659cef6fe7d99b632a5cf955b169cd5fd7d8fd" },
  { path = "spikes/vectors/vault/snapshot.json", sha256 = "6493ef611d47ff81d3c0f3f363a3013fa8ec49810dc09cc8089950b954eee076" },
  { path = "tools/ref/tests/test_profile_inventory.py", sha256 = "5acfff1613e9fe1261b52308b448bc332a2ba7da78e996a5084bc7d5505b9801" },
  { path = "docs/contracts/vault.md", section = "11.4 The index snapshot in pieces, `pneuma-snapshot/1`", sha256 = "c99af8330e1fa4742be69bfa23fd755bb7a930071048bb1faac68877961b76e7" },
  { path = "docs/design.md", section = "Versioned readers and bounds", sha256 = "240fe4427a515676153f90f72b25cf5a8f2796dce3cd8aa23eee274bd865903e" }
]
captured = [
  { run = "51460743861", job = "rust", test = "pneuma-vault::lib::pieces::tests::a_piece_missing_moved_repeated_or_cut_off_is_refused", report = "66a2d809c1b58df091f001ae93e92a1ee30e7eb533d0139d52ecbd7a908db258" },
  { run = "51460743861", job = "rust", test = "pneuma-vault::lib::pieces::tests::another_snapshot_s_piece_is_refused", report = "66a2d809c1b58df091f001ae93e92a1ee30e7eb533d0139d52ecbd7a908db258" },
  { run = "51460743861", job = "rust", test = "pneuma-vault::lib::pieces::tests::a_nonce_is_the_prefix_the_number_and_the_last_mark", report = "66a2d809c1b58df091f001ae93e92a1ee30e7eb533d0139d52ecbd7a908db258" },
  { run = "51460743861", job = "rust", test = "pneuma-vault::lib::pieces::tests::another_role_seq_context_key_or_format_is_refused", report = "66a2d809c1b58df091f001ae93e92a1ee30e7eb533d0139d52ecbd7a908db258" },
  { run = "51460743861", job = "rust", test = "pneuma-vault::lib::pieces::tests::a_body_of_any_length_opens_to_itself_with_one_form", report = "66a2d809c1b58df091f001ae93e92a1ee30e7eb533d0139d52ecbd7a908db258" },
  { run = "51460743861", job = "rust", test = "pneuma-vault::reads::an_index_snapshot_is_read_in_pieces_and_a_wrong_piece_gives_none", report = "66a2d809c1b58df091f001ae93e92a1ee30e7eb533d0139d52ecbd7a908db258" },
  { run = "51460743861", job = "rust", test = "pneuma-vault::vectors::snapshots_in_pieces_reproduce_from_their_seeds", report = "66a2d809c1b58df091f001ae93e92a1ee30e7eb533d0139d52ecbd7a908db258" },
  { run = "51460743861", job = "rust", test = "pneuma-vault::vectors::snapshot_refusals_give_their_codes", report = "66a2d809c1b58df091f001ae93e92a1ee30e7eb533d0139d52ecbd7a908db258" },
  { run = "51460743861", job = "rust", test = "pneuma-recall::lib::index::snapshot::tests::a_refused_piece_gives_no_index_whatever_was_read_before_it", report = "66a2d809c1b58df091f001ae93e92a1ee30e7eb533d0139d52ecbd7a908db258" },
  { run = "51460743861", job = "vectors", test = "ref.tests.test_profile_inventory.Inventory.test_snapshot_versions_and_unknown_id", report = "76941ed378bb08f663b781cb14b6c09f80790c9b020085f54c98585c6cb33bc3" },
  { run = "51460743861", job = "vectors" }
]

[[claim]]
id = "rule-54-04-peak"
says = "A load holds a stated number of pieces at once, in safe Rust. The scale job at 50,000 records reports the peak added and the load's time within the limits of E54-T02, and the open-time checks of E09-T09 are unchanged."
artifacts = [
  { path = "crates/pneuma-recall/src/index/snapshot.rs", sha256 = "64bbd5c7f12a0644dd04cd63612d55db7ac70aee003a1126c3179cbc30da2b0e" },
  { path = "crates/pneuma-vault/src/pieces.rs", sha256 = "39f6b80a1eae0bd6d8c39e967c78d69fb72bb137ef2b2bcfb307a8bc5bed8019" },
  { path = "docs/contracts/recall.md", section = "2.3a The saved form", sha256 = "3393a3152d4804e5d8414921a64560e08e00d2c5cd04cf852ba10f66f1b349d3" },
  { path = "docs/decisions.md", section = "Five answers on the third audit's work", sha256 = "ba53d8f0dca90d2c825e3a3d7e66dbc460c9e9c60ee9c918f81dd97a0c072915" }
]
captured = [
  { run = "51460743861", job = "scale" },
  { run = "51460743861", job = "rust", test = "pneuma-recall::lib::index::snapshot::tests::held_bytes_are_decoded_once_they_fill_a_batch_or_the_snapshot_ends", report = "66a2d809c1b58df091f001ae93e92a1ee30e7eb533d0139d52ecbd7a908db258" },
  { run = "51460743861", job = "rust", test = "pneuma-vault::lib::pieces::tests::a_reader_gives_whole_pieces_then_the_last_then_nothing", report = "66a2d809c1b58df091f001ae93e92a1ee30e7eb533d0139d52ecbd7a908db258" },
  { run = "51460743861", job = "rust", test = "pneuma-vault::reads::an_index_snapshot_binds_the_checked_root_tail_rules_and_current_key", report = "66a2d809c1b58df091f001ae93e92a1ee30e7eb533d0139d52ecbd7a908db258" },
  { run = "51460743861", job = "rust", test = "pneuma-synth::lib::timing::measures::snapshot_tests::snapshot_load_matches_rebuild_and_thin_recall_on_a_checked_vault", report = "66a2d809c1b58df091f001ae93e92a1ee30e7eb533d0139d52ecbd7a908db258" }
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

- [x] RULE-54-04. The snapshot is sealed in pieces of one fixed size with the vault's own cipher, each bound to its position, to the last piece and to the snapshot's header, so a missing, moved, repeated, swapped or cut-off piece is refused and the index rebuilds. The way pieces are chained is a published one, with vectors the Python reference and Rust both produce.
- [x] RULE-54-04-PEAK. A load holds a stated number of pieces at once, in safe Rust. The scale job at 50,000 records reports the peak added and the load's time within the limits of E54-T02, and the open-time checks of E09-T09 are unchanged.

## Verification

```sh
hence query explain ready-sealed-pieces development/epics/epic-54-snapshot-in-pieces/epic-54-snapshot-in-pieces.spl
cargo test --locked -p pneuma-vault -p pneuma-profile
python3 tools/check_vectors.py
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.

**Closed on 2026-12-24 at `ed47ad1`**, main's head. CI run [51460743861](https://github.com/Berigny/pneuma/actions/runs/51460743861), started by hand at that commit with the scale job at 8,000 and 50,000 records, passed in every job that ran: 11 jobs, the scale job among them. Its macOS job was cancelled with no step run, for want of a runner, so the run is marked failed; this record cites no macOS job, and the owner's decision of 2026-12-24 is to go by the Linux and Windows jobs. At 50,000 records the scale job reported the most a load added as 104,345,600 bytes against the limit of 256,000,000, and a load's 95th percentile as 0.857 s against 2 s, over 5 loads; a finished load held 85,831,680 bytes. The `rust` job ran the thirteen tests the record cites by name, and the `vectors` job found the vectors the Python reference writes equal to a fresh run and ran the inventory's test of the snapshot's versions. E54-T01 to T03 closed the same day. The deviations said below stand: the profile's list of formats is unchanged, the binding is in each piece's associated data, and sealing still builds the whole file. The mutants workflow passed on the pull request's last commit and is not cited, since the record does not pin the exclusions file.

**Not built: back to the owner (2026-12-24).** The owner's go-ahead was read with one condition: a figure that shows the format would not help comes back before it is built ([decisions](../../../../docs/decisions.md#the-third-audits-epics-go-ahead)). The figures after [E54-T03](E54-T03-compact-body.md) show that.

- At 50,000 records the snapshot is now 31.3 MB and a load adds 183.8 MB at its peak, against a limit of 512 MB (run [51338185804](https://github.com/Berigny/pneuma/actions/runs/51338185804), `b89cecb`).
- The sealed bytes and their opened copy together are now 62.7 MB, a third of that peak. The rest is the open vault, the index being built and the decoder's working memory, which a sealed form read in pieces does not touch.
- Read in pieces, a load would stop holding one copy of the snapshot, or both if the rows were also decoded as they arrive: 31 to 63 MB of 184 MB at best, and the second only by giving up decoding rows on several cores.
- The cost is a second sealed format with its own way of chaining pieces, vectors in two languages, the open-time checks rewritten around a partial read, and one more format to carry forever.

Nothing of `pneuma-snapshot/1` was written. The ticket stays open for the owner to withdraw or to ask for. If a lower limit matters more than these figures suggest, the decoder's working memory is the larger part to look at first.

**The owner asked for it (2026-12-24).** Shown these figures and asked whether to withdraw the ticket or build it, the owner answered "Build" ([decisions](../../../../docs/decisions.md#five-answers-on-the-third-audits-work)). The limit on what a load may add is 256 MB from the same day.

**Built, not closed (2026-12-24).** It waits for a CI run that passes and for E54-T02 and E54-T03 to close; no criterion is ticked and the record is not pinned. On branch `e54-sealed-pieces`:

- **The format.** `pneuma-snapshot/1` ([vault contract](../../../../docs/contracts/vault.md#114-the-index-snapshot-in-pieces-pneuma-snapshot1), section 11.4): the header of `/0`, 19 bytes drawn for the snapshot, then the body in pieces of 65,536 bytes, each sealed by itself with XChaCha20-Poly1305 under the snapshot key. The chaining is STREAM's (Hoang, Reyhanitabar, Rogaway and Vizár, CRYPTO 2015), with the nonce layout the RustCrypto `aead` crate calls `StreamBE32`: the prefix, the piece's number as four bytes, and one byte that marks the last piece. Nothing in it is new.
- **The binding.** The index's binding to its checked open (log id, checkpoint, head, data-key inventory, rule-set hashes) was the tail of the sealed body. It is now part of every piece's AAD and is not stored, so a snapshot bound to another open is refused at its first piece, before a row is decoded.
- **The vault.** `crates/pneuma-vault/src/pieces.rs` (`seal_pieces`, `open_pieces`, `PieceReader`), and in `reads.rs` `Vault::open_index_pieces`, which gives the saved form a piece at a time and holds two sealed pieces at most. `open_index_snapshot` still gives it whole, for tests. A `/0` file under the role `exact-index` is stale and the index rebuilds.
- **The decoder.** `ExactIndex::open_snapshot` takes the pieces as they are opened and decodes them 64 at a time (4 MiB): whole lines only, the rows of a batch on up to eight cores, each scope built into the index at once. A refused piece or a bad line gives no index, whatever was read before.
- **Vectors.** `spikes/vectors/vault/snapshot.json`, V45 to V63: four sealed snapshots and fifteen refusals, each built by `tools/ref/vault.py` and by the crate from the same seeds.
- **The inventory.** The design's table of versioned readers lists both snapshot ids, with a test in `test_profile_inventory.py`.

Hand checks on one Mac; they support nothing until CI passes:

- `cargo test --locked -p pneuma-vault -p pneuma-recall -p pneuma-synth -p pneuma-profile`: all pass, from a rebuild of this branch's own sources. New among them: 12 unit tests in `pieces.rs`, `reads::an_index_snapshot_is_read_in_pieces_and_a_wrong_piece_gives_none` on both logs, the two vector tests, and four decoder tests in `snapshot.rs`.
- Every decoding test of `snapshot.rs` now reads its bytes through pieces of 1, 5, 7, 64 and 1,000 bytes in batches of 1, 64, 200 and all, and each must give the same index.
- `python3 tools/check_vectors.py`, `cargo fmt --all -- --check`, `cargo clippy --locked --workspace --all-targets -- -D warnings`, `pneuma-scan` `leak`, `purity`, `deps`, `primes` and `deletes`, `spl_lint.py` and `plan_walk.py --strict --offline --no-hence`: no finding.

**Differs from the ticket.**

- Task 2 names the profile's list of formats. That list holds each file format's first id and was left alone when `pneuma-keys/1` and `pneuma-anchor/2` arrived, so it is unchanged here too, and the profile's vectors with it. The new id is in the design's inventory of versioned readers, which is where E44-T01 put those.
- The record named `idem.rs`, `pneuma-profile` and `tools/ref/profile.py`; none of them changed. The record now lists the files that did.
- The binding moved into the AAD, which the ticket did not ask for. It is what "bound to the snapshot's header" needs if a stale snapshot is to be refused before it is decoded.
- Sealing still builds the whole file in memory before the durable write. Only the load reads in pieces.

**Measured.** The scale job twice: at `d088aae`, run [51426813314](https://github.com/Berigny/pneuma/actions/runs/51426813314), and at `d010b2e`, run [51430788576](https://github.com/Berigny/pneuma/actions/runs/51430788576), whose code is the same. Beside them, the compact form alone at `b89cecb`, run [51338185804](https://github.com/Berigny/pneuma/actions/runs/51338185804). Each is five loads on one of CI's four-core Linux machines.

| At 50,000 records | Compact form (E54-T03) | In pieces, first run | In pieces, second run | Limit |
|---|---|---|---|---|
| Sealed file | 31,340,506 bytes | 31,347,316 bytes | 31,347,316 bytes | |
| Most a load added | 183,750,656 bytes | 111,349,760 bytes | 87,474,176 bytes | 256,000,000 bytes |
| Load, p95 | 0.864 s | 0.954 s | 0.834 s | 2 s |
| Still held after the load | 50,376,704 bytes | 93,036,544 bytes | 69,091,328 bytes | |

| At 8,000 records | Compact form | In pieces, first run | In pieces, second run |
|---|---|---|---|
| Most a load added | 32,571,392 bytes | 14,995,456 bytes | 18,649,088 bytes |
| Load, p95 | 0.143 s | 0.157 s | 0.140 s |

- The peak fell by 72.4 MB in one run and 96.3 MB in the other, 39% and 52%: the "tens of megabytes" put to the owner. Both limits hold with room in both runs.
- The load's time is unchanged within what these machines vary by: 0.09 s slower in one run and 0.03 s faster in the other.
- What a load still holds is not steady between runs: 93.0 MB and 69.1 MB here, 50.4 MB for the compact form, and 102.8 MB in the run before that for the same index. The index built from the log is 96.4 MB. No cause is established, and no limit is set on it.
- **The first run is marked failed, for another measure.** Recall's p95 at 50,000 records was 50,555 µs against 50,000. Recall does not read the snapshot, and in seven earlier scale runs on these machines that figure was between 33,506 and 69,338 µs, over the limit in three. In the second run it was 34,087 µs and every measure was within its limit.
- **The second run is marked failed too, for a test.** Its timing job passed. Its release tests failed once in `snapshot_load_prepares_the_index_with_one_requested_run`, a test from E54-T01: it read a load's peak and then what the load still held, and another test's thread took a page between the two readings, so the load seemed to hold 4,096 bytes more than its peak. `time_snapshot_opens` now reads what is held first and takes the lesser of the two. The same job passed on the same commit in the pull request's own run.

**Remains.** A CI run that passes with the scale job in it, then the pin and its `captured` jobs. The conclusion reverses if a piece that is missing, moved, repeated, another snapshot's or cut off opens, if a refused piece leaves an index behind, or if a load's peak or time passes the limits of 2026-12-24.

