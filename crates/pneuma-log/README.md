# pneuma-log

store/0 formats: log entries, segment lines, RFC 9162 Merkle trees, genesis and checkpoint objects, lanes and heads, the store's clock rules, the export manifest, reports and the streaming verifier. Pure in CER's sense, held by its `clippy.toml`.

> **Provenance.** This crate is a copy of `evidence-log` from CER (<https://github.com/Berigny/CER_CENTR>), Apache License 2.0, at commit `015d60cd31265d56bf155ece4e653e0afcad8ed5`, taken into the app on 2026-12-16 (design section 1; Epic 43). It has been changed since: the crate and its use paths are renamed, its tests read the vectors from `evidence/test-vectors/`, its root denies the float lint, and it reads the two store schemas from `evidence/spec/schema/`, and its manifest takes the app's lints but for `unwrap_used`. The record formats and their bytes are unchanged. CER's notice is in the repository's `NOTICE`, and each file says where it came from in its first line.

Its tests run with the workspace's: `cargo test -p pneuma-log`. The vectors they read are CER's, kept byte for byte in [`evidence/`](../../evidence/README.md).
