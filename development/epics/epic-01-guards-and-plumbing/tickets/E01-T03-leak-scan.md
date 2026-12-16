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

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). Written after the ticket closed, by [E42-T06](../../epic-42-plan-with-own-logic/tickets/E42-T06-backfill-records.md): pinned at `7da99aa`, the commit every Result of Epics 01 to 03 names, and citing the jobs of CI run 47816222469 that ran there.

```record
trace = "ticket-walk/0"
subject = "task:leak-scan"
context = "epic-01"
goal = "The leak scan refuses internal terms and model names in files and commit messages while the repository passes."
commit = "7da99aa15c57859246785294f5f32b70bf6aadee"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-01-05-repository-passes"
says = "The repository passes, and every lexicon term's fixture fails."
artifacts = [{ path = "crates/pneuma-scan/tests/leak.rs", sha256 = "f7c845652721f539739be712efc065d1b907830914ff850e7d553a3b972c4feb" }, { path = "docs/contracts/scan.md", section = "1. The lexicon", sha256 = "6155551f93e3a275fdc884679717c91b2c7fe58afb072e5c56f969454e286085" }]
checks = [{ command = "cargo test --locked -p pneuma-scan", by = "local" }, { command = "cargo run --locked -p pneuma-scan -- leak", by = "local" }]
captured = [{ run = "47816222469", job = "rust" }, { run = "47816222469", job = "scan" }]

[[claim]]
id = "rule-01-05-ordinary-words"
says = "Each ordinary word passes in prose and fails as a declared identifier."
artifacts = [{ path = "crates/pneuma-scan/tests/declared.rs", sha256 = "d010a233aabf3900b050e41bc92183d4b52efb0ce45a15fab227e5748c3ea1cb" }, { path = "docs/contracts/scan.md", section = "3. Ordinary words", sha256 = "4ea2eb37b835568e243769425184ca2fa108508b1484b95962a879cb146135d0" }]
checks = [{ command = "cargo test --locked -p pneuma-scan", by = "local" }]
captured = [{ run = "47816222469", job = "rust" }]

[[claim]]
id = "rule-01-05-lists"
says = "An empty lexicon and non-UTF-8 files fail. An allow or ordinary entry without a reason fails."
artifacts = [{ path = "crates/pneuma-scan/tests/lexicon.rs", sha256 = "1b19bee05e8825ef92aa7187cf9d9bc45d55f0c77903fecf9de9fee78445b435" }, { path = "crates/pneuma-scan/tests/lists.rs", sha256 = "e901086954864bd0a50a7cda59934c187c24c40e268a748951c053effd6ec609" }, { path = "docs/contracts/scan.md", section = "4. The lists", sha256 = "ce2d1327d851c94ebcedafed9e2a60bc3d19467ec77e20e7e9bc429b03d5b96c" }]
checks = [{ command = "cargo test --locked -p pneuma-scan", by = "local" }]
captured = [{ run = "47816222469", job = "rust" }]

[[claim]]
id = "rule-01-05-no-line-text"
says = "Findings never contain line text."
artifacts = [{ path = "crates/pneuma-scan/tests/run.rs", sha256 = "7740c61fcbca58df7d24fa1156eb693acb8920f9cb5e061ed4ec4ebb0a181159" }, { path = "docs/contracts/scan.md", section = "7. Files and a run", sha256 = "b14209bfc6246bcd0b303053753bf459dd8eeecfcf76a696062ef09be84b74ed" }]
checks = [{ command = "cargo test --locked -p pneuma-scan", by = "local" }]
captured = [{ run = "47816222469", job = "rust" }]

[[claim]]
id = "rule-01-01-mutants"
says = "Zero unexplained mutants, and the scan job is green."
artifacts = [{ path = "docs/contracts/scan.md", section = "cargo-mutants", sha256 = "3d297fbde9c54f6b3b8c4eb114a87d22359fc95ce6dccc73315f39c6f349c08a" }]
checks = [{ command = "cargo mutants -p pneuma-scan", by = "local" }]
captured = []
```
