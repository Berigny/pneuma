# Similarity model comparison

Step F6.4 ([E09-T04](../../development/epics/epic-09-scale-and-gate-c/tickets/E09-T04-model-comparison-spike.md)): the two candidate similarity models of [design 12, item 3](../design.md#still-to-decide), compared on synthetic text only. It measures, for each model, build time, query time at 50,000 entries, added size, and whether two runs on one machine give identical lists. It picks no model and sets no floor: the choice on real text, with Mac timings, is [E21-T01](../../development/epics/epic-21-model-and-quote-limits/tickets/E21-T01-model-comparison.md)'s.

**Measured on 2026-12-15 by run [49541340825](https://github.com/Berigny/pneuma/actions/runs/49541340825)** of the `similarity-models` workflow, at `af8fe89`. Both models' files were fetched, both ran twice in two processes on one runner, and each gave identical vectors and identical lists across its two runs.

## The candidates

| Model | Repository | Numbers per entry | Longest text read | Files fetched |
|---|---|---|---|---|
| multilingual-e5-small | `intfloat/multilingual-e5-small` | 384 | 512 tokens | `onnx/model.onnx` (else `model.onnx`), `tokenizer.json` |
| paraphrase-multilingual-MiniLM-L12-v2 | `sentence-transformers/paraphrase-multilingual-MiniLM-L12-v2` | 384 | 128 tokens | `onnx/model.onnx` (else `model.onnx`), `tokenizer.json` |

Both are named as design 12, item 3 names them, and [`spikes/similarity/models.toml`](../../spikes/similarity/models.toml) lists them. The design gives the first model's MIT licence and no file sizes or hashes for either. Each file is fetched from `https://huggingface.co/<repository>/resolve/main/<path>`. Since the design pins no sha256, none is pinned: the job prints each file's size, sha256 and the repository commit it came from in its log, and writes them to `fetch-<model>.json`. A `sha256` added to a file's table in `models.toml` makes later fetches refuse any other bytes; the revision can be pinned to the commit the first run saw the same way.

Multilingual-e5-small reads stored text with the prefix `passage: ` and queries with `query: `, as its card asks; the other model takes none. Each model's last hidden state is averaged over the text's tokens and scaled to length 1.

## Where it lives

| Path | What it holds |
|---|---|
| `spikes/similarity/compare.py` | The harness: synthetic text, the fetch, a run, the comparison of two runs and the summary. Standard library only, except a candidate's run, which needs the three packages below. |
| `spikes/similarity/models.toml` | The two candidates, their repositories and files. |
| `spikes/similarity/requirements.txt` | numpy 2.2.1, onnxruntime 1.20.1 and tokenizers 0.21.0, installed only on GitHub's runner. |
| `spikes/similarity/test_compare.py` | The harness's own tests, with a stub model and local files. |
| `.github/workflows/similarity-models.yml` | The `similarity-models` job. |

The spike is outside the workspace and outside CI. It has no crate and no `Cargo.toml`, touches neither `Cargo.toml` nor `Cargo.lock`, and nothing in pneuma reads it. Its workflow runs only when started by hand (`workflow_dispatch`): no push or pull request starts it, no other job needs it and no branch rule requires it, so it never blocks. `ci.yml` is unchanged; `tools/check_workflow.py`'s reader reads the new workflow as it reads every workflow (case J18 of the [CI contract](../contracts/ci.md)).

## The job

Started from the repository's Actions tab, "similarity-models", "Run workflow", with two inputs: `entries` (default 50000) and `queries` (default 200). On one `ubuntu-24.04` runner, with Python 3.13, it:

1. downloads the wheels of `requirements.txt` with their dependencies, prints each wheel's sha256, and installs from those files alone;
2. runs the harness's tests, those that need numpy included;
3. fetches each model's files and records each file's path, size, sha256 and repository commit;
4. runs each model twice, each run in a process of its own;
5. compares each model's two runs, writes the summary table to the run's page, and keeps every result file as the artefact `similarity-models`.

The model files and indexes stay on the runner; only the JSON results are kept. A model whose files cannot be fetched is recorded as `unfetched` with the reason, and the other model still runs.

## What a run measures

**Text.** The entries and queries come from xorshift64*, as pneuma-synth's pseudo-word generator, from seed 193: each entry is one to four plain sentences in English, French, German or Spanish, built from fixed frames, nouns, numbers and pseudo-word names; each query is one such sentence. Nothing a person wrote is used.

**Build time.** Loading the model, turning every entry into its numbers in batches of 64 texts of like length, and writing the index (32-bit floats, 384 per entry) to disk with a sync. The three parts are recorded apart and together, in whole milliseconds.

**Query time.** For each of the 200 queries: turning the query into its numbers, comparing it with every entry, and listing the first 5. The median and the 95th percentile (nearest rank) are recorded in whole microseconds, for the whole query and for its two parts.

**Lists.** Each pair scores in whole hundredths, rounded down from the 32-bit cosine, as `pneuma-similar`'s float adapter does ([similar contract](../contracts/similar.md), section 6.2), and a list is ordered by hundredths, then by entry id, as in section 3 there. A run keeps, for each query, the first 5 (design 7's limit) at a floor of 0, and the sha256 of the whole order of all entries.

**Identical lists.** The two runs of a model on one runner, in two processes, give identical lists when every query's first 5 and every whole order are equal. Whether the two indexes are equal byte for byte is recorded beside it.

**Added size.** The model's files, the index at 50,000 entries, and the native libraries of ONNX Runtime and the tokenizer as this Python build installs them, each in bytes and summed.

The runtime is ONNX Runtime through its Python binding. It measures the model's own work on the runner's processor; the app's runtime and its binding are chosen later (foundation 11), and Mac timings are [Epic 20](../../development/epics/epic-20-mac-timings-and-idle/README.md)'s.

## Results

From run [49541340825](https://github.com/Berigny/pneuma/actions/runs/49541340825)'s `summary.json`: 50,000 synthetic entries from seed 193, 200 timed queries, 384 dimensions, a limit of 5 and a floor of 0, on a GitHub-hosted runner with 4 processors (AMD EPYC 9V45, Linux x86_64), ONNX Runtime 1.20.1, tokenizers 0.21.0, and an exact search in numpy 2.2.1. Each cell gives run 1, then run 2.

| Model | Build time | Query median / p95 at 50,000 | Added size (model, index, runtime) | Identical lists | Identical indexes |
|---|---|---|---|---|---|
| multilingual-e5-small | 191.9 s, 192.1 s | 8.0 / 12.7 ms, 10.0 / 16.5 ms | 607.3 MB (487.4, 76.8, 43.2) | yes | yes |
| paraphrase-multilingual-MiniLM-L12-v2 | 182.6 s, 180.9 s | 8.0 / 10.2 ms, 10.5 / 19.4 ms | 599.3 MB (479.4, 76.8, 43.2) | yes | yes |

- **Build time** is almost all embedding: 190.5 s and 181.2 s of the first runs went to embedding the 50,000 entries, about 3.8 ms and 3.6 ms an entry, with about 1 s to load the model and 0.4 s to write the index.
- **Query time** splits into embedding the query (medians 5.0 to 8.5 ms) and the exact search over the index (medians 2.5 to 3.1 ms). The second run of each model was slower in its tails, on the same runner, so the p95 figures carry the runner's noise; neither model is clearly faster.
- **Added size** is the model's ONNX file and tokenizer, an index of 50,000 vectors of 384 32-bit values (76.8 MB), and the runtime's libraries. Megabytes here are 10^6 bytes.
- **Determinism**: each model's two runs gave the same sha256 over its vectors and over its result lists, so on one machine a rebuild gives the same index and the same lists.
- **Files**: the files were fetched from the repositories' main revisions, at commits `614241f622f53c4eeff9890bdc4f31cfecc418b3` and `e8f8c211226b894fcb81acc59f3b34ba3efd5f42`, and their sizes and sha256 are in the run's `fetch-*.json`. None is pinned yet.

On this runner the two candidates are close on every measure, and both are deterministic; the figures do not pick one. Quality on real text and Mac timings are [E21-T01](../../development/epics/epic-21-model-and-quote-limits/tickets/E21-T01-model-comparison.md)'s and [Epic 20](../../development/epics/epic-20-mac-timings-and-idle/README.md)'s.

## If the files cannot be fetched

The job then records the model as `unfetched`, with each path it tried and why it failed, and the summary says "not fetched". This note will then say so for that model, and [foundation 11](../foundation.md#11-deferred)'s row on the real similarity model stands as it is.

## What stays open

The `inferred[]` floor and the 0.01 similarity step stay open: the floor needs labelled results (foundation 11) and the step is design 12, item 8's. Whether an 8-bit form will do, and which model to pick, stay open too. The lists here are kept at a floor of 0 for that reason.

## Running the harness here

Only with the stub model, which needs no file and no package; numpy's tests are skipped where it is not installed.

```sh
python3 -I -m unittest discover -s spikes/similarity -p 'test_*.py' -v
python3 -I spikes/similarity/compare.py run --model stub --run 1 --files target/similarity-files --out target/similarity --entries 2000 --queries 50
```
