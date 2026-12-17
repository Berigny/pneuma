# Contracts and their vectors

A contract is the spec of one part of the foundation, written before its Rust (foundation 2.1). Each one lives at `docs/contracts/<name>.md`, starts as a copy of [TEMPLATE.md](TEMPLATE.md), and has a generator, `tools/make_<name>_vectors.py`, that writes its vectors from an independent Python reference. This page fixes what every contract and generator share: the layout of the folders, the envelope of a vector file, case tables, and the vectors job. It was written for foundation step F0.2 and changes nothing in the design or the plan; where they disagree, the design wins, then [foundation.md](../foundation.md), and this page is wrong.

**Sources.** Foundation sections 2.1, 2.2, 4.5, 4.6 and 7.1 (F0.2), and section 12, questions 12 and 13; the codes-and-walks spike ([docs/spikes/codes-and-walks.md](../spikes/codes-and-walks.md)) and its generator, `tools/make_codes_walks_vectors.py`.

## Layout

| Path | What it holds |
|---|---|
| `docs/contracts/<name>.md` | The contract, from [TEMPLATE.md](TEMPLATE.md). |
| `tools/make_<name>_vectors.py` | Its generator: a thin script over `tools/ref/`. |
| `spikes/vectors/<name>/` | Its vector files, written only by its generator. |
| `tools/vectors.toml` | Which generator writes each folder under `spikes/vectors/`. It lives outside that folder, so no generator reads it as a vector file. |
| `tools/check_vectors.py` | The vectors job: every generator in the manifest with `--check`. |
| `tools/ref/` | The Python reference package, standard library only: `canon` (the writer and canonical bytes), `envelope` (the shape below), `cases` (case ids and coverage), `run` (a generator's modes), `manifest` (the job), and one module per contract as each lands. |
| `tools/ref/tests/` | Its unit tests: `python3 -B -m unittest discover -s tools/ref/tests -t tools`. |

One name joins the four: folder `spikes/vectors/<name>/`, contract `docs/contracts/<name>.md`, generator `tools/make_<name>_vectors.py` (with `_` for `-`), and the `contract` member of every file in the folder. Names are kebab-case.

The spike's files stay where they are. The files directly in `spikes/vectors/` and those in `spikes/vectors/dictionaries/` belong to `tools/make_codes_walks_vectors.py`; its `--check` reads only those, and leaves every other folder to its own generator. The manifest claims them as `"."` and `dictionaries`.

The Phase 3 [subject walk contract](subject-walk.md) has its own
[synthetic spike](../spikes/subject-walk.md) and belongs to
[Epic 34](../../development/epics/epic-34-kinds/README.md). The Phase 3
[ontology contract](ontology.md), for external ontology modules, mappings and
the admitted reports of outside tools, belongs to
[Epic 41](../../development/epics/epic-41-external-ontologies/README.md); its
vectors are `spikes/vectors/ontology/`.

## Envelope

Every vector file of a contract has one shape:

```json
{
  "about": "docs/contracts/grades.md section 3",
  "contract": "grades",
  "version": "1",
  "cases": [
    { "name": "T2-count-5", "input": { "count": "5" }, "expect": { "level": 2 } },
    { "name": "T20-negative-age", "input": { "age": "-1" }, "error": "negative-age" }
  ]
}
```

`tools/ref/envelope.py` checks it and reports every problem it finds, each with a fixed code (its `ALL`), never only the first.

**The file.**

- UTF-8 JSON, laid out as `tools/ref/canon.py`'s `dumps` writes it: two-space indent, members in the order the generator built them, a final newline. `--check` compares bytes.
- No object names a member twice, and there is no `NaN` or infinity.

**The top level** has exactly four members:

- `about`: `docs/contracts/<contract>.md`, optionally followed by a space and where in it, such as `section 3`.
- `contract`: the contract's name.
- `version`: a decimal string. A change to a file's shape is a new version.
- `cases`: a list of at least one case.

**A case** has `name`, `input`, and exactly one of `expect` and `error`; nothing else.

- `name`: 1 to 128 ASCII letters, digits, `.`, `_` or `-`, starting with a letter or digit, unique within its file. A name that begins with a case id covers it (see "Case tables").
- `input`: an object.
- `expect`: any value the rules below allow.
- `error`: a fixed kebab-case code from an enum with `ALL` in the contract's crate, like the spike's `Reason` (`crates/pneuma-walks/src/check.rs`). The generator passes the enum's codes, and a code outside them is refused.

**Values.**

- Text is printable ASCII, U+0020 to U+007E, member names included.
- Other text goes in a carrier, `{ "utf8_hex": "<lowercase hex of its UTF-8 bytes>", "note": "<optional ASCII note>" }`, with nothing else beside the two. Byte offsets into it are then unambiguous. Bytes that are not UTF-8 are a plain hex string.
- Integers lie within ±(2^53 − 1). There are no floats.
- Codes, coordinates, seqs, periods, counts, generations and record ids are JSON strings. A member named `code`, `coordinate`, `seq`, `period`, `count`, `generation` or `id`, or the plural of one, or a name ending in `_` or `-` and one of those (`record_id`, `read-seq`, `codes`, `key-generation`), holds no JSON number or boolean at any depth. A contract may add names (`decimal_members`), and says so in its Conformance section.
- A JSON number appears only for a small structural value, such as a level or a prime.
- An input that must hold a shape these rules refuse, such as a count given as a JSON number for a negative case, is carried as its JSON text in a string, or as hex, and the contract says which.

What a checker cannot see, the contract and its review keep: any input shaped like a secret is carried as hex, so the repository holds nothing a secret scanner would flag, and a huge table is committed as a SHA-256 digest plus counts, as the spike's shared-depth file is.

## Case tables

A case table is a Markdown table whose header's first cell is exactly `Case`. Each row's first cell is one case id: capital letters, then a number with no leading zero, such as `X1`, `T22` or `P9`. Every named case of a contract is a row of a case table; ranges written in prose, such as "V1-V9", are not read. Tables inside fenced code blocks are examples and are not read either.

A vector case covers a case id when its name is the id, or the id followed by `-` and more: `X1` and `X1-shuffled` cover X1, and `X10` does not. One id may be covered by many cases, in any of the contract's files.

`tools/ref/cases.py` reads the tables. A row whose first cell is not one id, a header with no delimiter row under it, and an id that two rows give are each an error, never skipped.

## Generators

A generator is a thin script over the package:

```python
#!/usr/bin/env python3
"""Generate the vectors for docs/contracts/<name>.md."""

import sys

from ref import run


def build():
    # Assert the contract's numbers and every rule, then return
    # {file name: envelope} for spikes/vectors/<name>/.
    ...


if __name__ == "__main__":
    sys.exit(run.main(sys.argv[1:], "<name>", build))
```

`run.main` gives every generator the spike's two modes:

- **Write.** `python3 tools/make_<name>_vectors.py` writes the folder.
- **`--check`.** Fails when a committed file differs from a fresh run, is missing, or when the folder holds a file the generator does not write.

Before anything is written or compared, every mode checks every file against the envelope and the writer, and checks that every case id in the contract's tables has a vector case. A run with a problem lists them all and writes nothing.

## The vectors job

CI's `vectors` job, on Python 3.13:

1. runs the unit tests of `tools/ref/`;
2. self-test: copies the checkout to a temporary folder, plants a folder that no generator claims, and requires the spike's `--check` to pass there while `tools/check_vectors.py` fails and names the folder;
3. runs `tools/check_vectors.py`: it fails on a folder under `spikes/vectors/` that no manifest entry claims, a claimed folder that is missing, a manifest entry it cannot read, and any generator whose `--check` fails, and reports them all.

Run it locally the same way: `python3 -B -m unittest discover -s tools/ref/tests -t tools`, then `python3 -B tools/check_vectors.py`.

## Readings

Where the plan is silent, F0.2 took these readings. Questions 12 and 13 of foundation section 12 are taken as defaults (`docs/decisions.md`, "Defaults taken"); the rest are readings of this step's own.

1. **Two forms in `canon`.** Foundation 2.2 calls the spike's `canonical` (`tools/make_codes_walks_vectors.py:136`) its writer, but that function gives the compact RFC 8785 bytes behind dictionary ids, and the spike's files are written by its `dump`, with a two-space indent and members in build order. Reading: `canon` lifts both, unchanged: `canonical` and `digest` for ids, as CER's `canon::digest` gives them, and `layout` for files. `dumps`, which generators call, adds the envelope's value checks before `layout`. The spike keeps its own copies, so its vectors never change under it, and `tools/ref/tests/test_canon.py` holds the two byte-equal on every spike file.
2. **The spike's files predate the rules.** Four of its eleven files hold non-ASCII prose, a multi-line string or a float. Reading: they stay as written. The envelope's rules apply to the files of the generators that follow.
3. **Which members are codes.** The plan says codes, seqs, periods, counts and record ids are strings, but a JSON value does not say which member holds a code. Reading: by member name, as "Values" says, with names a contract may add; a negative case that needs a refused shape carries it as text.
4. **How a case names its id.** The plan says `--check` fails when a case id "names no vector case", but not how a case names one. Reading: by the start of its name, as "Case tables" says. A separate member would widen the envelope; a name already has to be unique and readable.
5. **The form of a case table.** Reading: the header's first cell is exactly `Case`, each row holds one bare id, and a malformed table is an error, so a typo cannot drop a case from the check.
6. **One name for folder, contract and generator.** Reading: as "Layout" says, and every file's `contract` member is that name, so a file copied into another contract's folder fails.
7. **No members beyond the envelope's.** Reading: the top level has exactly its four members and a case exactly its four, so a typo such as `expected` fails rather than being ignored. A note about a file goes in `about` or in the contract.
8. **The write mode checks too.** The plan gives case-id coverage to `--check`. Reading: writing runs the same checks first and writes nothing on a problem, so a folder a generator writes always passes `--check` on the day it is written.
9. **The spike's folder in the manifest.** Its files sit directly in `spikes/vectors/`. Reading: the manifest names that folder `"."`, and a file directly in `spikes/vectors/` is unclaimed unless `"."` is claimed.
10. **Hidden names.** Reading: the job's claims and a generator's extra-file check leave alone names that start with `.`, such as a desktop's folder metadata, which no generator writes and Git ignores.
11. **The self-test runs on a copy.** Reading: the job plants its stray folder in a copy of the checkout, never in the checkout itself, and checks both halves of the acceptance there: the spike's `--check` ignores the folder, and the job fails on it.
12. **`--cer` with no CER checks.** Reading: a generator with no checks against CER says so and carries on, so `tools/check_vectors.py --cer DIR` can run every generator.
13. **No `--cer` mode** (E43-T02). The evidence store is the app's own since Epic 43, so there is no CER checkout to check against, and reading 12 no longer applies. Reading: the generators and the vectors job take no `--cer` and refuse it as an unknown argument. The checks it ran live on: the profile's ids, the store's acceptance of each object and the schema hashes in `pneuma-profile`'s tests, its event times and ids in `tests/js/profile.mjs` against the store's JavaScript reference under `evidence/`, and the codes generator's dictionary ids and `kernel/2` primes against the store's coordinate/0 vectors under `evidence/`, in both its modes.
