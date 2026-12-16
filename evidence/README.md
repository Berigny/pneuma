# The evidence store's data from CER

The evidence store's crates, `pneuma-evidence`, `pneuma-coordinate`, `pneuma-log` and `pneuma-store`, came from CER (<https://github.com/Berigny/CER_CENTR>) at commit `015d60cd31265d56bf155ece4e653e0afcad8ed5`, under the Apache License 2.0 (design section 1; the repository's `NOTICE`). This folder holds the files outside those crates that their tests and the app's tests read, at the paths CER gives them, so that the copies find them where CER's code looked:

| Path | From CER | Read by |
|---|---|---|
| `test-vectors/` | `test-vectors/`, whole | the four crates' tests; `pneuma-lattice`'s test of `kernel/2` |
| `spec/schema/store-genesis-0.schema.json`, `spec/schema/checkpoint-0.schema.json` | `spec/schema/` | `pneuma-log`, which builds their hashes in; `tools/reference/log.mjs` |
| `tools/reference/evidence.mjs`, `tools/reference/log.mjs` | `tools/reference/` | `tests/js/profile.mjs`, the profile's second implementation |

Every file here is kept byte for byte as it is at that commit: `SHA256SUMS` lists each with the SHA-256 of its bytes, and `pneuma-evidence`'s `provenance` test fails if a file differs, is missing, or is not listed. Git never converts their line endings (`.gitattributes`). `test-vectors/README.md` is CER's description of the vectors; its links point into CER's repository layout, and CER's spec and design documents were not copied (Epic 43, finding 01).

All data here is synthetic. The keys in `test-vectors/keys/` are public test keys derived from fixed strings; never use them for anything real.

A few of these files hold bytes the repository's scan would otherwise refuse, kept so on purpose: a vector that is not UTF-8, invalid JSON for the parser's refusals, and a case folder named for the store's `epoch` field. `scan/kept.toml` lists each by path and SHA-256 (`docs/contracts/scan.md`, section 4.4).
