# Pneuma: Rust foundation

This plan builds the Rust libraries that the first slice (design 10) stands on, on top of the codes-and-walks spike. It names the crates, their public shapes and dependencies, the workspace guards, the tests, the build order and the gates that stop wider work when a design assumption fails. It changes nothing in the design; where the two disagree, the design wins and this plan is wrong.

**Status.** A plan. The spike's four crates exist: `pneuma-lattice`, `pneuma-walks`, `pneuma-codes` and `pneuma-depth`, with 2,264 lines of source and 2,773 of tests. Release tests pass (55), and `tools/make_codes_walks_vectors.py --check` reports 11 vector files matching a fresh run.

**Sources.** Design sections 2 to 12 ("design 5" means design section 5); `docs/decisions.md`; `docs/spikes/codes-and-walks.md`; CER at commit `015d60cd31265d56bf155ece4e653e0afcad8ed5`. Paths are marked CER, DSS or Ayva when they are not in this repository. A path marked CER is CER's at that commit: since Epic 43 the evidence store is the app's own, copied from there, and CER's `crates/evidence-core/`, `evidence-coordinate/`, `evidence-log/` and `evidence-store/` are this repository's `crates/pneuma-evidence/`, `pneuma-coordinate/`, `pneuma-log/` and `pneuma-store/`, with CER's `test-vectors/`, two schemas and its JavaScript reference under `evidence/` (design 1; `NOTICE`). Nothing reads CER's repository. DSS and Ayva are sources of ideas and test shapes, never of code (design 9, "Lesson from DSS").

**What the foundation is.** Everything below the app binary that Linux CI can build and test with synthetic data:

- the `pneuma/0` profile and the fact log;
- the rule engine and the first rule sets;
- grades, byte checks, placement and the log fold;
- the vault over CER store/0, with erasure, recovery and the anchor file;
- client-neutral capture and verified use;
- the exact half of recall, and the similarity half as a seam with a test model;
- the idle pass and the verifier;
- the CI checks and the synthetic scenarios.

The MCP server, the app binary, the keychain, the viewer and the client adapters come after it (section 11).

## Contents

1. Approach and the rules every crate keeps
2. Method
3. Crates
4. Workspace foundations
5. Test plan per crate
6. Scenarios and the spine
7. Build order, gates and risks
8. Mapping to design section 10
9. Known failure modes this plan closes
10. Sizes
11. Deferred
12. Open questions for the owner

---

## 1. Approach and the rules every crate keeps

Three ideas shape the plan.

1. **Contracts first.** Each crate gets a spec in `docs/contracts/<name>.md` and vectors from an independent Python reference before its Rust lands. Vectors pin the rules and numbers; the Rust is the second implementation.
2. **An early spine.** Milestone F4 runs one scripted three-turn session through capture, the vault, recall and the verifier: thin, but real. Later milestones widen that path rather than build parts in isolation.
3. **Gates.** Four gates (A to D, section 7.2) stop wider work when a design assumption fails, before other code depends on it. A risk register (section 7.3) names what each gate retires.

### 1.1 The design's rules, and how each is held

| Rule (AGENTS.md, design) | How the foundation holds it | Checked by |
|---|---|---|
| A prime stands for a meaning, never a word (design 3, "Words are never primes") | Term ids are a 16-byte type in their own keyspace with no integer conversion; no committed data file maps a word to a lattice prime | `pneuma-scan primes`; compile-fail doc tests; MVP (n) |
| Codes are coordinate/0 decimal strings in every layer (design 12) | Profile data holds every code, seq, period and count as a decimal string; vectors hold them as JSON strings; `pneuma-codes` keeps strings at every boundary | profile checker; vectors; Node round trip |
| Similarity is never evidence (design 9) | `pneuma-similar` returns whole hundredths used only to order recall results; no crate that decides, counts or places can reach it | `pneuma-scan deps`; MVP (o) |
| Every change to a grade, place or link is a reproducible event | Each event carries a run stamp (read seq, rule-set id and hash, engine id, period, model version if used); event times derive from the log; a re-run writes the same bytes | verifier replay; MVP (t), (u), (x) |
| No output waits for approval (design 12) | No API takes an approval; every write returns its receipt and grade at once | capture scenarios; MVP (p) |

### 1.2 Foundation rules

- **Purity.** A pure crate reads a fact log as of a seq. Seq and period are always arguments. It never touches files, clocks, threads, processes or the network.
- **Integers.** No floating point outside the similarity adapter and the test crate. Exact values are fractions written as `"n/d"`.
- **Ordered maps.** Pure crates use `BTreeMap` and `BTreeSet`, never `HashMap` or `HashSet`, so iteration order never varies between processes.
- **Rule-like lists.** Any list of conditions is an enum with `ALL` and a `*_without` seam, so a test can remove each part (section 2.5).
- **No content where it cannot be erased.** No reply, prompt or query text reaches the log, events, reasons, run reports, errors or log output.
- **Synthetic data only** (AGENTS.md): scripted chats, seeded pseudo-words and a few phrases written for these tests.

---

## 2. Method

### 2.1 Contracts

Each contract follows the spike's form (`docs/spikes/codes-and-walks.md`):

- an opening that names the design sections it implements and says it changes nothing in the design;
- sources, and a files table of the generator and each vector file;
- numbered rule sections, each ending in a T-list;
- claims: every number the design quotes, recomputed, with a verdict;
- how it was checked, including cross-checks against CER;
- ambiguities and the readings taken, numbered;
- "done when".

Three sections are new:

- **Conformance**: the vector envelope (2.2) and what a second implementation must reproduce byte for byte.
- **Ablation**: every rule-like part, with its `ALL` list and `*_without` seam.
- **Mutants**: the hand list for rule text and the cargo-mutants result, with each survivor explained.

A reading the design leaves open is written as "Reading N" with a default. Defaults are taken under the owner's approval of recommended defaults (2026-12-05), as the spike's were (`docs/decisions.md`, 2026-12-06, "Codes-and-walks readings"), and each is recorded in `docs/decisions.md` in its own `docs:` commit. Section 12 lists the ones that need the owner's eye before the first vault.

### 2.2 Vectors and reference generators

**Envelope.** Every vector file has one shape:

```json
{
  "about": "docs/contracts/grades.md section 3",
  "contract": "grades",
  "version": "1",
  "cases": [ { "name": "...", "input": { }, "expect": { } } ]
}
```

- A case has `expect` or `error`, never both. An `error` is a fixed kebab-case code from an enum with `ALL`, like the spike's `Reason` (`crates/pneuma-walks/src/check.rs:102`, `ALL` at `:123`).
- Names are unique within a file.
- Files are written by the spike's canonical writer (`tools/make_codes_walks_vectors.py:136`): printable-ASCII strings, integers within ±(2^53 − 1).
- Codes, seqs, periods, counts and record ids are JSON strings. A JSON number appears only for small structural values, such as a level or a prime.
- Text that is not printable ASCII is carried as `utf8_hex`, with an optional ASCII `note`. Byte offsets are then unambiguous.
- Any input shaped like a secret is carried as hex, so the repository holds nothing a secret scanner would flag.
- Huge tables are committed as a SHA-256 digest plus counts, as the spike's shared-depth file is.

**Layout.**

- One folder per generator: `spikes/vectors/<name>/`. The spike's top-level files and `dictionaries/` stay where they are.
- The spike's `--check` now treats every JSON file under `spikes/vectors/` as its own (`known = {... OUT.rglob("*.json")}`, `tools/make_codes_walks_vectors.py:1468`, `OUT` at `:28`), so a second generator's folder would fail it. F0 narrows it to its own top-level files and `dictionaries/`.
- `tools/vectors.toml` maps each folder to its generator. The `vectors` job runs every generator's `--check` and fails on a folder no generator claims. The manifest lives outside `spikes/vectors/`, so no generator scans it.

**The Python reference.**

- `tools/ref/` is a package, standard library only. `canon` is the spike's writer, lifted; `envelope` checks the shape above; one module per contract.
- Each `tools/make_<name>_vectors.py` is a thin script over the package, with the spike's two modes: write and `--check` (`tools/ref/run.py`). Until Epic 43 a third, `--cer DIR`, ran checks against a checkout of CER; the store is now the app's own, so those checks run in the store's and the profile's own tests, and the codes generator checks its dictionaries against the store's coordinate/0 vectors under `evidence/` in both modes.
- Each generator asserts the design's numbers and every rule before it writes anything.
- Each generator's `--check` also reads the case ids listed in its contract's tables (X1, T1, P1 and so on, through one shared function in `tools/ref/`) and fails when an id names no vector case, so "every case is in the vectors" is a check a run can fail.
- Where Rust and Python disagree, the contract decides, and the losing side gets the vector that caught it.
- Python 3.13's `unicodedata` is Unicode 15.1, so no vector depends on it.

**Depth of the reference.**

| Contract | Python reference | Published data instead of Python |
|---|---|---|
| profile | full: objects, canonical bytes and ids, deterministic `at`, periods, lanes | none |
| reason | the full engine, reading the same TOML through `tomllib` | none |
| grades | full: bands, products, final grade, windows, ticks | DSS's 64-state truth table, compared once by hand and recorded in the spec |
| place | full | none |
| decide | the six rule sets through the reference engine, with the fact builders | none |
| state | the fold over scripted sessions and seeded random logs | none |
| match | compare and witness normalisation, citations, quote spans over ASCII text | UAX #29 word boundaries: Unicode's `WordBreakTest.txt`, converted to vectors |
| screen | the full pattern grammar | none |
| vault | blob, key-file, tombstone and anchor file layouts | AEAD: RFC 8439 section 2.8.2 and the XChaCha20-Poly1305 draft's appendix A.3 |
| recall | small cases: filters, order key, skip and abstain reasons, term ids over ASCII words | none |
| similar | the integer test model in full | none |
| idle, verify | expected events and findings for small logs | none |
| scenarios | expected outcomes for every small scenario | none |

The reference comes to about 2,800-4,200 lines of Python.

### 2.3 Cross-checks against the evidence store

The evidence store is the app's own, copied from CER at commit `015d60cd` with its tests, its vectors and its JavaScript reference (design 1; Epic 43; `NOTICE`). The cross-checks run against that copy:

- **Ids and canonical bytes**: Python `tools/ref/canon`; `pneuma_evidence::object::compute_id` (`crates/pneuma-evidence/src/object.rs:31`) and `seal` (`:36`); the reference's JavaScript `objectId` and `seal` (`evidence/tools/reference/evidence.mjs:154`, `:159`), run by Node.
- **Deterministic event time**: `service_at` and `format_millis` (`crates/pneuma-log/src/clock.rs:89`, `:100`) against `serviceAt` and `formatMillis` (`evidence/tools/reference/log.mjs:185`, `:190`).
- **Digests**: `canon::digest` (`crates/pneuma-evidence/src/canon.rs:20`) gives `"sha256:" + hex`; pneuma's own digests use the same text form.
- **Store checks**: `verify_log`, `verify_store` and `verify_export_dir` (`crates/pneuma-store/src/verify.rs:49`, `:145`, `:175`).
- **Locating the store's files**: Rust tests read the store's vectors from `evidence/test-vectors/`, as `crates/pneuma-lattice/tests/dictionaries.rs` does, and `pneuma-evidence`'s `provenance` test checks every file under `evidence/` against `evidence/SHA256SUMS`. The `node` job runs the reference kept under `evidence/tools/reference/`. Until Epic 43, tests found CER through Cargo's checkout and the `node` job checked CER out at the pinned commit; nothing reads CER's repository now.

### 2.4 The fact log, time and purity

Every derived value (codes, places, grades, recall answers, idle-pass events, verifier findings) is a pure function of four things:

1. the fact log, the sequence `(seq, received_at, id, record)` in log order;
2. a seq to read at;
3. the hashes of the rule sets in force;
4. a period.

`pneuma-profile` defines the `FactLog` trait (`upto(seq)`, `by_id(id)`) and `MemFactLog` for tests. Only `pneuma-vault` reads the evidence store's log. So vectors are pairs of (fact log, query) and answer; a replay needs only the log prefix an event names; and the verifier is the same code run again as of the event's seq.

**Time.**

- `received_at` is the store's `Timestamp` (`crates/pneuma-evidence/src/time.rs:8`).
- `period = secs.div_euclid(345_600)` and `day = secs.div_euclid(86_400)`, in UTC, with no date crate and no host time zone.
- A record's age is the current period minus its write period. A negative age is the verifier finding `negative-age`, never clamped to 0.
- Events use the period of their read seq. Live recall uses the period of the clock the caller passes. A client's turn time is a claim, never a period.
- Tests script `received_at` with the store's `ScriptClock` (`crates/pneuma-store/src/clock.rs:84`) over `MemLog` (`crates/pneuma-store/src/mem.rs:35`).

### 2.5 Removal, shuffle, properties and mutants

**Removal.** Every rule-like list follows the walk checker's pattern: an enum with `ALL` (`crates/pneuma-walks/src/check.rs:208`, `ALL` at `:256`), a `*_without(part)` function (`check_walk_without`, `:320`), and a test that removing any one part fails at least one vector (`crates/pneuma-walks/tests/walks.rs:532`). For the rule engine and every shipped rule set, the test runs over rules, overturn conditions, outranking pairs and conflict declarations (design 9: every rule and overturn condition must change some outcome).

**Shuffle.** Every input whose order carries no meaning is permuted, and output, trace and hash must not change: rules, facts, overturn conditions, outranking pairs, conflicts, TOML table order, index insertion order, and the items of a batch at fixed seqs (MVP (y)). Up to 8 items, every permutation; beyond, 2,000 seeded ones.

**Properties.** `proptest` 1.12, with regression files committed.

**Mutants.** cargo-mutants 27.1.0, per crate before the crate lands. Every survivor is killed by a new vector or listed in `.cargo/mutants.toml` with a one-line reason. The spike's baseline: 230, 88, 137 and 53 mutants for lattice, walks, codes and depth, with three missed in walks: `Open::none` (`crates/pneuma-walks/src/check.rs:17`), which is equivalent, and `Display` for `Rule` and `Reason`, which a display test kills.

A **hand list** covers what removal cannot, in Ayva's form (Ayva `deploy/ubuntu/appdeploy/tests/mutate_sealed_drop.py:26-40`): each entry names a file, the text to replace, its replacement and the test that must fail. `tools/hand_mutants.py` runs it. It covers a default rule made fixed, a reversed outranking pair, a widened conflict key, a parameter moved by one and a dropped erasure step.

---
## 3. Crates

### 3.1 Map

The four spike crates stay as they are. Sixteen crates are added: fourteen ship in the app, `pneuma-scan` is a CI tool, and `pneuma-synth` is for tests only. "Pure" means section 1.2's purity rule applies.

| Crate | Purpose | Design | Kind | First milestone |
|---|---|---|---|---|
| `pneuma-lattice`, `pneuma-walks`, `pneuma-codes`, `pneuma-depth` | Lattice, movement rules, codes, shared depth (spike, done) | 3, 4, 7 | pure | done |
| `pneuma-scan` | CI checks: leak scan, commit scan, word-to-prime check, dependency and purity rules, delete guard, rule checker over shipped sets | 2, 3, 9, 10 | tool (lib and bin) | F0 |
| `pneuma-rules` | The rule engine `pneuma-reason/0`: rule-set format, checker, stages, outranking, why and why-not, limits, hash | 9 | pure | F1 |
| `pneuma-profile` | The `pneuma/0` profile: kinds, field tables, ids, profile checker, deterministic event time, periods, `FactLog`, run stamp | 3, 5, 6, 9, 12 | pure | F2 |
| `pneuma-grade` | Bands, exact product, display values, score, grade, final grade, recall tier, windows, recall state, fade ticks | 5 | pure | F2 |
| `pneuma-match` | Compare normalisation, the text view, UAX #29 words, witness equality, `record://` citations, quote spans | 5, 6 | pure | F3, quotes F7 |
| `pneuma-place` | Default place, "also" entries, evidences-a-mode, unmet pair and uncovered counts, overlap bands | 3, 8 | pure | F3 |
| `pneuma-decide` | The five first-slice rule sets plus the decay parameters, their fact inputs and the `Decision` API | 5, 7, 9 | pure | F3 |
| `pneuma-state` | The log folded as of a seq: counts, grades, ticks, standing, places, links, due events, replay | 5, 7, 9 | pure | F3 |
| `pneuma-screen` | The secret screen: redaction to a fixed point, per-class counts, leftovers | 6 | pure | F4 |
| `pneuma-vault` | The one ingester over the evidence store's store/0 log: batches, the idempotency map, sealed blobs, key file, recovery, erasure, tombstones, checkpoints, anchor file, export, hit verification | 6, 10, 12 | I/O | F4 |
| `pneuma-capture` | Client-neutral capture: turn close, siblings, late deliveries, pastes, cards, acts, taint sources, verified use at turn close, unused counts | 5, 6 | I/O | F4 thin, F8 |
| `pneuma-similar` | The similarity half's seam: model trait, integer test model, whole hundredths, rebuild beside and swap | 7 | pure except its adapter | F6 |
| `pneuma-recall` | The exact half and the query: term ids, index, sealed snapshot, filters, order, skip and abstain reasons, `get`, brief, use facts, the `lineage`, `history`, `places` and `session` views | 7 | I/O | F4 thin, F9 |
| `pneuma-idle` | The idle pass: run key, fold, link proposals from shared use, recount, uncovered counts, similarity rebuild, budgets, run report | 5 | I/O | F10 |
| `pneuma-verify` | Recompute every code, grade, decay and demotion as of any seq; replay rule runs; check the anchor file and exports | 5, 10 | I/O | F4 thin, F10 |
| `pneuma-synth` | Scenario format, seeded synthetic data, the spine and MVP scenarios, the 50,000-record vault, timing binaries | 10 | tests only | F4 |

### 3.2 Dependencies and guards

Normal dependencies only:

```
pneuma-evidence   <- base64, ed25519-dalek, sha2              (the evidence store,
pneuma-coordinate <- pneuma-evidence                           copied from CER at
pneuma-log        <- pneuma-evidence, sha2                     commit 015d60cd;
pneuma-store      <- pneuma-evidence, pneuma-log, rusqlite,    Epic 43)
                     libc (unix)
pneuma-lattice <- walks <- codes <- depth                      (spike)
pneuma-rules    <- serde, toml, sha2, thiserror               (no store crate, no pneuma crate)
pneuma-grade    <- thiserror
pneuma-match    <- unicode-segmentation, serde_json, thiserror
pneuma-screen   <- zeroize, thiserror
pneuma-place    <- lattice, walks
pneuma-profile  <- pneuma-evidence, pneuma-log, codes
pneuma-decide   <- rules, profile, grade, place
pneuma-state    <- decide, rules, grade, place, profile, codes, walks, lattice
pneuma-similar  <- match, sha2                                (floats only in its adapter module)
pneuma-vault    <- pneuma-store, pneuma-evidence, pneuma-log, profile,
                   chacha20poly1305, x25519-dalek, hmac, sha2, zeroize, getrandom,
                   rustix (Apple targets only)
pneuma-capture  <- vault, state, decide, match, screen, place, profile
pneuma-recall   <- vault, state, decide, profile, codes, depth, lattice, match, similar, hmac, sha2
pneuma-idle     <- vault, state, decide, place, similar, profile
pneuma-verify   <- pneuma-store, vault, state, profile, codes, walks, rules
pneuma-scan     <- serde, serde_json, toml, sha2
pneuma-synth    <- everything; nothing depends on it
```

`pneuma-capture` needs a count of other records holding a quoted span. It takes that through a `ScopeCounter` trait object, which `pneuma-recall` implements, so capture does not depend on recall.

**Guards**, checked by `pneuma-scan deps` over `cargo metadata` and by CER-style `cargo tree` checks (CER `.github/workflows/ci.yml:26-40`):

- `pneuma-rules` has none of the evidence store's four crates in its tree (design 9: the engine depends on nothing in the store).
- No path leads from `pneuma-rules`, `pneuma-decide`, `pneuma-grade`, `pneuma-state`, `pneuma-place`, `pneuma-capture` or `pneuma-profile` to `pneuma-similar`, so similarity cannot reach a decision.
- `pneuma-synth` is a leaf: no crate depends on it, not even as a dev-dependency, which would compile two copies of the types it wraps. Tests that need several crates live in `crates/pneuma-synth/tests/`.
- No crate pulls `tokio`, `rmcp`, `reqwest`, `hyper` or `rusqlite` directly (MVP (f)), but two. `pneuma-store`, which owns the SQLite file, takes `rusqlite` as a normal dependency, and `pneuma-synth` as a dev-dependency for the hand-edited log test (spine check 11); each at the exact version `=0.43` with `bundled`.
- Pure crates pull none of `rusqlite`, `libsqlite3-sys`, `getrandom` or `pneuma-store`, and their sources name none of `std::fs`, `std::net`, `std::process`, `std::thread`, `SystemTime`, `Instant` or `UNIX_EPOCH`.
- Floats are denied by `#![deny(clippy::float_arithmetic)]` in every crate except `pneuma-similar` (adapter module only, with a reason comment) and `pneuma-synth`.

### 3.3 The crates

Each entry gives purpose, API sketch, what it borrows and avoids, and its size in lines including doc comments (source / tests). API sketches show shape, not final names. Tests are in section 5.

#### `pneuma-scan` (F0)

**Purpose.** The checks design 2, 3 and 10 ask CI to make, as one binary so local runs match CI: `pneuma-scan leak | commits | primes | deps | deletes | rules`.

