# E01-T99 · Finalise and hand off

## Summary

**Role** reviewer. **Target** the epic contract, the claim register and the evidence at the checked revision. **Depends on** [E01-T02](E01-T02-vector-layout.md), [E01-T04](E01-T04-scan-guards.md), [E01-T05](E01-T05-no-network-and-mutants.md) and [E01-T06](E01-T06-toolchain-pin.md).

## Tasks

1. Check each RULE-01 condition against the CI contract, the scan crate contract, the spike note's section 9 and the ticket Results.
2. Check that CI ran its ten jobs green at the pin: run 47652809240 at `09fab93` and run 47816222469 at `7da99aa`.
3. Check the F0 review's fixes, `5ab41ff` to `09fab93`, as ci.md and scan.md record them.
4. Review CLAIM-01-01 to CLAIM-01-04 against the findings and record each disposition.
5. On the owner's Mac, record the facts with Hence and validate the plan.

## Acceptance criteria

- [ ] RULE-01-01 to RULE-01-08. Every F0 guard fails its planted fixture while the repository passes, and CI runs its ten jobs green at the pinned toolchain.
- [ ] The reviewer records the evidence supporting the contract and the disposition of each claim.
- [ ] The handoff is reproducible from pinned revisions and retained evidence.

## Verification

On the owner's Mac, from the repository root:

```sh
P=development/epics/epic-01-guards-and-plumbing/epic-01-guards-and-plumbing.spl
hence --version
hence task assert '(given contract-rules-hold)' "$P" --agent reviewer --task finalise
hence task assert '(given review-evidence-recorded)' "$P" --agent reviewer --task finalise
for n in 01 02 03 04; do hence task assert "(given claim-01-$n-reviewed)" "$P" --agent reviewer --task finalise; done
HENCE_AGENT=reviewer hence task complete finalise "$P" --agent reviewer
hence plan validate "$P" --strict
hence plan board "$P"
hence query explain epic-01-closure-ready "$P"
```

[backfill.md](../../../backfill.md) runs these once, after completing the engineer tasks. Record `hence --version` here: Hence is in beta.

## Notes

The [findings synthesis](../findings/SYNTHESIS.md) and the [claim register](../claim-register.yaml) hold the evidence. The [contract](../epic-01.contract.yaml) lists the rules.

Handoffs are whole-epic: Epics 02, 03, 04 and 07 each assert `epic-01-handoff-accepted` once this ticket is accepted.

## Result

**Done.** The F0 review's fixes, `5ab41ff` to `09fab93`, were checked and recorded on 2026-12-06 in the crate contracts ci.md ("For the F0 review's fixes") and scan.md (its cargo-mutants runs).

- CI on GitHub Actions: run 47652809240 at `09fab93` passed all ten jobs; run 47653169088 showed that a failing `stable` job leaves the run passing; run 47816222469 at `7da99aa`, on origin/main, passed 10 of 10.
- Claims: CLAIM-01-01 to CLAIM-01-04 are supported by findings 02 to 04, and no overturn condition is recorded.
- Checked revisions: `09fab93e12e4b15717346e1f998b75ff4717f042` for F0, and `7da99aa15c57859246785294f5f32b70bf6aadee` on origin/main for run 47816222469.
- Beside F0: the licence, decided on 2026-12-07 in `493f83c`, has been in main since that day, with CI green at `7da99aa` (run 47816222469). The merge `7af4f68` brought it into the F3 work, and CI run 48001745889 there passed 10 of 10 jobs ([finding 05](../findings/05-defaults-and-licence.md)).

Hence: not yet recorded; see [../../../backfill.md](../../../backfill.md).

## Record

Baseline added 2026-12-12 by [E42-T08](../../epic-42-plan-with-own-logic/tickets/E42-T08-baseline-built-code.md): the epic's rules pinned at `7da99aa`, the commit the Result names, with the jobs of CI run 47816222469 that passed there. The Result above is unchanged. Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)).

