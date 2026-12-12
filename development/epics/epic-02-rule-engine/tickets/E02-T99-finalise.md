# E02-T99 · Finalise and hand off

## Summary

**Role** reviewer. **Target** the epic contract, the claim register, gate A and the evidence at the checked revision. **Depends on** [E02-T06](E02-T06-draft-rule-sets-and-gate-a.md).

## Tasks

1. Check each RULE-02 condition against the reason crate contract, the ticket Results and CI.
2. Check the F1 review's fixes, `53f424a` to `f29dd14`, as reason.md records them.
3. Check gate A and its five rechecks in `docs/decisions.md`, and record its result.
4. Review CLAIM-02-01 to CLAIM-02-03 against the findings and record each disposition.
5. On the owner's Mac, record the facts with Hence and validate the plan.

## Acceptance criteria

- [ ] RULE-02-01 to RULE-02-07. The rule engine passes X1-X22, the 2,000 random cases and its properties in Rust and Python, and gate A is recorded in docs/decisions.md.
- [ ] RULE-02-08. Gate A holds, recorded 2026-12-06 and rechecked through `2eb0ba7` on 2026-12-07. Gate A's result is recorded in docs/decisions.md.
- [ ] The reviewer records the evidence supporting the contract and the disposition of each claim.
- [ ] The handoff is reproducible from pinned revisions and retained evidence.

## Verification

On the owner's Mac, from the repository root:

```sh
P=development/epics/epic-02-rule-engine/epic-02-rule-engine.spl
hence --version
hence task assert '(given gate-a-recorded)' "$P" --agent reviewer --task finalise
hence task assert '(given contract-rules-hold)' "$P" --agent reviewer --task finalise
hence task assert '(given review-evidence-recorded)' "$P" --agent reviewer --task finalise
for n in 01 02 03; do hence task assert "(given claim-02-$n-reviewed)" "$P" --agent reviewer --task finalise; done
HENCE_AGENT=reviewer hence task complete finalise "$P" --agent reviewer
hence plan validate "$P" --strict
hence query explain epic-02-closure-ready "$P"
```

[backfill.md](../../../backfill.md) runs these once, after completing the engineer tasks. Record `hence --version` here: Hence is in beta.

## Notes

The [findings synthesis](../findings/SYNTHESIS.md) and the [claim register](../claim-register.yaml) hold the evidence; [finding 01](../findings/01-gate-a-holds.md) holds gate A.

Handoffs are whole-epic: Epic 05 asserts `epic-02-handoff-accepted` once this ticket is accepted.

## Result

**Done.** The F1 review's fixes, `53f424a` to `f29dd14`, are recorded in the reason crate contract: cargo-mutants over the lines they change tested 54 mutants and missed none.

- Gate A holds: recorded on 2026-12-06 in `0b5ac5d` and rechecked after five independent audits, the last in `2eb0ba7` on 2026-12-07. Design 9 needs no amendment.
- Claims: CLAIM-02-01 to CLAIM-02-03 are supported by findings 01 to 03, and no overturn condition is recorded.
- One property of foundation 5.2 is narrowed by reading 17 ([finding 02](../findings/02-outranking-property.md)).
- Checked revisions: `2eb0ba7e8be4366bcaa0d8edce484b7d6e23a4ed` for gate A, and `7da99aa15c57859246785294f5f32b70bf6aadee` on origin/main, whose run 47816222469 passed 10 of 10 jobs.

Hence: not yet recorded; see [../../../backfill.md](../../../backfill.md).

## Record

Baseline added 2026-12-12 by [E42-T08](../../epic-42-plan-with-own-logic/tickets/E42-T08-baseline-built-code.md): the epic's rules pinned at `7da99aa`, the commit the Result names, with the jobs of CI run 47816222469 that passed there. The Result above is unchanged. Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)).

