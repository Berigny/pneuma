# pneuma-evidence

evidence/0 core: strict JSON, RFC 8785 canonical JSON and SHA-256 digests, object shape rules and ids, Ed25519 attestations, verification, and UTC timestamps.

> **Provenance.** This crate is a copy of `evidence-core` from CER (<https://github.com/Berigny/CER_CENTR>), Apache License 2.0, at commit `015d60cd31265d56bf155ece4e653e0afcad8ed5`, taken into the app on 2026-12-16 (design section 1; Epic 43). It has been changed since: the crate and its use paths are renamed, its tests read the vectors from `evidence/test-vectors/`, its root denies the float lint, and its manifest takes the app's lints but for `unwrap_used`. The record formats and their bytes are unchanged. CER's notice is in the repository's `NOTICE`, and each file says where it came from in its first line.

Its tests run with the workspace's: `cargo test -p pneuma-evidence`. The vectors they read are CER's, kept byte for byte in [`evidence/`](../../evidence/README.md).

**Mutants (Epic 43, E43-T01).** The app holds the crate to the mutants bar (`docs/decisions.md`, 2026-12-17): `tests/surface.rs` adds the cases CER's tests did not hold, and every test binary, unit tests included, starts with `a_bound_stops_a_run_that_hangs`, which fails a run that passes 120 seconds (`docs/contracts/ci.md`, reading 54). No line outside its tests changed for it. `.cargo/mutants.toml` excludes seven of its mutants as equivalent, each with its reason: `<` made `<=` twice in `format_number`, `&&` made `||` and `>` made `>=` in `shortest_digits`, and `>` made `==`, `<` or `>=` in `split_sci`. Finding 01 of Epic 43 gives the counts.
