# E60-T03 · Check subject, relationship and time before serving a hit

## Record

```record
trace = "ticket-walk/0"
subject = "task:corroboration"
context = "epic-60"
goal = "E60-T01 and E59-T03. Test more than a name match on questions that may have no answer."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-60-03"
says = "In an isolated reader, test each requested subject, predicate and period against supported, in-scope sources at the cut. Withhold on missing evidence or unresolved conflict. Measure prevented errors, lost hits, stale versions and disclosures on new scripts without dropping common words from matching."
artifacts = [
  { path = "spikes/assistant-eval/tests/corroboration.rs" },
  { path = "spikes/assistant-eval/tests/corroboration/scripts.rs" },
  { path = "spikes/lasting-facts/tests/harness/mod.rs" },
  { path = "docs/decisions.md", section = "Which sources can support a lasting fact" },
  { path = ".github/workflows/ci.yml" },
  { path = "development/epics/epic-60-retention-and-abstention/findings/03-corroboration.md" }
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

- [ ] RULE-60-03. In an isolated reader, test each requested subject, predicate and period against supported, in-scope sources at the cut. Withhold on missing evidence or unresolved conflict. Measure prevented errors, lost hits, stale versions and disclosures on new scripts without dropping common words from matching.

## Verification

```sh
hence query explain ready-corroboration development/epics/epic-60-retention-and-abstention/epic-60-retention-and-abstention.spl
cargo test --locked --manifest-path spikes/assistant-eval/Cargo.toml --test corroboration
```

Use the [ticket procedure](../../../INITIATION.md). Check readiness before starting. Cite named cases from a passing CI run at the pin. Keep local measurements under `checks`.

## Result

On the candidate over `7d50446`, Hence 0.7.0 derived `ready-corroboration`. Six local tests passed. The [paired comparison](../findings/03-corroboration.md) found 52 prevented false responses and zero lost exact hits on the harder scripts with dated support. The 26 questions without lexical matches still failed. A separate second-assertion requirement lost 50 hits. The typed questions, provenance, dates, aliases and external witnesses are scripted. The prompt replay defect remains. No product rule changes. Reopen for a changed pairing, false admission, lost source check, future input or changed policy.
