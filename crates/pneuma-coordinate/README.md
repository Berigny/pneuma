# pneuma-coordinate

coordinate/0: dictionaries and their ids, and encode, decode, divides, check and extends over canonical decimal coordinates below 2^1024. Pure in CER's sense: no file system, network, clock, threads or randomness, held by its `clippy.toml`.

> **Provenance.** This crate is a copy of `evidence-coordinate` from CER (<https://github.com/Berigny/CER_CENTR>), Apache License 2.0, at commit `015d60cd31265d56bf155ece4e653e0afcad8ed5`, taken into the app on 2026-12-16 (design section 1; Epic 43). It has been changed since: the crate and its use paths are renamed, its tests read the vectors from `evidence/test-vectors/`, its root denies the float lint, and its manifest takes the app's lints but for `unwrap_used`. The record formats and their bytes are unchanged. CER's notice is in the repository's `NOTICE`, and each file says where it came from in its first line.

Its tests run with the workspace's: `cargo test -p pneuma-coordinate`. The vectors they read are CER's, kept byte for byte in [`evidence/`](../../evidence/README.md).