```record
trace = "ticket-walk/0"
subject = "task:finalise"
context = "epic-02"
goal = "The rule engine: contract, reference, vectors and crate agree, with gate A recorded."
commit = "7da99aa15c57859246785294f5f32b70bf6aadee"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-02-01"
says = "Each step closed with CI green and the reason generator's --check passing."
artifacts = [{ path = "tools/make_reason_vectors.py", sha256 = "8bedd10e7019062a1533c2e78454a08911d1d26e0db7d78d0f5b8e32d7fb438e" }]
captured = [{ run = "47816222469", job = "rust" }, { run = "47816222469", job = "vectors" }]

[[claim]]
id = "rule-02-01-mutants"
says = "Zero unexplained mutants in the crates the epic touched. Mutants run in the mutants workflow, not in ci.yml, so no ci.yml run covers this."
artifacts = [{ path = "tools/hand_mutants.toml", sha256 = "64a74c548edea5476b6862483f74d3f37b754ffbbf58d8749717d94329cc2744" }]

[[claim]]
id = "rule-02-02"
says = "The reason contract and vectors come from the independent Python reference, and the crate passes them."
artifacts = [{ path = "docs/contracts/reason.md", sha256 = "7608ab183804f891f92eb0342966c8359e0aa049a9fad0145acd8abcc2d01bfa" }, { path = "tools/ref/reason.py", sha256 = "4d267b99616dfb28fcc598da22aef2be4eb223bcb36b67542d89487f98f151db" }, { path = "crates/pneuma-rules/tests/vectors.rs", sha256 = "39be162b9898f393937610b4a1e3fa40af43d2bcc9891a359aef0c50e3bb643d" }]
captured = [{ run = "47816222469", job = "vectors" }, { run = "47816222469", job = "rust" }]

[[claim]]
id = "rule-02-03"
says = "Conclusions do not depend on rule or fact order."
artifacts = [{ path = "crates/pneuma-rules/tests/props.rs", sha256 = "b5937591ad6baabcdeedd35b543604270cc5ac9ca7f7957de1fec2c3a4e1c9ad" }, { path = "crates/pneuma-rules/tests/random.rs", sha256 = "d171ee887297c0398fbbbc6169ec4720807e60edebb2dd86785310bac5f93646" }]
captured = [{ run = "47816222469", job = "rust" }]

[[claim]]
id = "rule-02-04"
says = "A rule set whose counted conclusion rests on inferred facts alone is refused with its lint."
artifacts = [{ path = "crates/pneuma-rules/src/check.rs", sha256 = "2b860c3ddc60a62365f248d0163e6726024a05be8cfe156bd441f9c358e7c18a" }, { path = "crates/pneuma-rules/tests/vectors.rs", sha256 = "39be162b9898f393937610b4a1e3fa40af43d2bcc9891a359aef0c50e3bb643d" }]
captured = [{ run = "47816222469", job = "rust" }]

[[claim]]
id = "rule-02-05"
says = "Rule sets hash canonically: formatting and order never change the hash, any parameter does."
artifacts = [{ path = "crates/pneuma-rules/src/hash.rs", sha256 = "5516d28db7d24b5d413df00fbcf199c8dafbcb1f6817ab4c4c495eb6d18f4b62" }]
captured = [{ run = "47816222469", job = "rust" }, { run = "47816222469", job = "vectors" }]

[[claim]]
id = "rule-02-06"
says = "A run past a limit ends with an error and no conclusions; why-not is a view of the trace."
artifacts = [{ path = "crates/pneuma-rules/src/run.rs", sha256 = "bf01ee6e81c5b8123b8c3e16e390a86d2ed8b479ff5ccc4fdbfff3ca28792452" }, { path = "crates/pneuma-rules/src/why.rs", sha256 = "d4691546e64dce0e4e380ea30a4a5213a2d16b379a82fe641ce300b51c9e951d" }]
captured = [{ run = "47816222469", job = "rust" }]

[[claim]]
id = "rule-02-07"
says = "pneuma-rules is free of evidence crates."
artifacts = [{ path = "crates/pneuma-rules/Cargo.toml", sha256 = "a1810e9fdd200f000ffe15f50e72884f2fe877253b2789ae554019011c8adfd0" }]
captured = [{ run = "47816222469", job = "purity" }]

[[claim]]
id = "rule-02-08"
says = "Gate A is recorded: each first-slice decision is a rule set that passes the checker, removal and shuffle."
artifacts = [{ path = "docs/decisions.md", section = "Gate A", sha256 = "c154cdcb3ccdecddfe0ef7a7a1417679de7739434280f6f8193de219493a4395" }, { path = "crates/pneuma-rules/tests/shipped.rs", sha256 = "4f81e46959e0bbc637a191094f89ae66c9bea165e166293f52eb50276a28172e" }]
captured = [{ run = "47816222469", job = "rust" }, { run = "47816222469", job = "scan" }]
```
