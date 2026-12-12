# E03-T99 · Finalise and hand off

## Summary

**Role** reviewer. **Target** the epic contract, the claim register and the evidence at the checked revision. **Depends on** [E03-T03](E03-T03-node-cross-check.md) and [E03-T05](E03-T05-grade-crate.md).

## Tasks

1. Check each RULE-03 condition against the profile and grades crate contracts, the CI contract and the ticket Results.
2. Check the F2 review's fixes and verify round, `fb8c6cd` to `fb6806b`, and `40f663d`, in the git log.
3. Review CLAIM-03-01 and CLAIM-03-02 against the findings and record each disposition.
4. On the owner's Mac, record the facts with Hence and validate the plan.

## Acceptance criteria

- [ ] RULE-03-01 to RULE-03-07. Profile ids and event times agree in Python, Rust and Node, and pneuma-grade passes T1-T22 with readings 1 to 8 recorded.
- [ ] The reviewer records the evidence supporting the contract and the disposition of each claim.
- [ ] The handoff is reproducible from pinned revisions and retained evidence.

## Verification

On the owner's Mac, from the repository root:

```sh
P=development/epics/epic-03-profile-and-grades/epic-03-profile-and-grades.spl
hence --version
hence task assert '(given contract-rules-hold)' "$P" --agent reviewer --task finalise
hence task assert '(given review-evidence-recorded)' "$P" --agent reviewer --task finalise
for n in 01 02; do hence task assert "(given claim-03-$n-reviewed)" "$P" --agent reviewer --task finalise; done
HENCE_AGENT=reviewer hence task complete finalise "$P" --agent reviewer
hence plan validate "$P" --strict
hence query explain epic-03-closure-ready "$P"
```

[backfill.md](../../../backfill.md) runs these once, after completing the engineer tasks. Record `hence --version` here: Hence is in beta.

## Notes

The [findings synthesis](../findings/SYNTHESIS.md) and the [claim register](../claim-register.yaml) hold the evidence.

Handoffs are whole-epic: Epics 05, 06 and 07 assert `epic-03-handoff-accepted` once this ticket is accepted.

## Result

**Done.** The F2 review is recorded only in the git log: its fixes `fb8c6cd` to `1b92b67`, the merge `68fabab` and `1728c75`, and the verify round `cc3cebf` to `fb6806b`, all on 2026-12-07 ([finding 03](../findings/03-f2-review.md)). The profile and grades crate contracts hold no review record.

- `40f663d` bumps serde_json to 1.0.157 for two advisories.
- CI on GitHub Actions: run 47816222469 at `7da99aa`, which holds all of the above, passed 10 of 10 jobs.
- Claims: CLAIM-03-01 and CLAIM-03-02 are supported by findings 01 to 03, and no overturn condition is recorded.
- Checked revisions: `fb6806b636bb1aeb1a78630da6fb69488a901fa8` for the verify round, and `7da99aa15c57859246785294f5f32b70bf6aadee` on origin/main.

Hence: not yet recorded; see [../../../backfill.md](../../../backfill.md).

## Record

Baseline added 2026-12-12 by [E42-T08](../../epic-42-plan-with-own-logic/tickets/E42-T08-baseline-built-code.md): the epic's rules pinned at `7da99aa`, the commit the Result names, with the jobs of CI run 47816222469 that passed there. The Result above is unchanged. Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)).

