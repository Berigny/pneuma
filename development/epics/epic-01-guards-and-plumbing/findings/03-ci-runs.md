# Finding 03 · CI ran its ten jobs green at 09fab93 and at 7da99aa

- **Kind** Fact from recorded CI runs.
- **Checked** 2026-12-08, pneuma at `665f331a000b2d6a1a6dbe2ff657c97d61706f1d`; origin/main at `7da99aa15c57859246785294f5f32b70bf6aadee`.
- **Bears on** E01-T05, E01-T06, E01-T99, RULE-01-07, RULE-01-08 and CLAIM-01-02 to CLAIM-01-04.

## What was checked

- [docs/contracts/ci.md](../../../../docs/contracts/ci.md), "How this was checked", the runs on GitHub's runners of 2026-12-06.
- GitHub Actions run 47816222469 at `7da99aa` on origin/main.
- `rust-toolchain.toml` and `.github/workflows/ci.yml` at `665f331`.

## What was found

| Run | Result |
|---|---|
| 47652809240, push of `09fab93` | All ten jobs passed. The `rust`, `no-network` and `macos` jobs printed rustc 1.100.1 and Unicode 18.0.0 on `ubuntu-latest` and `macos-latest`. The canary failed to connect inside the namespace and the release tests passed there. |
| 47653169088, manual, `stable_fails` set | The `stable` job failed and the run passed; the other nine jobs passed. |
| 47816222469, `7da99aa` on origin/main | 10 of 10 jobs green. |

## Consequence

The ten jobs, rust, stable, macos, node, vectors, msrv, deny, purity, no-network and scan, pass at the pin, and a failing stable job does not block a merge. `7da99aa` was then on origin/main and not in `665f331`.

## Since then

The merge `7af4f68` brought `7da99aa` into the F3 work and was pushed to main on 2026-12-08. CI run 48001745889 at `7af4f68` passed 10 of 10 jobs. `64bdc67`, which brought the state review's later fixes, was pushed to main on 2026-12-08, and CI run 48066842546 there passed 10 of 10 jobs.
