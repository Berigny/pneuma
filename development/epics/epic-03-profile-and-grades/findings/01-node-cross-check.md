# Finding 01 · Ids and event times agree in Python, Rust and Node at the CER pin

- **Kind** Fact from the profile crate contract and the CI contract.
- **Checked** 2026-12-08, pneuma at `665f331a000b2d6a1a6dbe2ff657c97d61706f1d`.
- **Bears on** E03-T01, E03-T03, RULE-03-04 and CLAIM-03-01.

## What was checked

- [docs/contracts/profile.md](../../../../docs/contracts/profile.md#12-the-node-cross-check), section 12 and "How this was checked".
- [docs/contracts/ci.md](../../../../docs/contracts/ci.md#11-cer-a-private-repository), section 11, CER as a private repository.
- `git log d967605^..b7572d9` in this worktree, and the fetch commits `b341da9`, `f977b41`, `ecf2d11` (merged in `68fabab`), `1728c75` and `56ac577`.

## What was found

| Check | Recorded result |
|---|---|
| Python against CER (`--cer`) | CER's `evidence id` equals Python's id for all 45 objects; `evidence verify` accepts them and refuses all 74 refused objects; `evidence file-hash` equals Python's hash for all 22 schema files. |
| Node against CER (F2.3) | `node tests/js/profile.mjs --cer`: 45 objects, 22 schema hashes, 74 refused objects, 11 `at` values, 14 times, 25 lanes and 19 keys agree. |
| Rust against CER (F2.2, F2.3) | CER's `object::check` and `compute_id` accept every sealed object with the same id; `tests/node.rs` runs T18 to T20 in debug and release. |
| The node job | Checks CER out read-only at the pin, checks its HEAD, and runs the script; its fetch of the private repository takes a token (`b341da9`, `f977b41`, `ecf2d11`, `1728c75` and `56ac577`). |

## Consequence

Ids and event times agree in Python, Rust and Node at CER `015d60cd31265d56bf155ece4e653e0afcad8ed5`, so CLAIM-03-01 is supported. The profile stays a draft until gate D (RULE-03-07), when the second half of risk 8 retires.