```record
trace = "ticket-walk/0"
subject = "task:finalise"
context = "epic-03"
goal = "Profile and grades: contracts, references, vectors and crates agree across Python, Rust and Node."
commit = "7da99aa15c57859246785294f5f32b70bf6aadee"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-03-01"
says = "Each step closed with CI green and the profile and grades generators' --check passing."
artifacts = [{ path = "tools/make_profile_vectors.py", sha256 = "38452de73c5555144be5618d0babd3b9f46000f5ea9f38f7bb6739803fde2bb5" }, { path = "tools/make_grades_vectors.py", sha256 = "cf0d5be99beb4b48a03ef725970f1260eae5c7f9da638d5a78d5e988c4ccb6b0" }]
captured = [{ run = "47816222469", job = "rust" }, { run = "47816222469", job = "vectors" }]

[[claim]]
id = "rule-03-01-mutants"
says = "Zero unexplained mutants in the crates the epic touched. Mutants run in the mutants workflow, not in ci.yml, so no ci.yml run covers this."
artifacts = [{ path = "tools/hand_mutants.toml", sha256 = "64a74c548edea5476b6862483f74d3f37b754ffbbf58d8749717d94329cc2744" }]

[[claim]]
id = "rule-03-02"
says = "The profile and grades contracts and vectors come from the independent Python reference first."
artifacts = [{ path = "docs/contracts/profile.md", sha256 = "147c6170388254bfaa2b8326354bac52077236c22627d8412ee8200f168c3a86" }, { path = "docs/contracts/grades.md", sha256 = "03f6fe29e03bf63fbf83afbc42ad13a48f565a11890709cc0fdafa032d7de05d" }, { path = "tools/ref/profile.py", sha256 = "b7f4338b47b02dbdeb7ee2bb5f3a216a01d300aa9bfefe1ebb4e75f7832de6ac" }, { path = "tools/ref/grades.py", sha256 = "04f5c3b70df80f1cb49f6c5e4e918346bb3471e55bb474b6f1c43db7cb290765" }]
captured = [{ run = "47816222469", job = "vectors" }, { run = "47816222469", job = "rust" }]

[[claim]]
id = "rule-03-03"
says = "Every number in profile data is a decimal string; wrong types are refused."
artifacts = [{ path = "crates/pneuma-profile/tests/vectors.rs", sha256 = "b22ae7c0afc1ee0a556d4d219c65cb2ca741c8d0c5415f91a09bc76debebc69c" }]
captured = [{ run = "47816222469", job = "rust" }]

[[claim]]
id = "rule-03-04"
says = "Ids equal CER's compute_id, and ids and times agree in Python, Rust and Node."
artifacts = [{ path = "crates/pneuma-profile/tests/node.rs", sha256 = "a6434b8eb8cb4bd2964435115d258b430ef68aac311491de2f1e87307d439fbf" }]
captured = [{ run = "47816222469", job = "rust" }, { run = "47816222469", job = "node" }]

[[claim]]
id = "rule-03-05"
says = "Integers and exact fractions only; no floats in pneuma-grade."
artifacts = [{ path = "crates/pneuma-grade/tests/contract.rs", sha256 = "12ade84f5d7bafd71866e8a5855d85c2da8d51fb8175b9c1d75aab199feb4fbc" }]
captured = [{ run = "47816222469", job = "rust" }, { run = "47816222469", job = "purity" }]

[[claim]]
id = "rule-03-06"
says = "The grades contract's numbers and cases hold."
artifacts = [{ path = "docs/contracts/grades.md", sha256 = "03f6fe29e03bf63fbf83afbc42ad13a48f565a11890709cc0fdafa032d7de05d" }, { path = "crates/pneuma-grade/tests/vectors.rs", sha256 = "f3e9f02c909c05ed7bde972f28020d311dc7ed0630958bcda30a37c5e7ceea3a" }]
captured = [{ run = "47816222469", job = "rust" }, { run = "47816222469", job = "vectors" }]

[[claim]]
id = "rule-03-07"
says = "The profile stays a draft until gate D; its removal seam and properties hold."
artifacts = [{ path = "crates/pneuma-profile/tests/props.rs", sha256 = "2fe524f0dd0b70f1fd47f01e401640d24a9993b91ed3ca8aab64d76b26e81eb0" }, { path = "crates/pneuma-profile/tests/api.rs", sha256 = "82f9c909bf53b27affd02829a802f4fc8125c15d36be6af99df0421c3a25fe1c" }]
captured = [{ run = "47816222469", job = "rust" }]
```