- **Leak scan.** The lexicon is parsed at run time from design section 2's first column, so it can never drift from the design. Ranges, a capital prefix and two numbers joined by a hyphen, expand. Matching is case-sensitive, on letter boundaries. A term that begins an alias in the same table (as `anchor` begins "anchor file", and the first word of "Rest node" begins that alias) is flagged only where that alias does not follow. Section 2 itself and code spans that name DSS or CER files and ids (design 2) are exempt. `scan/allow.toml` entries need a path, a line pattern and a reason; an entry without a reason, or one never used, fails. An empty lexicon fails, and so does a file that is not valid UTF-8. Findings give path, line and term, never the line's text.
- **Ordinary words.** Some first-column terms are also ordinary English words, or names that std and CER use (a capitalised step name at the start of a sentence, a lowercase noun, CER's `epoch` field, std's task type), and the bare number of the full score, which displays may show (design 2). They are listed in a reviewed `scan/ordinary.toml`, each with a reason, and are flagged only where pneuma names something: Markdown headings, and identifiers pneuma declares (Rust items, fields and variants; TOML and JSON keys). Every other term is flagged everywhere outside section 2 and code spans. The scan's own test fails if an entry of `ordinary.toml` is not a first-column term or has no reason, and a fixture shows each listed word passing in prose and failing as a declared identifier.
- **Model names.** AGENTS.md bars them from code and docs. `scan/names.toml` holds only SHA-256 hashes of lowercased names; the scan hashes each word and each pair of adjacent words, so the repository never names a model even in its own allowlist.
- **Commit scan.** Commit messages of the push or PR range, read from standard input (`git log --format=%B base..head`), through the same lexicon and names, ignoring the attribution trailer.
- **Word-to-prime check.** Any committed JSON, TOML or CSV file outside `crates/pneuma-lattice/` that maps a natural-language word to a lattice prime fails (design 3; design 8, "Rule for builders"). A fixture proves the check fails.
- **Dependencies and purity.** Section 3.2's guards.
- **Delete guard.** Only the vault's erasure module and its orphan sweep may remove a file. Elsewhere outside tests, a removal call needs `DELETE-OK(<reason>)` on its line.
- **Rules.** Every `rules/*.toml` passes `pneuma_rules::check`, and its hash equals the one compiled into `pneuma-decide`.

```rust
pub enum Check { Leak, Commits, Names, Primes, Deps, Purity, Deletes, Rules } // Check::ALL
pub struct Lexicon { /* terms and aliases from design section 2 */ }
pub fn lexicon(design_md: &str) -> Result<Lexicon, ScanError>;          // empty is an error
pub struct Finding { pub path: String, pub line: u32, pub what: String } // never line text
pub fn leak(lex: &Lexicon, allow: &Allow, path: &str, bytes: &[u8]) -> Result<Vec<Finding>, ScanError>;
pub fn commits(lex: &Lexicon, names: &Names, messages: &str) -> Vec<Finding>;
pub fn primes(path: &str, bytes: &[u8], lattice_primes: &BTreeSet<u64>) -> Vec<Finding>;
pub fn deps(metadata: &serde_json::Value, policy: &DepPolicy) -> Vec<Finding>;
pub fn deletes(path: &str, text: &str) -> Vec<Finding>;
pub fn run_without(check: Check, root: &Path) -> Result<Vec<Finding>, ScanError>; // removal seam
```

**Borrows.** DSS's commit-history scan and its path-and-line report (DSS `scripts/pub1_esoteric_scan.py:247-253`); DSS's delete-path guard (DSS `hardening/ci_delete_path_guard.py:17-26`); CER's purity step (CER `.github/workflows/ci.yml:26-40`). **Avoids** a case-insensitive lexicon that flags ordinary words (DSS `scripts/pub1_esoteric_scan.py:129-138`).

**Size.** 500-800 / 300-450.

#### `pneuma-rules` (F1)

**Purpose.** The rule engine of design 9, defined so that results never depend on rule or fact order.

**Format (TOML).** Top level: `id = "pneuma-rules-<name>/<n>"`, `engine = "pneuma-reason/0"`. Then:

- `[params]`: integers, decimal strings, or lists of values from a declared enum (the place set's type list, the evidence set's taint sources). Nothing else.
- `[[predicate]]`: `name`; `args` with kinds `record | seq | period | count | address | mode | source | enum:<list>`; `origin` (`checked | inferred`); `model_writable`.
- `[[rule]]`: `id`, `kind` (`fixed | default`), `head` and `body` as atoms. An atom is an array: a predicate name, then arguments, where `?x` is a variable and anything else a constant of the declared kind. A body atom may compare a count argument with a parameter (`at-least`, `below`); there is no other arithmetic.
- `[[overturn]]`: `id`, `targets` (rule ids), `body`.
- `[[conflict]]`: `id`, either functional (`predicate`, `key` positions) or a pair (`a`, `b`, `key_a`, `key_b`); optional `may_be_undecided = true`.
- `[[outranks]]`: `higher`, `lower`, as rule ids.
- `[limits]`: `max_facts`, `max_candidates`, `max_held`.

No negation, no recursion. Exceptions are overturn conditions.

**Semantics.**

- **Stages.** A predicate's stage is one more than the highest stage of every predicate read by its rules' bodies and by the overturn conditions targeting those rules; facts are stage 0. Predicates joined by a conflict share the higher stage. Each stage is computed from scratch, in order.
- **One stage.** The candidates are every rule instance whose body matches facts and conclusions of earlier stages. Every fixed head is held. A default candidate survives unless an overturn condition targeting its rule matches under a binding that extends the candidate's, or a held fixed conclusion conflicts with its head.
- **Outranking.** A head is held when, for every surviving candidate that conflicts with it, some surviving candidate with that head has a rule that outranks the rival's. Outranking is the declared pairs plus their transitive completion, computed once. When conflicting heads all survive and none is held, the run records `undecided` with both rules. Later stages may read the built-in `undecided:<conflict id>` over the key, never either rival.
- **Errors.** A limit hit is `RunError::Limit { name, stage }`; two conflicting fixed conclusions are `RunError::FixedConflict`. Either way the caller writes a `pneuma/error@1` event and concludes nothing: there is no partial result.
- **Why and why not.** Both are views of the run's trace, with no other code path. Why-not for (rule, head): the candidate's fate (overturned by an id, blocked by a fixed rule, outranked by ids, undecided against ids); otherwise each body atom with no match consistent with the head; otherwise `no-joint-match`. It never depends on the order body atoms are tried.
- **Hash.** The parsed set becomes a normalised value, with every list whose order carries no meaning sorted by id and body atoms sorted canonically. Its SHA-256 over the canonical writer is `sha256:<hex>`, so TOML formatting and table order never change it. The engine computes it itself; `pneuma-decide`, which may depend on `evidence-core`, tests that it equals CER's `canon::digest` of the same value.
- **Where sets come from.** In the foundation every set is compiled in (`include_str!`) and checked against its compiled hash. Loading person-tuned sets, and category decisions kept as default rules, from vault records waits for phase 2 (section 11); the TOML parser, the rule-set record and the hash check are what that will reuse.

**Checker lints**, each with a failing fixture:

| Lint | Refuses |
|---|---|
| `unknown-predicate` | a predicate used but not declared |
| `derived-and-given` | a predicate both concluded by rules and supplied as a fact |
| `loop` | rules that depend on each other in a loop (design 9) |
| `duplicate-id` | two rules, overturn conditions or conflicts with one id |
| `unknown-rule` | an unknown id in `targets`, `higher` or `lower` |
| `outranking-cycle` | an outranking cycle |
| `overturn-on-fixed` | an overturn condition targeting a fixed rule |
| `head-var-unbound` | a head variable absent from the body |
| `inferred-only-counted` | a rule whose body is all `inferred` and whose head is a counted conclusion: an evidence item, a confirmed link, a hit, eligibility, a band or an opening (design 9) |
| `overturn-reads-model-writable` | an overturn condition reading a predicate a model can write (design 9) |
| `conflict-across-stages` | a conflict between predicates the stages cannot place together |
| `unranked-conflict` | conflicting default rules with no outranking, unless the conflict says `may_be_undecided` |

```rust
pub const ENGINE_ID: &str = "pneuma-reason/0";
pub fn parse_toml(text: &str) -> Result<RuleSet, LoadError>;
pub fn check(rs: &RuleSet) -> Vec<Lint>;                    // empty means accepted; Lint::ALL
pub fn check_without(rs: &RuleSet, lint: Lint) -> Vec<Lint>;
pub fn compile(rs: RuleSet) -> Result<Compiled, Vec<Lint>>;
pub fn hash(rs: &RuleSet) -> String;                         // "sha256:<hex>"
impl RuleSet { pub fn without(&self, part: &PartId) -> RuleSet; } // rule, overturn, outranks or conflict
pub struct Facts;  impl Facts { pub fn insert(&mut self, a: Atom) -> Result<(), TypeError>; }
pub fn run(c: &Compiled, f: &Facts) -> Result<Run, RunError>;
pub struct Run { pub held: BTreeSet<Atom>, pub undecided: Vec<Undecided>, pub trace: Trace }
impl Run { pub fn why(&self, a: &Atom) -> Option<Why>;
           pub fn why_not(&self, r: &RuleId, head: &Atom) -> WhyNot; }
```

**Borrows**, from DSS plain code rather than its evaluator: outranking only when declared, never from order (DSS `packages/lang-cube/dss_lang_cube/checksum.py:380-384`); every pair compared, so arrival order cannot matter (`:460-468`); an unresolved conflict resolves to nothing, with a reason (DSS `packages/code-state/dss_code_state/resolver.py:88-150`); lints for unknown predicates and loops (DSS `apps/backend/backend/fieldx_kernel/revision.py:115-148`); duplicate ids and unknown targets (DSS `packages/evidence/dss_evidence/elephant_fragment.py:384-401`). **Avoids** the evaluator failures in section 9.

**Size.** 1,400-2,000 / 1,000-1,500.

#### `pneuma-profile` (F2; frozen at gate D)

**Purpose.** Fix the `pneuma/0` profile before the first vault. `pneuma/0` keys the profile data in every record, so it is hashed into every id (design 12).

- **Object shape.** `op: "assert"`. `schema.ref = "pneuma/<kind>@1"`, giving one lane per kind through CER's `lane_of` (CER `crates/evidence-log/src/lane.rs:56`); `schema.hash` is the hash of `schemas/pneuma/<kind>@1.json`. `subject.system = "pneuma"`; `subject.key` is the record id for events about a record, and a random 128-bit hex id for a capture, never a client's session id. Actors: service `pneuma-ingester` for captures and runs; `human` with a random id for the person's acts; `agent`, always with `on_behalf_of`. `prev` only ever means "replaces", within a lane, never a citation. Never the ext key `capture/0` or the subject system `evidence-store`.
- **Content.** Captures and prompts carry only `content.hash`, the SHA-256 of the sealed blob's plaintext, which starts with a random salt (`pneuma-vault`). Events carry `content.inline` (codes, ids and counts only), so they verify offline without a blob. A rule-set record (kind `rules`) carries the normalised rule set inline, so an export replays rule runs without the binary.
- **Profile data, `ext["pneuma/0"]`.** Printable ASCII; every code, seq, period, count and generation a decimal string matching `0|[1-9][0-9]*`; record ids `sha256:<64 hex>`; closed enums; unknown fields refused; no free text and no term ids, ever. A JSON boolean or number where a count or code belongs is refused, and so is a field whose JSON type is not the one its table declares; a small code such as `"10"` is a string like any other. CER's parser enforces only its own JSON rules (`json::parse`, CER `crates/evidence-core/src/json.rs:119`), and `object::check` (CER `crates/evidence-core/src/object.rs:41`) only its object rules, which require an ext key to look like a profile id and nothing more (`:199-211`); the profile checker runs after them and enforces the rest.
- **Empty is a value.** An empty reply or prompt is captured as a record whose redacted bytes are empty; its blob, hash and grade inputs are written as for any other. Nothing treats empty as absent.
- **Kinds** (a draft of 22, frozen at gate D): `setting`; `prompt`; `turn` (with `path`: hook-stop, display-hook, transcript, card, paste, import); `next-prompt`; `witness` (a match between captures by different paths); `check` (quote matched, id cited, verify result); `use` (a use fact); `act` (copy, reuse, attach); `place-claim`; `retraction`; `note`; `decision`; `supersession`; `contradiction`; `grade` (written, and the lineage kinds promoted, demoted, restored, marked-disputed, fade-tick, rolled-off, expired, faded); `link` (proposed, confirmed, retired); `fold`; `taint`; `rules` (a rule-set record); `idle-run`; `erasure`; `error`.
- **Run stamp**, on every event a run writes (design 9, "How a decision is recorded and replayed"): read seq; rule-set id and hash; engine id; period; the conclusion with its rule and overturn-condition ids; the similarity model version if the run read an inferred fact.
- **Deterministic events.** For an event derived from (subject, rule-set hash, read seq): `at = format_millis(service_at(received_at of the read seq, prev ats))`, no salt. A re-run produces identical bytes, which CER answers with `duplicate: true`. Age events are keyed by (record, period, hash of the rule set holding the windows). This holds for events only: a capture carries a random salt and a random subject key, so a second delivery of the same turn would be a new object, and CER's `duplicate` never applies to it. The salt is never derived from a persistent key to make a capture repeatable, since that would let a guess be confirmed after erasure.
- **Idempotency key** for captures: an HMAC under the vault's id key of (`pneuma-idem/1`, client, session, turn id, path, delivery), where delivery is the client's own event or message id when the hook gives one, and otherwise the keyed witness hash of the delivered bytes; for a prompt, of (`pneuma-idem/1`, client, session, prompt id). It is kept inside the record's sealed blob, never in the log, and `pneuma-vault` owns the lookup. Two stops of one turn with different bytes, or with different client ids, are two records (siblings); a second delivery of the same bytes with no client id is the same record.
- **File format ids** (inside files, not profile ids): `pneuma-blob/0`, `pneuma-keys/0`, `pneuma-anchor/0`, `pneuma-snapshot/0`, `pneuma-scenario/0`.

```rust
pub struct Seq(u64);  pub struct Period(i64);  pub struct RecordId(String);
pub enum Kind { Setting, Prompt, Turn, NextPrompt, Witness, /* … */ Error }
impl Kind { pub const ALL: [Kind; 22]; pub fn schema_ref(self) -> &'static str; }
pub struct Record { pub kind: Kind, pub subject_key: String, pub actor: Actor, pub at: String,
                    pub prev: Vec<RecordId>, pub content: Content, pub body: Body }
pub fn to_object(r: &Record) -> evidence_core::json::Value;
pub fn seal(r: &Record) -> Result<(RecordId, Vec<u8>), ProfileError>;   // canonical bytes and id
pub fn check_profile(v: &Value) -> Result<Record, Vec<ProfileError>>;   // after object::check
pub fn check_profile_without(v: &Value, rule: ProfileRule) -> Result<Record, Vec<ProfileError>>;
pub fn deterministic_at(read: Timestamp, prev_ats: &[Timestamp]) -> String;
pub fn period_of(t: Timestamp) -> Period;  pub fn day_of(t: Timestamp) -> i64;
pub struct LogItem { pub seq: Seq, pub received_at: Timestamp, pub id: RecordId, pub record: Record }
pub trait FactLog { fn upto(&self, seq: Seq) -> &[LogItem]; fn by_id(&self, id: &RecordId) -> Option<&LogItem>; }
pub struct MemFactLog;
pub struct RunStamp { /* the fields above */ }
```

**Borrows.** CER's id, canonical form and lane rules, as cited. Ayva's recorded times, so a retry writes the same bytes (Ayva `packages/evidence/dss_evidence/activity_ledger.py:148-152`), and its pure record builders with allow-listed fields (Ayva `packages/evidence/dss_evidence/activity_peo.py:15`, `:153`). **Avoids** DSS's placeholder content ids and period-less events (DSS `packages/evidence/dss_evidence/promotion_decay.py:356-377`).

**Size.** 700-1,000 / 500-800.

#### `pneuma-grade` (F2)

**Purpose.** Design 5 in plain code. Facts already decided go in (which items count, whether supersessions or a contradiction stand, whether the record is model-written); levels, grade, tier and recall state come out.

| Item | Value (all match DSS) |
|---|---|
| Bands (count v) | 0 gives level 0; 1-2 give 1; 3-5 give 2; 6 or more give 3 |
| Exact values | level L is L/3; the stored product is l1·l2·l3/27 in lowest terms, written `"n/d"`; 11 distinct values over 64 triples |
| Display values | intact (0, 2, 4, 6); linked (0, 2, 4, 7); truth-and-care (0, 2, 5, 8) |
| Score | the product of display values; shown only, never read by a rule or sort; the full score, 336, only at levels (3, 3, 3) |
| Counted grade | the lowest level: 0 Collapsed, 1 Thin, 2 Established, 3 Durable; over 64 triples, 37, 19, 7 and 1 |
| Truth-and-care count | truth + care when both are at least 1, else 0 |
| Recall tier | Collapsed none; Thin 1; Disputed 1; Established 2; Durable 3 |
| Period | 345,600 s of `received_at`, never a client's time |
| Windows | Thin rolls off at age 1 or more; Disputed expires at age 2 or more; a fade tick at each age 7, 14, 21, … when Established as that period starts; faded at 3 ticks; Durable holds |
| Demotion | one step in all, however many supersessions stand: Durable, Established, Disputed, Thin, Collapsed (Collapsed stays) |
| Model-written cap | at most Thin until an item is counted after write |

**Final grade, in order** (reading 1): the counted grade; then the model-written cap, min(grade, Thin), keeping Collapsed; then, if any supersession stands, one step down, ignoring a contradiction; otherwise, if a contradiction stands and the grade is Thin, Disputed. The other readings (2 to 8) are in section 12.

Ticks are a pure function of the grade history, whatever the evaluation schedule: a period in which nothing ran still yields its tick.

```rust
pub enum Level { L0, L1, L2, L3 }  impl Level { pub fn from_count(v: u32) -> Level; }
pub struct Counts { pub intact: u32, pub linked: u32, pub truth: u32, pub care: u32 }
pub struct Levels { pub intact: Level, pub linked: Level, pub truth_and_care: Level }
pub fn levels(c: &Counts) -> Levels;   pub fn product(l: &Levels) -> Product; // "n/d"
pub mod display { pub fn score(l: &Levels) -> u16; }                           // shown only
pub enum Grade { Collapsed, Thin, Disputed, Established, Durable }
pub fn counted_grade(l: &Levels) -> Grade;
pub struct Standing { pub supersessions: u32, pub contradiction: bool, pub capped: bool }
pub fn final_grade(g: Grade, s: &Standing) -> Grade;
pub fn final_grade_without(g: Grade, s: &Standing, step: FinalStep) -> Grade;   // FinalStep::ALL
pub fn tier(g: Grade) -> Option<u8>;
pub struct Windows { pub thin_rolloff: u32, pub disputed_expiry: u32, pub fade_every: u32, pub fade_out: u32 }
pub struct History { pub write: i64, pub at_period_start: Vec<Grade> }          // built by pneuma-state
pub fn ticks(h: &History, now: i64, w: &Windows) -> u32;
pub enum RecallState { In, RolledOff, Expired, Faded, Never }
pub fn recall_state(g: Grade, age: i64, ticks: u32, w: &Windows) -> Result<RecallState, GradeError>; // negative age
```

**Borrows.** DSS's numbers: bands, exact values and display values (DSS `packages/evidence/dss_evidence/quaternary_gradient.py:23-44`); the lowest-level rule and tiers (DSS `packages/evidence/dss_evidence/soil_grade.py:55-64`) and the cap (`:129-142`); windows (DSS `packages/evidence/dss_evidence/promotion_decay.py:28-38`); one-step demotion (`:344-352`); the period length (DSS `packages/ledger/dss_symbolic_ledger/chain.py:28`). DSS's 64-state truth table as an oracle shape (DSS `docs/schemas/dss-2.0/soil-grade-truth-table-v1.json`), and its tests as cases (DSS `packages/evidence/tests/test_quaternary_gradient.py:38-56`, `:97-138`, `:152-176`, `:182-200`; `packages/evidence/tests/test_soil_grade.py:70-106`, `:149-158`). Two limits of those sources: the truth table has no Disputed rows, since DSS reaches Disputed only through a review posture (its `rule` field, line 13), so T10 and T22 add them; and DSS's case where the cap wins over the review posture (`test_soil_grade.py:160-162`) is deliberately not imported, because reading 6 marks a capped Thin record Disputed. **Avoids** DSS's decay timing faults (section 9).

**Size.** 600-900 / 700-1,000.

#### `pneuma-match` (F3; quotes F7)

**Purpose.** The byte checks design 9 keeps in plain code: matching copies, quote spans and citations, plus the word segmentation that quotes and term ids share.

- **Unicode.** `unicode-segmentation` pinned at `=1.13.3`, which carries Unicode 17.0.0 (its `src/tables.rs:17`). Its word test (`has_alphanumeric`, `src/word.rs:1014`, used by `unicode_words` at `:1039`) calls std's `is_alphabetic` and `is_numeric` only when std's own Unicode version is 17.0.0, and its own 17.0.0 tables otherwise (`src/tables.rs:33-56`). So word counts do not depend on the compiler, and pneuma needs no word table of its own. A test asserts the version.
- **No std Unicode predicates** in this crate: `to_lowercase`, `is_whitespace`, `is_alphanumeric`, `split_whitespace` and `trim` are disallowed by its `clippy.toml`, since std's tables change with the compiler.
- **Compare normalisation** (design 5, "Regrading during and between turns"): CRLF and lone CR become LF; each run of U+0020 becomes one; nothing else. No case folding, no NFC or NFD. Offsets are byte offsets into the normalised UTF-8.
- **Witness normalisation**: the same, then U+0020 and LF trimmed at both ends (a reading; section 12). Compared before redaction; only the match is kept.
- **Words**: UAX #29 word segments that contain a letter or digit. Each Han character, kanji or hiragana is a word; a katakana run is one word; `3.14` is one word; emoji and punctuation are not words.
- **Text view** of a record, which term ids (`pneuma-recall`) and quote spans both read: a text part as captured; a part declared JSON (tool input and tool output) as its string values, unescaped, in document order, joined by LF, with object keys and numbers left out as structure, as DSS found it must after keys and ordinals swamped its results (DSS `apps/backend/backend/search/token_index.py:111-150`); a JSON part that does not parse, as its bytes. Nothing is dropped without that stated rule, and the view's version is part of the index identity.
- **Quotes**: a maximal span on word boundaries of the normalised reply, at least `min_words` (12) words long, found on word boundaries in exactly one record returned in the turn, and in fewer than `max_other` (3) other records of the read scope as of the reply batch's read seq, siblings counting as one record. A span inside any text pneuma itself put in that turn's tool results (labels, `why`, notices, ids, codes) is refused as `mirror`. One verified use per (reply, record): the first qualifying span by reply byte offset. Both limits are parameters of the evidence rule set.
- **Citations**: `record://sha256:<64 lowercase hex>`, matched exactly; repeats count once; a citation counts only if the record verifies, a fact the caller supplies.

