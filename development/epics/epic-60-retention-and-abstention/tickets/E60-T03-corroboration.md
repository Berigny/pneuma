# E60-T03 · Check subject, relationship and time before serving a hit

## Record

```record
trace = "ticket-walk/0"
subject = "task:corroboration"
context = "epic-60"
goal = "E60-T01 and E59-T03. Test more than a name match on questions that may have no answer."
commit = "b3e821648e1bfea512a7bb3fb98c8bfd7a999c38"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-60-03"
says = "In an isolated reader, test each requested subject, predicate and period against supported, in-scope sources at the cut. Withhold on missing evidence or unresolved conflict. Measure prevented errors, lost hits, stale versions and disclosures on new scripts without dropping common words from matching."
artifacts = [
  { path = "spikes/assistant-eval/tests/corroboration.rs", sha256 = "6a766d81deb3fc174ce1c021dabd7a6e776796d6779809795dbef21a3126b1a0" },
  { path = "spikes/assistant-eval/tests/corroboration/scripts.rs", sha256 = "55bc46c3b5298b11ed6a87ee0b006e24955d384849a3eb125c0ed7c21efd2e60" },
  { path = "spikes/lasting-facts/tests/harness/mod.rs", sha256 = "6f8aa13263b583283b879c6f6e292cd2a23eb279ff196f189e67ede83ee6809b" },
  { path = "docs/decisions.md", section = "Which sources can support a lasting fact", sha256 = "f6eb89664494549b603d7284be749672c4c8322a52ea20e05b5211afd4747404" },
  { path = ".github/workflows/ci.yml", sha256 = "72de6ee2173037d5034ff14f45b083b49147a2e6d967c5e55d84eaa7738f08e8" },
  { path = "development/epics/epic-60-retention-and-abstention/findings/03-corroboration.md", sha256 = "263aca20e74c24ec9442417d0196babba2fc124a30d9c182c4d69c7395b5f576" }
]
captured = [
  { run = "51693363985", job = "vectors", test = "pneuma-assistant-eval::corroboration::compare_all_six_readers_on_disjoint_people_and_paired_controls", report = "1904086cae4959ad0f5ccf276f2bcd898bb0ed537322b7ac1297e5112e44252a" },
  { run = "51693363985", job = "vectors", test = "pneuma-assistant-eval::corroboration::a_copy_must_be_independent_supported_and_bound_to_the_same_assertion", report = "1904086cae4959ad0f5ccf276f2bcd898bb0ed537322b7ac1297e5112e44252a" },
  { run = "51693363985", job = "vectors", test = "pneuma-assistant-eval::corroboration::replay_checks_cut_alias_reversal_and_independent_origins", report = "1904086cae4959ad0f5ccf276f2bcd898bb0ed537322b7ac1297e5112e44252a" },
  { run = "51693363985", job = "vectors", test = "pneuma-assistant-eval::corroboration::an_unmatched_conflict_can_block_an_exact_hit_but_cannot_add_one", report = "1904086cae4959ad0f5ccf276f2bcd898bb0ed537322b7ac1297e5112e44252a" },
  { run = "51693363985", job = "vectors", test = "pneuma-assistant-eval::corroboration::fixed_readers_on_new_histories_include_a_lexical_gap_and_stale_distractors", report = "1904086cae4959ad0f5ccf276f2bcd898bb0ed537322b7ac1297e5112e44252a" },
  { run = "51693363985", job = "vectors", test = "pneuma-assistant-eval::corroboration::an_external_witness_is_a_replay_input_never_an_automatic_promotion", report = "1904086cae4959ad0f5ccf276f2bcd898bb0ed537322b7ac1297e5112e44252a" }
]
checks = [
  { command = "cargo test --locked --manifest-path spikes/assistant-eval/Cargo.toml --test corroboration", by = "local" },
  { command = "cargo clippy --locked --manifest-path spikes/assistant-eval/Cargo.toml --test corroboration -- -D warnings", by = "local" }
]
```

## Summary

**Role** engineer. **Depends on** [E60-T01](E60-T01-retrieval-diagnosis.md).

**Origin** E60-T01 and E59-T03. Test more than a name match on questions that may have no answer. Read the [contract](../epic-60.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md).

## Tasks

1. Add same-name subjects, aliases without support, missing and wrong predicates, overlapping and superseded versions, incomplete pairs and later corrections. Include similar names, dates in gaps, withdrawn and erased sources, taint, a cross-project collision, weak sources, quoted assertions, corrections and unsupported model paraphrases. Include supported controls for every refusal family.
2. Compare the plain window, ordinary recall, name-only, subject plus predicate, and full dated support. Keep the evidence checks independent of any particular model or vendor. Include independent corroboration as a separate arm. Use the same candidates and return silence on an unresolved conflict. A similarity score cannot confirm anything.
3. Freeze the policies on a development script. Report error and recall counts on previously unseen people. Include controls where the only correct answer uses a common term. Keep any rule change for an owner decision and a new version.

4. Exercise the experimental `fact-sources/0` policy in [the source decision](../../../../docs/decisions.md#which-sources-can-support-a-lasting-fact). Check witnessed prompt assertions, independent copies of pastes, explicit time-bounded aliases, grade caps and removal of any supporting record. Replay the same synthetic inputs. This cannot promote the prompt prototype or repair missing witness events in the production log.

## Acceptance criteria

- [x] RULE-60-03. In an isolated reader, test each requested subject, predicate and period against supported, in-scope sources at the cut. Withhold on missing evidence or unresolved conflict. Measure prevented errors, lost hits, stale versions and disclosures on new scripts without dropping common words from matching.

## Verification

```sh
hence query explain ready-corroboration development/epics/epic-60-retention-and-abstention/epic-60-retention-and-abstention.spl
cargo test --locked --manifest-path spikes/assistant-eval/Cargo.toml --test corroboration
```

Use the [ticket procedure](../../../INITIATION.md). Check readiness before starting. Cite named cases from a passing CI run at the pin. Keep local measurements under `checks`.

## Result

On the candidate over `7d50446`, Hence 0.7.0 derived `ready-corroboration`. Six local tests passed. The [paired comparison](../findings/03-corroboration.md) found 52 prevented false responses and zero lost exact hits on the harder scripts with dated support. The 26 questions without lexical matches still failed. A separate second-assertion requirement lost 50 hits. The typed questions, provenance, dates, aliases and external witnesses are scripted. The prompt replay defect remains. No product rule changes. Reopen for a changed pairing, false admission, lost source check, future input or changed policy.

[CI run 51693363985](https://github.com/Berigny/pneuma/actions/runs/51693363985) passed on main at b3e8216. The six named cases checked the paired scripts and their limits. The typed assertion and identity inputs remain synthetic.
