# E23-T04 · Ship licence notices with the binary

## Summary

**Role** engineer. **Target** the licence notices of every dependency, collected by `cargo-about` 0.9.3, and the repository's `LICENSE` and `NOTICE`, which carry CER's notice, shipped with the binary. **Depends on** [E23-T01](E23-T01-app-binary.md).

## Tasks

1. Add `cargo-about` 0.9.3 with a template, and collect the notices of every dependency in the tree.
2. Add the repository's `LICENSE` and `NOTICE`, unchanged: `NOTICE` carries CER's notice for the evidence store (Epic 43).
3. Ship the collected file with the binary, and fail the build if a dependency has no notice.
4. Check that the notices match the `deny.toml` licence list.

## Acceptance criteria

- [ ] RULE-23-05. Every notice ships with the binary.
- [ ] RULE-23-05. A dependency without a notice fails the build.
- [ ] RULE-23-05. The repository's `LICENSE` and `NOTICE` ship unchanged.

## Verification

On the owner's Mac, from the repository root:

```sh
cargo about --version
cargo +1.89.0 deny --locked check licenses
cargo build --locked --release -p pneuma-app
```

Record where the notices sit beside the binary. Then `HENCE_AGENT=engineer hence task complete licence-notices development/epics/epic-23-app-and-ingester/epic-23-app-and-ingester.spl --agent engineer`.

## Notes

"Third-party licence notices (`cargo-about` 0.9.3)" in [foundation 11](../../../../docs/foundation.md#11-deferred).

The README and `docs/decisions.md` say any binary pneuma ships carries CER's `LICENSE` and `NOTICE` and the licence notices of every other dependency (`7da99aa`, in main since 2026-12-07). Since Epic 43 the store's code is the app's own, and the repository's `NOTICE` carries CER's notice.

The similarity model's licence notice is added with the model in [E28-T01](../../epic-28-similarity-runtime/tickets/E28-T01-model-runtime.md).

## Result

Pending. Ticket verification not run.