```record
trace = "ticket-walk/0"
subject = "task:finalise"
context = "epic-01"
goal = "Guards and plumbing: every guard fails its planted fixture while the repository passes."
commit = "7da99aa15c57859246785294f5f32b70bf6aadee"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-01-01"
says = "Each step closed with CI green and every generator's --check passing."
artifacts = [{ path = "tools/check_vectors.py", sha256 = "416ecbcfc4e363b679be0857462d05a69b194fe1215e3768ade7f2cb8884e76a" }, { path = "tools/vectors.toml", sha256 = "f133564f731906e3beb276ad4c59ccd967dffc77b3ddb815d5cd6fb81771611b" }]
captured = [{ run = "47816222469", job = "rust" }, { run = "47816222469", job = "vectors" }]

[[claim]]
id = "rule-01-01-mutants"
says = "Zero unexplained mutants in the crates the epic touched. Mutants run in the mutants workflow, not in ci.yml, so no ci.yml run covers this."
artifacts = [{ path = "tools/hand_mutants.toml", sha256 = "64a74c548edea5476b6862483f74d3f37b754ffbbf58d8749717d94329cc2744" }]

[[claim]]
id = "rule-01-02"
says = "No library code in F0; every guard is proved on a planted fixture that fails while the repository passes."
artifacts = [{ path = "crates/pneuma-scan/tests/leak.rs", sha256 = "f7c845652721f539739be712efc065d1b907830914ff850e7d553a3b972c4feb" }, { path = "crates/pneuma-scan/tests/primes.rs", sha256 = "b0973f919d65971238312ff859408a5da9ec19d2b063a2cca1bcca0f0a7f2f86" }, { path = "crates/pneuma-scan/tests/deletes.rs", sha256 = "691c3a3b0e22cfe4fd870541dcceff0e00af61c0a5d9c708241a09b1b468f9e7" }, { path = "crates/pneuma-scan/tests/purity.rs", sha256 = "6a53a5ddc1a444a3c1f97980e754b0e6563720387887398de5c5d983bc802bf5" }]
captured = [{ run = "47816222469", job = "rust" }, { run = "47816222469", job = "scan" }]

[[claim]]
id = "rule-01-03"
says = "The spike's release tests and vector files are kept as they were."
artifacts = [{ path = "tools/make_codes_walks_vectors.py", sha256 = "b47fa0e30150a1d318ccf1cc32cea6f72164ae1bf1de88d01877ba2ee569767b" }]
captured = [{ run = "47816222469", job = "rust" }, { run = "47816222469", job = "vectors" }, { run = "47816222469", job = "macos" }]

[[claim]]
id = "rule-01-04"
says = "Every folder under spikes/vectors has one generator; an unclaimed folder fails."
artifacts = [{ path = "tools/vectors.toml", sha256 = "f133564f731906e3beb276ad4c59ccd967dffc77b3ddb815d5cd6fb81771611b" }, { path = "tools/check_vectors.py", sha256 = "416ecbcfc4e363b679be0857462d05a69b194fe1215e3768ade7f2cb8884e76a" }]
captured = [{ run = "47816222469", job = "vectors" }]

[[claim]]
id = "rule-01-05"
says = "Internal terms and model names are refused in tracked files and commit messages."
artifacts = [{ path = "crates/pneuma-scan/tests/leak.rs", sha256 = "f7c845652721f539739be712efc065d1b907830914ff850e7d553a3b972c4feb" }, { path = "crates/pneuma-scan/tests/names_and_commits.rs", sha256 = "b5247741321ad83a092e86cd22b587c550e19c2cf40352b8ae74363b4c508f2f" }, { path = "docs/contracts/scan.md", section = "6. Commit messages", sha256 = "14ec78ff72beb80c012b3875b61e5fa14ed95970addd70c249e5af59cbf05cd8" }]
captured = [{ run = "47816222469", job = "scan" }, { run = "47816222469", job = "rust" }]

[[claim]]
id = "rule-01-06"
says = "Word-to-prime maps, unmarked removals and impure crates are refused."
artifacts = [{ path = "crates/pneuma-scan/tests/primes.rs", sha256 = "b0973f919d65971238312ff859408a5da9ec19d2b063a2cca1bcca0f0a7f2f86" }, { path = "crates/pneuma-scan/tests/deletes.rs", sha256 = "691c3a3b0e22cfe4fd870541dcceff0e00af61c0a5d9c708241a09b1b468f9e7" }, { path = "crates/pneuma-scan/tests/purity.rs", sha256 = "6a53a5ddc1a444a3c1f97980e754b0e6563720387887398de5c5d983bc802bf5" }]
captured = [{ run = "47816222469", job = "scan" }, { run = "47816222469", job = "purity" }]

[[claim]]
id = "rule-01-07"
says = "Release tests run with no network after a canary that fails to connect."
artifacts = [{ path = ".github/workflows/ci.yml", sha256 = "cdc3e8e06aef4ca08635225e040f75e9631f17383309baea6342cc95431fe147" }, { path = "crates/pneuma-scan/tests/workflows.rs", sha256 = "d74cf35c2e5fa2fcad5ffa313cea0ebabc65981da3cab9fe4460b33611416b1a" }]
captured = [{ run = "47816222469", job = "no-network" }]

[[claim]]
id = "rule-01-08"
says = "The toolchain and its Unicode version are pinned and checked first in pinned jobs."
artifacts = [{ path = "rust-toolchain.toml", sha256 = "30f620bf8acb906417a0ab713ed5ff94c509ee075aef720cca10bd98f5c5b5fc" }, { path = "tools/toolchain.py", sha256 = "a15763b290f1c913500964a713865de066fe3e5c0a360042aad50d783f8771ab" }]
captured = [{ run = "47816222469", job = "rust" }]
```