```rust
pub const UNICODE_VERSION: (u8, u8, u8) = (17, 0, 0);
pub fn normalise(b: &str) -> String;                                // compare normalisation
pub fn witness_equal(a: &str, b: &str) -> bool;                     // witness normalisation
pub fn words(s: &str) -> impl Iterator<Item = Word> + '_;  pub struct Word { pub start: usize, pub end: usize }
pub fn citations(reply: &str) -> Vec<String>;                       // deduplicated, in order
pub enum Form { Text, Json }
pub fn text_view(parts: &[(Form, &str)]) -> String;                 // TEXT_VIEW_VERSION in the index identity
pub trait ScopeCounter { fn others(&self, span: &str, record: &str, cap: u32) -> u32; }
pub struct QuoteRule { pub min_words: u32, pub max_other: u32 }
pub fn quotes(reply: &str, returned: &[(&str, &str)], scope: &dyn ScopeCounter,
              rule: &QuoteRule, mirror: &[&str]) -> Vec<Quote>;  // one per record, with byte span
pub fn quotes_without(/* … */ check: QuoteCheck) -> Vec<Quote>;     // QuoteCheck::ALL
```

**Borrows.** DSS's grounding by exact equality with a named reason per failure (DSS `apps/backend/backend/fieldx_kernel/telemetry_invariants.py:607-648`), and its refusal of echoes of labels the system supplied (DSS `apps/backend/backend/fieldx_kernel/reasoned_skim.py:104-110`). **Avoids** DSS's first-occurrence spans with code-point offsets and its hash taken after collapsing whitespace (section 9).

**Size.** 450-700 / 400-650.

#### `pneuma-place` (F3)

**Purpose.** Design 3's placement in plain code. It produces the facts the place rule set reads.

- **Default place by declared type**, a parameter list of the place rule set: text gives Text; tool use gives Actions; an attachment declared `image/*` gives Images; `audio/*` gives Sound; test output inside a tool call stays Actions; no type defaults to Motion or Measurements (design 3, "Who picks the place").
- **Several modes.** The place is an open pair or trio that covers all of the turn's modes, smallest first, then lowest block (a reading; section 12). If none is open, the first mode in block order (Text, Images, Sound, Motion, Measurements, Actions), with the rest as "also" entries. In the first slice pairs and trios are closed, so the second form applies; tests open blends synthetically to cover the first.
- **Evidences a mode**: the mode is the place, is part of the place's blend, or is an "also" entry.
- **Unmet pair and uncovered counts** over places in force as of a seq. An "also" mode opposite one of the place's modes never counts as unmet, since opposite modes never blend (design 3, "Pairs and trios").
- **The default place is stored with the capture**, so opening a category later moves no record.
- **Open categories.** In the foundation every shipped call passes `Open::none()` (`crates/pneuma-walks/src/check.rs:17`): the core and modes are always open, and nothing opens a pair, trio or kind before phase 2. Tests build other `Open` sets synthetically. Building `Open` from logged category decisions waits for phase 2 (section 11).
- **Overlap bands** (F3.7): design 8's starting bands as whole-count comparisons (`5 × |C ∩ S| ≥ 4 × |C|` and so on), returning every band that holds. They are facts for the phase 2 distinctness rule set, built now so that phase 0's "same as" check runs on synthetic record sets. Comparing definitions, and the two-language case, stay with the person and phase 2.

```rust
pub struct Part { pub kind: PartKind, pub media_type: Option<String> }
pub struct DefaultPlace { pub place: Place, pub also: Vec<Place> }
pub fn default_place(parts: &[Part], open: &Open, types: &TypeList) -> DefaultPlace;
pub fn default_place_without(/* … */ rule: TypeRule) -> DefaultPlace;   // TypeRule::ALL
pub fn evidences(p: &DefaultPlace, m: Mode) -> bool;
pub fn unmet_pairs(places: &[DefaultPlace], open: &Open) -> u64;
pub fn uncovered(places: &[DefaultPlace], open: &Open) -> u64;
pub struct Cover { pub size: u64, pub shared_with_c: u64 }               // |X| and |C ∩ X|
pub enum Band { SameAsParent, SameAs(usize), RefinementOf(usize), Exclusive }
pub fn bands(c: u64, parent: Cover, siblings: &[Cover]) -> Vec<Band>;   // every band that holds
```

**Borrows.** DSS's defaults by entry class and media type, mapped to modes (DSS `apps/backend/backend/fieldx_kernel/informational_unit.py:247-266`); pneuma gives Actions to tool use. **Avoids** DSS's blend lookup, which returns the wrong pair for 9 of 12 (DSS `apps/backend/backend/kernel/macro_lattice.py:442`; design 3).

**Size.** 300-450 / 300-450.

#### `pneuma-decide` (F3)

**Purpose.** The five first-slice decisions of design 9's table as TOML rule sets under `rules/`, plus a parameters-only set for the decay windows, each with typed fact inputs and named cases. Fact inputs are typed structs; `pneuma-state` builds them from the log.

| Rule set | Facts (origin) | Rules and overturn conditions (draft) | Conflicts and outranking | Params |
|---|---|---|---|---|
| `pneuma-rules-place/0` | `default_place` (checked); `person_claim`, latest unretracted per source by seq (checked); `model_claim` (inferred, model-writable); `record_session` (checked); `closed` (checked) | default `by-default`, `by-model`, `by-person`; overturn conditions `closed` and `other-session` on `by-model` | `one-place`, functional on record; person over model over default | type list |
| `pneuma-rules-evidence/0` | `quote_match`, `id_match`, `verified`, `captured`, `tainted`, `model_written`, `already_counted`, `same_path`, `unmatched_paste` | default `admit-quote`, `admit-id-link`; overturn conditions `tainted`, `not-captured`, `model-written`, `already-counted`, `same-path`, `unmatched-paste` | `admit` against `refuse`, per item | `min_words` 12, `max_other` 3, day length 86,400; `taint_sources`, the tool kinds that bring outside content, read by the plain code that writes taint (`pneuma-capture`) |
| `pneuma-rules-standing/0` | `maker_established` (the maker's counted grade as of the previous seq, before demotion, at Established or better; for a model-written maker, care only from the person's own copy or attach); `tainted`; `retracted` | default `stands`; overturn conditions `tainted`, `retracted` | none needed | none |
| `pneuma-rules-recall/0` | record `state` (collapsed, rolled-off, expired, faded, unmatched-paste, erased); `in_scope`; `known_place`; `known_terms`; `verified` | default `eligible`, one overturn condition per skip reason; default `abstain-<reason>` per reason | `abstain-first`, functional on the query, ordered by outranking: out-of-scope, unknown-place, unknown-terms, none-verified, no-match | none |
| `pneuma-rules-links/0` | `proposed`; `verified_between`; `joint_use`; `shared_kind` (depth 2 or more); `tainted`; `moved` | default `confirm-by-quote`, `confirm-by-joint-use`, `confirm-by-shared-kind`; overturn `tainted` on each; default `retire-after-move` | `confirmed` against `retired`, per pair; retirement outranks confirmation | none |
| `pneuma-rules-decay/0` | none | none | none | windows: thin 1, disputed 2, tick every 7, fade out at 3; period 345,600 s |

- Proposals in the first slice come from shared use only (design 10, "First slice"). `confirm-by-shared-kind` ships dormant: no first-slice record has a kind, so it fires only on synthetic kind paths in tests. Similarity-proposed links wait for phase 2.
- The abstain order is data, so changing it is a new rule version, never a code change.
- The list of taint sources is data too, one value per tool kind a hook can report. Which kinds a client can tell apart is a phase 0 client question; until then the list holds the kinds the hook-event model names.
- Age events (fade ticks, roll-offs, expiry) are plain code outside rule runs, keyed by the decay set's hash (design 9).
- **Rule-set records.** Design 9 writes each set once to the vault as a `pneuma-rules-<name>/<n>` record with its hash. The vault writes every shipped set at init, and at each open writes any shipped set whose hash the log does not yet hold, in one batch; the lookup by hash makes this idempotent. The verifier's `rule-set-unknown` finding reads these records.

```rust
pub struct Shipped { pub place: Compiled, pub evidence: Compiled, pub standing: Compiled,
                     pub recall: Compiled, pub links: Compiled, pub decay: DecayParams }
pub fn shipped() -> Result<&'static Shipped, DecideError>; // include_str! of rules/*.toml; refuses on a hash mismatch
pub struct Decision<T> { pub value: T, pub stamp: RunStamp, pub rules: Vec<RuleId>, pub overturns: Vec<OverturnId> }
pub fn place_in_force(f: &PlaceFacts, at: Seq, now: Period) -> Result<Decision<PlaceInForce>, RunError>;
pub fn admit(f: &EvidenceFacts, at: Seq, now: Period) -> Result<Decision<Vec<Admission>>, RunError>;
pub fn standing(f: &StandingFacts, at: Seq, now: Period) -> Result<Decision<Stands>, RunError>;
pub fn eligibility(f: &RecallFacts, at: Seq, now: Period) -> Result<Decision<Eligibility>, RunError>;
pub fn abstain(f: &QueryFacts, at: Seq, now: Period) -> Result<Decision<Option<AbstainReason>>, RunError>;
pub fn links(f: &LinkFacts, at: Seq, now: Period) -> Result<Decision<Vec<LinkChange>>, RunError>;
```

**Borrows.** From DSS: latest claim per source by log position, since log position is time (DSS `packages/code-state/dss_code_state/resolver.py:88-150`); abstaining first when an input is missing (DSS `packages/flow/dss_flow/abstention.py:37-75`). **Avoids** two copies of one rule, reasons built apart from the run, and only the first problem reported (section 9).

**Size.** 500-800, plus rule text 200-350 / 500-800.

#### `pneuma-state` (F3)

**Purpose.** The log folded as of a seq, incrementally. It builds the typed facts `pneuma-decide` reads, counts items per record (design 5, "What each factor counts"), keeps each record's grade history, standing, place in force and links, and lists the events now due. It is also the replay engine the verifier calls.

- Items are counted only from logged facts, once per their rule: per record, per distinct cited record, per citing session, per capture path, per pair, or per record per UTC day.
- `due_events(now)` lists lineage, age, place and link events whose key is not yet in the log, so a second call after they are written returns nothing.
- Folding from scratch and folding one item at a time give the same state at every seq.

```rust
pub struct State { /* as of a seq */ }
impl State {
    pub fn new(rules: &'static Shipped) -> State;
    pub fn apply(&mut self, item: &LogItem) -> Result<(), StateError>;        // seq order only
    pub fn as_of(log: &dyn FactLog, at: Seq, rules: &'static Shipped) -> Result<State, StateError>;
    pub fn record(&self, id: &RecordId) -> Option<&RecordView>; // counts, levels, grade, history, standing, place, links
    pub fn due_events(&self, now: Period) -> Result<Vec<Record>, StateError>;
}
pub fn replay(log: &dyn FactLog, event: &LogItem) -> Result<Replayed, StateError>;
pub fn verify_written(log: &dyn FactLog, at: Seq) -> Vec<WrittenFinding>;
```

**Borrows.** Log position as time (DSS `packages/code-state/dss_code_state/resolver.py:88-150`). **Avoids** DSS's decay that depends on when a pass runs (section 9).

**Size.** 1,000-1,500 / 1,000-1,500.

#### `pneuma-screen` (F4)

**Purpose.** The secret screen of design 6: a local scan for keys, tokens and passwords before a blob is sealed.

- **Streams.** Capture runs the screen on every stream it seals: the prompt, the reply, each tool input and tool output, pasted text, display copies and capture-card text. The witness compare runs before redaction (design 6); everything after it reads only redacted bytes. The term index, quote spans and the similarity model never see a byte the screen removed.
- **Classes, declared.** Screen v1 has six classes, in a small declared grammar, not regular expressions, so Python and Rust agree exactly: `private-key` (a private-key header line through its footer, or to the end); `provider-key` (literal prefix, character set and length range); `url-userinfo`; `bearer` (an `Authorization: Bearer` or `Basic` value); `jwt` (three base64url parts joined by dots, the first starting `eyJ`); `secret-assign` (`key | token | secret | password` assignments with a minimum value length and character set). Placeholders such as `$VAR`, `<...>` and a fixed list of dummy words are excluded. There is no class for long hex or long mixed runs, email addresses, IP addresses, phone numbers or decentralised ids: such classes match commit hashes, content hashes and pneuma's own `record://sha256:<hex>` citations in ordinary coding chats, and personal data is outside screen v1 (question 14).
- **Redaction.** Each hit becomes `[redacted:<class>]`, repeated until a pass finds nothing (at most 3 passes; a test pins it), before any truncation.
- **What is kept.** Per-class counts and the screen version, in the record's profile data. No fingerprint of a secret is kept anywhere. Buffers that held a hit are zeroed.
- **Leftovers.** A second scan of the redacted output runs the same six classes with looser lengths, and returns counts per class only. Leftovers are expected to be zero. When they are not, the record is still written at once, never held: its profile data carries the leftover counts, and its `why` carries the token `screen-leftovers`. Nothing else changes, so a false leftover costs a label, never a capture.

```rust
pub const VERSION: u32 = 1;
pub fn scan(b: &[u8]) -> Vec<Hit>;                        // class and byte range only
pub fn redact(b: &[u8]) -> Redacted;                      // bytes, counts per class, passes
pub fn leftovers(b: &[u8]) -> BTreeMap<Class, u32>;
pub fn scan_without(b: &[u8], p: Pattern) -> Vec<Hit>;    // Pattern::ALL
```

**Borrows.** From Ayva's log export: the shape of named rules with per-class counts (Ayva `deploy/ubuntu/logs-export/export_journal.py:39-52`) and a second scan over the redacted text that returns counts only (`:54-65`, `:77-84`), with only the six classes above taken from its lists; the pattern classes of DSS's repository check (DSS `.github/workflows/privacy-check.yml:45-95`). **Avoids** Ayva's hex-run, long-value, email, IP-address, phone and decentralised-id classes (`:46-51`, `:61-64`), which would redact hashes and record ids that pneuma's own citations need.

**Size.** 300-500 / 350-550.

#### `pneuma-vault` (F4; erasure F5)

**Purpose.** The glue over the evidence store's store/0 log (design 6, "Writing"). The only crate that writes the log, blobs and key file. Linux CI covers it through `MemLog`, `SqliteLog` in temporary folders, `ScriptClock` and `SeedSigner`.

