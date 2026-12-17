# E43-T99 · Finalise and hand off

## Summary

**Role** reviewer. **Target** the epic contract, the claim register and the evidence at the checked revision. **Depends on** [E43-T01](E43-T01-copy-crates.md), [E43-T02](E43-T02-retire-cer.md) and [E43-T03](E43-T03-store-unsafe.md).

## Tasks

1. Check each RULE-43 condition against the Results of E43-T01 and E43-T02 and their CI runs.
2. Compare the copy with CER at `015d60cd`: each file of the four crates, with the names renamed, differs only as RULE-43-01 allows, and `evidence/` matches `SHA256SUMS`.
3. Check that no vector or scenario changed between the last commit with CER's crates and the checked revision.
4. Review CLAIM-43-01 and CLAIM-43-02 against the finding and the Results, and record each disposition, with the owner's choices from finding 01.
5. Record the facts with Hence and validate the plan.

## Acceptance criteria

- [x] RULE-43-01 to RULE-43-06. The store is the app's own, its formats keep their bytes, nothing reads CER's repository, and the copied crates meet the mutants bar.
- [x] The reviewer records the evidence supporting the contract and the disposition of each claim.
- [x] The handoff is reproducible from pinned revisions and retained evidence.

## Verification

From the repository root:

```sh
P=development/epics/epic-43-own-evidence-store/epic-43-own-evidence-store.spl
hence --version
hence task assert '(given contract-rules-hold)' "$P" --agent reviewer --task finalise
hence task assert '(given review-evidence-recorded)' "$P" --agent reviewer --task finalise
for n in 01 02; do hence task assert "(given claim-43-$n-reviewed)" "$P" --agent reviewer --task finalise; done
HENCE_AGENT=reviewer hence task complete finalise "$P" --agent reviewer
hence plan validate "$P" --strict
hence plan board "$P"
hence query explain epic-43-closure-ready "$P"
```

Record `hence --version` here: Hence is in beta. If `epic-43-closure-ready` does not hold, `hence query why-not epic-43-closure-ready "$P"` names what is missing.

## Notes

The [findings synthesis](../findings/SYNTHESIS.md) and the [claim register](../claim-register.yaml) hold the evidence. The [contract](../epic-43.contract.yaml) lists the rules and the open items.

If an overturn condition is shown, its claim clears only after the fix is rechecked and `claim-43-NN-remediation-verified` is recorded. The original finding stays.

## Result

Open. The review is recorded in [finding 02](../findings/02-review.md), at `48d4dfc`, E43-T02's close on main. It found 12: one "must", three "should" and eight nits. Two nits are fixed on the E43-T99 branch; the "must" and the "should" findings went to the owner, who took every recommendation (item 5). The ticket is not done until CI passes on this branch and the Hence step has run.

