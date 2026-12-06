# {Name}: contract

> **Using this template.** Copy it to `docs/contracts/<name>.md`, replace every `{...}` and every `<name>` or `<crate>` in code, and delete this note. Keep every section: write "None." under one that does not apply, with the reason. The rules shared by every contract (envelope, case tables, generators) are in [README.md](README.md); this file says only what is this contract's own. Case ids take one capital letter for the contract (X for the rule engine, T for grades, P for placement) and run from 1; the `A1` and `A2` rows below are placeholders, and the generator's `--check` fails until each id in the tables has a vector case.

{One paragraph: what this contract fixes, the design sections it implements, and the crate built on it. It changes nothing in the design; where the two disagree, the design wins and this contract is wrong.}

**Sources.** Design sections {n} ("design 5" means design section 5); foundation sections {n}; `docs/decisions.md` {entries}; CER at commit `015d60cd31265d56bf155ece4e653e0afcad8ed5` {files, where used}. Paths are marked CER, DSS or Ayva when they are not in this repository; DSS and Ayva are sources of ideas and test shapes, never of code.

**Files.**

| Path | What it holds |
|---|---|
| `tools/make_<name>_vectors.py` | The generator: this contract's rules in Python, standard library only, over `tools/ref/`. It asserts every number in "Claims" and every rule before it writes anything. `--check` fails if the committed vectors differ from a fresh run or a case id below has no vector; `--cer DIR` adds checks against a CER checkout at the pinned commit. |
| `tools/ref/<name>.py` | The reference: {what it computes}. |
| `spikes/vectors/<name>/<file>.json` | {What its cases hold.} |

Every code, seq, period, count and record id in these files is a JSON string.

## 1. {First rule area}

### 1.1 {Rule}

{The rule as a testable statement, citing the design section it comes from.}

### 1.2 Tests

- **T1.** {What the Rust test checks, and against which vector file.}

## 2. {Next rule area}

{Numbered rule sections, each ending in its tests.}

## Cases

Every named case, one row each. A vector case covers an id when its name is the id or begins with the id and `-`.

| Case | Input | Expected |
|---|---|---|
| A1 | {setup} | {outcome} |
| A2 | {setup} | {error code} |

## Claims

Every number the design quotes for this part, recomputed by the generator.

| Claim (design {n}) | Recomputed | Verdict |
|---|---|---|
| {the design's words and number} | {the generator's value} | Confirmed, or wrong with the right value |

## Conformance

What a second implementation must reproduce, and how it is compared.

- **Files and envelope.** Each file under `spikes/vectors/<name>/` follows the envelope in [README.md](README.md). {For each file: what a case's `input` and `expect` hold.}
- **Error codes.** {The enum, its `ALL` and each code's meaning; the generator passes the same list, and no other code may appear in `error`.}
- **Decimal members.** {Member names this contract adds to the envelope's code, seq, period, count and id, or "None".}
- **Byte for byte.** {What must match as bytes, such as canonical bytes, ids and digests, and what is compared as parsed values.}
- **Carried as text or hex.** {Inputs held as JSON text, `utf8_hex` or hex, and why.}

## Ablation

Every rule-like part: an enum with `ALL`, a `*_without(part)` seam, and a case that fails when the part is removed (foundation 2.5).

| Part | `ALL` list | Seam | A case that fails without it |
|---|---|---|---|
| {rule, check or condition} | `<Enum>::ALL` | `<fn>_without` | {case id} |

## Mutants

### Hand list

Changes that removal cannot make, each with the case that must fail (foundation 2.5).

| File | Text | Replacement | Case that must fail |
|---|---|---|---|
| {path} | {text} | {replacement} | {case id} |

### cargo-mutants

`cargo mutants -p <crate>` with `.cargo/mutants.toml`, before the crate lands.

| Crate | Mutants | Excluded | Caught | Unviable | Missed | Timed out |
|---|---|---|---|---|---|---|
| `<crate>` | {n} | {n} | {n} | {n} | 0 | 0 |

{Each survivor: the case or test that now kills it, or why it is equivalent, with its exclusion in `.cargo/mutants.toml`.}

## How this was checked

- {What the generator asserts, and how long it runs.}
- {Cross-checks against CER at the pinned commit, in Rust, Python or Node.}
- {What the Rust tests compare with the vectors.}

## Readings

Where the design is unclear or silent, and the reading taken.

1. **{What is open.}** {Where the design says it, and why it is open.} Reading: {the reading}. {For a default from foundation section 12, add: "Default taken on {date} under the owner's approval of recommended defaults (2026-12-05); the owner may change it before the first vault."}

## Done when

- `python3 tools/make_<name>_vectors.py --check` passes, so the vectors match this contract and every case id above has a vector case.
- {The Rust tests pass against the vectors.}
- Every part in "Ablation" fails a case when removed, and every hand mutant fails its case.
- `cargo mutants -p <crate>` finds no missed or timed-out mutant apart from those `.cargo/mutants.toml` excludes with a reason.
- Every reading has a default.
