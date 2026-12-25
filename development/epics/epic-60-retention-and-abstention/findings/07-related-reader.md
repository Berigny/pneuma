# E60-T07 · Related material without inference during lookup

**Keep a small directory alongside the checked sources for further tests.** Once the caller already has a subject, a role and the current project and log head, one binary search returns separate pointers to an answer and related material. In a synthetic Windows release build, a directory for 50,000 checked statement pointers and 50,000 links took 3,400,024 bytes. The median build took 33.56 ms. The program has no third-party dependencies.

## What a reader can see

The [demo](../../../../spikes/related-reader/src/main.rs) uses the visual rules of an invented design system. It prints three searches for the visible result at position 3.

| Subject | Direct evidence | Navigation | Display |
|---|---|---|---|
| Keyboard focus | A continuous outline, source 101 | Selection, source 102 | Checked answer with a separate related item |
| Pointer hover | None | Keyboard focus, source 101 | Related material only. No claim that hovering shows the focus outline. |
| Pressed state | None | None | No match |

In the [class comparison](06-class-affinity.md), related records often occupied space on a question that required silence. Keeping navigation separate gives the caller a useful destination without granting the related record authority over a different subject. Even the label “checked answer” here assumes the upstream system has checked the complete claim and context. The reader never creates that support.

## Preparation and lookup

The [directory](../../../../spikes/related-reader/src/index.rs) takes a disposable projection of already checked synthetic inputs. Each subject is an opaque fixture identifier independent of an underlying lattice path. The role selects one of the eight positions in the subject walk. Preparation keeps the latest decision per key and per directed route at the requested project and cut. A closing decision or disagreement at the same position suppresses that entry. A stale directory refuses a request at a different project or log head. The application would have to supply those trusted values and recheck live source eligibility before exposing any text.

Build the direct rows first. Attach up to three currently available destinations in subject order after filtering, with the same role and one hop only. No link can supply the direct field. The cap is an experimental choice. A withdrawn destination disappears on rebuild without removing other roles. Tests cover both directions of input order, conflicting entries, cross-project and future rows, a closed link, a revoked target and comparison with a direct scan of all 512 keys on 64 subjects.

Queries allocate no result list, run no model or rule evaluation and open no files. The directory holds source and statement offsets. The example displays fixed, previously supplied text. All fixtures are created in memory. It writes no store format, assigns no primes and adds no tool or permission.

## Adding subjects under one foundation

The [partition test](../../../../spikes/related-reader/src/tests.rs) checks a declared inventory of 130 visual requirements on two components. Each atomic obligation has one property. Two obligations can share a source clause, for instance a button's text colour and its leading inset. The first partition has 64 siblings. Splitting inline padding into two properties gives 65, with the other 63 unchanged. Each accepted partition covers the declared inventory exactly once. A foreign claim, duplicated meaning, refinement presented beside its parent, cross-cutting class and gap fail the checks.

This exercises strict coverage on one finite inventory. It cannot prove that a new real-world definition is complete. The growth of subjects is independent of the 29 used to compare existing paths. The [design](../../../../docs/design.md) still governs all stored categories and their admission rules.

## Local measurements

Windows x64, pinned Rust 1.100.1, release executable 178,176 bytes (174 KiB). Medians of five process runs. Each subject has eight input facts and there is one directed link per fact. Each size compares 128 exact results with exhaustive inspection. The directory size includes the handle and its live boxed entries. It excludes source text, input facts, transient build maps, allocator overhead and other process memory.

| Statements | Subjects | Directory bytes | Build ms | 128 paired checks ms | Median ns per lookup | p95 ns per lookup |
|---:|---:|---:|---:|---:|---:|---:|
| 1,000 | 125 | 68,024 | 0.680 | 0.308 | 57 | 69 |
| 50,000 | 6,250 | 3,400,024 | 33.560 | 22.086 | 152 | 294 |
| 250,000 | 31,250 | 17,000,024 | 170.245 | 106.773 | 357 | 484 |

Each process measured 101 batches of 1,000 lookups per size. One in five queries addressed an absent subject. The two rightmost columns are percentiles of **batch averages** including key selection. They exclude startup, question interpretation, source verification, reading text and rendering. No individual-request latency claim follows. This synthetic test does not measure Gate C, natural-language search, memory retention or cold load.

## Reproduce

```sh
cargo test --offline --locked --manifest-path spikes/related-reader/Cargo.toml
cargo run --offline --release --locked --manifest-path spikes/related-reader/Cargo.toml -- demo
cargo run --offline --release --locked --manifest-path spikes/related-reader/Cargo.toml -- measure
```

The executable writes its diagnostic report to standard error. The existing vectors job runs correctness tests. Timing stays a local check. Reopen for a different result from exhaustive search, a stale citation, a history gap or an answer promoted by a link. Before considering adoption, measure key resolution from real question shapes on synthetic transcripts, rebuild cost after a changed source and the complete read through the verifier. The subject interpretation and assignment checks in E60-T06 remain necessary.