1. Each RULE-43 condition against the evidence, each checked by the reviewer (finding 02, "What was checked"):
   - RULE-43-01. Every file of the four crates, against CER's at `015d60cd` with the names renamed and both formatted, differs outside tests only by the paths to `evidence/`, the float lint in each root, the removal marks, three hook calls that do nothing outside the crate's own unit tests, and `import`'s fold naming the value it took before. No assertion of CER's tests changed; the store's bench example is the one file left out. It holds, under RULE-43-06's wording, which R02 leaves to the owner.
   - RULE-43-02. `LICENSE` is CER's Apache 2.0 text byte for byte, `NOTICE` carries CER's notice unchanged and lists what came from where, each copied file names its source and the commit in its first line, and each crate takes the workspace's licence. It holds.
   - RULE-43-03. Each of `evidence/`'s 324 files is CER's file at the same path, byte for byte; no vector, scenario or schema changed between `337321c`, main's last commit with CER's crates, and `48d4dfc`; CI run 49935615425 passed the rust, macos, vectors, no-network and node jobs at `3166247`, and run 49955859371 at `33f4d28`. It holds.
   - RULE-43-04. The scans, deny and msrv jobs passed in both runs. The places the copied code meets the app's rules are fixed with bytes kept or recorded in finding 01, and the owner's answers to its two questions are open. `pneuma-store` allows `unsafe_code` in the whole crate where five blocks need it (R04, "should"). It holds, with R04 for the owner.
   - RULE-43-05. No lock file names a git source, no workflow names `PAT11`, `CER_CENTR` or a `GIT_CONFIG_*` variable, `cer-access.yml` is gone, and every job of runs 49955859371 and 49949088767 passed with no workflow naming the secret. Its clause on documents does not hold: sixteen other epics' contracts, RULE-20-02, RULE-23-05, RULE-39-03, and E20-T01, E20-T99, E23-T04, E29-T01 and E39-T01 still name CER as a live dependency, and E20-T01's second criterion cannot pass as written (R01, "must"). Three secrets set for CER's token are still on the repository (R03, "should").
   - RULE-43-06. `cargo mutants --list` with and without `.cargo/mutants.toml` gives the counts E43-T01's close records, the 42 equivalent exclusions were read against their code and hold, and three were run by hand (finding 02). Mutants run 49927101990 at `4f595b7` tested 2,140 mutants, none missed or timed out, and its root step caught 6; run 49949088767 caught the root step's 6 after E43-T02. It holds as written, wider than the decision of 2026-12-17 (R02, "should").
2. The claims, recorded in the [claim register](../claim-register.yaml):
   - CLAIM-43-01 is supported, and its overturn condition is not shown: no vector, record id, canonical text or test result differs.
   - CLAIM-43-02 is supported, and its overturn condition is not shown: no CI job, test or tool reads CER's repository or needs its token. R01 is in documents, which the condition does not name.
3. The fixes on the E43-T99 branch: this ticket's first criterion now names RULE-43-06 (R11), and the contract's `implementation_status` gives the closing runs and this review (R12). Neither touches a file the pinned records of E43-T01 and E43-T02 cite: `plan_walk.py --strict` on this plan gives 0 problems. These pass on the branch, run by an agent, and support nothing until CI runs them: `pneuma-scan leak` and the commit scan, `spl_lint.py`, `plan_walk.py --no-hence --offline --strict` over every plan, and `hence plan validate --strict` on this plan with Hence 0.7.0.
4. The owner's questions, each with the review's recommendation:
   - RULE-43-06's wider wording (R02): ratify it with an entry in `docs/decisions.md`.
   - Whether the four crates stay off the pure list with their lint exceptions (finding 01, R04): keep them off, keep `unwrap_used` off, and narrow `pneuma-store`'s `unsafe_code` to the five blocks with attributes.
   - Whether `scan/kept.toml` is how the scan passes CER's 20 vectors (finding 01, R08): accept it, with an entry in `docs/decisions.md`.
   - The secrets (R03): delete `PAT11`, `PAT1` and `CER_PAT`, and revoke their tokens, once sure `CER_PAT` serves nothing outside this repository.
   - The plans that still name CER, E20-T01's Notes among them (R01): reword them before Epic 43 closes, on this branch or in a ticket of its own.
