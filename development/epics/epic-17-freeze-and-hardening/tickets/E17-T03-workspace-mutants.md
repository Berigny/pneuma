# E17-T03 · F11.2b Mutants across the workspace

## Summary

**Role** engineer. **Target** `cargo mutants` over the workspace, with survivors killed or explained in `.cargo/mutants.toml`, and the hand-mutant list complete in `tools/hand_mutants.toml`. **Depends on** [E17-T01](E17-T01-contract-freeze-gate-d.md).

## Tasks

1. Run `cargo mutants` over the workspace.
2. Kill each survivor with a test, or explain it in `.cargo/mutants.toml`.
3. Complete the hand-mutant list for rule text, and run it.
4. Record the run and its counts in the "Mutants" section of each crate contract.

## Acceptance criteria

- [ ] RULE-17-05. Zero unexplained mutants across the workspace.
- [ ] RULE-17-05. Every hand mutant fails its case.
- [ ] RULE-17-01. CI is green, and a run of the mutants workflow started by hand agrees.

## Verification

From the repository root, at the revision under check:

```sh
cargo mutants --workspace
python3 -B tools/hand_mutants.py --check
python3 -B tools/hand_mutants.py
```

Record the revision, the results and the CI run on GitHub Actions in the Result. Then, on the owner's Mac, from the repository root: `HENCE_AGENT=engineer hence task complete workspace-mutants development/epics/epic-17-freeze-and-hardening/epic-17-freeze-and-hardening.spl --agent engineer`.

## Notes

Step F11.2b in [foundation-steps.json](../../../../docs/foundation-steps.json). Question 22's default ([foundation 12](../../../../docs/foundation.md#12-open-questions-for-the-owner)): cargo-mutants per crate before it lands, survivors killed or explained in `.cargo/mutants.toml`, the workspace run and `--in-diff` on pull requests, and a hand list for rule text. The owner chose on 2026-12-09 to start the workspace run by hand, at the end of each milestone, rather than nightly ([decisions](../../../../docs/decisions.md)).

The mutants workflow is section 4 of the [CI contract](../../../../docs/contracts/ci.md#4-the-mutants-workflow), and the hand list and its runner are section 5.

## Result

Pending. Ticket verification not run.
