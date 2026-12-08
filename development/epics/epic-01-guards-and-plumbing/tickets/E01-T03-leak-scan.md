# E01-T03 · F0.3 pneuma-scan: leak scan with ordinary words, model-name scan and commit scan

## Summary

**Role** engineer. **Target** `crates/pneuma-scan` (library and binary), `scan/allow.toml`, `scan/ordinary.toml`, `scan/names.toml` and the `scan` job. **Depends on** [E01-T01](E01-T01-workspace-manifest.md).

## Tasks

1. Read the lexicon at run time from design section 2: ranges expand, matching is case-sensitive on letter boundaries, and a term that begins one of its aliases passes when the whole alias follows.
2. Exempt code spans that name a file or an id, and section 2 itself.
3. Load `scan/allow.toml` (path, line pattern, reason) and `scan/ordinary.toml` (words allowed in prose and refused as declared names, each with a reason).
4. Match `scan/names.toml`'s SHA-256 hashes of lowercased model names against words and adjacent word pairs.
5. Add the `commits` subcommand, which reads messages on stdin, and the `scan` job over tracked text files and the push or pull request range.

## Acceptance criteria

- [ ] RULE-01-05. The repository passes, and every lexicon term's fixture fails.
- [ ] RULE-01-05. Each ordinary word passes in prose and fails as a declared identifier.
- [ ] RULE-01-05. An empty lexicon and non-UTF-8 files fail. An allow or ordinary entry without a reason fails.
- [ ] RULE-01-05. Findings never contain line text.
- [ ] RULE-01-01. Zero unexplained mutants, and the `scan` job is green.

## Verification

From the repository root, at the revision under check:

```sh
cargo test --locked -p pneuma-scan
cargo run --locked -p pneuma-scan -- leak
git log --format='%H%n%B%x00' | cargo run --locked -p pneuma-scan -- commits
cargo mutants -p pneuma-scan
```

## Notes

Step F0.3 in [foundation-steps.json](../../../../docs/foundation-steps.json). The [scan crate contract](../../../../docs/contracts/scan.md), sections 1 to 8, gives the rules; its cases S3, S6, S13, S14, S18, S19, S27 and S29 hold the acceptance.

[AGENTS.md](../../../../AGENTS.md), "Words" and "Commits", is the rule the scan enforces.

## Result

**Done** on 2026-12-06 and pushed.

- Commits `7d21d4b`, `1805667` and `f0e0fd7`.
- scan.md records cargo-mutants over the whole crate: 538 mutants, 1 excluded as equivalent, 464 caught, 73 unviable, none missed and none timed out.
- The F0 review changed the trailer, code-span and model-name rules (`5ab41ff`, `85aa6a1`, `cef35d0`); [E01-T99](E01-T99-finalise.md) holds the review.
- CI on GitHub Actions: run 47652809240 at `09fab93` passed all ten jobs, and run 47816222469 at `7da99aa`, on origin/main, passed 10 of 10.

Hence: not yet recorded; see [../../../backfill.md](../../../backfill.md).