5. The owner decided on 2026-12-17: "Please merge and push latest then do all recommended fixes" (`docs/decisions.md`, "Owner's decisions on the review of Epic 43"). The review's branch merged to main as `d4c43fa`, and the fixes are on the E43-T99 fixes branch past it (finding 02, "The owner's decisions and the fixes"):
   - R01 is fixed: every plan that is not done names CER only as where the store came from. Sixteen contracts' entry lines and Epic 20's, RULE-20-02, RULE-23-05 and RULE-39-03, Epic 20's and 23's plans' acceptance text, and E20-T01 (its second criterion, Verification and Notes, now linking `AGENTS.md#the-evidence-store`), E20-T99, E22-T02, E23-T04, E25-T01, E29-T01 and E39-T01, with the findings and READMEs that named CER's `Signer`, `rusqlite` or log.
   - R02 and R06: RULE-43-06 stands, its time bound worded as ci reading 54 has it; the contract's rule says so.
   - R03: `PAT11`, `PAT1` and `CER_PAT` were deleted on 2026-12-17; revoking their tokens is the owner's step.
   - R04 and finding 01: the four crates stay off the pure list with `unwrap_used` off. `pneuma-store`'s narrower `unsafe_code` is not made here: its manifest and the four source files with the five blocks are pinned by E43-T01's record, so the change is a ticket of its own, [E43-T03](E43-T03-store-unsafe.md), which `finalise` now needs.
   - R08: `scan/kept.toml` is accepted.

   On the branch, run by an agent and supporting nothing until CI runs them: `pneuma-scan leak` and the commit scan, `spl_lint.py`, `plan_walk.py --no-hence --offline --strict` over every plan, `plan_walk.py --offline` on every plan against `d4c43fa` with no claim newly defeated, `hence plan validate --strict` on Epics 20, 23 and 43, and the workspace's fmt, clippy and tests.
6. The Hence step waits for CI on main past these fixes. With R01 fixed, the review supports asserting `contract-rules-hold`, `review-evidence-recorded`, `claim-43-01-reviewed` and `claim-43-02-reviewed`, and neither `store-bytes-differ` nor `cer-still-read`.

Checked revision: `48d4dfcdb1a8ba1cb54b0adf1f0e20cdaf9e2a6e`.

## Closed

**Closed on 2026-12-17.** The review merged to main as `d4c43fa`, and its fixes went on main as `8fcb5ed` (CI run 49975604675, 10 of 10 jobs) and E43-T03's `2f28048` (CI run 49978953330, 10 of 10 jobs); the record is pinned at `2f28048`. The record's checksum check is run from `evidence/`, since `SHA256SUMS` lists paths relative to it. The reviewer asserted `contract-rules-hold`, `review-evidence-recorded`, `claim-43-01-reviewed` and `claim-43-02-reviewed`, and neither `store-bytes-differ` nor `cer-still-read`; `finalise` is complete and `epic-43-closure-ready` derives. Left to the owner: revoking the tokens behind the deleted secrets PAT11, PAT1 and CER_PAT.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). At close: pin at the commit CI passed with `plan_walk.py --at <commit> --pin`, and cite the run under `captured`.