- **Layout.** `store/` holds CER's files only (`log.db`, its `-wal` and `-shm`, `LOCK`); `init` needs it empty. Beside it: `blobs/<random id>`, `keys`, `keys.recovery`, the sealed index snapshot, the sealed idempotency map, and `similarity/<model hash>/` with a `current` pointer file.
- **Init and open.** `init` creates the store and writes every shipped rule set as a `rules` record; each open writes, in one batch, any shipped set whose hash the log does not yet hold (`pneuma-decide`, "Rule-set records").
- **Idempotency.** Inside CER's lease and before it seals a blob, the ingester looks up the batch's idempotency keys (`pneuma-profile`) in the idempotency map. A hit returns the receipts of the batch that wrote that record, read back from the log, and writes no blob and no entry. The prompt's key is how "the prompt if new" is decided. The map is derived: kept in memory, sealed beside the index snapshot under the snapshot key, and rebuilt past its header's seq from the keys inside each live record's blob. A crash between the blob's sync and `commit` therefore leaves an orphan blob (swept at start-up) and no row; a crash after `commit` leaves a record whose row the rebuild finds. The map also holds each live record's keyed witness hash, which erasure uses to find matching copies.
- **One batch per capture.** Write and sync the blob, then `commit` (CER `crates/evidence-store/src/api.rs:506`) the prompt if new, the turn, any witness, the place claim, the grade record and verified uses: all or nothing, one `received_at`, past the last batch's: CER truncates its clock's reading to the millisecond and gives a batch the last one's time when its clock repeats, steps back or its next reading falls in the same millisecond as the last batch's (CER `crates/evidence-log/src/clock.rs:74-79`), and `pneuma-state` reads a run of equal times as one write batch, so the vault waits for its clock past the last batch's time, or refuses the write (`docs/contracts/state.md`, reading 1; section 12, question 28). Events in a lane use `append_if_heads` (`:521`), so a race gives `S_STALE_HEADS`, never a fork. One ingester holds CER's lease (CER `crates/evidence-store/src/sqlite/lease.rs:1-43`); CER's writer opens in WAL mode with full sync (CER `crates/evidence-store/src/sqlite/mod.rs:139-140`).
- **Durable on macOS.** On Apple targets a plain `fsync` leaves data in the drive's cache, and the store's writer, as it came from CER, sets neither of SQLite's `fullfsync` pragmas, which pneuma did not reach without changing the store's code. So after each `commit`, and before any receipt is returned, the vault calls `sync_durable` on `store/log.db-wal`, opened read-only; `F_FULLFSYNC` flushes the whole drive cache, including the pages SQLite has already handed to the system. Writes of blobs, the key file, the snapshot, the map and the anchor file go through the same seam. `sync_durable` is `File::sync_all`, which is expected to issue `F_FULLFSYNC` on Apple targets; that, and its cost per batch, are confirmed on a Mac (question 25). On Linux it is `fsync`. A capture batch hands its blob files and folders to the drive with plain `fsync` and flushes the drive's cache once with the key file, rather than once per file (E09-T05; the owner's decision of 2026-12-17). The macOS CI job compiles the Apple path (section 4.5).
- **Blob `pneuma-blob/0`.** XChaCha20-Poly1305 with a 24-byte nonce under a random data key per record. AAD is the format id, the blob id and the record id. Plaintext: a 32-byte random salt, a keyed hash (witness key) of the witness bytes before redaction, the record's idempotency keys, then the redacted captured bytes. `content.hash` is the SHA-256 of that plaintext, so a guess cannot be confirmed, even after erasure. Blob ids are random and one blob belongs to one record, never shared between matching copies, so erasing one record never orphans another.
- **Key file `pneuma-keys/0`.** Generation; data keys by blob id; witness key; id key; term key; snapshot key; the recovery public key. Sealed under that generation's key-encryption key, with format and generation (and each wrapped key's blob id) in the AAD. Written to a temporary file, synced, renamed, folder synced. Keys shorter than 32 bytes are refused.
- **Recovery** (F5.5; question 7). `keys.recovery` holds the current generation's key-encryption key sealed to the recovery public key (X25519 key agreement, then XChaCha20-Poly1305), written at every rotation before the previous one is deleted. A rotation never needs the recovery secret, and the recovery secret alone opens the newest generation, so it restores every record that has not been erased and no record that has. Showing the secret once and storing the vault key in the keychain wait for the app.
- **Erasure** (one module owns every delete):
  1. delete the record's data key;
  2. write key-file generation n + 1, with a new snapshot key, under a new key-encryption key, and seal that key to the recovery public key;
  3. put generation n + 1's key-encryption key in the `KeyStore`, then delete generation n's and its recovery copy;
  4. delete the blob, the record's index rows, its idempotency rows (a key built from a client event id stays as an erased row; question 26) and its similarity entries;
  5. reseal both indexes and the idempotency map under the new snapshot key;
  6. rebuild CER's write-ahead log: with readers closed, drop and reopen the CER writer through `SqliteLog::open` (CER `crates/evidence-store/src/sqlite/mod.rs:286`), so SQLite folds `log.db-wal` into `log.db` on last close. CER's log holds no content, so this removes only stale pages;
  7. append the tombstone `pneuma/erasure@1`. It lists what remains: the record object (salted hash, codes, ids, counts); its entry (seq, `received_at` and CER's `epoch`); its attestations; every checkpoint root covering it; the events that name it (grade, lineage, link, use, check, place and witness events, and any rule run keyed on it), which hold ids and codes only (question 4); matching copies that stay; a key built from a client event id, if any (question 26); and exports and backups made before. It lists what was removed: the blob, the data key, the index rows, the idempotency rows and the similarity entries.
- **Matching copies.** The same bytes can arrive as a hook capture, a differing display copy, a paste and a sibling, each its own record with its own blob. Before step 4 the vault lists the records joined to the erased one by sibling or witness events, and those whose keyed witness hash equals its own (from the idempotency map, never by reading plaintext). The erasure result returns them, so the caller can erase them too; nothing waits for an approval, and the tombstone names each that stays.
- **Reads.** `BlobState` is `Live`, `Erased` (a tombstone exists), `Missing` or `Altered`. The verifier reports an erased blob as erased, not missing, as CER's roadmap plans (CER `docs/roadmap.md:295`).
- **Hit verification.** At open the vault calls CER's `prove::inclusion` (CER `crates/evidence-store/src/prove.rs:157`) once against the newest checkpoint, which checks the checkpoint's signature and that the stored entries give its root, and keeps every entry's leaf hash in memory (32 bytes each, about 1.6 MB at 50,000). Entries after that checkpoint are checked along the entries' hash chain from it; with no checkpoint yet, from the first entry. If the stored entries do not give the signed root, every record that checkpoint covers is unverified. Per hit, recall asks the vault to re-read the object's bytes and check that they hash to the id its checked entry names, then to open the blob and check `content.hash`: one object read, one decryption and two SHA-256 passes, timed inside gate C's recall limit. Nothing is re-proved from the log per query, since `prove::inclusion` reads every leaf.
- **Retries.** A retry that finds a blob, export or anchor file already written succeeds only if the bytes are identical.
- **Checkpoint.** Once per finished idle-pass run, through `checkpoint` (CER `crates/evidence-store/src/api.rs:543`) with a `&dyn Signer` (CER `crates/evidence-store/src/signer.rs:23`).
- **Unsigned tail.** Entries written since the newest checkpoint are hash-chained but carry no store signature until the next one. The verifier reports their count, never as a finding; whether each capture batch should also be signed is question 24.
- **Anchor file `pneuma-anchor/0`.** `log_id`, `store_key`, the checkpoint object and its signature line, `size`, `head`, `root`. To check it: compare `log_id`; verify the signature line offline; if the log has grown, a consistency proof from the anchor file's size (CER `crates/evidence-store/src/prove.rs:317`); if the size is equal, compare roots.
- **Export.** CER's `export` (CER `crates/evidence-store/src/export.rs:101`) plus each record's codes by name as decimal strings and the rule-set records. Verified by `verify_export_dir` and `pneuma-verify`; blob checks stay vault-only.
- **Start-up sweep.** A blob no record names is an orphan from a crash before `commit`, and is deleted.
- **Seams.** `KeyStore` (`MemKeyStore` and a file-backed store for tests; the keychain is deferred); `Entropy` (getrandom, or a seeded stream in vectors); `sync_durable`; CER's `Signer` (`SeedSigner`, CER `crates/evidence-store/src/signer.rs:47`) and `Clock` (CER `crates/evidence-store/src/clock.rs:27`); `FaultPoint`, which tests use to stop at each step of a batch, a rotation, an erasure or a write of the anchor file.

```rust
pub trait KeyStore { fn current(&self) -> Result<(Gen, Kek), VaultError>;
                     fn put(&mut self, g: Gen, k: Kek) -> Result<(), VaultError>;
                     fn delete(&mut self, g: Gen) -> Result<(), VaultError>; }
pub trait Entropy { fn fill(&mut self, buf: &mut [u8]); }
pub trait Derived { fn drop_record(&mut self, id: &RecordId); fn reseal(&mut self, k: &SnapshotKey) -> Vec<u8>; }
pub fn sync_durable(f: &std::fs::File) -> std::io::Result<()>;    // F_FULLFSYNC on Apple targets
pub enum Written { New(Vec<Receipt>), Already(Vec<Receipt>) }      // Already: nothing was written
pub struct Vault<L> { /* the one ingester */ }
impl<L: LogWrite> Vault<L> {
    pub fn write_capture(&mut self, b: CaptureBatch) -> Result<Written, VaultError>;
    pub fn append_events(&mut self, ev: &[Record]) -> Result<Vec<Receipt>, VaultError>; // duplicate is success
    pub fn open_blob(&self, id: &RecordId) -> Result<(BlobState, Option<Zeroizing<Vec<u8>>>), VaultError>;
    pub fn verify_hit(&self, id: &RecordId) -> Result<HitCheck, VaultError>;              // per hit, no proof
    pub fn erase(&mut self, id: &RecordId, why: ErasureReason, derived: &mut [&mut dyn Derived])
        -> Result<Erasure, VaultError>;                                                   // tombstone and copies
    pub fn checkpoint(&mut self, s: &dyn Signer) -> Result<CheckpointInfo, VaultError>;
    pub fn anchor_file(&self) -> Result<AnchorFile, VaultError>;
    pub fn facts(&self) -> Result<impl FactLog + '_, VaultError>;
    pub fn export(&self, out: &Path) -> Result<ExportInfo, VaultError>;
}
pub fn check_anchor(r: &dyn LogRead, a: &AnchorFile) -> AnchorVerdict;
pub fn restore(dir: &Path, secret: &RecoverySecret, into: &mut dyn KeyStore) -> Result<Restored, VaultError>;
```

**Borrows.** From Ayva: the minimum key length (Ayva `packages/evidence/dss_evidence/activity_peo.py:31`, `:52-58`); success on a retry only when the bytes already there are identical (Ayva `packages/evidence/dss_evidence/activity_ledger.py:55-70`); key custody that keeps at most two generations, lets the previous key still open its file during a change, and keeps keys outside backup paths (Ayva `deploy/ubuntu/appdeploy/tests/test_e55_t29_seal_custody.py:78`, `:97`, `:112`). From CER: every function cited above, used unchanged.

**Size.** 1,450-2,150 / 1,200-1,750.

#### `pneuma-capture` (F4 thin; F8)

**Purpose.** Client-neutral capture (design 6), driven by a hook-event model so no client is needed in CI, plus verified use at turn close (design 5).

- **Events.** `PromptSubmitted`, `ReplyStopped`, `ReplyDisplayed`, `PasteReceived`, `CardCalled`, `ActTaken` (copy, reuse, attach), `ToolUsed`, `SessionEnded`, `Tick(now)`. Each carries client, session, turn id, the client's own event id when it has one, bytes and declared parts. Hook input is labelled unauthenticated.
- **Re-delivery.** Every event that would write a capture goes through the vault's idempotency lookup first (`pneuma-vault`), so a second delivery returns the original receipts and writes nothing.
- **Turn close.** A new prompt, session end, or an idle timeout, which is a setting and never a rule input. A closing prompt goes into the same batch as the turn's `next-prompt` event.
- **Late and out-of-order deliveries.** The capturer keeps, per session, the prompts that arrived before the stop they close. A stop that arrives after its next prompt is closed at once, with that prompt's `next-prompt` event in its batch. A delivery for a session that has already ended, or for a turn already closed by idle timeout, is written as its own capture, flagged `late` in its profile data, with `received_at` taken at ingest like any other; it never reopens a written batch. Whether the hook side spools deliveries while the app is down is the app's question (section 11).
- **Taint sources** (design 7, "Taint"). `ToolUsed { kind }` reports a tool call by kind, never its content. When its kind is in the evidence set's `taint_sources` list, the capturer writes a `taint` event for the session from that seq: every reply closed after it in that session is tainted, to the session's end, and replies closed before it are not. Receiving a tainted record in `hits[]` or from `get` taints the turn the same way (`pneuma-recall`).
- **Streams.** The screen (`pneuma-screen`) runs on the prompt, the reply, each tool input and output, pastes, display copies and card text before anything is sealed; a non-zero leftover count is written with the record, never held.
- **Siblings.** Every version (repeated stops, rewinds, edits) is its own record, linked as a sibling; the version carried forward is the last before the next prompt. A person's edit is a new record with a `human` actor.
- **Witness.** A display-hook copy that matches the stopped reply is a witness (truth); one that differs is kept as its own capture and named in a `check` fact.
- **Pastes.** Kept as "saved, not yet in recall" until a capture by another path matches; the match is then a witness and a copy. A second paste is care, never a witness.
- **Capture cards.** The session id is minted per chat; cards are numbered under it, each linking to the previous one. Collapsed at write; Thin once its witness arrives and its session id resolves.
- **Automated prompts**: a non-person actor and no care (MVP (l)).
- **Provenance items** come from client data only, never typed by the person or passed by a model.
- **Order of work for one turn**: screen; witness compare before redaction; verified use; place; grade inputs; one batch.
- **Verified use.** Inputs: the reply, the session's use facts since its prompt (since its previous turn for a card), the returned records' texts, and a `ScopeCounter`. A quote adds a link item and a truth item to both records, plus care to the used record; an id alone adds one link item to each; each counts once per citing session, and only from a captured, untainted reply. A record only in `inferred[]` counts when quoted: the quote is the evidence, not the similarity.
- **Unused count.** At most one per session for a returned hit the captured reply does not use; a verified use resets it. A return with no captured reply counts as neither; an `inferred[]`-only record gets no count. It orders recall and never changes a grade.

```rust
pub enum HookEvent { PromptSubmitted(Turn), ReplyStopped(Turn), ReplyDisplayed(Turn), PasteReceived(Paste),
                     CardCalled(Card), ActTaken(Act), ToolUsed(ToolUse), SessionEnded(SessionRef), Tick(Timestamp) }
pub struct ToolUse { pub session: SessionRef, pub turn: String, pub kind: ToolKind }  // no content
pub struct Capturer<'v, L> { /* vault, settings */ }
impl<L: LogWrite> Capturer<'_, L> {
    pub fn on_event(&mut self, e: HookEvent, scope: &dyn ScopeCounter) -> Result<Written, CaptureError>;
}
pub fn build_batch(state: &State, t: &ClosedTurn, keys: &BatchKeys) -> Result<CaptureBatch, CaptureError>; // pure, vectored
pub fn verified_uses(reply: &str, uses: &[UseFact], texts: &dyn TextSource, scope: &dyn ScopeCounter,
                     rule: &QuoteRule, mirror: &[&str]) -> Vec<VerifiedUse>;
pub fn unused_counts(state: &State, session: &SessionRef) -> BTreeMap<RecordId, u32>;
```

**Borrows.** DSS's prompt and reply of a turn written together (DSS `apps/backend/backend/fieldx_kernel/orchestrator.py:4425-4432`); Ayva's recorded times, so a retry writes the same bytes (`pneuma-profile`). **Avoids** keeping only the final reply after a regeneration, and tagging every retrieved record as used (section 9).

**Size.** 900-1,350 / 800-1,250.

#### `pneuma-similar` (F6)

**Purpose.** The similarity half's interface and everything about it that can be made deterministic (design 7, "The similarity half"). The real model, its runtime and its timings are deferred.

- **`SimilarityModel`**: `version()` covers the model, its runtime build and settings; `vector(text)`.
- **Scores** become `Hundredths` (0 to 100) by rounding down; that is the only form other crates see. Floats live only in the adapter module.
- **Search** compares the query with every entry, with no approximate index; ties break by record id. The floor and the limit of 5 for `inferred[]` are parameters.
- **Failure.** If the model cannot run, `inferred[]` is empty and a notice says why.
- **Rebuild** builds beside the old index and switches the `current` pointer with one rename; the old index serves until then. Erasure removes entries from every index folder.
- **The test model.** Integer counts in 64 buckets, each normalised word going to the bucket given by SHA-256 of a fixed label and the word, modulo 64. Hundredths are exact: the largest h with h²·|a|²·|b|² ≤ 10,000·(a·b)². Python reproduces it on any machine.

```rust
pub struct Hundredths(u8);
pub trait SimilarityModel { fn version(&self) -> ModelVersion; fn vector(&self, text: &str) -> Result<Entry, ModelError>; }
pub struct SimilarIndex { /* entries by record id */ }
impl SimilarIndex {
    pub fn build_beside(dir: &Path, m: &dyn SimilarityModel, items: &mut dyn Iterator<Item = (String, String)>) -> Result<Built, SimilarError>;
    pub fn swap(dir: &Path, b: Built) -> Result<(), SimilarError>;
    pub fn search(&self, q: &Entry, floor: Hundredths, limit: u8) -> Vec<(String, Hundredths)>;
    pub fn drop_record(&mut self, id: &str);
}
pub struct TestModel;  // integer buckets
```

**Borrows.** DSS's cache keyed by model and content hash, so the index is derived and rebuildable (DSS `packages/evidence/dss_evidence/vector_cache.py:1-28`). **Avoids** clearing the cache before a rebuild (section 9).

**Size.** 300-500 / 250-400.

#### `pneuma-recall` (F4 thin; F9)

**Purpose.** The exact half and the query (design 7).

- **Query** (design 7, "The query"): `{query, place?, includes?, near?, kinds?, since?, until?, client?, model?, session_id?, cites?, inferred? = true, limit <= 20}`. Refusals: `limit` above 20; "cites at least k" above 16, with `why_not: cites-above-16`; a place at the core, which is an unknown place (`docs/decisions.md`, 2026-12-06, "Codes-and-walks readings"). `cites` is a decimal string, added by this plan (section 12, question 18).
- **Steps 1 to 9** of design 7, each with typed outputs. Scope is enforced in the index key, by default the caller's client and project; `get` of an id out of scope gives `why_not: out-of-scope`. Skip and abstain reasons come from the recall rule set.
- **Order key**, total: tier (descending); shared-category depth with `near` (descending); terms matched (descending); rarest matched term, by document frequency (ascending); fade ticks (ascending); similarity in hundredths (descending); unused count (ascending); checkpointed first; seq (descending); record id last.
- **Budget.** A query that hits its work budget returns what it has with `truncated: true` and `why_not: budget`, never an abstain reason.
- **Verification.** Hits are verified against the newest checkpoint, newer ones by the hash chain from it, through the vault's `verify_hit`: the entry's leaf hash was checked once at open, and each hit costs one object read, one decryption and two hashes (`pneuma-vault`, "Hit verification"). A hit that fails is dropped with `none-verified`. Erased records are never returned to models.
- **Siblings before their fold.** Until the idle pass writes a fold, a reply's versions would each match as separate hits. Recall joins records linked by sibling or witness events into one hit at query time, showing the version the fold will carry forward (the same plain-code choice the idle pass makes) with a `siblings` count and an `unfolded` token in its `why`. After the fold the same hit comes back without the token, so repeated stops and rewinds neither flood results nor inflate counts.
- **Term ids.** 16 bytes: the first half of HMAC-SHA256(term key, `"pneuma-term/1"`, 0x00, the normalised word). `TermId` has no integer conversion. Lookup never creates an entry; unknown terms are reported.
- **Term normaliser v1**: the record's text view from `pneuma-match` (so a JSON tool payload gives its string values, not its keys or numbers), then UAX #29 words, then std's `to_lowercase`; no NFC or NFD. The index reads only redacted bytes. The normaliser and text-view versions and `char::UNICODE_VERSION` are part of the index identity, so a compiler with other Unicode tables rebuilds the index once instead of reading it wrongly; a test fails with a clear message when `char::UNICODE_VERSION` differs from the value recorded beside the pinned toolchain (section 4.5).
- **Index.** Kept in memory, rebuilt from the log, sealed to a `pneuma-snapshot/0` file under the snapshot key, with a header of last applied seq, index identity and rule-set hashes. The thin exact index is sealed in pieces as `pneuma-snapshot/1` since E54-T04 (vault contract, section 11.4). A snapshot whose header does not match is rebuilt. Divisibility uses prime-count rows, keeping `pneuma-codes`' check that `FactorIndex::query` equals `query_by_division` (`crates/pneuma-codes/src/index.rs:115`, `:152`).
- **`why`**: typed tokens (`under`, `depth`, `terms`, `grade`, `score`, `tie-similarity`) through one fixed template, with no free text and no query text.
- **Taint.** A turn that receives a tainted record in `hits[]` or from `get` is tainted, and so is everything the model then writes. Tainted records never appear in `inferred[]` or the brief.
- **Brief** (a reading; section 12): the session's own last turns plus the top hits of an implied recall over the same scope and skips, untainted only, within a fixed size budget; it writes a use fact as `get` does.
- **Use facts** name the calling client and session and every returned id, `inferred[]` included; never the query text.
- **Views** (F9.3) for design 7's other tools and resources: `lineage(record)`, the events that name the record (supersessions, contradictions, siblings, folds, links, grade changes), each with its run stamp and the why and why-not recomputed from its rule run; `history(record)`, its grade, place and links at each seq where one changed (a reading; question 27); `places(scope)`, the open categories with their codes as decimal strings and the number of records placed at each in the caller's scope, never unmet or uncovered counts (design 8: those are the viewer's); `session(id)`, the session's records in log order with grades and places. Views return ids, codes, grades, places and `why` tokens, never record text, so they write no use fact; refusals (`out-of-scope`, `unknown-record`) are values. `verify` is `pneuma-verify`'s.

```rust
pub struct TermId([u8; 16]);
pub fn terms(s: &str) -> Vec<String>;                                 // term normaliser v1
pub struct ExactIndex;
impl ExactIndex {
    pub fn rebuild(log: &dyn FactLog, texts: &dyn TextSource, k: &TermKey) -> Result<Self, RecallError>;
    pub fn apply(&mut self, item: &LogItem, texts: &dyn TextSource) -> Result<(), RecallError>;
    pub fn seal(&self, k: &SnapshotKey) -> Vec<u8>;
    pub fn open(b: &[u8], k: &SnapshotKey, identity: &IndexIdentity) -> Result<Self, RecallError>;
}
impl ScopeCounter for ExactIndex { /* phrase lookup by postings, then a byte check */ }
pub fn recall(ix: &ExactIndex, sim: Option<&SimilarIndex>, state: &State, q: &Query, caller: &Scope, now: Period)
    -> Result<(Answer, UseFact), RecallError>;
pub fn get(/* … */) -> Result<(GetAnswer, UseFact), RecallError>;   // withheld or absent, with a reason
pub fn brief(/* … */) -> Result<(Brief, UseFact), RecallError>;
pub fn lineage(state: &State, id: &RecordId, caller: &Scope) -> Result<Lineage, WhyNot>;
pub fn history(state: &State, id: &RecordId, caller: &Scope) -> Result<History, WhyNot>;
pub fn places(state: &State, caller: &Scope) -> Places;               // codes as decimal strings
pub fn session(state: &State, id: &SessionRef, caller: &Scope) -> Result<SessionView, WhyNot>;
```

**Borrows.** From DSS: scope as a key range inside the index read (DSS `apps/backend/backend/retrieval/sqlite_qp_index.py:1441-1444`); ties broken by id (`:1452-1458`); named `truncated` outcomes on a row or time cap (`:1326-1377`); a normaliser version that is part of the index id (DSS `apps/backend/backend/search/token_index.py:74-108`); the known-and-unknown benchmark's shape, its three query classes (present, absent and borderline, DSS `apps/backend/backend/benchmarks/dss292_known_unknown_benchmark.py:1-11`), lengths 4, 8, 16 and 32 and seeds 193, 42 and 7 (`:46-52`), scored per class with exact counts (section 5.10) rather than DSS's rate gates (`:752-756`); versions joined at query time, where DSS doubled results until a version was demoted (DSS `apps/backend/backend/search/service.py:406-411`). **Avoids** movement rules on word ids and an order with no unique last key (section 9).

**Size.** 1,400-2,100 / 1,150-1,700.

#### `pneuma-idle` (F10)

**Purpose.** The idle pass's logic (design 5, "Regrading during and between turns"). Scheduling by the OS's idle time is deferred; here a run is called with a budget.

- **Run key**: start seq, period, rule-set hashes and model version. A run reads as of its start seq, across resumes. `pneuma/idle-run@1` events mark started, stopped (with the reason and what was left) and finished. Resume reads the latest unfinished run from the log.
- **Steps, in log order**: fold siblings; propose links from shared use; recount and write due events; update uncovered counts; rebuild the similarity index beside the old one.
- **Relinking.** A move retires the links that depended on the old path and adds those the new path supports, and both records are recounted, in one batch (design 5).
- **Budgets** (`Steps(n)`, `Writes(n)`, batch size) are settings. They decide where a run stops, never what an event says.
- **One checkpoint** at the end of a finished run.
- **A new rule version.** When an open writes a shipped set with a new hash, the next run re-runs the affected decisions under it, within its budgets (design 9). Events written under the old version keep verifying against it; new ones name the new version.
- **Never**: opening a category; counting a model-written record's citation toward the cited record; counting a tainted record; deleting content.

```rust
pub struct RunKey { pub start: Seq, pub period: Period, pub rules: Vec<String>, pub model: Option<ModelVersion> }
pub enum Budget { Steps(u64), Writes(u32) }
pub fn run<L: LogWrite>(v: &mut Vault<L>, state: &mut State, ix: &mut ExactIndex, sim: Option<&mut SimilarIndex>,
                        b: Budget, batch: u32, signer: &dyn Signer) -> Result<RunReport, IdleError>;
pub fn run_without(/* … */ step: IdleStep) -> Result<RunReport, IdleError>;   // IdleStep::ALL
```

**Size.** 600-900 / 600-900.

#### `pneuma-verify` (F4 thin; F10)

**Purpose.** Design 5's verifier: recompute every code, grade, decay and demotion as of any seq, and replay every rule run.

| Finding | Meaning |
|---|---|
| `log-invalid` | CER's report fails (CER `crates/evidence-store/src/verify.rs:48`, `:144`) |
| `profile-invalid` | a record breaks the profile |
| `hash-mismatch`, `decrypt-failed` | a blob does not match its record or does not open |
| `blob-missing`, `blob-altered` | no blob and no tombstone; or bytes changed |
| `code-mismatch` | a code differs from the walk rule's |
| `grade-mismatch`, `decay-mismatch`, `demotion-mismatch` | a written grade, age event or demotion differs from the recomputed one |
| `rule-replay-mismatch` | a run's conclusion differs on replay, naming the rule |
| `rule-set-unknown` | an event names a rule set the log does not hold |
| `negative-age` | a record's age is below zero |
| `anchor-mismatch` | the anchor file does not match the log |

An erased blob is reported as erased, separately, never as a finding. The report also gives the count of entries since the newest checkpoint (the unsigned tail), never as a finding. Each finding names the record, seq, and the factor or rule. A small binary, `pneuma-verify-export`, checks an export in a fresh process with no keys.

```rust
pub enum Finding { LogInvalid, ProfileInvalid, /* … */ AnchorMismatch }  // Finding::ALL
pub fn verify_vault<L: LogRead>(v: &VaultReader<L>, as_of: Seq) -> Report;     // findings, erased list
pub fn verify_export(dir: &Path) -> Result<Report, VerifyError>;
pub fn verify_without(/* … */ check: Finding) -> Report;
```

**Borrows.** DSS's named reason per failure (DSS `apps/backend/backend/fieldx_kernel/telemetry_invariants.py:607-648`); CER's verifiers.

**Size.** 400-700 / 400-600.

#### `pneuma-synth` (tests only; F4 onward)

**Purpose.** A language-neutral scenario format, seeded synthetic data, the spine and MVP scenarios, the 50,000-record vault and the timing binaries.

- **Steps**: `capture`, `paste`, `card`, `recall`, `get`, `brief`, `reply` (with quotes and ids), `act`, `place`, `retract`, `supersede`, `contradict`, `taint`, `erase`, `idle` (with a budget), `clock` (advance in milliseconds), `checkpoint`, `export`, `verify`, `expect` (ids, grades, places, answers, findings).
- **Text**: pseudo-words from a seeded xorshift64* generator over a fixed syllable table, stated so Python reproduces it; a few multilingual phrases written for these tests, as `utf8_hex`. Never text from a real conversation or repository.
- Every scenario runs on `MemLog` and on `SqliteLog`. Expected outcomes come from the Python references, never from the Rust under test.
- **Synthetic vault shape** (F6.2), from one fixed seed: about one prompt per reply; sessions mostly of 2 to 10 turns, with a few of several hundred; reply lengths log-normal around a few hundred characters with a tail to about 150,000; bursty periods, with peaks about ten times the median; a share of empty replies (present, but empty); tool turns with JSON payloads. The shape follows aggregate counts of archived DSS ledgers, never their text.
- **Quote-pair harness** (F7.2): a binary that samples (reply, record) pairs from a vault whose quote check sits near its limits (10 to 14 words; 2 to 4 other records), writes them with the rule's verdict to a JSON file for a person to label, reads the labels back and reports false uses with the bound that zero false uses in n pairs gives (below 1% at 95% confidence for n of 300 or more). In the foundation it runs on synthetic vaults only; labelling waits for a person (design 12, item 8).

**Size.** 700-1,200 / scenario files 600-1,000.

---
## 4. Workspace foundations

### 4.1 Cargo

Changes to the root `Cargo.toml`:

- `resolver = "3"` (now `"2"`, `Cargo.toml:2`). Resolver 2 ignores `rust-version` when it picks versions: in a scratch test it locked `proptest` 1.12.0, which needs Rust 1.88, under `rust-version = "1.75"`. Resolver 3 respects it, and works with edition 2021.
- `rust-version = "1.89"` stays (`Cargo.toml:13`). It is forced by `rusqlite` 0.43, which `pneuma-store` uses. The whole dependency set below passes `cargo +1.89.0 check --workspace --all-targets --locked`.
- `edition = "2021"` and `publish = false` stay (`Cargo.toml:12`, `:14`).
- `license = "Apache-2.0"` in `[workspace.package]`, and `license.workspace = true` in every crate: the owner's answer to section 12, question 1, on 2026-12-07. The repository's `LICENSE` holds the text, and `pneuma-scan deps` fails a crate whose licence is anything else (`docs/contracts/scan.md`, section 9.2).
- The dev-profile `opt-level = 3` for the evidence store's arithmetic and SHA-256 stays (`Cargo.toml:35-42`); `chacha20poly1305` joins it if vault tests are slow in debug.
- `Cargo.lock` stays committed, and every cargo step in CI uses `--locked`.

### 4.2 Lints

A crate cannot add lints beside `[lints] workspace = true` (checked with cargo 1.100), so the floor is in the workspace and the rest at each crate root.

```toml
[workspace.lints.rust]
unsafe_code = "forbid"

[workspace.lints.clippy]
print_stdout = "deny"   # stdout will carry the MCP channel
dbg_macro = "deny"
todo = "deny"
unwrap_used = "deny"    # clippy.toml: allow-unwrap-in-tests = true
```

**Pure crates** (the four spike crates, `pneuma-rules`, `pneuma-profile`, `pneuma-grade`, `pneuma-match`, `pneuma-place`, `pneuma-decide`, `pneuma-state`, `pneuma-screen`, and `pneuma-similar` outside its adapter):

- a crate-root `#![deny(clippy::float_arithmetic, clippy::disallowed_methods, clippy::disallowed_types)]` (`pneuma-similar` allows floats in its adapter module only);
- a per-crate `clippy.toml`: a copy of the disallowed lists for file system, network, process, thread and clock in CER `crates/evidence-coordinate/clippy.toml` (82 lines; `crates/evidence-log/clippy.toml` holds the same lists with other reason strings), with pneuma's own reasons, plus `std::collections::HashMap` and `HashSet`, and `allow-unwrap-in-tests = true` again, since a crate's file replaces the root one;
- `pneuma-match` also disallows std's Unicode predicates (section 3.3).

The four spike crates join these rules in F0; any `HashMap` there becomes a `BTreeMap`.

### 4.3 Dependencies

All resolve together and compile on 1.89. `x25519-dalek` 3.0.0 and `curve25519-dalek` 5.1.0 declare `rust-version` 1.85 and share `rand_core` 0.10 and `digest` 0.11 with the RustCrypto crates, so they add no duplicate version; F5.5 confirms them in the `msrv` and `deny` jobs.

| Crate | Version and features | Licence | Used by |
|---|---|---|---|
| `pneuma-evidence` | the workspace's, copied from CER at commit 015d60cd (Epic 43) | Apache-2.0 | profile, vault, verify; decide (dev, digest check) |
| `pneuma-log` | the workspace's, as above | Apache-2.0 | profile, vault |
| `pneuma-store` | the workspace's, as above; brings `rusqlite` 0.43 (`bundled`) | Apache-2.0 | vault, verify; synth |
| `pneuma-coordinate` | the workspace's, as above | Apache-2.0 | codes |
| `serde` | 1, `derive` (in use) | MIT OR Apache-2.0 | rules, scan |
| `serde_json` | 1 (in use) | MIT OR Apache-2.0 | match (text view of JSON parts), scan; tests |
| `sha2` | 0.11 (in use) | MIT OR Apache-2.0 | rules, similar, recall, vault, scan |
| `toml` | 1.2.3, `default-features = false`, `["std", "serde", "parse"]` | MIT OR Apache-2.0 | rules, scan |
| `thiserror` | 2.0.21 | MIT OR Apache-2.0 | every library's error enum |
| `unicode-segmentation` | `=1.13.3` (Unicode 17.0.0) | MIT OR Apache-2.0 | match |
| `hmac` | 0.13 | MIT OR Apache-2.0 | vault (witness and id keys), recall (term ids) |
| `chacha20poly1305` | 0.11, `["zeroize"]` (XChaCha20-Poly1305) | Apache-2.0 OR MIT | vault |
| `x25519-dalek` | 3.0.0, `default-features = false`, `["zeroize", "static_secrets"]`; brings `curve25519-dalek` 5.1.0 | BSD-3-Clause | vault (recovery, F5.5) |
| `zeroize` | 1.9, `["derive"]` | Apache-2.0 OR MIT | screen, vault |
| `getrandom` | 0.4.3 | MIT OR Apache-2.0 | vault only, behind the `Entropy` seam |
| `rustix` | 1.1.6, `default-features = false`, `["std", "fs"]`, Apple targets only; already in the lock through `tempfile` | Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT | vault only, behind the `Durable` seam: plain `fsync` on a Mac, where std's `sync_all` is always a full flush (E09-T05) |
| `proptest` | 1 (1.12.0 under resolver 3 at 1.89) | MIT OR Apache-2.0 | dev, every crate |
| `tempfile` | 3 | MIT OR Apache-2.0 | dev: vault, capture, idle, verify, synth |
| `rusqlite` | `=0.43`, `bundled` | MIT | store; dev: synth, for the hand-edited log test |

**Tools**: cargo-deny 0.22.3, run through its published workflow step because the tool itself needs Rust 1.95; cargo-mutants 27.1.0.

**Not used**, and why:

- `unicode-normalization`: its 0.1.26 carries Unicode 18.0.0 (its `src/tables.rs:18`), and nothing in pneuma normalises to NFC or NFD.
- `regex`: the screen uses a declared grammar that Python matches exactly.
- `rand`: entropy comes from `getrandom` behind a seam; tests use seeded streams.
- Date and time crates: periods are integer arithmetic on the store's timestamps.
- `rusqlite` directly, outside the store and one test: only `pneuma-store` owns a SQLite file. Its dependency, the one dev-dependency and any later use must be exactly `0.43` with `bundled`, because `libsqlite3-sys` declares `links = "sqlite3"` and two versions cannot coexist.
- A logging crate: run reports and error events are the record. Logging arrives with the app binary, with its content canary.

The repository's `NOTICE` carries CER's notice for the four store crates and says where they came from; it ships with any binary pneuma builds, with every other dependency's licence notice (section 11).

### 4.4 Supply chain: `deny.toml`

```toml
[graph]
targets = ["aarch64-apple-darwin", "x86_64-apple-darwin", "x86_64-unknown-linux-gnu"]

[advisories]
unmaintained = "all"
yanked = "deny"

[licenses]
allow = ["Apache-2.0", "MIT", "BSD-3-Clause", "Unicode-3.0"]
confidence-threshold = 0.93
[licenses.private]
ignore = false

[bans]
multiple-versions = "warn"
wildcards = "deny"
allow-wildcard-paths = true
deny = [
  { crate = "chrono",      reason = "periods are integers; unmaintained" },
  { crate = "reqwest",     reason = "no network connections (MVP f)" },
  { crate = "hyper",       reason = "no network connections (MVP f)" },
  { crate = "openssl-sys", reason = "RustCrypto only" },
]

[sources]
unknown-registry = "deny"
unknown-git = "deny"
allow-registry = ["https://github.com/rust-lang/crates.io-index"]
# No git source: the evidence store is the workspace's own (Epic 43).
allow-git = []
```

On a copy of the repository with these dependencies, `cargo deny check` reports advisories, bans, licences and sources all ok, with one duplicate-version warning (`syn` 2 and 3). Since the owner chose Apache-2.0 (section 12, question 1), `[licenses.private]` no longer skips the workspace's own crates, so a crate without a licence field fails the licence check; one with another allowed licence passes it, and `pneuma-scan deps` catches that (section 4.1).

### 4.5 CI

The existing jobs stay (`.github/workflows/ci.yml:13-54`), with `permissions: contents: read` (`:7-8`).

**Toolchain.** The `rust` job now takes a floating stable toolchain (`dtolnay/rust-toolchain@stable`, `.github/workflows/ci.yml:19`). F0.6 adds `rust-toolchain.toml` with an exact release (the stable one current at F0.6), which the `rust`, `vectors`, `no-network` and `scale` jobs use, so a new release can change neither clippy's verdict nor `char::UNICODE_VERSION` under them without a commit. A separate `stable` job runs the same checks on the newest release as an early warning; it may fail without blocking.

In this table, a push means a push to `main`. A standalone branch can run ordinary CI by manual dispatch. [CI trigger decision](decisions.md#ordinary-ci-triggers)

| Job | Trigger | What it runs |
|---|---|---|
| `rust` (existing) | push, PR | fmt; clippy `-D warnings`; debug and release tests; the 2,000-record determinism scenario; on the pinned toolchain |
| `stable` | push, PR; may fail | the `rust` job's steps on the newest stable release |
| `macos` | push, PR; slower, required before a release | on `macos-latest`: `cargo check --workspace --all-targets --locked`, then `cargo test --locked -p pneuma-vault` and the spine, so the Apple paths (`sync_durable`, file locks, renames and syncs) compile and run; no network namespace |
| `node` (extended) | push, PR | `tests/js/roundtrip.mjs`; `tests/js/profile.mjs`, which recomputes profile ids and event times through the evidence store's JavaScript reference, kept under `evidence/tools/reference/` |
| `vectors` (extended) | push, PR | every generator in `tools/vectors.toml` with `--check`, Python 3.13 |
| `msrv` | push, PR | `cargo +1.89.0 check --workspace --all-targets --locked` |
| `deny` | push, PR | `cargo deny check` |
| `purity` | push, PR | `pneuma-scan deps`; CER-style `cargo tree -e normal` checks per pure crate; the source check for clocks, files, network, processes and threads |
| `scan` | push, PR | `pneuma-scan leak`, `commits` (over the push or PR range), `primes`, `deletes`, `rules` |
| `no-network` | push, PR | `cargo fetch --locked`; then, inside one namespace with no network (`unshare -rn`, or `sudo unshare -n` where user namespaces are off), a named step `canary` that tries a TCP connect to a public address and a DNS lookup and must fail with a network error, then the release tests with `--offline`. The job fails if `unshare` is missing or the canary connects; a test over `.github/workflows/ci.yml` fails if the `canary` step is missing or no longer comes before the tests in the same namespace (MVP (f), Linux half) |
| `mutants` | manual, at the end of each milestone; `--in-diff` on PRs | `cargo mutants` per crate; fails on an unexplained survivor; `tools/hand_mutants.py` |
| `scale` | nightly, manual | the 50,000-record vault and the timing binaries; writes `timings.json` as an artefact and fails outside gate C's limits |
| `similarity-models` | manual only, outside the workspace | the F6.4 comparison of the two candidate models; never blocks |

### 4.6 Folders and commit order

```
docs/foundation.md                 this plan
rust-toolchain.toml                the exact toolchain for CI's pinned jobs
docs/contracts/<name>.md           one spec per contract
spikes/vectors/<name>/             vectors, one folder per generator (the spike's files stay)
tools/vectors.toml                 folder-to-generator manifest
tools/ref/                         the Python reference package (standard library only)
tools/make_<name>_vectors.py       one generator per contract
tools/hand_mutants.py, .toml       the hand-mutant runner and list
schemas/pneuma/<kind>@1.json       field tables, hashed into schema.hash
rules/<name>.toml                  the shipped rule sets
scan/allow.toml, scan/names.toml   leak-scan allowlist; hashed model names
scan/ordinary.toml                 lexicon terms that are also ordinary words, with reasons
spikes/similarity/                 the model comparison (F6.4), excluded from the workspace
crates/pneuma-<name>/              one folder per crate
crates/pneuma-synth/scenarios/     scenario files
tests/js/                          Node cross-checks
.cargo/mutants.toml, deny.toml     mutant exclusions with reasons; supply-chain policy
```

**Commit order per contract**, as the spike did: spec and vectors; then the crate; then its CI step; then review fixes, each adding the vector that would have caught the problem. Subjects say what changed (`<area>: <statement>`), with no model names.

### 4.7 Errors

- Each library has one `thiserror` enum with stable kebab-case codes, like CER's `StoreError::code_str` (CER `crates/evidence-store/src/api.rs:375`).
- Errors and their messages carry ids, seqs and codes, never content bytes.
- Refusals that a model will see (abstain and `why_not` codes) are values, not errors.
- A failed rule run, a failed batch or a broken invariant becomes a `pneuma/error@1` event where a vault is open; nothing fails silently.

---

## 5. Test plan per crate

### 5.1 Matrix

"Vectors" names the generator under `tools/` and its folder under `spikes/vectors/`. Every crate also passes clippy with its lints, cargo-mutants with no unexplained survivor, and the removal test for each of its `ALL` lists.

| Crate | Vectors from a reference | Properties | Removal and shuffle | Other |
|---|---|---|---|---|
| `pneuma-scan` | none (fixtures) | none | `Check::ALL` | a failing fixture per lexicon term, per name hash, per guard |
| `pneuma-rules` | `reason/`: conformance, lints, random, hash | 3 (5.2) | rules, overturn conditions, outranking pairs, conflicts; every permutation | hand mutants |
| `pneuma-profile` | `profile/`: objects, bad, at, periods, lanes | round trip; any field change changes the id; decimal fields refuse leading zeros, signs and JSON numbers | `ProfileRule::ALL` | Node cross-check of ids and `at`; the four negative cases below |
| `pneuma-grade` | `grades/`: levels, scores, final, windows, ladder, claims | 3 (5.3) | `FinalStep::ALL`, `WindowRule::ALL` | no floats |
| `pneuma-match` | `match/`: word-break, words, normalise, witness, citations, text view, quotes | normalise idempotent; word counts add across a boundary split | `QuoteCheck::ALL` | golden counts; Unicode version |
| `pneuma-place` | `place/`: defaults, evidences, counts, bands | the default never depends on part order; bands never depend on sibling order | `TypeRule::ALL` | synthetic open blends; the "same as" pair |
| `pneuma-decide` | `decide/`: P, V, W, L and N cases | none | every part of each rule set; shuffle | hand mutants; hash equals CER's digest |
| `pneuma-state` | `state/`: 25 or more scripted sessions, seeded random logs | 4 (5.5) | batch items at fixed seqs | byte-identical events across processes |
| `pneuma-screen` | `screen/`: cases as hex | redact idempotent; leftovers zero on the vectors; findings never hold input bytes | `Pattern::ALL` | at most 3 passes; hashes and citations kept |
| `pneuma-vault` | `vault/`: AEAD (published), blob, keys, recovery, tombstone, anchor file layouts | open after seal; key file round trip | `ErasureStep::ALL` | fault points; idempotency; canary; copies; custody; restore |
| `pneuma-capture` | `capture/`: event scripts to batches; uses; unused; taint | a re-delivered event returns the original receipts and writes nothing | `CloseCause::ALL`, `CaptureRule::ALL`, `UseCheck::ALL` | MVP (j), (l), (p), (q), (s) |
| `pneuma-similar` | `similar/`: test-model vectors, hundredths, ties | identical lists across runs | none | failure gives an empty list and a notice |
| `pneuma-recall` | `recall/`: queries, order, abstain, term ids, views | answer independent of index insertion order; unknown terms leave the index byte-identical | `SkipReason::ALL`, `OrderKey::ALL` | known-and-unknown harness; siblings joined |
| `pneuma-idle` | `idle/`: expected events for small logs | resume after k writes equals one run, for every k | `IdleStep::ALL` | MVP (t), (u) |
| `pneuma-verify` | `verify/`: expected findings per planted edit | none | `Finding::ALL` with `verify_without` | fresh-process export check; unsigned-tail count |
| `pneuma-synth` | scenario expectations from the references | none | none | spine; 2,000-record determinism; 50,000-record timings |

**Profile negative cases**, taken from Ayva's tests and from the shapes of archived ledgers (aggregate counts only): an empty reply is captured as a value, with its blob, hash and grade inputs, never treated as absent; a count or code given as a JSON boolean or number is refused; a small code such as `"10"` stays a string in the profile data, the index, the vectors and every library result; a field whose JSON type differs from its table's, or between two records of one kind, is refused.

### 5.2 `pneuma-rules`

**Conformance cases**, each run under every permutation of rules, facts, overturn conditions and outranking pairs (every one up to 8 items, else 2,000 seeded):

| Case | Setup | Expected |
|---|---|---|
| X1 | `p <- a`, `q <- a`, overturn of `p` when `q` | `q` held; `p` overturned |
| X2 | default `b <- a`; fixed `c <- b` | `b` and `c` held (stages) |
| X3 | `A: x`, `B: y`, `C: z`, all conflicting; A outranks B, B outranks C | `x` (transitive completion) |
| X4 | `A1: x`, `A2: x`, `B1: y`, `B2: y`; A1 outranks B1, A2 outranks B2 | `x` (team outranking) |
| X5 | `x`, `y` unranked; `q_yes <- x`; `q_no <- f` | undecided x/y; `q_no` held |
| X6 | A outranks B for `x`/`y`; `d <- y` | `x`; neither `y` nor `d` |
| X7 | `W: x`; `L1: y`; `L2: y`; W outranks L1 only | undecided |
| X8 | fixed `F: x`; default `D: y`, conflicting | `x`; why-not for `D` names `F` |
| X9 | an overturn condition targeting a fixed rule | refused |
| X10 | no facts; `R: h <- m` | why-not names `m` missing |
| X11 | a chain longer than `max_candidates` | `Limit` error; nothing concluded |
| X12 | every vector set and shipped set | removing any one part changes some case |
| X13 | an outranking pair or target naming an unknown id | refused |
| X14 | duplicate rule ids | refused |
| X15 | `p <- q`, `q <- p` | refused (loop) |
| X16 | a body predicate nothing produces or supplies | refused |
| X17 | `warrant(open)`, `warrant(walk)`, no conflict declared | both held |
| X18 | any refusal | why-not comes from the run's trace |
| X19 | one decision called from two callers | one rule-set id and hash in both events |
| X20 | an all-inferred body concluding an evidence item | refused |
| X21 | the engine fails mid-run | error event; nothing concluded |
| X22 | `W: x <- g` (g absent), `L: y <- f`, W outranks L | `y` held |

X5 and X7 declare `may_be_undecided = true`; without it the checker refuses them, which they also test.

**Vectors** (`spikes/vectors/reason/`): `conformance.json`; `lints.json`, one failing fixture per lint with its code; `random.json`, 2,000 seeded small rule sets (up to 6 predicates, 8 rules, 3 overturn conditions, random acyclic outranking, 10 facts) with held atoms, undecided and trace from the Python engine; `hash.json`, one set in shuffled TOML giving one hash, and any parameter change giving another.

**Properties.** Two conflicting default heads are never both held. Adding an outranking pair never turns a held atom undecided. Every held atom has a `why`.

**Hand mutants** on the vector sets: a default rule made fixed; an outranking pair reversed; a conflict key widened; a parameter moved by one. Each must fail a named case.

### 5.3 `pneuma-grade`

| Case | What it checks |
|---|---|
| T1 | All 64 triples: grades 37 / 19 / 7 / 1, 11 products, and the 24 possible scores (0, 8, 16, 20, 24, 28, 32, 40, 48, 56, 60, 64, 70, 80, 84, 96, 112, 120, 128, 140, 192, 210, 224, 336) |
| T2 | Bands at counts 0, 1, 2, 3, 5, 6, 7, 10, 100 |
| T3 | Products `"1/27"`, `"1/1"`, `"0/1"`; counts (2, 4, 7) give `"2/9"`; levels (1, 1, 2) give `"2/27"` |
| T4 | The lowest level sets the grade in every position |
| T5 | The model-written cap and its lift; a record lifted out of Collapsed at age 1 is already rolled off |
| T6 | Truth-and-care: (0, 5) gives 0; (1, 1) gives level 1; (4, 5) gives level 3 |
| T7 | Design 5's example: Thin 48, Established 120, Durable 336; a first turn at 60, then 192 |
| T8 | Thin (1, 3, 3) scores 112 and Established (2, 2, 2) scores 80, yet recall puts the Established record first |
| T9 | `received_at` 345,599.999 s is period 0 and 345,600 s is period 1; a Thin record written 1 ms before a boundary rolls off 1 ms after it |
| T10 | Thin is in recall at age 0 and out at exactly age 1; Disputed is in at age 1 and out at age 2 |
| T11 | Ticks at ages 7, 14 and 21; none at 6, 8, 13, 15 or 20; faded at 21, not 20 |
| T12 | A record Durable from age 5 and demoted to Established at age 15 ticks at 21, 28 and 35, and fades at 35 |
| T13 | A period in which nothing ran still yields its tick |
| T14 | A re-run at the same seq, period and rule-set hash writes nothing |
| T15 | Each grade demoted one step, once; Collapsed stays |
| T16 | Two supersessions give one step; retracting one keeps it; retracting both gives `restored` |
| T17 | B supersedes C, A supersedes B; retracting A restores B only |
| T18 | Demotion applies below the count: a new item that raises the counted grade still leaves one step down |
| T19 | Contradiction: marks Thin as Disputed; ignored while a supersession stands; Thin with both gives Collapsed; Established with both gives Disputed; Established with a contradiction alone is unchanged |
| T20 | Age counts from the write period; a negative age is an error, never 0 |
| T21 | No `f32` or `f64` in the source (lint and scan) |
| T22 | Disputed rows, which DSS's truth table lacks: a contradiction marks Thin as Disputed at age 0; Disputed is in recall at age 1 and expired at age 2; a contradiction retracted at age 1 restores Thin at the next recount, already rolled off; a model-written Thin record with a standing contradiction is Disputed (reading 6) |

Reading checks ride along: a capped Thin record can be marked Disputed; intact is 0, 4, 5 or 6; the linked count is not capped at 16.

**Properties.** Adding an item never lowers the counted grade. A standing supersession never raises the final grade. Recall state is monotone in age for a fixed grade history.

### 5.4 `pneuma-decide`: named cases

**Placement.**

| Case | Claims, in seq order | Expected |
|---|---|---|
| P1 | default Text; model Images | Images, placed by a model |
| P2 | default Text; model Images; person Sound | Sound, placed by the person |
| P3 | person Sound at seq 5; person Images at seq 9 | Images |
| P4 | person Sound; its retraction; model Images | Images |
| P5 | a model claims a pair while pairs are closed | refused with `closed`; the default stays |
| P6 | the same claims in another batch order at the same seqs | the same answer |
| P7 | a model claims a record of another session | refused with `other-session`; the default stays |
| P8 | a model claims the place the default already gives | `same_as_default`; nothing else changes |
| P9 | person Sound; then a model claims Images | `outranked`; Sound stays |

**Evidence** (V1-V9): a verified quote admitted (link and truth to both records, care to the used one); an id alone gives a link only; one case per refusal: `tainted`, `not-captured`, `model-written`, `already-counted`, `same-path`, `unmatched-paste`; a record only in `inferred[]` admitted when quoted.

**Standing** (W1-W8): a supersession by an Established maker stands and demotes one step; a Thin maker's does not; a chain of three versions with the newest retracted; two supersessions of one record give one step; a contradiction of a Thin record marks it Disputed; a contradiction of an Established record changes nothing; a model-written supersession stands only after the person's own copy or attach lifts the maker; a tainted maker's supersession never stands.

**Recall** (L1-L8): one case per skip reason (collapsed, rolled-off, expired, faded, unmatched-paste, erased); each abstain reason alone; every pair of abstain reasons gives the earlier one in the order.

**Links** (N1-N7): confirmed by a verified quote between the pair; confirmed by the person's joint use; tainted, not confirmed; a proposal with no confirming fact stays proposed, and why-not names the missing fact; a link retired after a move; a place correction that relinks; the shared-kind rule fires on synthetic kind paths and stays inert on first-slice data.

**Bands** (F3.7, `pneuma-place`): one vector per starting band of design 8, at each boundary (4/5 exactly, one record short, 1/5 exactly); two siblings that both hold; a sibling lying inside C but not the other way round; and the "same as" pair, two synthetic record sets that cover each other at 4/5 or more, for which "same as" is the only band that holds. Sibling order never changes the result.

**For every shipped set**: the checker passes; removal of every rule, overturn condition, outranking pair and conflict changes some case; shuffle gives identical runs; the hand mutants fail; the hash equals CER's `canon::digest`; the Python engine, reading the same TOML, agrees on every case.

### 5.5 `pneuma-state`

- **Scripted sessions** (25 or more) and seeded random logs: Rust's per-seq counts, grades, places, standing and due events equal Python's.
- **Incremental equals scratch** at every seq.
- **Due events** at the same (seq, period, rule hash) are empty the second time.
- **Encoded events are byte-identical** across two processes.
- **Shuffle**: items of a batch at fixed seqs, in any order.
- **`verify_written`**: zero findings on clean logs, exactly one per planted error.

### 5.6 `pneuma-match`

- **Word breaks**: every case of Unicode 17.0.0's `WordBreakTest.txt`, converted to vectors, passes through `unicode-segmentation`.
- **Golden counts** (checked on 1.13.3): "The quick brown fox can't jump 32.3 feet, right?" is 9 words; "well-known e-mail" 4; "v1.2.3 and 3,000.50 and 1e9" 5; eight Han characters 8; "カタカナとひらがなと漢字" 9; "コーヒー" 1; "안녕하세요 세계" 2.
- **Normalisation**: CRLF against LF; lone CR; double spaces; tabs and no-break spaces left alone; "NFC and NFD forms do not match".
- **Witness**: equal after trimming; unequal on any inner byte.
- **Citations**: exact form only; upper-case hex refused; repeats once.
- **Text view**: a nested object (its keys are not words; its nested string values are); an array of numbers (no words); a 150,000-character string (every word); JSON escapes such as `\n` and `\u00e9`, unescaped before words; a part declared JSON that does not parse, kept as its bytes.
- **Quotes** (F7): 11 and 12 words; a span in two returned records; 2 and 3 other records in scope; siblings as one; the mirror rule; CRLF against LF; first qualifying span by byte offset; one use per (reply, record).

### 5.7 `pneuma-screen`

Every secret-shaped input is stored as `input_hex`. Each of the six classes has a hit and a near miss; placeholders are not hits; a nested secret needs a second pass; four nested layers break the contract and are pinned by a test. A 40-hex commit hash, a 64-hex SHA-256 and a `record://sha256:<64 hex>` citation are kept, with zero leftovers. A near miss that only the looser leftover lengths catch is counted, and the record is still written. Properties: `redact` is idempotent, leftovers are zero on every vector, no finding holds input bytes, and offsets map back to the hit. A canary test checks that a planted secret appears in no error, event or report.

### 5.8 `pneuma-vault`

- **AEAD** vectors from RFC 8439 section 2.8.2 and the XChaCha20-Poly1305 draft's appendix A.3; blob and key-file vectors from a seeded entropy stream, whose layouts the Python reference checks.
- **Batches**: all or nothing, with a fault at each item; a re-run of deterministic events gives `duplicate: true`; stale heads give `S_STALE_HEADS`; the orphan sweep removes a blob left by a crash before `commit`; under a `ScriptClock` that repeats a reading, one that steps back, and one that moves less than a millisecond, its next reading in the same millisecond as the last batch's, consecutive batches get distinct `received_at` values, each past the last batch's.
- **Idempotency**: a second delivery of a turn returns the original receipts, creates no blob file and leaves the log head unchanged; so does a second delivery of its prompt; two stops of one turn with different bytes give two records. A crash between the blob's sync and `commit`, then the same delivery, gives one record and, after the sweep, no orphan. A crash after `commit` with the map's file lost, then the same delivery, returns the original receipts once the map is rebuilt. After erasure, a delivery keyed by a client event id returns the original receipt marked erased and writes nothing, also after a rebuild; one keyed by the witness hash writes a new record.
- **Rule-set records**: `init` writes each shipped set once; a second open writes nothing; a shipped set with a new hash is written at the next open.
- **Durability seam**: a counting `sync_durable` in tests shows one call after every `commit`, before any receipt is returned, and one per write of a blob, the key file, the snapshot, the map or the anchor file; the `macos` job runs these tests on Apple's path.
- **Hit verification**: an object row edited in a copy of `log.db` makes that record's hits fail and leaves every other hit verified; an edited entry fails the open-time root check for the records its checkpoint covers; with no checkpoint, entries are checked along the chain from the first.
- **Fault points**: a crash at each step of a batch, a rotation, an erasure and a write of the anchor file leaves a vault that opens and verifies.
- **Custody**: at most two key generations, and their recovery copies, exist at any point of a change; the previous one still opens its file until the change ends; no key file sits under a backup path; keys under 32 bytes are refused.
- **Retries** succeed only on identical bytes for blobs, exports and anchor files.
- **Erasure canary** (MVP (e), (k)): a capture holds a canary text. After erasure, every file under the vault folder and the test's temporary folder (`log.db`, `log.db-wal`, `log.db-shm`, `keys`, `keys.recovery`, blobs, the snapshot, the idempotency map, the similarity folders and exports made after) is searched for the canary text, the record id, its content hash, its blob id, its salt, its data key and its wrapped data key. The canary text, salt, data key and wrapped key have no hit at all. Every hit of the record id, content hash or blob id lies in a class the tombstone lists. The old key-file generation no longer opens, and `verify_store` passes. A test fails if the tombstone omits a class a hit falls in.
- **Matching copies**: erasing a hook capture whose paste copy exists returns the paste in the erasure result and names it in the tombstone; recall of the erased record's words then finds the paste, never the erased record.
- **Recovery** (F5.5): after two erasures and their rotations, a restore from the recovery secret alone, into an empty key store, opens every surviving blob and neither erased one; no rotation reads the recovery secret; `keys.recovery` matches its layout vector.
- **Anchor file**: checked after growth by a consistency proof, and at equal size by root; a mismatched `log_id`, signature or root gives `anchor-mismatch`.
- Every test runs on `MemLog` and `SqliteLog`.

### 5.9 `pneuma-capture`

Event scripts mapped to expected batches (record kinds, ids, fields): turn close by next prompt, session end and idle timeout; siblings from repeated stops and rewinds; a display copy that matches and one that differs; automated prompts; pastes, matched and unmatched; capture cards from Collapsed to Thin; copy, reuse and attach as care once per record per day.

- **Re-delivery and lateness**: every event delivered twice writes once; a stop that arrives after its next prompt is closed at once with that prompt's `next-prompt` event in its batch; a delivery after its session ended is written alone, flagged `late`, with `received_at` from ingest.
- **Taint sources**: an outside read (`ToolUsed` of a kind in `taint_sources`) before a reply taints it; the same read after the reply leaves it untainted and taints the next; taint lasts to the session's end; a kind not in the list taints nothing; changing the list is a new rule version.
- **Streams**: a planted token in a prompt, a reply, a tool input and a tool output is redacted before sealing, and its term id finds nothing in the index (the similarity half's half of this check is in F9.1b).
- **Verified use**: quotes and ids from scripted replies; a model's own recall or `get` adds nothing; a tainted reply's quotes and ids add nothing to any record; unused counts rise once per session and reset on a verified use.
- **Batch times**: two captures under a `ScriptClock` that repeats a reading (and one within the same millisecond) are two write batches to `pneuma-state`.

### 5.10 `pneuma-similar`, `pneuma-recall`, `pneuma-idle`, `pneuma-verify`

- **Similar**: test-model vectors and hundredths from Python; ties by id; a failing model gives an empty `inferred[]` and a notice; a rebuild beside the old index, with queries served throughout; erasure removes entries in every folder.
- **Recall**: one order case per key position; every abstain reason alone and combined; refusals for `limit` above 20, `cites` above 16 and a place at the core; `truncated` under a budget; scope by key range; a tainted record kept out of `inferred[]` and the brief; a snapshot with a stale header rebuilt; a different index identity rebuilt; use facts that hold ids and never the query words; `FactorIndex::query` equal to `query_by_division`; three siblings before the idle pass give one hit with `siblings` 3 and `unfolded`, and the same hit after the fold; a JSON tool payload indexed by its string values only; a `char::UNICODE_VERSION` other than the recorded one fails with a message naming both.
- **Known-and-unknown harness** (lengths 4, 8, 16, 32; seeds 193, 42, 7), over seeded pseudo-words, with exact counts per class. *Present*: every query term occurs in exactly one record, which is the first hit every time. *Absent*: no query term occurs in the vault; every query abstains `unknown-terms` with no hit. *Borderline*: the query shares some of its terms with a record, which is returned with a `why` that names how many terms matched, never all, and is never an abstention; or it shares none (a paraphrase), and the exact half abstains, while anything the similarity half lists stays in `inferred[]`, labelled similar, never a hit and never evidence. The run fails on any count off these expectations.
- **Views**: `lineage` of a superseded record names the supersession, whether it stands, and its rule ids; `history` lists each seq where its grade, place or links changed; `places` gives codes as decimal strings and no unmet or uncovered counts; `session` lists records in log order; an out-of-scope id gives `out-of-scope` as a value; no view writes a use fact or returns record text.
- **Idle**: a second run on the same log, rules and model appends nothing; a run stopped after k writes and resumed gives the same events as one run, for every k; every grade or link change has an event; a move relinks in one batch; one checkpoint per finished run.
- **Verify**: zero findings on every synthetic vault; each kind of planted edit gives exactly its finding; removing any check leaves a planted edit unfound; an erased record is listed as erased; a log built without rule set n's record gives `rule-set-unknown` for each event that names n; the report gives the unsigned tail's count.

### 5.11 Scale and timings (gate C)

Release builds on the CI runner (4 cores, Linux); median and p95 written to `timings.json`.

| Measure | Limit |
|---|---|
| Write 50,000 records in capture batches, sealing included | report only (CER alone: 10.24 s at batch 5) |
| Exact recall, 1-3 terms with scope and filters, per-hit verification included (object read, blob decryption, two hashes per hit) | p95 at most 50 ms |
| Quote check at turn close: a 2,000-word reply against 20 returned records, other records counted over the read scope; timed in F7.1, once quotes exist | p95 at most 100 ms |
| Full recount after a rule-version change | at most 60 s in all, resumable by batch |
| Capture wait while an idle pass writes (batch of 200 events) | p95 at most 250 ms |
| End-of-run checkpoint | report only (CER: 0.0317 s, about 0.6 µs per entry) |
| Erase one record, including both index rebuilds | at most 5 s |
| Index load from its snapshot, with the open-time root check against the newest checkpoint / rebuild from the log | at most 2 s / at most 60 s |
| CER `verify_store` plus pneuma's replay | at most 60 s together (CER alone: 2.62 s) |
| Brute-force similarity: 50,000 seeded entries of 384 numbers in 32-bit floats, searched by the adapter's brute-force search, independent of the test model (which stays the correctness model) | p95 at most 50 ms; identical lists across two runs |
| Resident memory of the indexes | at most 300 MB |

Before the idle pass exists (F10), the recount is timed as a `pneuma-state` fold from scratch that writes its due events in batches, and the capture wait against a writer of 200-event batches. Recall is timed first with the thin exact half (F4.5) and again with the full one (F9.1a), which must stay inside the same limit. Per push, a 2,000-record vault checks that two runs give identical outputs; it never times. The CER numbers are from a probe of CER's own benchmark on Linux, not macOS.

F6.3 uses the thin exact index's sealed snapshot path for the first load timing. The sample includes the vault's actual open-time root and tail check, snapshot read, authentication and decode. Report a rebuild separately. F9.1a reuses that path and rechecks it with full recall. The [owner's decision](decisions.md#exact-index-snapshot-load-before-gate-c) records the order.

---
## 6. Scenarios and the spine

### 6.1 The spine: `three-turns`

One synthetic session in one synthetic project, run end to end in F4.7 and kept green from then on. The client and project ids are made up. The project setting turns capture on (care "by your setting"), and every reply has a display-hook copy equal to it (a witness, so truth 1). `received_at` comes from CER's `ScriptClock` inside period 5198, which starts at 1,796,428,800 s (2026-12-05T00:00:00Z).

| Turn | Closed by | Counts (intact, linked, truth + care) | Levels | Grade, score | Exact product | Place code | Also code |
|---|---|---|---|---|---|---|---|
| A, first | next prompt | 6, 2, 1 + 2 | (3, 1, 2) | Thin, 60 | `"2/9"` | `"18340530"` | none |
| B, middle, uses a tool | next prompt | 6, 3, 1 + 2 | (3, 2, 2) | Established, 120 | `"4/9"` | `"18340530"` | `also-b6`: `"9927891870"` |
| C, last | session end | 6, 3, 1 + 1 | (3, 2, 1) | Thin, 48 | `"2/9"` | `"18340530"` | none |

- These match design 5's example: Thin 48, Established 120, and a first turn at Thin 60.
- 18,340,530 = 5·2·3·13·41·31·37, a record placed in Text (design 3, "What a record carries"); the spike confirms it.
- 9,927,891,870 = 5·2·3·13 · 307·283·293, the Actions "also" entry.
- B is placed in Text with Actions in "also", because pairs are closed and Text comes first in block order (design 3, "Who picks the place").

**What the spine checks:**

1. Three capture batches, one CER `commit` each, with A's next prompt in A's batch.
2. As of the last seq, the grades, scores and products above.
3. The codes above, derived from the walk rule and never stored in the log.
4. Every record passes the profile checker; no JSON number appears in any profile data.
5. Ingesting the same turns again returns the original receipts, creates no blob file and leaves the log head unchanged (the vault's idempotency map; CER's `duplicate` is for deterministic events only).
6. Nothing waits: each capture returns its record id and grade.
7. A word only in B returns B, with a `why` naming its place and grade. An unknown word abstains `unknown-terms`, and the index is byte-identical before and after. A place at the core abstains `unknown-place`. `cites: "17"` is refused with `why_not: cites-above-16`. Use facts name ids and never the query's words.
8. With the clock moved to period 5199, a word only in A or C returns no hit and `why_not` lists `rolled-off`; B is still returned.
9. After one byte of B's blob changes on disk, B's word abstains `none-verified`, and the verifier reports `blob-altered` for B and nothing else.
10. The export verifies in a fresh process with no keys and recomputes A, B and C. An export holding a forged grade event that calls B Durable gives `grade-mismatch` naming the linked factor. A hand-edited line fails CER's check (MVP (d)). A canary search of the export finds no prompt or reply text.
11. A hand-edited log (MVP (d)). In a copy of the vault, with the writer closed, CER's six guard triggers are dropped, one object row of B is edited, and the triggers are created again, through `rusqlite` at CER's exact version. `verify_store` reports the edited line; the verifier gives `log-invalid` for B; B's word abstains `none-verified`; A's and C's words still return verified hits.
12. B's tool input and tool output each carry a planted token. Both are redacted before sealing, B's profile data counts them with zero leftovers, the token's term id finds nothing, and the grades and codes above are unchanged.

### 6.2 Later scenarios

Each is a file in `crates/pneuma-synth/scenarios/`, with expected values from the Python references.

| Scenario | Milestone | What it covers |
|---|---|---|
| `erase-one` | F5.4 | Erasure of a cited record with a paste copy: the canary, the listed traces, the copy named in the result, the verifier's `erased`, and replay that still agrees (gate B) |
| `pastes-and-siblings` | F8.1a, F8.1b | Repeated stops and a rewind as siblings; a late stop; an unmatched paste kept out of recall, then matched by the hook path; a second paste as care; a display copy that differs |
| `outside-read` | F8.1c, F8.2 | A web read mid-session taints later replies only; their quotes add nothing |
| `quoting-turns` | F8.2 | A middle turn quoting three verified records; a record cited twice; a citation by id alone; an unused return; B reaching Durable at the full score and A reaching levels (3, 2, 3), 192 |
| `supersede-chain` | F8.3, F9.3 | A chain of three versions with the newest retracted; two supersessions of one record; contradictions of a Thin and an Established record; a model-written supersession that stands only after the person's own acts; each shown by `lineage` beside its target |
| `two-clients` | F9.2 | A decision written under one synthetic client and recalled, verified, by another with a widened scope (MVP (a)); a tainted hit tainting its turn and staying out of `inferred[]` and the brief |
| `idle-rerun` | F10.2 | An idle pass; a re-run that writes nothing; a place correction that relinks; a resume after a budget stop; a new rule version re-run, with old events still verifying under the old one |

---

## 7. Build order, gates and risks

### 7.1 Milestones and steps

Every step ends with CI green, its generator's `--check` passing, cargo-mutants clean for the crates it touched, and its readings recorded in `docs/decisions.md`. The step ids match the machine-readable work list, `docs/foundation-steps.json`. A step whose id ends in a letter is one contract of a larger piece: each keeps to one crate's public API, or one rule set, plus its vectors. F1 and F2 run in parallel; F3.1, F3.2 and F4.3 need only F0; F3.7 needs only F3.1; F6.1 can run beside F5; F8.1a needs the spine, not gate C.

**F0. Guards and plumbing.** No library code yet; every guard proven on a planted fixture.

| Step | Delivers | Acceptance |
|---|---|---|
| F0.1 | Resolver 3, the lint floor, per-crate `clippy.toml` for the spike crates, `deny.toml`, the `msrv` and `deny` jobs, the mutants baseline | `cargo +1.89.0 check --workspace --all-targets --locked` passes; `cargo deny check` is ok apart from the `syn` warning; the 55 release tests and "11 vector files match" are unchanged; the three walks survivors are killed or explained |
| F0.2 | `tools/ref/` (canon, envelope, case-id coverage), `tools/vectors.toml`, the narrowed spike `--check`, the extended `vectors` job, `docs/contracts/` template | The spike's check passes and ignores `spikes/vectors/<other>/`; an unclaimed folder fails the job; the envelope checker refuses a case with both `expect` and `error`; a case id in a contract table with no vector fails `--check` |
| F0.3 | `pneuma-scan` leak (with `scan/ordinary.toml`), names and commit scans; `scan` job | The repository passes; a generated fixture for every lexicon term fails; each ordinary word passes in prose and fails as a declared identifier; an empty lexicon, an undecodable file, and an allow or ordinary entry without a reason each fail; output never holds line text |
| F0.4 | `pneuma-scan` deps, purity, primes and deletes; `purity` job | Passes on the repository; fixtures fail for `tokio` in a pure crate, `std::fs` in a pure crate, a `HashMap`, an `f64`, a word-to-prime table, an unmarked file removal and a `rusqlite` dependency outside `pneuma-synth`'s dev-dependencies |
| F0.5 | `no-network` job with its `canary` step; `mutants` job; `tools/hand_mutants.py` | The release tests pass with no network; on every run the `canary` step fails to connect before the tests run, and the job fails if it connects or `unshare` is missing; the workflow test fails when the step is removed or moved after the tests; the hand-mutant runner reports a sample mutant killed |
| F0.6 | `rust-toolchain.toml` with an exact release; the `stable` early-warning job; the `macos` job | The pinned jobs report the pinned `rustc`; `stable` runs and cannot block a merge; `macos` checks the workspace and runs the spike's tests on `macos-latest` |

**F1. Rule engine.** Retires risks 1 and 9.

| Step | Delivers | Acceptance |
|---|---|---|
| F1.1a | `docs/contracts/reason.md`; `tools/ref/reason.py`; `spikes/vectors/reason/{conformance,lints}.json` | The generator asserts X1-X22 and every lint before writing; `--check` passes, and fails when an X case or a lint in the contract has no vector |
| F1.1b | `spikes/vectors/reason/{random,hash}.json` from the same engine | 2,000 seeded random cases written, identical across two runs; one hash for shuffled TOML and another for any parameter change |
| F1.2 | `pneuma-rules`: loader, checker, hash, `without` | Every lint fixture fails with its code; the hash ignores TOML formatting and order and changes with any parameter; no `evidence-*` in the tree |
| F1.3 | `pneuma-rules`: stages, run, trace, why, why-not, limits | X1-X22 hold under every permutation, or 2,000 seeded ones; a limit gives an error and no conclusions; why-not exists only as a view of the trace |
| F1.4 | Random cross-check, properties, removal, mutants | All 2,000 random cases agree with Python; the three properties hold; zero unexplained mutants; hand mutants fail their cases |
| F1.5 | Draft `rules/*.toml` (six sets) with hand-written fact cases; gate A | Each set passes the checker, removal and shuffle; gate A recorded |

**F2. Profile and grades.** Retires the first half of risk 8.

| Step | Delivers | Acceptance |
|---|---|---|
| F2.1 | `docs/contracts/profile.md`; `schemas/pneuma/*.json`; `tools/ref/profile.py`; `spikes/vectors/profile/` | The generator asserts every profile rule, the idempotency key's layout and the four negative cases; ids from Python equal the evidence store's `compute_id` (until Epic 43 through `--cer` and CER's own command; now in `pneuma-profile`'s tests) |
| F2.2 | `pneuma-profile` | Every vector's bytes and id match; every bad case gives its code, a boolean count, a JSON-number code and a field of the wrong type included; `"10"` stays a string; `ProfileRule` removal passes; the properties hold |
| F2.3 | `tests/js/profile.mjs`; the `node` job runs the store's JavaScript reference under `evidence/` (until Epic 43, a checkout of CER) | Every id and `at` agree in Python, Rust and Node |
| F2.4 | `docs/contracts/grades.md`; `tools/ref/grades.py`; `spikes/vectors/grades/` | The generator asserts 37/19/7/1, 11 products and 24 scores; the spec records the comparison with DSS's truth table, its missing Disputed rows and the DSS case not imported |
| F2.5 | `pneuma-grade` | T1-T22 and the claims pass; readings 1 to 8 recorded; no floats; zero unexplained mutants |

**F3. Decisions and replay.** Retires risk 2.

| Step | Delivers | Acceptance |
|---|---|---|
| F3.1 | `pneuma-place` with its contract and vectors | Defaults for every type; any open blend covering all modes is chosen, smallest first; "also" modes opposite the place never count as unmet; shipped calls pass `Open::none()`; `TypeRule` removal passes |
| F3.2 | `pneuma-match` part 1: normalisation, witness, citations, words, text view | Every `WordBreakTest.txt` case passes; the golden counts and text-view vectors hold; the Unicode version is asserted; std's Unicode predicates are refused by lint |
| F3.3a | `tools/ref/decide.py` with the shared fact builders; final `rules/place.toml`; `spikes/vectors/decide/place.json` | P1-P9 hold in Python and through `pneuma-rules`; removal and shuffle pass on the set |
| F3.3b | Final `rules/evidence.toml`, `taint_sources` included; `decide/evidence.json` | V1-V9 hold in Python and Rust; removal and shuffle pass |
| F3.3c | Final `rules/standing.toml`; `decide/standing.json` | W1-W8 hold in Python and Rust; removal and shuffle pass |
| F3.3d | Final `rules/recall.toml`, the abstain order as outranking data; `decide/recall.json` | L1-L8 hold in Python and Rust; removal and shuffle pass |
| F3.3e | Final `rules/links.toml`, the shared-kind rule dormant; `decide/links.json` | N1-N7 hold in Python and Rust; removal and shuffle pass |
| F3.3f | `rules/decay.toml` (parameters only); the six sets together | Every part of every set changes some case; `pneuma-scan rules` passes; the hand mutants for rule text fail their cases |
| F3.4 | `pneuma-decide`: fact inputs, `Decision`, `shipped()` | Rust agrees on every named case; each shipped hash equals the store's `canon::digest`; a changed rule file refuses to load; `pneuma-scan rules` runs in CI; hand mutants fail |
| F3.5a | `tools/ref/state.py`; `tools/make_state_vectors.py`; `spikes/vectors/state/` | The generator asserts per-seq counts, grades, places, standing and due events over 25 or more scripted sessions and seeded random logs before writing; `--check` passes |
| F3.5b | `pneuma-state` fold | Per-seq counts, grades, places, standing and due events equal Python's for every vector log |
| F3.6 | `pneuma-state` replay and properties | Incremental equals scratch at every seq; a second `due_events` is empty; events are byte-identical across processes; shuffle passes; `verify_written` finds exactly the planted errors |
| F3.7 | `pneuma-place` overlap bands, with vectors | The band vectors pass in Python and Rust, the "same as" pair included; sibling order never changes the result |

**F4. Vault and spine.** Retires the first half of risks 4 and 7.

| Step | Delivers | Acceptance |
|---|---|---|
| F4.1 | `pneuma-vault` keys and blobs: formats (the blob carries the idempotency keys), seams (`sync_durable` included), custody | AEAD vectors pass; blob and key-file vectors round-trip; short keys are refused; custody holds |
| F4.2a | `pneuma-vault` writes: init with rule-set records, batches, `sync_durable` after `commit`, fault points, retries, orphan sweep | Batch, duplicate, stale-heads, rule-set-record and fault-point tests pass on `MemLog` and `SqliteLog`; the counting seam shows `sync_durable` before every receipt; retries succeed only on identical bytes; under a clock that repeats, steps back or moves less than a millisecond, no two batches share a `received_at` |
| F4.2b | `pneuma-vault` reads: idempotency map, `FactLog`, `BlobState`, hit verification, export | The idempotency tests of section 5.8 pass, both crash cases included; an edited object row fails only its own hit; an edited entry fails the open-time check |
| F4.3 | `pneuma-screen` with its contract and vectors | The six classes' vectors and properties pass; hashes and citations are kept with zero leftovers; nothing secret is kept |
| F4.4 | `pneuma-capture`, thin: hook events, close by next prompt and session end, the screen on every stream, one batch through the idempotency lookup | The spine's capture checks (1-6) pass, check 5 as restated; two captures under a `ScriptClock` that repeats a reading (and one within the same millisecond) are two write batches to `pneuma-state` |
| F4.5 | `pneuma-recall`, thin: text view, term ids, index, filters, tier order, abstain, hit verification, use facts, refusals | The spine's recall checks (7-9) pass |
| F4.6 | `pneuma-verify`, thin, and `pneuma-verify-export` | The spine's export checks (10) pass |
| F4.7 | `pneuma-synth`: scenario format, runner, `three-turns` | The whole spine, checks 1-12, passes on `MemLog` and `SqliteLog` |

**F5. Erasure, recovery and the anchor file.** Retires risk 3 and the rest of risk 7.

| Step | Delivers | Acceptance |
|---|---|---|
| F5.1a | Key-file rotation: generation n + 1 under a new key-encryption key, put before delete, the recovery copy, fault points | A crash at each rotation step leaves a vault that opens; at most two generations exist during a change and the previous one opens its file until it ends |
| F5.1b | Erasure steps 1-7, the tombstone's remains and removed lists, matching copies in the result | A crash at every erasure step leaves a vault that opens and verifies; `ErasureStep` removal fails a test; the hand mutant that drops a step fails; the result lists sibling, witness and same-hash copies |
| F5.2 | The erasure canary, the remains check and matching copies | MVP (e) and (k) on Linux: no file holds the canary text, salt, data key or wrapped key; every hit of the record id, content hash or blob id lies in a class the tombstone lists; the paste copy is named, and recall finds it and never the erased record; `verify_store` passes |
| F5.3 | Checkpoint, anchor file, export with codes and rule sets | The anchor file is checked after growth and at equal size; exports verify offline (MVP (c)) |
| F5.4 | `erase-one` and seeded erasures in every scripted session; gate B | Replay gives the written grades, with `erased` the only report; gate B recorded |
| F5.5 | Recovery: the recovery public key, `keys.recovery`, `restore`; `x25519-dalek` in the `msrv` and `deny` jobs | After two erasures and rotations, a restore from the recovery secret alone opens every surviving blob and neither erased one; no rotation reads the secret; the layout vector matches; the `msrv` and `deny` jobs pass with the new crates |

**F6. Scale.** Retires risk 5.

| Step | Delivers | Acceptance |
|---|---|---|
| F6.1 | `pneuma-similar` with the test model | Vectors agree with Python; ties by id; failure gives an empty list and a notice; build beside and swap |
| F6.2 | The 50,000-record generator, with the shape of section 3.3 (`pneuma-synth`); the 2,000-record determinism check per push | Two runs, in two processes, give identical outputs; the generated vault's length, session and period statistics match the stated shape |
| F6.3 | Thin exact index snapshot load, timing binaries for section 5.11 except the quote check, the `scale` job and gate C | Those measures within their limits, or gate C's amendment recorded |
| F6.4 | A spike outside CI and the workspace: the two candidate similarity models of design 12, item 3, on synthetic text | Build time, query time at 50,000 entries, added size and identical lists across two runs on one machine, for each model, recorded in a spike note and `docs/decisions.md`; the floor and the 0.01 step stay open; if the models' files cannot be fetched, the note says so and section 11's row stands |

**F7. Quotes.**

| Step | Delivers | Acceptance |
|---|---|---|
| F7.1 | `pneuma-match` quotes: spans, `ScopeCounter`, mirror, one use per pair; the quote-check timing binary | The quote vectors pass in Rust and Python; `QuoteCheck` removal passes; the `scale` job times the quote check at turn close inside its gate C limit |
| F7.2 | The quote-pair harness (`pneuma-synth`) | On a synthetic vault it writes pairs near both limits with the rule's verdict and reads labels back; a fixture of 300 labelled pairs with no false use reports a bound below 1% at 95% confidence, and one with a false use reports it |

**F8. Capture in full and verified use.**

| Step | Delivers | Acceptance |
|---|---|---|
| F8.1a | Turn close in full: siblings, display copies, idle timeout, late and out-of-order deliveries | The capture vectors for close, siblings, copies and lateness pass; MVP (p) |
| F8.1b | Care events: automated prompts, pastes, cards, acts | The capture vectors for care pass; `pastes-and-siblings`; MVP (l); a copy or reuse raises the grade by a lineage event (the write side of MVP (q)) |
| F8.1c | Taint sources: `ToolUsed`, `taint_sources`, `taint` events | The taint-source vectors pass; a changed list is a new rule version |
| F8.2 | Verified use at turn close; unused counts; recall's `ScopeCounter`; `outside-read` | `quoting-turns` and `outside-read`; MVP (q), (s) |
| F8.3 | Model-written records; place claims with their four states; moves of several records; retractions; standing; taint from received records | `supersede-chain`; a place correction leaves the turn's id and bytes unchanged (MVP (j)); a move of several records is one batch with one event per record; the write side of MVP (b) and (w) |

**F9. Recall in full.**

| Step | Delivers | Acceptance |
|---|---|---|
| F9.1a | The exact half in full: order key, budgets, scope, siblings joined, reuse of the F6.3 snapshot path with full recall, hit verification, the Unicode-version test | MVP (d), (i), (m), (n); the recall measure re-timed in the `scale` job within gate C's limit |
| F9.1b | The similarity half in recall: `inferred[]`, labels, notice, taint kept out | MVP (o), (r) with the test model, (v); a planted token reaches no similarity entry |
| F9.2 | `get`, the brief, `why`; the known-and-unknown harness; `two-clients` | MVP (a) with synthetic clients; the read side of (w); the harness's counts per class as section 5.10 states |
| F9.3 | Views: `lineage`, `history`, `places`, `session` | The view vectors pass; `lineage` shows `supersede-chain`'s supersessions beside their targets (MVP (b)); codes are decimal strings; no view writes a use fact |

**F10. Idle pass, relinking and the full verifier.**

| Step | Delivers | Acceptance |
|---|---|---|
| F10.1 | `pneuma-idle`: run key, steps, budgets, resume, one checkpoint | MVP (t); resume after k writes equals one run, for every k |
| F10.2 | Links end to end; relinking; a new rule version re-run; `idle-rerun` | MVP (b) and (u); N5 and N6 end to end; after set n + 1 ships, old events verify under n and new ones name n + 1 |
| F10.3 | `pneuma-verify` in full | MVP (g) and (x); every planted edit found; removing any check loses one; a log without set n's record gives `rule-set-unknown`; the unsigned tail is counted |

**F11. Freeze and hardening.**

| Step | Delivers | Acceptance |
|---|---|---|
| F11.1 | Contract freeze (gate D): kinds, field names, schema hashes, every spec complete | A checklist CI runs: every contract has the template's sections and a default for every reading; every case id in its tables has a vector; the leak scan and a link check over `docs/` pass; the schema hashes equal the files; every vector passes in Rust, Python and Node. The owner's review of kinds and readings is recorded in `docs/decisions.md`, outside this acceptance |
| F11.2a | The content canary over everything the vault and its runs produce | Zero hits in the log, events, reasons, run reports, errors and exports |
| F11.2b | Mutants across the workspace | Zero unexplained mutants; every hand mutant fails its case |
| F11.2c | The MVP suite in `pneuma-synth` | Every MVP check CI can run passes on both log kinds; the nightly 50,000-record run is within gate C's limits; no reading is open without a default |

### 7.2 Gates

| Gate | When | Holds if | Otherwise |
|---|---|---|---|
| A | End of F1 | Each first-slice decision is written as a rule set that passes removal and shuffle, with no recursion inside a run and no status set by plain code beside it | That decision moves to plain code, and design 9's table is amended with the owner before F3.3a |
| B | End of F5 | With erasures interleaved in every scripted session, replay from logged check facts gives the written grades; byte re-checks report `erased` for tombstoned records and `blob-altered` or `blob-missing` otherwise | Design 5 and 6 are amended on which counted items survive erasure (question 4) before F6 |
| C | End of F6, with the quote check at F7.1 and recall again at F9.1a | Every measure in section 5.11 is within its limit | Within 3 times: an amendment is recorded (for example a persistent index in a SQLite file opened with CER's exact `rusqlite`, or incremental verification). Beyond 3 times: wider work stops until the owner picks the amendment |
| D | F11.1 | The profile's kinds, fields and schema hashes are frozen and every vector passes in Rust, Python and Node | Before gate D, synthetic vaults are disposable and shapes change freely; after it, a shape change is a new profile version |

### 7.3 Risk register

Ranked by how much of the design would change if the risk came true.

| # | Risk | Evidence that it is real | Retired in | Amend if |
|---|---|---|---|---|
| 1 | The engine's results depend on rule or fact order, or some rules decide nothing | DSS's evaluator applies outranking pairs in list order after the fact (DSS `packages/shared-types/shared_types/elephant_closure.py:208-223`), consults overturn conditions only when a rule is tried (`:168-187`), infers conflict from names (`:67-71`) and stops silently at a cap (`:47-49`); design 9 forbids each | F1 (gate A) | a decision needs recursion inside a run: plain code, design 9 amended |
| 2 | Grades do not replay: a written grade differs from a recomputed one, decay depends on when a pass ran, or a re-run writes new events | DSS ticks only when a pass falls in the right period and re-emits roll-offs each run (DSS `packages/evidence/dss_evidence/promotion_decay.py:213-230`); design 5 needs ticks "as if" decay ran every period, and design 9 needs re-runs to write nothing | F3.5a, F3.5b, F3.6 | a design 5 rule needs the wall clock: design 5 amended |
| 3 | Erasure breaks verifiability | Design 5 says the verifier recomputes every grade; design 6 says erasure deletes the blob; CER has no erasure yet (CER `docs/roadmap.md:295`) | F5 (gate B) | replay needs erased bytes: design 5 and 6 amended |
| 4 | The single writer stalls captures, loses batches or writes a turn twice | CER's `SqliteLog` is one writer under a lease (CER `crates/evidence-store/src/sqlite/mod.rs:174`; `sqlite/lease.rs:1-43`); a checkpoint re-hashes every entry; captures carry a random salt, so CER cannot see a second delivery as a duplicate; on macOS a committed batch may sit in the drive's cache | F4.2a, F4.2b, F5.1a, F6.3 | capture waits past its limit: smaller batches, or the pass yields between batches |
| 5 | Scale: recall, the quote check's scope count, a full recount, erasure's index rebuild or verification is too slow at 50,000 records | The quote rule needs a scope-wide phrase count over sealed text; CER's own times are on Linux only | F6 (gate C) | beyond 3 times: the owner picks a persistent index, incremental verification or a smaller scope |
| 6 | Hidden nondeterminism | `HashMap` order differs per process; std's Unicode tables are 16.0.0 on Rust 1.89 and 18.0.0 on current stable; TOML formatting could change a rule-set hash; a floating CI toolchain changes them without a commit | F0, F0.6, F1, F3.2, F9.1a | none: guards |
| 7 | Content leaks into what cannot be erased, or a copy survives erasure | Design 7's use facts and design 9's reasons must hold no content; CER's log is append-only; the same bytes can arrive as several records | F0, F5.2, F11.2a | none: canary |
| 8 | The profile freezes wrong | `pneuma/0` is hashed into every record id (CER `crates/evidence-core/src/object.rs:30`; design 12) | F2 draft, F11.1 | before gate D, change freely; after it, a new profile version |
| 9 | Inferred facts reach counted conclusions | Design 9, "Inference proposes, determinism confirms" | F1.2 | none: checker lint |
| 10 | Vectors and CI drift | The spike's `--check` treats any other JSON under `spikes/vectors/` as its own (`tools/make_codes_walks_vectors.py:1468`) | F0.2 | none: manifest |

---
## 8. Mapping to design section 10

### 8.1 Phase 0 items

| Phase 0 item (design 10) | Where the foundation covers it | What stays outside |
|---|---|---|
| Lock order: profile ids; section 5's counting, decay and quote rules as first rule-version defaults | Profile ids are fixed (design 12); the rules ship as `pneuma-rules-*/0` in F1.5 and F3.3a-F3.3f, each written as a rule-set record when a vault is made (F4.2a); the profile freezes at gate D (F11.1), before any real vault | Recalibration by replay needs real chats |
| Codes and walks | Done by the spike (`docs/spikes/codes-and-walks.md`); exports carry codes as decimal strings (F5.3); views return them as strings (F9.3) | The round trip through MCP waits for the MCP server |
| Grades: band boundaries | T2 (F2.5) | |
| Grades: witness disagreement | A display copy that differs (F8.1a) | Real display-hook tests need a client |
| Grades: a cited record erased | `erase-one` and gate B (F5.4); question 4 | |
| Grades: promotion, decay and demotion as of each seq | T9-T19 (F2.5); the fold at every seq (F3.5a, F3.5b, F3.6) | |
| Grades: first and last turns; a single-turn session | The spine (F4.7); capture vectors (F8.1a) | |
| Grades: a middle turn citing three verified records; a record cited twice; a citation by id alone | `quoting-turns` (F8.2); V1, V2 (F3.3b) | |
| Grades: a repeated paste, then a match by another path | `pastes-and-siblings` (F8.1a, F8.1b) | |
| Supersession and taint | W1-W8 (F3.3c); taint sources from tool output (F8.1c); `supersede-chain` (F8.3, F9.3); a tainted hit tainting its turn and staying out of `inferred[]` (F9.1b, F9.2) | |
| Regrading: a verified use; an unused return | `quoting-turns` (F8.2) | |
| Regrading: a place correction that relinks; an idle-pass re-run that writes nothing | N6 (F3.3e); `idle-rerun` (F10.1, F10.2) | |
| The rule engine: shuffles, removal, outranking, "undecided", why-not, a limit ending in an error event, a rule on inferred facts alone rejected | X1-X22 and the lints (F1); every shipped set (F3.3a-F3.3f, F3.4) | |
| The rule engine: a link retired after a move | N5 (F3.3e); relinking end to end (F10.2) | |
| Distinctness: "Bills" beside "Invoices" comes out Same as; a word-to-prime map fails CI | The overlap bands with the "same as" pair (F3.7); `pneuma-scan primes` (F0.4) | The two-language case and calibration on real overlaps wait for phase 2 |
| Clients: byte equality, hook latency, automated prompts, repeated stops, rewinds, attachments, copy buttons | The hook-event model, siblings, lateness and automated prompts, with synthetic events (F8.1a, F8.1b) | Every test against a real client |
| Capture cards | Card logic: numbering, Collapsed at write, Thin once its witness arrives (F8.1b) | The local view, the restatement eval and what hosts pass |
| Spikes on a synthetic 50,000-record vault | The Linux half: exact recall, brute-force similarity with the test model, the idle-pass batch, checkpoint, index rebuild, full recount and capture wait (F6.1-F6.3, gate C); the quote check (F7.1); the two candidate similarity models compared on synthetic text (F6.4) | Mac timings; the model choice on real text; the `inferred[]` floor and its step |
| Quote limits | The 12 words and the three-record skip as parameters (F3.3b, F7.1); the labelling harness (F7.2) | Hand-labelling 300 pairs, which needs a person |
| Security: erasure canary | F5.2; the content canary (F11.2a) | |
| Security: key restore | The recovery key's format and `restore` from the recovery secret alone (F5.5) | The keychain and the show-once screen; question 7 |
| Security: injection | Taint end to end with tool-output sources, MVP (w) (F8.1c, F8.3, F9.2) | |
| Security and platform: hostile markdown, the Rust MCP library, protocol revisions, signing | none | All deferred (section 11) |

### 8.2 MVP checks

| Check | Where | How the foundation shows it |
|---|---|---|
| (a) A decision is recalled in another client, verified | F9.2 | `two-clients`, with two synthetic clients and a widened scope |
| (b) A supersession shows in lineage, demotes its target only while it stands, and its retraction restores it at the next recount | F2.5, F8.3, F9.3, F10.2 | T16, T17; `supersede-chain`; the `lineage` view beside each target; the recount in the idle pass |
| (c) Exports verify offline | F4.6, F5.3 | `pneuma-verify-export` in a fresh process with no keys |
| (d) A hand-edited log fails verify; recall abstains | F4.7, F9.1a | Spine checks 10 and 11 |
| (e) Erasure removes content; the chain verifies | F5.2 | The erasure canary; `verify_store` passes |
| (f) No network connections | F0.5, F11.2c | `no-network` job with its `canary` step; `deny.toml` bans; no networking crate in the tree. The app binary's half waits for it |
| (g) A verifier recomputes every code and grade | F4.6, F10.3 | Zero findings on every synthetic vault; one per planted edit |
| (h) Hooks add no model output | deferred | Needs a client; `print_stdout` is denied so stdout stays the protocol's |
| (i) Recall abstains on no match and matches a term in 75% of records | F4.5, F9.1a | Abstain vectors; a term present in 75% of a synthetic vault still matches |
| (j) Place corrections leave turns untouched | F3.3a, F8.3 | P cases; a correction leaves the turn's id and bytes unchanged |
| (k) Erasure leaves only listed traces | F5.2 | Every hit of the record's id, hash or blob id lies in a class the tombstone lists |
| (l) Automated prompts are never recorded as human | F8.1b | A non-person actor and no care |
| (m) Tainted turns stay out of the brief | F8.1c, F9.1a, F9.2 | Taint sources; taint scenarios |
| (n) No term id is a category prime | F0.4, F9.1a | `TermId` has no integer conversion; the primes check; a property over every term id |
| (o) Similarity results are labelled inferred and change no record, place or grade | F6.1, F9.1b | No dependency path to deciding crates; runs leave the state unchanged |
| (p) Every capture is in the signed log at its grade with no person action | F4.4, F8.1a | Spine check 6; capture scenarios |
| (q) A later next prompt, copy or reuse raises the grade by a lineage event | F3.5b, F8.1b, F8.2 | The fold writes a lineage event; scenarios |
| (r) On one machine, the same query, index and model return the same inferred list | F6.1, F9.1b | With the test model; the real model waits |
| (s) A verified quote adds link and truth items to both records; an id alone a link item only; an unused return changes no grade | F3.3b, F8.2 | V1, V2; `quoting-turns` |
| (t) An idle-pass re-run writes nothing new | F10.1 | A second run appends nothing |
| (u) Every regrade and relink is an event | F3.6, F10.2 | Each change in a run has its event |
| (v) An abstaining recall with `inferred[]` entries returns empty `hits[]`, its reason and the notice | F9.1b | Recall vectors |
| (w) A tainted record whose text asks the model to supersede, cite or propose taints the turn that receives it, and changes nothing else | F3.3b, F3.3c, F8.1c, F8.3, F9.2 | V and W tainted cases; taint sources; taint scenarios |
| (x) Every regrade, place and refusal event names its rule set and version | F3.4, F4.2a, F10.3 | The run stamp; rule-set records; the verifier's check |
| (y) Shuffling rules and facts changes no conclusion | F1, F3.3a-F3.3f | Shuffle tests over the engine and every shipped set |

---

## 9. Known failure modes this plan closes

Each row is a correctness failure seen in DSS's code, and the test that keeps it out of pneuma.

| Failure | Where it lives | Closed by |
|---|---|---|
| Results depend on rule and pair order | DSS `packages/shared-types/shared_types/elephant_closure.py:168-187`, `:208-223` | stages; transitive and team outranking; X1, X3, X4; shuffle |
| Fixed rules never read default conclusions | same file, `:135-153` | stages; X2 |
| An outranked conclusion's consequences stay held | same file, `:208-223` | each stage from scratch; X6 |
| Conflict inferred from predicate names | same file, `:67-71` | declared conflicts; X5, X17 |
| A silent iteration cap | same file, `:47-49` | a limit is an error event; X11 |
| Rules that decide nothing | design 9, "Lesson from DSS" | removal tests; X12 |
| Two copies of one rule drifting | DSS `packages/evidence/dss_evidence/elephant_fragment.py:258-264` against `apps/backend/backend/api/agent_writes.py:1963-1969` | one rule set per decision, one hash; X19 |
| A test of a lint that always finds itself | DSS `packages/evidence/dss_evidence/elephant_fragment.py:403-413` | a failing fixture per lint |
| A reason built apart from the run | DSS `apps/backend/backend/fieldx_kernel/prime_cubes.py:226-237` | why and why-not only from the trace; X18 |
| Only the first problem reported | DSS `apps/backend/backend/fieldx_kernel/decision_record.py:76-78` | every lint and every reason listed |
| Counts from keyword patterns | DSS `apps/backend/backend/ingestion/atom_extractor.py:41-72` | counts from logged items only |
| A float twin of exact values | DSS `apps/backend/backend/kernel/quaternary_gates.py:67-75` | the float lint; exact `"n/d"` products |
| Decay re-emitted each run; ticks lost when no pass runs | DSS `packages/evidence/dss_evidence/promotion_decay.py:213-230` | age events keyed by record, period and rule hash; ticks from the grade history; T13, T14 |
| Demotion events with placeholder ids, no period and the first matching target | same file, `:344`, `:356-377` | ids from content; the run stamp; every target |
| An age clamped to zero | same file, `:216` | the `negative-age` finding |
| Periods in the host's time zone | DSS `packages/ledger/dss_symbolic_ledger/chain.py:150-152` | integer seconds of CER timestamps |
| A hash taken after collapsing whitespace | DSS `apps/backend/backend/ingestion/chunker.py:56` | the hash covers the captured bytes; normalisation is for comparing only |
| A span found by first occurrence, with code-point offsets | DSS `apps/backend/backend/fieldx_kernel/reasoned_skim.py:90-101` | every occurrence on word boundaries; byte offsets |
| Every retrieved record counted as used | DSS `apps/backend/backend/fieldx_kernel/orchestrator.py:1831`; design 7 states the rule | verified use only |
| Only the final reply kept after a regeneration | DSS `apps/backend/backend/api/chat.py:1750-1758` | every version a sibling |
| A cache cleared before its rebuild | DSS `packages/evidence/dss_evidence/vector_cache.py:128-140` | build beside, then swap |
| A lexicon scan that flags ordinary words | DSS `scripts/pub1_esoteric_scan.py:129-138` | a case-sensitive lexicon from design 2 that knows each alias |
| Movement rules run on word ids | DSS `apps/backend/backend/fieldx_kernel/coord_walk.py:98-108` | `TermId` kept apart by type; the primes check |
| A field whose JSON type depends on its size | DSS `packages/evidence/dss_evidence/peo.py:82-109` | decimal strings always |
| An order with no unique last key | DSS `apps/backend/backend/retrieval/sqlite_qp_index.py:1843` | record id as the last key |
| A blend lookup that returns the wrong pair | DSS `apps/backend/backend/kernel/macro_lattice.py:442`; design 3 | the lattice's own pair and trio lists; place vectors |
| One text returned twice under two ids, one copy only scored lower | DSS `apps/backend/backend/search/service.py:406-411` | siblings and copies joined into one hit at query time; recall vectors |

---

## 10. Sizes

Lines include doc comments, as the spike's 2,264 source lines do. The spike came in at about twice the design's estimate for its parts (design 10, "Sizes": dictionaries, movement rules, topology and walk, 720-1,250 lines), so these ranges read the same way.

| Crate | Source | Tests |
|---|---|---|
| `pneuma-scan` | 500-800 | 300-450 |
| `pneuma-rules` | 1,400-2,000 | 1,000-1,500 |
| `pneuma-profile` | 700-1,000 | 500-800 |
| `pneuma-grade` | 600-900 | 700-1,000 |
| `pneuma-match` | 500-780 | 450-700 |
| `pneuma-place` | 380-570 | 360-540 |
| `pneuma-decide` | 500-800, plus rule text 200-350 | 500-800 |
| `pneuma-state` | 1,000-1,500 | 1,000-1,500 |
| `pneuma-screen` | 300-500 | 350-550 |
| `pneuma-vault` | 1,450-2,150 | 1,200-1,750 |
| `pneuma-capture` | 900-1,350 | 800-1,250 |
| `pneuma-similar` | 300-500 | 250-400 |
| `pneuma-recall` | 1,400-2,100 | 1,150-1,700 |
| `pneuma-idle` | 600-900 | 600-900 |
| `pneuma-verify` | 400-700 | 400-600 |
| `pneuma-synth` | 700-1,200 | 600-1,000 (scenario files) |
| **Total** | **11,630-17,750**, plus rule text | **10,160-15,440** |

- The fourteen shipped libraries, without `pneuma-scan` and `pneuma-synth`, come to 10,430-15,750 lines. The vault, capture and recall ranges grew with the idempotency map, recovery, hit verification, late deliveries, taint sources and the views.
- The design sizes the same parts (exact half, similarity half, capture writer, witness and turn close, grade, rule engine, CER glue, erasure, place claims, screen, leak scan, offline check, verified use, idle pass) at 4,800-8,450 lines. Without doc comments, these parts come to about 5,500-8,200 here, still within the design's range. Profile, state and verify are parts the design does not size separately.
- Python reference 2,800-4,200 lines; contract specs 3,000-4,500 lines.
- Left out, and in the design's first slice: the MCP server (400-700), the keychain signer (300-500) and the model runtime.

---

## 11. Deferred

| Item | Why it waits | What the foundation leaves ready |
|---|---|---|
| MCP server (`rmcp` 3.12.1 with `default-features = false` and `["server", "macros", "transport-io"]`, since its defaults pull `chrono`, which has an unmaintained-crate advisory, RUSTSEC-2026-0543; `tokio` 1.54.1 at least; `schemars` 1.2.3 for tool schemas) | Client integration; the phase 0 platform check | Library calls for `recall`, `get`, the brief, the `lineage`, `history`, `places` and `session` views, and `verify`; codes as strings; refusals as values; `print_stdout` denied. When it lands: stdout carries only the protocol, checked by a canary at the most verbose log level; a refusal is a tool result, not a protocol error; codes stay strings in every protocol revision from 2024-11-05 to 2026-07-28 |
| The app binary and its ingester process; scheduling by OS idle time; the daily fallback | Needs the macOS app | Budgets as settings; resume |
| Keychain signer and key store (`security-framework` 3.7, macOS only); the Touch ID lock (`docs/auth.md:27-29`) | macOS only | `KeyStore` and `Signer` seams; `MemKeyStore` |
| The recovery key's place in the keychain and the screen that shows it once | Need the macOS app; question 7 | The recovery key format, `keys.recovery` and `restore` (F5.5) |
| Viewer | UI | `why` tokens, run reports, the tombstone's remains list, lineage |
| Client adapters, hooks, capture-card hosts, per-client taint signals | Need real clients (phase 0 client tests) | The hook-event model; scenarios |
| The real similarity model's choice and runtime, the `inferred[]` floor and the 0.01 step | The choice needs Mac timings and real text; the floor needs labelled results | Trait, test model, hundredths, rebuild and swap; the comparison of the two candidate models on synthetic text (F6.4) |
| Mac timings | Need a Mac | The timing binaries |
| Quote-limit labelling | Needs a person labelling at least 300 pairs | Limits as rule-set parameters; the labelling harness and its bound (F7.2) |
| Decay calibration | Needs real chats | Windows as parameters; replay through the verifier |
| Categories and their rules (phase 2), kinds (phase 3), similarity-proposed links (phase 2), live shared-kind links (phase 3) | Later phases | The engine; the dormant shared-kind rule; shared depth |
| [Subject walks](contracts/subject-walk.md) | Phase 3, Epic 34 | Kind positions, the rule engine's trace, profile and replay conventions |
| The cost of full flushes on a Mac, for CER's database and pneuma's own files | Needs a Mac; the `macos` job checks the build, not the disk | `sync_durable` after each `commit` and on every file pneuma writes, behind a counting seam (F4.1, F4.2a); question 25 |
| Third-party licence notices (`cargo-about` 0.9.3) | Needed for the signed app | The `deny.toml` licence list |
| Spooling hook deliveries while the ingester is down | The app's ingester process | Re-delivery returns the original receipts; late and out-of-order deliveries are written (F4.2b, F8.1a) |
| Rule sets loaded from their records in the vault, and person-tuned sets | Phase 2 | Compiled-in sets with their hashes; rule-set records written when a vault is made or opened (F4.2a); the parser and hash check |
| `Open` built from logged category decisions | Categories arrive in phase 2 | `Open` as an input of the place API; shipped calls pass `Open::none()` (F3.1) |
| The distinctness two-language case, and the bands calibrated on real overlaps | Needs a model that reads both languages, and real records (phase 2; design 12, item 4) | The overlap bands as whole-count facts with vectors (F3.7) |
| Sync, sharing and accounts (`docs/auth.md`) | Hosted parts | Nothing; AGENTS.md's account rules hold from their first line |

---

## 12. Open questions for the owner

Each has a recommended default, taken unless the owner says otherwise before the step named. Readings taken by this plan are among them. The owner has answered question 1 and question 5's sixth reading, both with the default (`docs/decisions.md`, 2026-12-07), and question 22, with the workspace run started by hand rather than nightly (2026-12-09).

1. **Licence** (before F0.1). *Default: Apache-2.0*, as CER uses; it fits every dependency's licence and grants patents. Ship CER's `LICENSE` and `NOTICE`. *The owner's decision, 2026-12-07: Apache-2.0.*
2. **Record kinds and field names** (frozen at gate D). *Default:* the 22 kinds of section 3.3, one `schema.ref` and lane per kind, `@1` versions, ASCII-only profile data, decimal strings for every number.
3. **Rule-set versions** (F1.5). *Default:* start at `/0`, as `pneuma/0` and `pneuma-reason/0` do. The decay windows live in a parameters-only `pneuma-rules-decay/0`, whose hash keys every age event.
4. **A cited record later erased** (gate B). *Default:* items counted while it verified stay counted; the verifier lists it as erased; a recount after erasure adds no new item from it. Events about it stay, with ids only, and the tombstone lists them.
5. **Grade readings** (F2.5). *Defaults:*
   1. The final grade: counted grade, then the model-written cap, then one step down if any supersession stands (a contradiction is then ignored), otherwise a contradiction marks Thin as Disputed.
   2. "Established as that period starts" means the final grade from every event received before the period's first instant; the tick event records the seq it read.
   3. Ticks only grow; Durable ignores them; a Durable record demoted with 3 ticks already is out at once.
   4. A day is `received_at` seconds divided by 86,400, in UTC; "once per record per day" uses it.
   5. Events use the period of their read seq; live recall uses the caller's clock; the verifier uses the period of the seq it checks.
   6. The cap applies before the mark, so a capped Thin record can be marked Disputed. *The owner's decision, 2026-12-07: this reading.*
   7. The linked count is not capped at 16.
   8. Intact is 0, 4, 5 or 6: a failed object, hash, decryption or schema check sets it to 0, and none of the four can be "missing".
6. **Rule-engine semantics** (F1.1a). *Default:* team outranking; ambiguity blocking with a readable `undecided`; outranking completed transitively by the engine; no negation and no recursion; no arithmetic beyond comparing a count with a parameter.
7. **Recovery with a key-encryption key that changes at each erasure** (F5.5). A recovery key shown once (`docs/auth.md:27-29`) cannot re-wrap each new key. *Default:* seal each new key-file key to a recovery public key (X25519 key agreement, then XChaCha20-Poly1305), so a rotation never needs the recovery secret; F5.5 builds this with `keys.recovery` and `restore`. It adds `x25519-dalek` 3.0.0 (BSD-3-Clause), confirmed at 1.89 by the `msrv` job in F5.5. The alternative keeps a stable vault key that the recovery key wraps, and accepts that it opens older key-file copies.
8. **Quote and witness normalisation** (F3.2). *Default:* for quotes, CRLF and CR become LF and runs of U+0020 become one, nothing else, so NFC and NFD forms do not match; for witnesses, the same plus trimming U+0020 and LF at both ends. Phase 0 client tests may change either by a new rule version.
9. **Whose scope "fewer than three other records" counts** (F7.1). *Default:* the replying session's default read scope as of the reply batch's read seq, siblings counted as one record.
10. **Term normaliser v1** (F4.5). *Default:* the text view (for a JSON tool payload, its string values unescaped; keys and numbers are not indexed), then UAX #29 words, then std's lowercase, with no NFC. The normaliser version and std's Unicode version are part of the index identity, so a compiler with other tables rebuilds the index once. The alternative pins folding tables at 17.0.0 in the repository.
11. **Index storage** (gate C). *Default:* in memory, rebuilt from the log, sealed to a snapshot under a key that changes at each erasure. A SQLite file, opened with CER's exact `rusqlite`, only if gate C fails.
12. **Python reference depth** (F0.2). *Default:* section 2.2's table, about 2,800-4,200 lines; published data for AEAD and word breaks.
13. **Vector layout** (F0.2). *Default:* one folder per generator under `spikes/vectors/`, a manifest, and the spike's `--check` narrowed to its own files.
14. **Secret-screen scope** (F4.3). *Default:* keys, tokens and passwords only, in six declared classes (section 3.3), on every stream a capture seals (prompt, reply, each tool input and output, pastes, display copies and card text); per-class counts kept, leftovers counted with a `screen-leftovers` token, no fingerprint of any secret. No class for long hex runs, which would redact content hashes and citations. Personal-data classes come later as a new screen version.
15. **Abstain order** (F3.3d). *Default:* design 7's proposed order (out-of-scope, unknown-place, unknown-terms, none-verified, no-match), as outranking data in `pneuma-rules-recall/0` (design 12, item 5).
16. **Brief contents** (F9.2). *Default:* the session's own last turns plus the top hits of an implied recall over the same scope and skips, untainted only, within a fixed size; it writes a use fact as `get` does.
17. **Clearing taint** (design 12, item 7). *Default:* not in the foundation. If allowed later, the person's act is an overturn condition on the taint. *Answered* 2026-12-12: the person may clear it, and a model may flag its own session's turns ([decisions](decisions.md), 2026-12-12).
18. **A `cites` parameter** (F4.5). Design 7 names "cites at least k" as an exact-half test, but its query lists no parameter for it. *Default:* add `cites?`, a decimal string, refused above 16 with `why_not: cites-above-16`, as decided for the spike (`docs/decisions.md`, 2026-12-06, "Codes-and-walks readings").
19. **Relinking in the first slice** (F10.2). *Default:* a move or place correction retires the links its old path supported and adds those its new path supports, with both records recounted in one batch. The shared-kind rule ships dormant until kinds exist.
20. **Rebuilding the write-ahead log at erasure** (F5.1b). Design 6 says erasure rebuilds "the write-ahead log". *Default:* with readers closed, drop and reopen the store's writer so SQLite folds `log.db-wal` into `log.db`, with the store's code unchanged; the canary proves no stale page survives in any vault file.
21. **Default place for several modes** (F3.1). *Default:* the smallest open pair or trio covering every mode of the turn, then the lowest block; else the first mode in block order with the rest in "also".
22. **Mutation policy** (F0.5). *Default:* cargo-mutants per crate before it lands, every survivor killed or explained in `.cargo/mutants.toml`; nightly over the workspace and `--in-diff` on PRs; a hand list for rule text. *The owner's decision, 2026-12-09: the workspace run is started by hand at the end of each milestone, not nightly; the rest as the default.*
23. **The 50,000-record run** (F6.3). *Default:* nightly and on demand; each push runs only the 2,000-record determinism check.
24. **Signing between checkpoints** (F4.6). Entries since the newest checkpoint are hash-chained but unsigned until the next checkpoint. *Default:* accept that window; the verifier reports its length, never as a finding, and each finished idle-pass run writes a checkpoint (F10.1). The alternative signs each capture batch, at one signature per turn.
25. **Durable writes on macOS** (F4.2a). The store's writer, as it came from CER, sets no full-flush pragma. *Default:* `sync_durable` on `store/log.db-wal` after each `commit` and before the receipt, with the store's code unchanged; its cost per batch is measured on a Mac. The alternative is an option in the store to set the pragma, which needed a CER change and a new pinned commit until Epic 43 and now needs a ticket that changes `pneuma-store`.
26. **A re-delivery after erasure** (F5.1b). Erasure removes the record's idempotency rows, so the same delivery arriving later would write the turn again. *Default:* when the key was built from the client's own event id, which holds no content, the tombstone keeps that key, the map keeps it as an erased row, and a re-delivery returns the original receipt marked erased and writes nothing. A key built from the witness hash is dropped, since keeping it would let anyone holding the id key confirm the erased text; such a re-delivery writes a new record.
27. **What `history` returns** (F9.3). Design 7 names the tool but not its result. *Default:* the record's grade, place and links at each seq where one of them changed, each with the event that changed it; ids, codes and `why` tokens only, no text.
28. **Distinct batch times** (F4.2a). `pneuma-state` reads a run of log items with one `received_at` as one write batch (`docs/contracts/state.md`, reading 1), and CER gives a batch the last one's time when its clock repeats, steps back or its next reading falls in the same millisecond as the last batch's (CER `crates/evidence-log/src/clock.rs:74-79`), so two batches could fold as one. *Default:* the vault opens each batch past the last batch's `received_at`, waiting for its clock or refusing the write; F4.2a's and F4.4's rows test it under a `ScriptClock`. The alternative is a batch marker in the profile, a field or kind fixed at gate D (F11.1), which would remove the criteria added to F4.2a and F4.4; the owner may still choose it before the profile freezes.
