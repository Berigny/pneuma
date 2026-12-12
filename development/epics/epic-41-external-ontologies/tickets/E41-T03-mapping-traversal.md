# E41-T03 · Write mapping traversal and projection in the reference

## Summary

**Role** engineer. **Target** a Python reference that turns a pinned mapping set into rule text and support, and vectors that fix every traversal case. **Depends on** [E41-T02](E41-T02-ontology-contract.md). Uses the status reference of [E34-T08](../../epic-34-kinds/tickets/E34-T08-subject-status-reference.md) when it is there.

[Finding 01](../findings/01-federation-review.md), X04, X05 and X08.

## Tasks

1. Add `tools/ref/ontology.py`. From a mapping set and a projection, derive the rules a kind profile adds:
   - exact, or narrower read from the local term to the external one, with a curated and reviewed mapping: a **fixed** rule over the mapping's assertion;
   - the same, with the mapping not yet reviewed: a **default** rule, overturned by the mapping's retraction or a new module version;
   - broader read downward, the reverse of a narrower mapping, a related match, or any mapping justified by lexical or similarity matching: **no rule**, and the mapping is recorded as a proposal only;
   - a projection with a declared loss: no support for a claim that needs what was lost.
2. Never read `confidence`. Store it as text.
3. Add `tools/make_ontology_vectors.py` writing `spikes/vectors/ontology/`, and claim the folder in `tools/vectors.toml`. Cover each rule above, a retracted mapping restoring the earlier status, a module version change, and an assertion placed at a node and then moved.
4. Check every generated rule set with the reference checker and with `pneuma_rules::check` in a `pneuma-rules` test.

## Acceptance criteria

- [x] RULE-41-02. No vector gives a claim more support than its mapping's direction and status allow. A reverse, related or similarity-justified traversal supports nothing.
- [x] No generated rule or fact holds a decimal fraction, and no projection names a lattice prime or code.
- [x] `python3 tools/check_vectors.py` and `cargo test -p pneuma-rules --release` pass.

## Verification

```sh
python3 tools/check_vectors.py
python3 -B -m unittest discover -s tools/ref/tests -t tools -v
cargo test -p pneuma-rules --release
cargo run -p pneuma-scan -- primes
HENCE_AGENT=engineer hence task complete mapping-traversal development/epics/epic-41-external-ontologies/epic-41-external-ontologies.spl --agent engineer
```

## Result

Completed on 2026-12-12, on `0f87cbc` with the changes uncommitted.

- `tools/ref/ontology.py`: `traverse` gives each row the first matching verdict of contract §3.2; `rule_set` and `toml_lines` write the rule text a mapping set adds (fixed over `mapping_reviewed`, default over `mapping_curated` with a `mapping_disputed` overturn condition).
- `tools/make_ontology_vectors.py` writes `spikes/vectors/ontology/`, claimed in `tools/vectors.toml`. `mappings.json` has 14 cases (N1–N13): reverse, related, lexical and similarity rows give no rule; an unreviewed row is defeated by a dispute; a retracted row's support returns when restored; an earlier module and a declared loss give no rule. The generator asserts every generated set passes the rule checker with no lint and that no rule text holds a confidence.
- `crates/pneuma-rules/tests/ontology.rs` loads every generated set, finds no lint with `pneuma_rules::check`, and holds in Rust what the reference holds on all 11 mapping runs and 6 report runs.
- `tools/ref/tests/test_ontology.py` (8 tests) and the manifest test, which now lists the ontology folder.
- Checks: `make_ontology_vectors.py --check` matches; `check_vectors.py` reports 9 generators pass; `cargo test -p pneuma-rules --release --test ontology` 3 passed; `cargo clippy -p pneuma-rules --all-targets -D warnings` and `cargo fmt --check` clean; `pneuma-scan primes` and `leak` no findings.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)).

```record
trace = "ticket-walk/0"
subject = "task:mapping-traversal"
context = "epic-41"
goal = "Mapping traversal gives support only where a mapping's direction and review allow."
commit = "0808b924b8d7caae2ffe2c9a0d5b0ac1b7f18b73"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-41-02"
says = "No vector gives a claim more support than its mapping's direction and status allow; reverse, related and similarity-justified rows support nothing."
artifacts = [{ path = "tools/ref/ontology.py", sha256 = "76eb1acd6bd525f5da9346d38cfdda43ba4609f38e3ba3661533fd3c9cb5c79f" }, { path = "tools/make_ontology_vectors.py", sha256 = "0633ea4e1cf5772f9f065b09bda080207a1c7477c3cdac30ae7d1f49015b4974" }, { path = "spikes/vectors/ontology/mappings.json", sha256 = "e156098b98b2311fd52cfe47ed32057a92895ef1091a7b1ab9170751583c5c1b" }]
captured = [{ run = "48923717666", job = "vectors" }]
checks = [{ command = "python3 -B tools/make_ontology_vectors.py --check", by = "local" }]

[[claim]]
id = "no-fraction-no-prime"
says = "No generated rule or fact holds a decimal fraction, and no projection names a lattice prime or code."
artifacts = [{ path = "spikes/vectors/ontology/projections.json", sha256 = "03936438b9d9f298f8a51ce571079fb4bca3fc0532364a55aadd8ee401a0c1a3" }, { path = "spikes/vectors/ontology/mappings.json", sha256 = "e156098b98b2311fd52cfe47ed32057a92895ef1091a7b1ab9170751583c5c1b" }]
captured = [{ run = "48923717666", job = "scan" }, { run = "48923717666", job = "vectors" }]
checks = [{ command = "cargo run -p pneuma-scan -- primes", by = "local" }]

[[claim]]
id = "rust-agrees"
says = "Every generated set passes pneuma_rules::check and holds in Rust what the reference holds."
artifacts = [{ path = "crates/pneuma-rules/tests/ontology.rs", sha256 = "5501a2e8ec12026c07bcc550c35df8fae494f6a98b525915908d248c74fbd482" }, { path = "tools/vectors.toml", sha256 = "1069739f35563991a2f01702379c37d98bd7e6296a4fdc243f7d353208399300" }]
captured = [{ run = "48923717666", job = "rust" }]
checks = [{ command = "cargo test -p pneuma-rules --release --test ontology", by = "local" }]
```