```record
trace = "ticket-walk/0"
subject = "task:finalise"
context = "epic-43"
goal = "Epic 43 closes with the store the app's own, its formats' bytes kept and nothing reading CER's repository, reviewed against the contract and the claims."
commit = "2f28048e1c9ef7b600a43d201d83ffeac490c68e"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-43-01-to-06"
says = "The store is the app's own, its formats keep their bytes, nothing reads CER's repository, and the copied crates meet the mutants bar."
artifacts = [{ path = "development/epics/epic-43-own-evidence-store/tickets/E43-T99-finalise.md", section = "Result", sha256 = "cbd6d9c4528f113f9f51cdf935c2c781adfff88b3dfa8f2955e66ee84c6fc45a" },
             { path = "development/epics/epic-43-own-evidence-store/epic-43.contract.yaml", sha256 = "416333215dafa19d7426091dfbf1854739429c2bd1675bf34c6bccd1c1cf025b" },
             { path = "development/epics/epic-43-own-evidence-store/findings/02-review.md", sha256 = "b4f165836014a21239e749a6631ed4c6a0a2e465bee858d3a27d996bc02d186b" },
             { path = "NOTICE", sha256 = "04d43b3a39628501d151d275446c627665c7ae82833138c17f40d2b2918dfefc" },
             { path = "evidence/SHA256SUMS", sha256 = "4eed0e65c76af6156205e2824c609ebb40d9d667b4bccbe2d09f427ac6f8d638" },
             { path = "crates/pneuma-evidence/tests/provenance.rs", sha256 = "ec2cb0224fe82db9598e2a96b9f172fbbf6dd95097a8f6f90e8850922c7a1946" },
             { path = "Cargo.lock", sha256 = "b3133bf36897a7dd5fe8f2329d0f5558132168004790f8c55fc70f1454a688dc" },
             { path = ".cargo/mutants.toml", sha256 = "8b5221a0ec720c03cc861a0619b6d72591a91f48a60a26e054230344f8490ef0" },
             { path = ".github/workflows/ci.yml", sha256 = "41157379ff3f2d88f86fb71be0f0a081d836251c60005c9803017c3e27037d4a" },
             { path = ".github/workflows/mutants.yml", sha256 = "60f3c7217ba921b3ee9d295a9d745a5da6725482ccf905d709ebc9c5e335fcd3" }]
checks = [{ command = "cargo test -p pneuma-evidence -p pneuma-coordinate -p pneuma-log -p pneuma-store --locked", by = "local" },
          { command = "cd evidence && shasum -a 256 -c SHA256SUMS", by = "local" },
          { command = "git diff --stat 337321c HEAD -- spikes/vectors 'crates/*/scenarios' schemas tools/vectors.toml", by = "local" },
          { command = "cargo mutants --list -p pneuma-store --no-config", by = "local" },
          { command = "cargo run --locked -p pneuma-scan -- leak", by = "local" },
          { command = "hence plan validate development/epics/epic-43-own-evidence-store/epic-43-own-evidence-store.spl --strict", by = "local" }]
captured = [{ run = "49978953330", job = "rust" }, { run = "49978953330", job = "macos" }, { run = "49978953330", job = "vectors" }, { run = "49978953330", job = "no-network" }, { run = "49978953330", job = "node" }, { run = "49978953330", job = "scan" }, { run = "49978953330", job = "purity" }, { run = "49978953330", job = "deny" }, { run = "49978953330", job = "msrv" }]

[[claim]]
id = "review-evidence"
says = "The reviewer records the evidence supporting the contract and the disposition of each claim."
artifacts = [{ path = "development/epics/epic-43-own-evidence-store/claim-register.yaml", sha256 = "6e38f6a6e6c3cd958427f3468e6ace20c6ad78c34a447b02dd7fae50d51ca313" },
             { path = "development/epics/epic-43-own-evidence-store/findings/SYNTHESIS.md", sha256 = "b14b5006d236f1cf55d8843f0fbbcf392aa99e3b298bf713afc51ad1b96c5dbe" },
             { path = "development/epics/epic-43-own-evidence-store/findings/02-review.md", sha256 = "b4f165836014a21239e749a6631ed4c6a0a2e465bee858d3a27d996bc02d186b" }]
checks = [{ command = "python3 -I development/tools/plan_walk.py --strict development/epics/epic-43-own-evidence-store/epic-43-own-evidence-store.spl", by = "local" },
          { command = "hence query explain epic-43-closure-ready development/epics/epic-43-own-evidence-store/epic-43-own-evidence-store.spl", by = "local" }]
captured = []

[[claim]]
id = "handoff-reproducible"
says = "The handoff is reproducible from pinned revisions and retained evidence."
artifacts = [{ path = "development/epics/epic-43-own-evidence-store/epic-43-own-evidence-store.spl", sha256 = "477b62e7d35794b65f466eddc78c7fb2042b0c36822a12b075fe2984b42570a0" },
             { path = "development/epics/epic-43-own-evidence-store/tickets/E43-T99-finalise.md", section = "Result", sha256 = "cbd6d9c4528f113f9f51cdf935c2c781adfff88b3dfa8f2955e66ee84c6fc45a" },
             { path = "development/epics/epic-43-own-evidence-store/findings/02-review.md", sha256 = "b4f165836014a21239e749a6631ed4c6a0a2e465bee858d3a27d996bc02d186b" }]
checks = [{ command = "hence plan validate development/epics/epic-43-own-evidence-store/epic-43-own-evidence-store.spl --strict", by = "local" },
          { command = "python3 -I development/tools/plan_walk.py --no-hence --offline --strict development/epics/*/*.spl", by = "local" }]
captured = []
```
