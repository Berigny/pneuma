# Scan: contract

This contract fixes what `pneuma-scan` checks as foundation steps F0.3 and F0.4 build it: the leak scan of internal terms, the model-name scan and the commit scan (F0.3); the dependency rules, the purity check, the word-to-prime check and the delete guard (F0.4); and the two CI jobs that run them. It implements design section 2 ("a CI leak scan blocks internal terms in shipped text"), design section 3 ("Words are never primes") and section 8's rule for builders, foundation section 3.2's guards, and the AGENTS.md rules on meaning, words and commits, as foundation section 3.3 plans the crate. It changes nothing in the design; where the two disagree, the design wins and this contract is wrong. Step F1.5 adds the rule-set check's first half, section 13: every shipped rule set loads, passes the rule engine's checker and is named for its file. Step F3.4 adds the other half, each set's hash against the one `pneuma-decide` compiles in, and the `rules` step of the `scan` job (sections 8 and 13).

**Sources.** Design sections 2, 3 ("Words are never primes"), 6 (erasure) and 8 ("Rule for builders"); AGENTS.md, "Meaning", "Words" and "Commits"; foundation sections 1.2 (purity, integers and ordered maps), 3.1 (which crates are pure), 3.2 (the crate's dependencies and the guards), 3.3 (`pneuma-scan`, and `pneuma-vault`'s erasure and start-up sweep), 4.5 (the `purity` and `scan` jobs), 4.7 (errors), 5.1 (its row of the matrix) and 7.1 (F0.3, F0.4 and F1.5); [reason.md](reason.md), sections 1, 2 and 9, for the rule sets the rule-set check reads; `docs/decisions.md`, "Defaults taken" (the mutation policy). DSS `scripts/pub1_esoteric_scan.py:247-253` for the path-and-line report and the scan of commit history, and DSS `scripts/pub1_esoteric_scan.py:129-138` for what to avoid: a lexicon matched without case, which flags ordinary words. DSS `hardening/ci_delete_path_guard.py:17-26` for the delete guard's shape: a fixed list of the calls that remove, checked over the source. CER `.github/workflows/ci.yml:26-40` for the purity step: `cargo tree -p <crate> -e normal --prefix none` per pure crate, a crate refused when a line starts with its name, an empty tree a failure, and a search of the pure crates' sources for std's file, network, process and thread modules and its clocks, braced imports included. The scan's own code copies no CER file; the evidence store's crates and their files under `evidence/` came from CER at commit `015d60cd` and are the app's own since Epic 43 (sections 4.4 and 9; reading 52).

**Files.**

| Path | What it holds |
|---|---|
| `crates/pneuma-scan/src/lib.rs` | `Check`, `Finding`, `ScanError`, `Config`, `Input`, the leak, model-name and commit checks, and a run over a repository (section 7). |
| `crates/pneuma-scan/src/main.rs` | The binary and its seven commands (section 8). |
| `crates/pneuma-scan/src/lexicon.rs` | The lexicon, read from design section 2 (section 1). |
| `crates/pneuma-scan/src/matcher.rs` | Finding terms in text, and blanking code spans (section 2). |
| `crates/pneuma-scan/src/rust.rs` | A lexical reader of Rust, shared by the declared names, the purity check's crate roots and the delete guard. |
| `crates/pneuma-scan/src/declared.rs` | The names a file declares (section 3.2). |
| `crates/pneuma-scan/src/lists.rs` | The three lists (section 4). |
| `crates/pneuma-scan/src/names.rs` | The model-name scan (section 5). |
| `crates/pneuma-scan/src/commits.rs` | Commit messages and their trailers (section 6). |
| `crates/pneuma-scan/src/files.rs` | The files a run reads (section 7). |
| `crates/pneuma-scan/src/cargo.rs` | The `Cargo` trait, the two questions the scan asks Cargo, and `CargoCommand`, which runs it (section 9.1). |
| `crates/pneuma-scan/src/deps.rs` | `DepPolicy` and the dependency rules over `cargo metadata` (section 9). |
| `crates/pneuma-scan/src/purity.rs` | The purity check: names, crate roots and `cargo tree` (section 10). |
| `crates/pneuma-scan/src/data.rs` | JSON, TOML and CSV read into one tree of values with their offsets (section 11.2). |
| `crates/pneuma-scan/src/primes.rs` | The word-to-prime check (section 11). |
| `crates/pneuma-scan/src/deletes.rs` | The delete guard (section 12). |
| `crates/pneuma-scan/src/rules.rs` | The rule-set check (section 13). |
| `scan/allow.toml` | Lines that may hold a term, each with a reason. |
| `scan/ordinary.toml` | Terms that are also ordinary words, each with a reason. |
| `scan/names.toml` | SHA-256 digests of lowercased model names, and nothing else. |
| `crates/<pure crate>/clippy.toml` | The types and methods clippy refuses in that crate (section 10.2). |
| `.github/workflows/ci.yml`, job `purity` | The dependency rules, the purity check, and the fixture tests of sections 9 and 10 (section 8). |
| `.github/workflows/ci.yml`, job `scan` | The leak and model-name scans of the checkout, the word-to-prime check, the delete guard, and the commit scan of the push or PR range (section 8). |

The scan has no generator, no Python reference and no vector folder (foundation 5.1: "none (fixtures)"). Its tests write their fixtures from the live lexicon, so a term added to design section 2 gets its failing fixture on the day it is added; the dependency and purity tests write fixture workspaces of small stand-in crates, which Cargo reads by path with no registry and no network. Each case id below names the Rust tests whose names begin with it in lower case: S6 is `s6_every_term_not_ordinary_fails_in_prose` and `s6_every_term_fails_as_a_file_name`, in `crates/pneuma-scan/tests/`.

## 1. The lexicon

### 1.1 Where it comes from

The lexicon is read from `docs/design.md` on every run, so it can never drift from the design (foundation 3.3).

- Section 2 runs from its `## 2.` heading to the next `## ` heading, or the end of the file.
- Its table is the first in section 2 whose header's first two cells are `Internal term` and `Plain alias`. It ends at the first line that is not a row, and no table after section 2 is read.
- Each row's first cell gives terms and its second cell gives aliases, by the rules of 1.2. The third cell is not read.
- No section 2, no such table, a table with no rows, or rows that give no term: `empty-lexicon`. A row with fewer than two cells: `design-table`, with its line.

### 1.2 Cell items

A cell holds items, read in this order:

1. Double quotes are dropped.
2. `;` splits the cell into groups.
3. In a group, `,` and `:` split items, and each pair of parentheses holds items of its own, split at commas: a cell of the form `A (b, c); D` gives `A`, `b`, `c` and `D`.
4. Runs of whitespace become one space, and an item left empty is dropped.
5. A word of the form `Q1-Q6`, one prefix of capital letters and two numbers in increasing order joined by a hyphen, expands to each member, `Q1` to `Q6`. The rest of its item, if any, is an item of its own. A hyphenated word that is not such a range, such as `well-known` or `base-4`, stays as written.
6. A bare number continues the head of the cell's first group when that head ends in a number: after a first group headed `Rank 6`, a bare `7` is the term `Rank 7`. With no such head, a bare number is a term of its own.

Each term is kept once. The design's table gives 132 terms today, 32 of them range members or a single code, and two that begin a plain alias of the table (S5).

### 1.3 Tests

- **S1-S5.** Synthetic tables of made-up words for ranges, groups, parentheses, heads, and each way to an empty lexicon or a bad row; the design's own table by shape and counts, so the test file spells no term.

## 2. Matching

### 2.1 Where a term matches

- **Case.** A term matches only as section 2 writes it (foundation 3.3).
- **Boundaries.** A term starts after nothing or after a character that is not a letter or digit. A term that begins with a capital and a lowercase letter may also start after a lowercase letter, as a term `Widget` does in `newWidget`. It ends before nothing or before a character that is not a letter or digit; a term that ends in a lowercase letter may also end before a capital, as in `anchorFile`. So `0xE9` and `M10` hold no term.
- **Separators.** A term of several pieces (split at spaces, hyphens and underscores) matches with any run of whitespace, hyphens and underscores between its pieces, so for a term `alpha beta`, `alpha beta`, `alpha-beta`, `alpha_beta` and the phrase broken across two lines all match, at the line where the term starts.
- **Longest first.** Where several terms match at one place, the longest wins, and hits never overlap: with terms `alpha` and `alpha beta`, the text `alpha beta` is one hit, not two.
- **Aliases.** A term that begins a plain alias of the table is no hit where the rest of that alias follows it, compared without case, after separators or straight after a capital (`anchorFile`); the alias's last word may run on, as in a plural. Two terms begin aliases today, the first words of "Anchor file" and "Rest node". Elsewhere each is a hit like any term.

### 2.2 What is exempt

- **Code spans that name a file or an id**, in every file and commit message, as design 2 exempts "code spans naming DSS or CER files and ids". A span is a run of backticks up to the next run of the same length on the same line; a run with no match on its line is text. A span names a file or an id when its text holds a `/`, a `::`, a `.` after a letter or digit and before a letter, or a `:` before a digit. Such a span is blanked to spaces, so lines and offsets stay where they were. Any other span, such as a bare word in backticks, is read like the text around it. An id without such a shape, such as a milestone's, passes only by an allow entry with its reason (section 4.1).
- **Section 2 of `docs/design.md`**, in that file only.
- Nothing else. Fenced code blocks are scanned like prose.

### 2.3 Tests

- **S6.** A fixture per term of the lexicon, generated at test time: every term that is not ordinary fails in Markdown prose and in a Rust comment, and every term fails as a file name.
- **S7-S12.** Boundaries, separators, the longest term, aliases, code spans that name a file or an id and bare ones, text between two spans of two backticks, unclosed runs and fences, and section 2.

## 3. Ordinary words

### 3.1 The rule

The terms listed in `scan/ordinary.toml` are also ordinary English words, or names that std and CER use. Each passes in prose and fails only where pneuma names something (foundation 3.3): in a file or folder name, a Markdown heading, a Rust item, field or variant, or a TOML or JSON key. Every other term fails everywhere outside section 2 and code spans. The list holds 16 terms today: eight capitalised words that also start sentences, two of them std's `Context` and `Sink` types; six lowercase words, among them Rust's words for an anonymous function and for a match that covers every case, and CER's `epoch` field; the one-letter `R`; and `336`, the full score that displays may show (design 2).

### 3.2 Declared names

Each reader is forgiving: text it cannot follow declares nothing more, and never stops the scan.

- **Paths.** A file's repository-relative path is a name pneuma declares, read at line 0 for every term, ordinary or not. Record kinds and other names that live in file names are covered here.
- **Markdown** (`.md`). The text of each ATX heading, one to six `#` after at most three spaces and before whitespace or the line's end, outside fenced blocks. A fence opens with three or more backticks or tildes after at most three spaces, and closes on a line of the same character, at least as many, after at most three spaces. A code span that names a file or an id in a heading is still exempt.
- **Rust** (`.rs`). The name after `fn`, `struct`, `enum`, `union`, `trait`, `type`, `mod`, `const`, `static` (with or without `mut`) and `macro_rules!`; each named field of a struct, union or braced variant; each variant of an enum. Comments, strings, raw strings, byte strings, characters, lifetimes and numbers are skipped, each where Rust ends it. A body is the first brace after the header outside angle brackets, and a tuple or unit struct has none. A `let` binding or a parameter is not a declaration here, and nor is a path in a field's type.
- **TOML** (`.toml`). Every key, bare or quoted and each part of a dotted one, in table headers, key-value lines and inline tables at any depth, as the `toml` crate's parser reads them, quotes included. A document with errors declares the keys the parser recovers. A key named again, as by a second header of the same table, is declared where the parser first met it, so the file still fails.
- **JSON** (`.json`). Every string a colon follows; an unclosed string runs to the end.
- **Other files**, such as Python, YAML, JavaScript and lock files: their path only.

### 3.3 Tests

- **S13.** Every ordinary word passes in Markdown prose, lists and tables, in Rust comments, bindings and string literals, in TOML and JSON values, and in Python and YAML.
- **S14.** Every ordinary word fails in 23 declared forms: two Markdown headings, twelve Rust declarations, six TOML keys, a JSON key, a file name and a folder name. In a code span that names a file inside a heading it passes; in a bare span there it fails.
- **S15.** Each reader on its own, with the text it cannot read.

## 4. The lists

All four are TOML. A list that TOML cannot read, or a field a list does not know, is `not-readable` with its line.

### 4.1 `scan/allow.toml`

`[[allow]]` tables of `path`, `line` and `reason`.

- An entry passes every hit on a line of the file at `path`, repository-relative and compared exactly, whose text contains `line` exactly. A pattern with a line break therefore never matches.
- A missing or blank `path` or `line` is `missing-field`; a missing or blank `reason` is `missing-reason`; each with the entry's line.
- An entry that no hit of the run uses is a finding, `unused allow entry`, at its line in the list.
- An entry never covers a path's own name.
- The list is scanned like any other file, so an entry's `line` must not hold the term it allows.

### 4.2 `scan/ordinary.toml`

`[[word]]` tables of `term` and `reason`. A term that is not a term of the lexicon is `not-a-term`; one listed twice is `listed-twice`; a missing term is `missing-field`; a missing or blank reason is `missing-reason`.

### 4.3 `scan/names.toml`

One array, `sha256`, of digests. An entry that is not 64 lowercase hex digits is `not-a-digest`; one listed twice is `listed-twice`; an empty array is `empty-names`, like an empty lexicon.

### 4.4 `scan/kept.toml`

`[[kept]]` tables of `path`, `sha256` and `reason`: files kept byte for byte as they came from elsewhere, whose bytes the scan would otherwise refuse. Today they are the evidence store's test vectors that CER wrote not to be UTF-8 or not to be JSON, and one case folder named for the store's `epoch` field (Epic 43; `evidence/README.md`).

- A file at `path`, repository-relative and compared exactly, whose bytes have the SHA-256 `sha256` passes the findings at its line 0 in the leak scan, which are its path's terms and `not UTF-8`; `not UTF-8` in the model-name scan; and `not UTF-8`, `not JSON` and `not TOML` in the word-to-prime check. Every other finding stands: a term on a line, a model name in a path or a line, a word table, and every check of Rust files.
- A file at other bytes passes nothing and is a finding, `not as kept`, at its line 0. An entry whose file the run does not list is a finding, `unused kept entry`, at its line in the list. Both are reported only when the leak, model-name or word-to-prime check runs.
- A missing or blank `path` or `sha256` is `missing-field`; a `sha256` that is not 64 lowercase hex digits is `not-a-digest`; a missing or blank `reason` is `missing-reason`; a path listed twice is `listed-twice`; each with the entry's line. A list that is absent keeps nothing.
- The list is read by those three checks and loaded apart from `Config`, so a run of the commit scan alone does not read it.

### 4.5 Tests

- **S16-S20.** An allow entry passes its own lines only, and fails unused; each list refuses an entry without a reason or a field; an ordinary word must be a term, listed once; the repository's lists load.
- **S22.** Digests: case, length, hex, twice, empty; the repository's are sorted.
- **S60.** Kept entries: two load with their lines and digests; an empty list keeps nothing; a missing or blank path, a missing digest, a missing reason, a digest in capitals, short, long or not hex, a path twice and an unknown field each fail with their code and line; the repository's list loads.
- **S61.** A kept file at its bytes passes its path's term, `not UTF-8` and `not JSON`, alone and in each check, and not a term on its line; at other bytes it fails `not as kept` and passes nothing; an entry whose file is gone is `unused kept entry`; the delete guard and purity check read no list; a list that does not load, or cannot be read, stops the run, and none keeps nothing.

## 5. Model names

AGENTS.md bars model names from the repository and from commit text beyond the attribution trailer. The repository never names one, not even in its list.

- A word is a run of letters and digits. Its pieces meet between a letter and a digit, at a camel hump (a lowercase letter, then a capital), and before the last capital of a run of capitals that a lowercase letter follows (`ABCDef`).
- Two words are adjacent when only spaces, tabs, hyphens and underscores separate them, with at most one line break among them; after the break, the next line's indentation and comment or quote markers (`/`, `#`, `>`, `*`, `!`) may come first. A blank line or any other punctuation separates.
- Each word, lowercased; the start of each word up to each place its pieces meet, lowercased, so a name with a version or another word fused after it keeps its digest; and each pair of adjacent words, lowercased and joined by one space: each is hashed with SHA-256 and looked up in `scan/names.toml`. A pair is reported at its first word's line, and a word gives one finding per listed digest.
- Code spans are not exempt here. A file's path is scanned too, at line 0.
- A finding reads `model name` and the first 12 hex digits of the digest, so a reader can find the entry without the repository spelling the name. A file that is not UTF-8 is a finding, `not UTF-8`.

### 5.1 Tests

- **S21.** A listed word fails in any case and beside any separator, and with digits or a camel hump after it, but not inside a longer word, at the start of a longer word in capitals, or after a hump; a listed pair fails when adjacent, across one line break with the next line's comment or quote markers, and not across a blank line, punctuation or a third word. Model names in fixtures are made-up words whose digests the test lists itself.
- **S23.** A path is scanned; the repository's list loads.

## 6. Commit messages

The commit scan reads messages on standard input, as `git log --format='%H%n%B%x00' <range>` writes them.

- Records are split at NUL bytes, and leading line breaks are dropped. A record whose first line is 40 or 64 lowercase hex digits names its commit, and its message starts on the next line. An empty record is skipped; input with no NUL byte is one message.
- The attribution trailer is blanked, and nothing else. The trailer is the message's last paragraph, when another paragraph comes before it and every one of its lines has the form `Token: value`, with a token of letters, digits and hyphens that starts with a letter or digit, and a value that is not blank. In it, a line whose token is one of `ATTRIBUTION`, the co-author line and the session link that this repository's commits end with, compared without case as Git compares tokens, is blanked; every other trailer line is read like the body.
- Code spans are blanked. Every term that is not ordinary is then a finding, as in prose: a message declares no names. Model names are found as in section 5.
- A finding's path is `commit <id>`, or `commit <n>` for the n-th message when its record names no commit; its line counts from the subject, line 1. Findings come in message order, then by line.

### 6.1 Tests

- **S24.** A fixture per term in a message's body and subject: each fails unless ordinary; a code span that names a file passes, and a bare one fails.
- **S25.** The attribution trailer is ignored, and only its lines: another trailer line beside it, of any token, is read, and so are the same lines in the body, a one-paragraph message and a last paragraph with a line that is not a trailer.
- **S26.** Records name their commit, and a line that is not a full id is the message's first line.

## 7. Files and a run

- **Files.** In a Git checkout, a root that holds `.git`: `git ls-files -z --cached --others --exclude-standard`, so a new file is scanned before its first commit and ignored files never are; a tracked file deleted from the working tree is skipped. Elsewhere, as in a test's folder: every file under the root, leaving out names that start with `.` and folders named `target`. Paths are sorted, with `/` separators. The files are listed only when a check that reads them runs.
- **Bytes.** Every listed file is read. One that is not UTF-8 is a finding at line 0, reported once however many checks read it: the leak and model-name checks report any such file, the word-to-prime check a data file (section 11.1), and the delete guard and the purity check a Rust file. The repository's only files that are not UTF-8 are two of the evidence store's test vectors, which `scan/kept.toml` keeps (section 4.4).
- **Input.** `Input` names the root, the commit messages if any, and Cargo if any (section 9.1). Without messages the commit check reads nothing; without Cargo the dependency check and the purity check's trees are skipped. The binary always passes Cargo; tests pass none where they read only files.
- **A run.** `Config::load` reads the design and the three lists when the leak, model-name or commit check runs; any error stops the run, as does an error from Cargo. For each file in path order: its leak, model-name, word-to-prime, rule-set, delete and purity findings, sorted by line and each once; then the allow entries no hit used, when the leak check runs, since only a run over every file can tell; then the kept entries whose file is not listed (section 4.4); then the purity check's findings about whole crates, its missing files and trees (sections 10.2 and 10.3), sorted; then the dependency rules' findings, sorted; then the commit findings, in input order.

### 7.1 Tests

- **S27.** A file that is not UTF-8 fails, once; the checks that read only Rust or data files report only those.
- **S28.** One fixture workspace plants a case for each of the eight checks. Each check finds its own, alone and in a full run, and a run without it finds the rest only; without commit messages or without Cargo, the checks that need them find nothing, and the purity check reads trees only through Cargo.
- **S30.** The repository passes every check, through the library and through each of the binary's file and Cargo commands.
- **S32.** Which files a folder and a checkout list.

## 8. The binary and the CI jobs

`pneuma-scan [--root DIR] <command>` runs over the repository at `DIR`, by default the current folder.

| Command | Checks | Reads |
|---|---|---|
| `leak` | the leak and model-name checks | the files |
| `commits` | the commit check | standard input |
| `primes` | the word-to-prime check (section 11) | the files |
| `deps` | the dependency rules (section 9) | `cargo metadata` |
| `purity` | the purity check (section 10) | the files and `cargo tree` |
| `deletes` | the delete guard (section 12) | the files |
| `rules` | the rule-set check (section 13) | the files |

- **Cargo.** `deps` and `purity` run Cargo in `DIR` with `--locked`, so a lockfile that does not match the manifests stops the run instead of being rewritten. Cargo's own messages, if any, reach standard error before the scan's line.
- **Output.** On standard error only: one `path:line: what` line per finding, then `pneuma-scan <command>: <n> findings` or `pneuma-scan <command>: no findings`. Standard output stays empty. A finding never holds the line's text (foundation 3.3).
- **Exit status.** 0 with no finding; 1 with findings; 2 when the run cannot be made, with `pneuma-scan <command>: ` and the error's code and message; 2 with a usage line for unknown or repeated arguments; 2 when standard input is not UTF-8.

The `purity` job runs on every push and pull request (foundation 4.5):

1. `cargo run --locked -p pneuma-scan -- deps`;
2. `cargo run --locked -p pneuma-scan -- purity`: the source check, the crate roots, and `cargo tree -e normal` for each pure crate, as CER's step reads it;
3. `cargo test --locked -p pneuma-scan --test deps --test purity`, so the job itself shows each guard failing on its planted fixtures. Its toolchain has clippy, which S45 runs.

The `scan` job runs on every push and pull request, on a full clone:

1. `cargo run --locked -p pneuma-scan -- leak`;
2. `cargo run --locked -p pneuma-scan -- primes`;
3. `cargo run --locked -p pneuma-scan -- deletes`;
4. `cargo run --locked -p pneuma-scan -- rules`, from F3.4 (section 13);
5. the commit scan of the range: `base..head` of a pull request; `before..after` of a push when `before` is a commit the clone holds; otherwise, as for a new branch, every commit reachable from the pushed one. It runs `git log --format='%H%n%B%x00' "$range" | cargo run --locked -p pneuma-scan -- commits` with `pipefail`, so a bad range fails the job too.

F3.4 added step 4, the `rules` step, as foundation 4.5 gives it. The `rust` job runs every test of this contract too, in debug and release.

### 8.1 Tests

- **S29.** A finding is its path, line and term, and never the line's text.
- **S31.** The binary's output, exit status and usage; a list it cannot load; standard input that is not UTF-8; each of `primes`, `deps`, `purity`, `deletes` and `rules` on a planted workspace; and Cargo refusing a lockfile that does not match, or a folder it cannot run in.

## 9. The dependency rules

### 9.1 Reading Cargo

`Cargo` is a trait with the two questions the scan asks: `metadata()`, the parsed output of `cargo metadata --format-version 1`, and `tree(package)`, the text of `cargo tree -p <package> -e normal --prefix none --target all`. `CargoCommand` runs the `cargo` that `CARGO` names, or `cargo` on the path, in the root, with `--quiet` and the arguments it was made with (the binary's `--locked`; tests add `--offline`), standard input closed and standard error passed through. A command that does not start or exits non-zero, or output that is not UTF-8 or not the JSON expected: `cargo`, naming the command.

### 9.2 The rules

`deps(metadata, policy)` reads each workspace member's declared dependencies (name, kind, version requirement and features; renamed, optional and platform-specific ones included) and the resolved graph (each dependency's kinds). `DepPolicy::REPOSITORY` holds foundation 3.2's rules by crate name. A crate the rules name that the workspace does not hold yet is simply absent, so each rule applies to a crate from the step that adds it.

A crate's **tree** is every crate reachable from it over its own dependencies of every kind, then over normal and build dependencies: what building and testing the crate compiles. A crate's **normal tree** follows normal dependencies only, for every platform. Each finding is at the crate's `Cargo.toml`, line 0.

| Rule (foundation 3.2) | Crates | Finding |
|---|---|---|
| No store crate | `pneuma-rules` | `<name> in its tree`, for each of the evidence store's crates in its tree: `pneuma-evidence`, `pneuma-coordinate`, `pneuma-log` and `pneuma-store` |
| No path to similarity | `pneuma-rules`, `pneuma-decide`, `pneuma-grade`, `pneuma-state`, `pneuma-place`, `pneuma-capture`, `pneuma-profile` | `pneuma-similar in its tree` |
| A leaf | every crate that names `pneuma-synth` | `pneuma-synth as a <kind>` |
| Banned | every crate that names `tokio`, `rmcp`, `reqwest` or `hyper` | `<name> as a <kind>` |
| SQLite | every crate that names `rusqlite`, but as `pneuma-store`'s dependency or `pneuma-synth`'s dev-dependency | `rusqlite as a <kind>` |
| SQLite's two uses | `pneuma-store`'s dependency and `pneuma-synth`'s dev-dependency on `rusqlite` | `rusqlite at <requirement>, not =0.43`; `rusqlite without bundled` |
| Pure trees | the pure crates | `<name> in its normal tree`, for each impure crate |
| The licence (foundation 4.1) | every workspace crate | `licence <expression>, not Apache-2.0`; `no licence, not Apache-2.0` |

- A kind reads `dependency`, `build-dependency` or `dev-dependency`. "Names" means the crate's own manifest declares it: a banned crate may still reach a crate that is not pure through another crate, such as the store's.
- The **pure crates** are foundation 3.1's thirteen: `pneuma-lattice`, `pneuma-walks`, `pneuma-codes`, `pneuma-depth`, `pneuma-rules`, `pneuma-profile`, `pneuma-grade`, `pneuma-match`, `pneuma-place`, `pneuma-decide`, `pneuma-state`, `pneuma-screen` and `pneuma-similar`.
- The **impure crates** are foundation 3.2's `rusqlite`, `libsqlite3-sys`, `getrandom` and `pneuma-store`; `tokio` and `axum`, which CER's own step refused; the four banned crates; and `security-framework`, the system keychain's crate.
- The SQLite requirement is compared as written: `=0.43`, the version CER's store asked for, held exactly, in both uses, so the lockfile holds one `rusqlite`. CER's own store asked for `0.43`; the copy asks for `=0.43` (Epic 43).
- The **licence** is the owner's choice of 2026-12-07 (`docs/decisions.md`): every crate takes the workspace's `license = "Apache-2.0"`. Cargo's licence expression is compared as written, so `MIT OR Apache-2.0` fails too, and a crate with only a `license-file` has no licence. The deny job's licence check covers the workspace's crates as well, but only refuses a crate with no licence or one outside its allow list, so another allowed licence would pass it.
- Metadata without its graph, or with a part the rules read missing or of the wrong type (a licence that is not text included): `cargo` (metadata).

### 9.3 Tests

- **S33.** A workspace shaped as foundation 3.2 plans, with the store's four crates and a stand-in for SQLite, passes.
- **S34-S39.** Each rule fails: directly, as a dev-dependency, through another crate, renamed and for another platform; a build-dependency of a dependency is in the tree and its dev-dependency is not; a crate the rule does not name passes; SQLite in the store as a dev- or build-dependency, and in either use at another version, with a requirement that is not exact, with none, or without `bundled`.
- **S40.** Metadata with a part missing or of the wrong type, and Cargo failing on a broken manifest or a missing folder: `cargo`.
- **S41.** The repository keeps the rules, and the policy's lists are foundation 3.2's, compared entry by entry with section 9.2's, so a misspelt entry fails rather than dropping its rule; its licence is Apache-2.0.
- **S56.** One workspace breaks every rule once; with each list of the policy emptied, or its licence, its own finding goes and only that one.
- **S59.** The licence: inherited from the workspace or written out, Apache-2.0 passes; no key, another licence, Apache-2.0 offered beside another, and a licence file each fail; a crate outside the workspace is not checked; another policy's licence is the one compared, and an empty one checks nothing.

## 10. The purity check

Foundation 1.2: a pure crate never touches files, clocks, threads, processes or the network, uses no floating point, and uses `BTreeMap` and `BTreeSet`, never `HashMap` or `HashSet`. Foundation 2.4: every value it derives depends only on the log, the seq, the rule hashes and the period, so it reads nothing from the process's environment or standard streams and writes nothing to them. Clippy enforces most of this through each pure crate's `clippy.toml`; this check makes sure clippy is armed, and adds what clippy cannot see.

### 10.1 Sources

Every `.rs` file under `crates/<pure crate>/src/`, but the similarity crate's adapter (`crates/pneuma-similar/src/adapter.rs` or the folder `adapter/`), which may read the model's files and use floats (foundation 3.1):

- each of `std::fs`, `std::net`, `std::process`, `std::thread`, `SystemTime`, `Instant` and `UNIX_EPOCH` where it stands whole, with no letter, digit or underscore just before or after it: a finding naming it, at its line. Comments and strings count, as in CER's step: a pure crate's source does not name them at all;
- each of `fs`, `net`, `process` and `thread` as a whole word inside a braced import of `std`, from `std::{` to the next `;`: `std::<module>`, at its line;
- in code, outside comments, strings and characters, each `f32` or `f64` identifier (`FLOAT_TYPES`), a finding naming it, and each float literal, `float literal`, each at its line. A float literal is a decimal number with a fraction (`2.5`, or `2.` not followed by `.`, `_` or a letter), an exponent (`1e3`, `1E-3`) or a float suffix (`2f32`, `2_f64`), as Rust's lexer reads one; hex, octal and binary numbers, ranges (`0..2`), methods and fields on integers (`1.max(2)`) and tuple indexes (`t.0.1`) are not, while a float after `..` is.

A pure crate's tests and benches are not read: they may write fixtures.

### 10.2 Crate roots and clippy

- A pure crate has `crates/<name>/clippy.toml` and `src/lib.rs`; a missing one is `missing` at its path, line 0.
- A pure crate's root (`src/lib.rs`, or `src/main.rs` if it has one) denies `clippy::float_arithmetic`, `clippy::disallowed_methods`, `clippy::disallowed_types` and `clippy::print_stderr` (`PURE_LINTS`), each by an inner `#![deny(...)]` or `#![forbid(...)]`. Each it does not deny is `does not deny <lint>`, at line 0. Without the deny, the types and methods its `clippy.toml` lists are only warnings.
- Each pure crate's `clippy.toml` lists, beside CER's file, network, process, thread and clock items and the hash-ordered maps: the types `f32` and `f64`, so a float method, cast or signature fails, not only arithmetic; std's environment functions (`std::env::args`, `args_os`, `current_dir`, `current_exe`, `home_dir`, `set_current_dir`, `temp_dir`, `var`, `var_os`, `vars` and `vars_os`) and `std::io::stdin`, `stdout` and `stderr`; and the per-process hash seed, `std::hash::RandomState`, under both its paths. The workspace's own `clippy.toml`, which every other crate reads, lists `std::io::stdout`, which will carry the MCP channel, as the workspace denies `clippy::print_stdout`.
- Every other crate's root under `crates/` denies `clippy::float_arithmetic` (foundation 1.2 and 3.2), but `pneuma-synth`'s.
- No attribute loosens what a root denies. In every `.rs` file under a crate's `src/`, each attribute, inner or outer, and each level inside a `cfg_attr`, that gives a loosening level (`allow`, `expect` or `warn`: `LOOSENING`) is read, its lints compared without case: in a pure crate outside its adapter, one of `PURE_LINTS` or a name that reaches them (`clippy::all`, `clippy::style`, `clippy::restriction`, `warnings` or `clippy`: `PURE_GROUPS`) is `<level>(<lint>)`, at the lint's line; in the adapter, those groups and a `warn` of `PURE_LINTS` are findings the same way, and an `allow` or `expect` of `PURE_LINTS` in a list with no `reason = "…"` that holds more than blanks is `<level>(<lint>) without a reason`; in every other crate but `pneuma-synth`, the float lint or a name that reaches it (`clippy::restriction`, `warnings` or `clippy`: `FLOAT_GROUPS`) is `<level>(<lint>)`. Other lints, `deny` and `forbid`, and levels in comments and strings pass. Tests and benches are not read. `pneuma-similar` is pure, so its root denies all four; its adapter will allow the float lint with a reason (F6).
- Clippy, in the `rust` job, refuses what each `clippy.toml` lists. S45 shows that it does for every pure crate present: a fixture crate with that crate's own `clippy.toml` and root attributes, holding a `HashMap`, a `HashSet`, `f64` arithmetic, a float method, a cast to a float, a file read, a network connection, a process, a thread, both clocks, an environment variable, the working folder, the arguments, standard input, a handle to standard output, `eprintln!` and the hash seed, fails clippy at each of those lines. Without the `clippy.toml` only the float arithmetic and the `eprintln!` lines fail, and without the attributes nothing does. The fixture always holds a `clippy.toml`, empty for none, so the repository's own settings above it never decide.

### 10.3 Trees

With Cargo, for each pure crate present: `cargo tree -p <name> -e normal --prefix none --target all`. Each line's first word is a crate name, and a line that names an impure crate (section 9.2) is `<name> in cargo tree -e normal`, at the crate's `Cargo.toml`, line 0. Output with no line naming the crate itself is `cargo` (tree), as CER's step fails on an empty tree. This repeats the pure-tree rule of section 9.2 by a second road, the one CER's step takes, so a fault in one reading is caught by the other.

### 10.4 Tests

- **S42.** Each of the seven names fails in code, a comment and a string; braced imports over one line or several; names inside longer words pass; the list is section 10.1's, entry by entry. Each shape of float literal and each float type in code fails, at its line; integers in every base and with suffixes, ranges (to names that read as an exponent or a suffix too), methods and fields on integers, tuple indexes (a two-digit one before another too), floats in comments and strings, and longer names holding `f32` or `f64` pass.
- **S43.** Roots: deny and forbid, split over several attributes; allow, warn, an outer attribute, a comment, a string, a lint without `clippy::` or under another tool's name, and an unclosed attribute deny nothing, nor does a deny that ends before a later allow; any crate's root and the float lint.
- **S44.** `cargo tree` on a fixture workspace: an impure crate through another crate fails, a dev-dependency does not; output that does not list the crate is `cargo`.
- **S45.** Clippy on fixture crates, under every pure crate's own settings and without them, as in 10.2.
- **S57.** Each loosening level of each pure lint and group, inner, outer, in a `cfg_attr`, beside other lints, spaced, in capitals and in a module, fails at the lint's line; other lints, `deny` and `forbid`, comments, strings, calls named `allow`, brackets that no `#` opens, a lint inside a bracketed item of a list, and another tool's lints pass; the adapter's allow with a reason passes, without one, with a blank one or with a misspelt key fails, and its `warn`, `clippy::all` and `warnings` fail; another crate's float lint and its groups fail, `clippy::all` passes; a run reads each crate's `src/` under its rule, not `pneuma-synth` or tests; the lists are this section's.
- **S46.** A run over a fixture repository: sources, roots and missing files of the crates present, the adapter, tests, other crates and other files; trees through Cargo; the repository passes.

## 11. The word-to-prime check

Design 3: a prime stands for a category, never for a word. Design 8's rule for builders: "If you are about to map words to primes, stop and ask." A committed data file that pairs words with lattice primes is how that would happen.

### 11.1 Which files

Every file whose name ends in `.json`, `.toml` or `.csv`, in any case, but the lattice's own data:

| Path | Why it may |
|---|---|
| `crates/pneuma-lattice/` and every file under it | The lattice itself (foundation 3.3). |
| `spikes/vectors/lattice.json` | The lattice's vectors, which the spike's generator writes and only tests read: design 3's steps beside their primes. |

The second is such a table, and S49 shows it fails at any other path.

### 11.2 Reading

- **JSON** by a small reader that keeps each value's offset. It reads what `serde_json` reads (S50) but in two ways: a lone surrogate escape reads as U+FFFD, and the depth limit is 256 levels inside the top value, where `serde_json`'s is 128.
- **TOML** by the `toml` crate's parser. A table starts at its header, or at the file's start for the top level.
- **CSV**: rows end at LF or CRLF, cells at commas; a cell in double quotes may hold commas, line breaks and doubled quotes, and an unclosed quote runs to the end; a quote inside an unquoted cell is text. Every cell is text, so only the whole file can be a table, at line 1.
- JSON or TOML that does not parse is `not JSON` or `not TOML`, at the line where it stops. A data file that is not UTF-8 is `not UTF-8`, at line 0.

### 11.3 What a table is

- A **word** is letters of any script, in runs joined by single spaces, with two letters at least: `north`, `due date`, `Größe`; not `a`, `n1`, `s_2` or ` east`.
- An **integer** is a JSON number or TOML integer with no fraction or exponent, or a string of decimal digits with no leading zero. A **lattice prime** is one of the lattice's 270 primes, 2 to 1733.
- Each object and array is read in **slots**, the ways it can pair a word with a value: an object's keys with their values; its keys with field `f` of values that are objects, one slot per `f`; an array of arrays, cell `i` with cell `j` of each row, one slot per pair; an array of objects, field `f` with field `g` of each element, one slot per pair. A slot of cells or fields opens only where a word meets an integer, and only the first 256 cells of a row, or fields of an element, are paired (`ROW_CELLS`), so the check's work grows with a row's words times its integers and never with the square of its width.
- A container is a **table** when one slot pairs at least 3 distinct words with lattice primes, and pairs no word with an integer that is not prime: below 2, past 64 bits, or with a lattice prime as a proper factor, which up to 1733 squared is every composite number. A word beside a prime past the lattice counts for neither side.
- Each table is a finding, `words mapped to lattice primes`, at the line where it starts; a CSV file is one array of rows, starting at line 1. Every container is read, nested ones included. The lines of a file's tables are counted in one pass over its text, so a file with a table in every container costs no more than reading it.

So a list of counts, sizes or versions beside words is no table once one of them is not prime, and a table needs three words at least.

### 11.4 Tests

- **S47.** Tables fail: keyed by word, nested, keyed records, rows either way round, records with named fields, decimal strings, a table with one more word beside an empty string, phrases, other scripts, the last lattice primes, two tables in one file, one inside the other and two past the first line; in TOML under a header, inline, as arrays of tables and in other bases; in CSV with and without a header, quoted, with doubled quotes and a quote inside a cell, with CRLF.
- **S48.** Two words; a word beside a number that is not prime, negative, past 64 bits or a decimal string of one, `"0"` among them; decimal strings with a leading zero or a sign; primes past the lattice; text that is not a word, a carriage return inside a CSV cell among them; floats; words and primes in different slots; lists of primes; other file types; empty files. Rows of 1,000 and 10,000 decimal strings and an element of 2,000 fields open almost no slots (`slots`), rows that mix words and integers no more than the bound, and a table in the first cells of wide rows is still found; two words beside two integers open exactly four slots, and a null, a boolean and a float beside them none.
- **S49.** The lattice's own data passes; the same table at a near path fails; the lattice's vectors fail at another path.
- **S50.** JSON and TOML that do not parse, at their line, a line break inside a string among them; a data file that is not UTF-8; the JSON reader against `serde_json` on 34 inputs, escapes and surrogate pairs, and its depth.
- **S51.** The lattice primes are `lattice.json`'s 270; a run reads every data file; the repository passes.

## 12. The delete guard

Foundation 3.3: only the vault's erasure module and its orphan sweep may remove a file (design 6: erasure deletes blobs, and the start-up sweep deletes orphan blobs). Elsewhere, outside tests, a removal call needs `DELETE-OK(<reason>)` on its line.

- **Removals.** The Rust identifiers `remove_file`, `remove_dir` and `remove_dir_all` outside comments, strings and characters: a call, an import, or a path to std's functions or to those of a crate that mirrors std's names. Each is `<name> without DELETE-OK`, at its line.
- **The mark.** `DELETE-OK(` then a reason that is not blank, then `)`, on the removal's line and whole before the call or whole after it, usually in a comment after the call. One mark with a reason passes every removal on its line. A mark on another line, one that opens before the call and closes after it, an empty or blank reason, an unclosed one, or another spelling counts for nothing.
- **Owners.** `crates/pneuma-vault/src/erasure` and `crates/pneuma-vault/src/sweep`, each as a file (`.rs`) or a folder, are not read. Neither exists yet: F4.2a writes the sweep and F5.1b the erasure module under these names, or changes `OWNERS` and this section.
- **Tests.** Not read: a path with a folder named `tests` or `benches`; an item after `#[test]` or `#[cfg(test)]`, from the attribute to the end of its body or its `;`, whichever comes first outside parentheses and brackets, or to the end of the file if neither does; and the rest of a file after an inner `#![cfg(test)]`. Other attributes, `cfg(not(test))` and `cfg(any(test, ...))` among them, exempt nothing.
- **Which files.** Rust files only: the app and its crates are Rust. A rename over a file, or a truncation, writes rather than removes, and is not read here.

### 12.1 Tests

- **S52.** Each removal fails as a call, an import, a path and a value, at its line.
- **S53.** The mark with a reason passes, before or after the call; without a reason, blank, unclosed, misspelt, around the call or on another line it does not.
- **S54.** Comments, doc comments, strings, raw strings and longer names are not removals; test items, test modules, test imports and test files are not read; code after a test item is, and so are other attributes. A test item's end is its body or `;` outside brackets: a block inside a type, a `;` inside a return type and a later item's parentheses neither end nor stretch it. A file may end in an unclosed attribute.
- **S55.** The owners, tests and benches, and files that are not Rust pass; near paths do not; a run reads every Rust file; the repository passes.

## 13. The rule-set check

Foundation 3.3: every `rules/*.toml` passes `pneuma_rules::check`, and its hash equals the one compiled into `pneuma-decide`. Step F1.5 landed the first half with the six draft sets ([reason.md](reason.md), section 9); F3.4 adds the hash, with `pneuma-decide` ([decide.md](decide.md), section 9.1), and the `scan` job's step.

- **Which files.** A shipped rule set is a file directly under `rules/` whose name ends in `.toml`, its name before that the set's name (`RULES_DIR`, `rule_set_name`). A file in a folder under `rules/`, or of another type, is not read.
- **Findings,** each at line 0, since the checker names parts, not lines: `not UTF-8`; `load <code>` for each code of a set that does not load (reason.md, section 1.5), in the engine's order; `id not named for its file` when the id is not `pneuma-rules-<name>/<version>` for the file's own name, at any version; each of the checker's findings as it writes them, `<lint> <part>` (reason.md, section 2.2); then, for a set that loads, `hash not the one pneuma-decide compiles in` when `pneuma_decide::SHIPPED` names the file's set with another hash, or `not a set pneuma-decide ships` when it does not name it (reading 51). A finding names codes, lints and part ids only, never the file's text.
- **The engine.** The check calls `pneuma_rules::parse_toml`, `pneuma_rules::check` and `pneuma_rules::hash`, and reads the hashes from `pneuma_decide::SHIPPED`, so the scan and the app read a set with one engine and compare it with the one table the app loads.

### 13.1 Tests

- **S58.** Which paths are sets; each shipped set as compiled in, and with a comment, passes; each failure as a finding: bytes that are not UTF-8, a text that is not TOML, two load codes in the engine's order, an id named for another file or for none, lints with their parts, a shipped set at another version, with a limit moved or under another set's name, whose hash is another, and a set the checker passes, at any version, that `pneuma-decide` does not ship; a run reads every set under `rules/` and nothing else there, and reports a file that is not UTF-8 once. S28 plants the place set with a limit moved, S31 runs `rules` on it, and S30 runs it over the repository's six sets.

## Cases

Every named case, one row each. Each id names the Rust tests whose names begin with it in lower case; there are no vector cases. S56 and S57 follow S55 in time, not in section. `tests/workflows.rs` holds the CI contract's J45 instead, which this crate's tests carry so that `cargo test` reads the workflows ([ci.md](ci.md), section 10).

| Case | Input | Expected |
|---|---|---|
| S1 | Synthetic tables with ranges, and hyphens that are not ranges | Ranges expand to their members; other hyphenated words stay |
| S2 | Groups, parentheses, colons, quotes and bare numbers after a numbered head; a term whose alias is itself | One term per item, each once; a bare number continues the head; a term begins only a longer alias |
| S3 | A design with no section 2, no table, no rows, a header with only one of the two cells, or its table after section 2; a run with no lexicon or no design | `empty-lexicon`, or `read` for a missing design; only a header of both cells starts the table, which ends at its last row |
| S4 | A row without two cells | `design-table`, with its line |
| S5 | Section 2's bounds; the design's own table | From `## 2.` to the next `## `; 132 sorted, trimmed terms, 32 range members or codes, two that begin an alias |
| S6 | A generated fixture per term: prose, a Rust comment, a file name | Every term that is not ordinary fails in text; every term fails as a file name |
| S7 | Terms beside letters, digits, punctuation and camel-case humps | A hit only on a boundary |
| S8 | A term of several pieces split by spaces, hyphens, underscores and a line break | One hit, at its first line |
| S9 | A shorter term inside a longer one | The longest term, once |
| S10 | A term that begins an alias of one or several words, with and without the rest after it | No hit where the whole rest follows, in any case or a plural; each word but the last ends on a boundary |
| S11 | Terms in code spans that name a file or an id, in bare spans, in spans whose dot follows a space or a bracket, between two spans of two backticks beside a file name, unclosed runs and fenced blocks | Spans that name a file or an id pass; bare spans, those dots, text between spans, unclosed runs and fences are scanned |
| S12 | Terms inside and after section 2 of the design, and the same text at another path | Only the design's section 2 passes |
| S13 | Every ordinary word in prose, comments, bindings, literals and values | No finding |
| S14 | Every ordinary word in 23 declared forms, and in code spans in a heading | One finding per form; none in a span that names a file, one in a bare span |
| S15 | Each declared-name reader, with text it cannot read | The names listed in section 3.2, and nothing more |
| S16 | An allow entry, its own line, another line, another path, a file name | Only its own line passes |
| S17 | An allow entry no hit uses | `unused allow entry` at its line in the list |
| S18 | Allow entries without a reason, a path or a line, with an unknown field, or unreadable | `missing-reason`, `missing-field` or `not-readable`, with the line |
| S19 | Ordinary entries without a reason or term, not a term, or listed twice; each bad list in a config | `missing-reason`, `missing-field`, `not-a-term`, `listed-twice`; the config refuses each |
| S20 | The repository's lists | Load, with a reason on every entry |
| S21 | A listed word or pair in any case, beside separators, with digits or a hump after it, across one line break, a blank line or punctuation | A finding by digest for the word or its start, and for a pair across separators and one line break; none otherwise |
| S22 | Digests in upper case, short, long, not hex, twice, none; the repository's list | `not-a-digest`, `listed-twice`, `empty-names`; the list is sorted |
| S23 | A path holding a listed word; the repository's list | A finding at line 0; the list loads |
| S24 | A generated fixture per term in a commit's body and subject; code spans | Every term that is not ordinary fails; a span that names a file passes, a bare one fails |
| S25 | The attribution's lines at the end, in the body, alone, or mixed with other lines; other trailer lines beside them | Only the attribution's lines in a last paragraph of trailers after another paragraph are skipped |
| S26 | Records with 40- and 64-digit ids, with none, and with a short id | `commit <id>` or `commit <n>`, lines from the subject |
| S27 | A file that is not UTF-8; Rust and data files that are not | `not UTF-8` at line 0, once per run; the delete guard and purity check report the Rust file, the word-to-prime check the data file |
| S28 | One workspace planting a term, a model name, a commit message, a word table, a SQLite dependency, `std::fs` in a pure crate, an unmarked removal and the place set with a limit moved | Each check finds its own, alone or with the others; a run without it finds only the others; without messages or Cargo, their checks find nothing |
| S29 | A finding on a line with a marker word | `path:line: term`, without the marker |
| S30 | The repository | No finding, through the library and each of the binary's commands |
| S31 | The binary with findings, none, bad arguments, an empty names list, bad standard input, each new command on a planted workspace, a stale lockfile, a folder Cargo cannot run in | Exit 1, 0 or 2; output on standard error only; `cargo` errors exit 2 |
| S32 | A folder with hidden names and `target`; a Git checkout with tracked, new, ignored and deleted files | The files listed in section 7 |
| S60 | Kept entries, well formed and each way malformed; the repository's list | Load with lines and digests; `missing-field`, `missing-reason`, `not-a-digest`, `listed-twice` or `not-readable`, with the line |
| S61 | A kept file whose path holds a term, one not UTF-8, one not JSON, one with a term on a line; at its bytes, at other bytes, gone | At its bytes, only the line's term; at other bytes, `not as kept` beside its findings; gone, `unused kept entry` at its line in the list |
| S33 | A workspace shaped as foundation 3.2 plans, with the store's crates and a stand-in for SQLite | No finding |
| S34 | The store's crates in the rule engine's tree: direct, dev, through another crate, a dependency's build- and dev-dependencies | `<name> in its tree` for each but the dependency's dev-dependency; another crate may use the store |
| S35 | Each deciding crate reaching the similarity crate: direct, through another crate, as a dev-dependency | `pneuma-similar in its tree` for all seven; a crate that does not decide passes |
| S36 | The test crate as a dependency, a dev-dependency and a build-dependency | `pneuma-synth as a <kind>` for each |
| S37 | Banned crates of each kind, renamed, for another platform, optional; one through another crate | `<name> as a <kind>` for each named; none through another crate |
| S38 | SQLite in other crates and kinds; in the test crate at `=0.42`, `0.43`, no version, `0.43.0`, without `bundled` | `rusqlite as a <kind>`; `rusqlite at <req>, not =0.43`; `rusqlite without bundled`; only `=0.43` with `bundled` as a dev-dependency passes |
| S39 | Every impure crate in a pure crate's normal tree, through another crate; as dev- and build-dependencies; in a crate that is not pure | `<name> in its normal tree` for the normal tree only |
| S40 | Metadata with parts missing or of the wrong type; a broken manifest; a missing folder | `cargo`, naming the command |
| S41 | The repository; the policy | No finding; each list is foundation 3.2's, entry by entry |
| S42 | Each impure name in code, a comment and a string; braced imports; names inside longer words; float literals and types in code, and integers, ranges, tuple indexes and floats in comments and strings | One finding per name, at its line; braced modules as `std::<module>`; none inside longer words; `float literal` or the type, at its line; none for the rest |
| S43 | Roots that deny, forbid, allow or warn the lints, outer, commented, quoted, unqualified, another tool's or unclosed; a deny before a later allow | `does not deny <lint>` for each not denied by an inner `deny` or `forbid` |
| S44 | `cargo tree` on a fixture with an impure crate through another crate, and as a dev-dependency; output without the crate | `<name> in cargo tree -e normal` for the normal tree only; `cargo` without the crate's line |
| S45 | A fixture crate with a `HashMap`, a `HashSet`, float arithmetic, a float method and cast, a file, a socket, a process, a thread, both clocks, the environment, the arguments, standard streams and the hash seed, under each pure crate's settings, and without them | Clippy refuses each line under the settings; only the float arithmetic and `eprintln!` lines without `clippy.toml`; nothing without the attributes |
| S46 | A fixture repository of pure, other and test-data crates; trees through Cargo; the repository | Findings for pure crates' sources and roots, missing files and the float lint, but not the adapter, tests or `pneuma-synth`; no finding in the repository |
| S47 | Word tables in JSON, TOML and CSV of every shape in 11.3 | `words mapped to lattice primes` at each table's first line |
| S48 | Two words; non-prime, negative, huge and padded numbers; primes past the lattice; non-words; floats; split slots; lists; other files; wide rows and elements | No finding; slots open only for words beside integers, within `ROW_CELLS` |
| S49 | The table under the lattice's own paths, at near paths, and the lattice's vectors at another path | Passes only under the lattice's paths |
| S50 | JSON and TOML that do not parse; a data file that is not UTF-8; 34 JSON inputs beside `serde_json`; escapes; arrays and objects at the depth limit and one past it | `not JSON` or `not TOML` at the line; `not UTF-8`; the reader agrees with `serde_json` |
| S51 | `lattice.json`'s primes; a run over data files; the repository | The 270 lattice primes; one finding per table or broken file; none in the repository |
| S52 | Each removal as a call, an import, a path and a value | `<name> without DELETE-OK` at its line |
| S53 | Marks with a reason, before or after; empty, blank, unclosed, misspelt, around the call, on another line | Only a mark with a reason, whole on the line before or after the call, passes |
| S54 | Removals in comments, strings and longer names; under `#[test]`, `#[cfg(test)]` and `#![cfg(test)]`, with brackets and blocks in the item's signature; after a test item; under other attributes; a file ending in an unclosed attribute | No finding but after a test item and under other attributes |
| S55 | The owners as files and folders, tests, benches, other file types, near paths; a run; the repository | Only near paths and other Rust files fail; no finding in the repository |
| S56 | One workspace breaking each dependency rule once, with each list of the policy emptied in turn | Six findings; each emptied list loses its own only |
| S57 | Lint attributes that loosen a pure crate's lints or another crate's float lint, in every shape; the adapter's reasons; a run over pure, adapter, other and test-data crates | `<level>(<lint>)` at the lint's line, or `without a reason` in the adapter; nothing for other lints, denying levels, comments, strings, `pneuma-synth` or tests |
| S58 | Paths under `rules/` and elsewhere; the six shipped sets, as compiled in, with a comment, at another version, with a limit moved and under another's name; a set `pneuma-decide` does not ship, at two versions; bytes that are not UTF-8, text that is not TOML, two load codes, a bad atom, ids named for other files, an undeclared predicate and a given head; a run over a folder of sets | No finding for a shipped set as compiled in or a file that is not one; otherwise `not UTF-8`, `load <code>`, `id not named for its file`, `<lint> <part>`, `hash not the one pneuma-decide compiles in` or `not a set pneuma-decide ships`, each at line 0, a file that is not UTF-8 once |

## Claims

None: design sections 2 and 3 quote no number for the scan. The counts in S5 describe the design's table as it is today and change with it; the 270 lattice primes are design 3's and the lattice crate's.

## Conformance

- **Files and envelope.** None: the scan writes no vector files, and no second implementation is planned.
- **Error codes.** `ScanError`, in `crates/pneuma-scan/src/lib.rs`: `empty-lexicon`, `design-table`, `not-readable`, `missing-field`, `missing-reason`, `not-a-term`, `listed-twice`, `not-a-digest`, `empty-names`, `read`, `git` and `cargo`. Its variants carry lines and paths, so it has no `ALL`; `error_codes_are_fixed` names every variant with its code, and each message begins with its code. A finding is not an error: it is a `Finding`, and the binary exits 1.
- **Decimal members.** None.
- **Byte for byte.** The binary's lines, `path:line: what`; the digests in `scan/names.toml`, which are the SHA-256 of the lowercased UTF-8 name; and the finding texts of sections 9 to 12.
- **Carried as text or hex.** Model names are carried only as digests.

## Ablation

| Part | `ALL` list | Seam | A case that fails without it |
|---|---|---|---|
| The leak scan | `Check::ALL` | `run_without(Check::Leak, _)` | S28, S17 |
| The model-name scan | `Check::ALL` | `run_without(Check::Names, _)` | S28 |
| The commit scan | `Check::ALL` | `run_without(Check::Commits, _)` | S28 |
| The word-to-prime check | `Check::ALL` | `run_without(Check::Primes, _)` | S28 |
| The dependency rules | `Check::ALL` | `run_without(Check::Deps, _)` | S28 |
| The purity check | `Check::ALL` | `run_without(Check::Purity, _)` | S28 |
| The delete guard | `Check::ALL` | `run_without(Check::Deletes, _)` | S28 |
| The rule-set check | `Check::ALL` | `run_without(Check::Rules, _)` | S28 |
| Each dependency rule | `DepPolicy`'s lists | a `DepPolicy` with that list emptied | S56 |
| Each impure name, lint, removal and table shape | `IMPURE_NAMES`, `PURE_LINTS`, `REMOVALS`, the slots of 11.3 | none: each is a case of its own | S42, S43, S52, S47 |
| Each loosening level and lint group | `LOOSENING`, `PURE_GROUPS`, `FLOAT_GROUPS` | none: each is a case of its own | S57 |

## Mutants

### Hand list

None: the scan has no rule text. Its lists are data the tests load, and each list's refusals are cases above.

### cargo-mutants

`cargo mutants -p pneuma-scan` with `.cargo/mutants.toml`, before the crate lands. F0.3 ran it over the whole crate. F0.4 ran it over the files it adds or changes, with `-f`: `lib.rs`, `main.rs`, `rust.rs`, `cargo.rs`, `data.rs`, `deletes.rs`, `deps.rs`, `primes.rs` and `purity.rs`. It ran again over the two files whose code changed after that run, `data.rs` and `deletes.rs`, and, with `--re`, over the functions whose survivors only new cases kill: `integer` in `primes.rs`, `crate_root` in `purity.rs`, and the JSON reader's `string`. The rerun of `data.rs` left one survivor there: dividing a surrogate pair's high half where it is subtracted gives the same character for the pair S50 used, and a pair with another high half kills it. F0.4 leaves the code of F0.3's other files as it was, but for moving the Rust token reader from `declared.rs` to `rust.rs`, which its runs cover, so F0.3's result for them stands.

| Run | Mutants | Excluded | Caught | Unviable | Missed | Timed out |
|---|---|---|---|---|---|---|
| F0.3, the whole crate | 538 | 1 | 464 | 73 | 0 | 0 |
| F0.4, the files it adds or changes | 512 | 0 | 427 | 42 | 43 | 0 |
| F0.4, `data.rs` and `deletes.rs` again | 193 | 0 | 175 | 17 | 1 | 0 |
| F0.4, `integer` and `crate_root` again | 30 | 0 | 30 | 0 | 0 | 0 |
| F0.4, the JSON reader's `string` again | 36 | 0 | 36 | 0 | 0 | 0 |
| F0 fixes, the lines they change (`--in-diff`) | 259 | 0 | 194 | 17 | 31 | 17 |
| F0 fixes, the functions that held survivors again | 85 | 0 | 85 | 0 | 0 | 0 |
| F1.5, the lines it changes (`--in-diff`) | 20 | 0 | 18 | 2 | 0 | 0 |
| F3.4, the lines it changes (`--in-diff`) | 6 | 0 | 5 | 1 | 0 | 0 |
| The licence rule, the lines it changes (`--in-diff`, the `deps` tests) | 6 | 0 | 4 | 2 | 0 | 0 |
| After the nightly runs, `mask_code_spans` again | 24 | 0 | 24 | 0 | 0 | 0 |
| After the nightly runs, the lines the one-pass count changes (`--in-diff`) | 9 | 0 | 7 | 2 | 0 | 0 |
| After the nightly runs, the mutant of `tables` that timed out, alone | 1 | 0 | 1 | 0 | 0 | 0 |

F0.3's one exclusion is equivalent: `Names::is_empty` is always false, because a names list never loads empty (`empty-names`). Earlier runs found the survivors that the tests named in S10, S11, S15, S16, S25 and S28 now kill: a two-word alias with a word that ends in a digit, a blanked span of wide characters before a later line, the reader's handling of fences, escapes, lifetimes, numbers, raw strings and generics, an allow pattern that reaches back into the line before, a blank line of spaces before a lone trailer, and `Check`'s display. The readers walk their text with character iterators rather than index cursors, and TOML keys come from the `toml` crate's parser, so no mutant can stall a reader into a timeout.

A first F0.4 run over the whole crate was stopped when it stalled on the JSON reader's cursor: a mutant that stops it moving never ends. The reader's loops, and the lattice's sieve, are now bounded by their input (reading 35), and no run of the crate's own has timed out since; the mutant both nightly runs timed out on is below. The second run's 43 survivors are dead: the JSON reader's surrogate pairs and its offsets for a line break in a string (S50); the CSV reader's quotes, doubled quotes and line ends (S47, S48), whose rewrite as one pass over characters also leaves no mutant that changes nothing; the mark's line, now read before and after the call (S53); the test-item reader's brackets, its start after the attribute and an attribute left open at the end of a file (S54); a leading zero and an empty string beside a word (S47, S48); and another tool's lints of the same names and a deny that ends before a later allow (S43). The reruns confirm it.

The F0 review's fixes ran it with `--in-diff` over the lines they change in `src/` since F0.4. Its 31 survivors are dead: a dot after a space or a bracket in a code span (S11); a word in capitals that starts with a listed name (S21); the exact count of slots, beside a null, a boolean and a float (S48); brackets that no `#` opens and a bracketed item in a lint list (S57); and a two-digit tuple index and ranges to names that read as an exponent or a suffix (S42). The rest changed nothing a case could see: a helper that measured each number, whose work the scan of the next word repeats, and an attribute's tokens read from one token earlier or later. Its 17 timeouts were mutants that stopped the float scan's or the lint level reader's cursor. Both now walk without a cursor: a run's words split at its dots, and each attribute from its `[`. The rerun, over the functions that held the survivors, kills all 85 mutants, with no timeout.

F1.5 adds the `rules` check (`rules.rs`, and its place in `lib.rs` and `main.rs`). The F1 review ran it with `--in-diff` over the lines F1.5 changes in the crate, `git diff 09fab93..82cd99d -- crates/pneuma-scan`, and the review's fixes ran it again: every mutant is caught, and the two unviable ones return a default finding, which does not compile.

F3.4 checks each set's hash against the one `pneuma-decide` compiles in (`rules.rs`). It ran with `--in-diff` over the lines F3.4 changes in the crate, `git diff 6efd922..cb179c5 -- crates/pneuma-scan`: every mutant is caught, and the unviable one returns a default finding, which does not compile.

The nightly run (`mutants.yml`), over the whole workspace at `7da99aa` and again at `65e6eb7`, found two more in this crate. In each run one of the eight shards was lost to its runner, so about an eighth of the workspace's mutants, this crate's among them, have no result there; the next complete run settles them. `*n += 1` turned to `*n -= 1` in `mask_code_spans` survived both runs: it reads a run of two backticks as one of length zero, which pairs the wrong runs and blanks the text between two such spans when a file name stands beside it. S11's case of text between two spans of two backticks now kills it. `&&` turned to `||` in `tables` timed out in both: it makes nearly every container a table, and each table's line was counted from the start of its file, so the repository run over the vector files took time in the square of their size, 1,761 s of tests at `65e6eb7` before cargo-mutants stopped it. The lines of a file's tables are now counted in one pass (section 11.3), so that mutant fails S47, S48, S50 and S51: run alone, its tests took 4 s, against the crate's baseline of 52 s. S47's two tables past the first line fail if the pass forgets where it stopped, which cargo-mutants does not try. The `--in-diff` rerun read `git diff 65e6eb7..8115d05 -- crates/pneuma-scan`. The reruns catch every mutant, and the two unviable ones return a default finding, which does not compile.

## How this was checked

- `cargo test -p pneuma-scan`, in debug and release: every case above, with the fixtures of S6, S13, S14 and S24 generated from the design's table at test time, and those of S33-S46, S56, S57 and S59 as fixture workspaces that Cargo and clippy read.
- `cargo run -p pneuma-scan -- leak`, `primes`, `deps`, `purity`, `deletes` and, from F1.5, `rules` on the repository: no findings; from F3.4, `rules` also compares each hash with the one `pneuma-decide` compiles in. The commit scan over the whole history, `git log --format='%H%n%B%x00' | cargo run -p pneuma-scan -- commits`: no findings, so the job's fallback for a new branch passes.
- The `purity` and `scan` jobs' commands, run locally as CI runs them, the commit scan over each step's own range.
- cargo-mutants, as above.

## Readings

Where the design or the plan is unclear or silent, and the reading taken. None is a default from foundation section 12.

1. **Case.** The plan matches case-sensitively, so a term written in another case passes, and so does a plural the table does not list, since a letter after a term is no boundary. Reading: as planned; the scan backs review up and does not replace it.
2. **Letter boundaries.** The plan says "letter boundaries" but section 2 holds codes, a capital and a digit. Reading: letters and digits both bind, so `0xE9`, and a code with another digit after it, such as `Q10` beside a term `Q1`, hold no term; a capitalised term may also start at a camel-case hump, and a term ending in lower case may end at one, so `newWidget` and `anchorFile` read as names.
3. **Separators.** Reading: a term of several pieces matches across any run of whitespace, hyphens and underscores, so it cannot escape as `alpha_beta` or across a line break.
4. **Aliases.** The plan names two aliases a term begins. Reading: the table gives them, and the rest of the alias is compared without case, after separators or a camel-case hump, with a plural allowed.
5. **Which code spans.** The plan exempts Markdown code spans; design 2 and AGENTS.md exempt only those that name DSS or CER files and ids, and the design wins. Reading: a span is exempt, in every file and commit message, since a Rust doc comment or a commit body names those files the same way, when its text has the shape of a path or an id: a `/`, a `::`, a `.` after a letter or digit and before a letter (an extension or a dotted id), or a `:` before a digit (a line). A bare word in backticks is read, so an internal term cannot pass by being put in a span. An id with none of these shapes, such as a CER milestone, needs an allow entry with its reason. Examples in this repository's own text use made-up words.
6. **Fences are scanned.** Reading: only code spans and section 2 are exempt, so a fenced block, which can hold shipped text such as a prompt or a usage line, is read like prose.
7. **Where pneuma declares names.** The plan lists Markdown headings, Rust items, fields and variants, and TOML and JSON keys. Reading: those, plus every file and folder name, which is where record kinds and other names live; Python, YAML and JavaScript are not read for declarations, so an ordinary word there passes, and their file names are still read.
8. **Readers, not parsers.** Reading: TOML keys come from the `toml` crate's recovering parser, which the scan already needs for its lists and which gives each key's byte span; Markdown, Rust and JSON have small lexical readers. The plan's `serde_json` is not added: JSON keys need byte spans, which its value parser does not give.
9. **Bytes that are not UTF-8.** The plan says such a file fails. Reading: a finding, `not UTF-8` at line 0, rather than an error, so one run reports it beside every other finding.
10. **The allow pattern.** Reading: `line` is literal text the line must contain, not a pattern language, compared on the line as written; an entry never covers a file's name; and the list itself is scanned.
11. **A design item that reads as a qualifier.** Section 2's cell for regrading gives, after a comma, words that say when it happens, which the rules of 1.2 read as a term. Reading: the scan cannot tell a qualifier from a term, so it keeps the item, and the two lines that use those words as plain English, design 5's heading and the plan's citation of it, are allowed with reasons.
12. **Bare numbers.** Reading: a bare number after a first group headed by words and a number continues that head; otherwise it stands alone, as the full score does.
13. **`R` is ordinary.** A single capital letter is a command's flag, a generic type parameter or a one-letter helper. Reading: listed as ordinary, so it fails only in a declared name; the movement rules `R1` to `R11` are not it, by 2.1's boundaries.
14. **Pairs.** The plan hashes "each pair of adjacent words". Reading: adjacent means separated only by spaces, tabs, hyphens or underscores and at most one line break, after which the next line's indentation and comment or quote markers may come, since a wrapped paragraph, comment or commit body still sets the two words side by side, as the leak scan's terms match across a line (reading 3). A blank line or other punctuation separates, so a pair never spans a sentence or a paragraph.
15. **Which names are listed.** Reading: the names of language models and their families, as a reader would write them. The similarity-model candidates that design sections 9 and 12 name, and the names of clients and companies, are not hashed, because the design itself names them; whether the design should name them is for the owner.
16. **The trailer.** The plan ignores "the attribution trailer". Reading: the attribution's own lines, the co-author line and the session link, in Git's trailer block, the last paragraph when every line of it is a trailer and another paragraph comes before it. Every other line is read, other trailer lines included, so a `Refs:` or a made-up token carries no term or model name unread.
17. **Which files.** Reading: in a checkout, every tracked file and every untracked file Git does not ignore, so a local run catches a new file before it is committed; outside a checkout, such as a test's folder, a walk that skips hidden names and `target`.
18. **Two subcommands, three checks.** The plan's binary takes `leak | commits | primes | deps | deletes | rules`. Reading: `leak` runs both the leak and the model-name checks over the files, and `commits` the commit check; `Check::Names` is its own part so removal can test it.
19. **Standard error only.** The workspace denies printing to standard output (`clippy::print_stdout`). Reading: findings and the summary go to standard error, which CI shows the same way.
20. **The API's shape.** The plan's sketch has `leak(lex, allow, path, bytes)` return a result and `run_without(check, root)`. Reading: `leak(config, path, bytes)` returns its findings and the allow entries it used, since a file is never an error, and `run_without(check, input)` takes the root and the commit messages, so the removal test covers the commit check too.
21. **Where the policy lives.** The plan's `deps(metadata, policy)` takes a policy without saying where it comes from. Reading: a Rust constant, `DepPolicy::REPOSITORY`, by crate name, so a change to a rule is a reviewed change with its test. A crate the rules name that the workspace does not hold yet is absent, not an error, so each rule holds from the step that adds its crate.
22. **`deps` returns a result.** The plan's sketch returns findings. Reading: metadata the rules cannot read is the error `cargo`, never an empty list, so a change in Cargo's output cannot pass in silence.
23. **What a tree is.** Reading: for the CER and similarity rules, what building and testing the crate compiles: its own dependencies of every kind, then theirs that are built with them, but not a dependency's dev-dependencies. For pure crates, the normal tree only, as foundation 3.2 and CER's step read it, for every platform (`--target all`), so a dependency for another platform cannot slip in.
24. **"Pulls directly".** Reading: the crate's own manifest names it, of any kind, renamed, optional or for any platform. Through another crate is allowed outside the pure crates, since CER's `evidence-store` pulls `rusqlite`.
25. **SQLite's exact version.** Reading: the requirement written exactly `=0.43`, with `bundled` among its features. `=0.43.0` would pin the same version under another spelling, and one spelling cannot drift from CER's `0.43`, which resolves to the same single copy.
26. **The impure crates.** The plan lists four for pure crates. Reading: those, `tokio` and `axum` as CER's step refuses them, the four banned crates, and `security-framework`, the keychain's crate; the metadata rule and the `cargo tree` step read the same list.
27. **Two roads to the pure trees.** The plan asks for `pneuma-scan deps` and CER-style `cargo tree` checks. Reading: both, in Rust. `deps` walks the resolved graph from `cargo metadata`, and `purity` reads `cargo tree` per pure crate as CER's step greps it, so a fault in one reading is caught by the other. The job keeps no shell copy of CER's loop, which would need a second list of pure crates.
28. **The source check.** Reading: CER's step's names as whole identifiers, so `Instantly` passes where CER's search would flag it, in code, comments and strings alike, plus braced imports of `std` up to the next `;`. Only `src/` is read, since tests and benches may use files. The similarity adapter is exempt, as foundation 3.1 lets it read the model's files: a file or folder named `adapter` under `crates/pneuma-similar/src/`, which F6.1 creates under that name or changes `ADAPTER` and section 10.
29. **Clippy checks maps, floats and listed calls.** Reading: the scan makes sure each pure crate has its `clippy.toml` and its root denies the four lints; clippy in the `rust` job refuses the uses; S45 shows that the armed settings of every pure crate present refuse a `HashMap`, a `HashSet`, float arithmetic, any use of the `f32` or `f64` type and each impure call. The float lint alone flags only arithmetic operators, so the types themselves are listed too; a float literal that never names its type is the purity check's to find (section 10.1). Foundation 3.2's float rule for the other crates is checked at each crate's root, `pneuma-synth` excepted.
30. **A crate's root.** Reading: `src/lib.rs` and `src/main.rs`. A crate that adds binaries under `src/bin/` carries the attribute in each, which review checks; no such binary exists yet.
31. **A word-to-prime table.** The plan says a file "that maps a natural-language word to a lattice prime" fails. Reading: a table, not a lone pair, since lattice primes are small numbers that sit beside words in ordinary data, such as counts, sizes and versions. At least three distinct words beside lattice primes in one slot of one object or array, and no word in that slot beside an integer that is not prime. Nested containers are read on their own, so a table cannot hide inside another.
32. **Words.** Reading: letters of any script, single spaces between runs, two letters at least. A key in `snake_case` or `kebab-case`, or one with digits, is a name, not a natural-language word.
33. **Decimal strings count.** Reading: `"2"` is the integer 2, since codes are carried as decimal strings (AGENTS.md); `"02"`, `"+2"` and `"2.0"` are text.
34. **Which data files.** Reading: by extension in any case. A JSON or TOML file that does not parse fails, so a broken file cannot hide a table; YAML and other formats are not read, and none is committed. Exempt: everything under `crates/pneuma-lattice/`, as the plan says, and `spikes/vectors/lattice.json`, the lattice's vectors, which lie outside that folder since the spike.
35. **JSON by hand.** Reading: a small reader keeps each value's offset, so a finding carries its line, which `serde_json` does not give. It reads what `serde_json` reads but that a lone surrogate reads as U+FFFD, since the check reads words, and that nesting may go to 256 levels, not 128, before it is refused. Its loops are bounded by the input's length, so no fault in its cursor can stall a run.
36. **Which removals.** Reading: the three std names wherever they stand as Rust identifiers, so an import counts as well as a call, and so does a crate that mirrors std's names. Renames and truncations write rather than remove. Only Rust is read: the Python and JavaScript under `tools/` and `tests/js/` are test tooling.
37. **Outside tests.** Reading: files under a `tests` or `benches` folder, items under `#[test]` or `#[cfg(test)]`, and the rest of a file after `#![cfg(test)]`. A helper compiled into the app is not a test, whoever calls it.
38. **The mark's place.** Reading: on the removal's line, as the plan says, with a reason that is not blank, and whole on one side of the call, so a comment that opens before the call and closes after it is no mark; one mark covers its line. A call split over lines carries the mark on the line that names the function.
39. **The owners' names.** Reading: `crates/pneuma-vault/src/erasure` and `crates/pneuma-vault/src/sweep`, each a file or a folder. F4.2a and F5.1b create them under these names, or change `OWNERS` and section 12.
40. **Cargo from the scan.** Reading: the binary runs Cargo with `--locked`, as CI's other steps do, so a stale lockfile fails here too; tests run it on fixture workspaces with `--offline` and path stand-ins, needing no registry and no network. Nested Cargo honours `CARGO_NET_OFFLINE`, which a job with no network can set.
41. **Eight checks, seven commands.** Reading: `deps` and `purity` are commands of their own, since the plan's `purity` job runs them and its `scan` job does not; `rules` is one too, as the plan's binary names it.
42. **Fused names.** The plan hashes each word, but a name is often written with its version or another word fused on, which hashes as a word of its own. Reading: each word is also looked up by its start up to each place its pieces meet (a letter beside a digit, a camel hump, the end of a run of capitals), so a listed name followed by digits or a capitalised word is found. Only starts are read, not later pieces, since a client name the design uses on purpose ends in a listed family name; such a name fused after another word passes.
43. **The check's work.** Reading: a slot opens only where a word meets an integer, since no other pair can make a table, and a row's or element's first 256 cells or fields are paired, so a wide row of decimal strings, which vectors carry by rule, costs nothing and a row that mixes words and integers costs at most 128 times 128 slots. A word table that starts past its rows' 256th cell is not read; no data file holds rows that wide.
44. **The environment and standard streams are not inputs.** Foundation 2.4 names the four inputs of every derived value, and foundation 1.2 bans hash-ordered maps so that results never vary between processes. Reading: a pure crate's `clippy.toml` also lists the process's environment, its working folder and arguments, the standard streams and the per-process hash seed, and its root denies `clippy::print_stderr`, so no fifth input enters and no content reaches a log through standard error. Standard output is refused workspace-wide, through a handle as `clippy::print_stdout` refuses it through the macros.
45. **Floats clippy cannot see.** Foundation 1.2 bans floating point in pure crates, but the float lint flags only arithmetic and the listed types only where a type is written, so `let x = 2.5;` or a float passed straight to a call names neither. Reading: the purity check reads a pure crate's code for float literals and the two type names, as Rust's lexer splits them, so no float enters by inference.
46. **A root's deny holds.** Clippy takes the innermost level, so one `#[allow(clippy::float_arithmetic)]` on an item undoes a root's deny for that item, and `allow(warnings)` or a group does the same for many lints at once. Reading: the purity check reads every source file of a crate for loosening levels of the lints its root must deny, the groups that hold them included, and only the adapter may allow its lints, each list with a written reason, as foundation 3.1's adapter carries its own. Allowing other lints stays a crate's own choice.
47. **The scan depends on the rule engine.** Foundation 3.2's graph gives `pneuma-scan <- serde, serde_json, toml, sha2`, but 3.3's rule-set check passes each set through `pneuma_rules::check`. Reading: the scan takes `pneuma-rules` as a normal dependency, so a shipped set is read by the app's own engine and never by a second copy; F3.4 adds `pneuma-decide` for the hashes, which brings the store's `pneuma-evidence` into the scan's tree (it was CER's `evidence-core`, fetched from CER, until Epic 43). No guard of 3.2 names the scan.
48. **The rule-set check lands in F1.5.** This contract gave the check to F3.4, but F1.5's tests name `pneuma-scan rules` and F3.3f's acceptance has it pass. Reading: F1.5 lands the command and the checker's half with the first sets; the hash half waits for `pneuma-decide` (F3.4), and so does the `scan` job's step, as foundation 4.5 and section 8 have it. Until then the `rust` job runs the check over the repository through S30; from F3.4 the `scan` job runs it too.
49. **Line 0.** The checker names parts, not lines. Reading: every rule-set finding is at line 0, the path itself, and names the part, so a reader finds a rule by its id.
50. **A set's id names its file.** Reading: the id is `pneuma-rules-<name>/<version>` for the file `rules/<name>.toml`, at any version, so two files cannot ship one id and a file's name says which set it holds; each set starts at `/0` (`docs/decisions.md`, "Defaults taken", question 3).

51. **A set `pneuma-decide` does not ship.** Foundation 3.3 compares each set's hash with the one compiled in, and says nothing of a set under `rules/` that the crate does not compile in. Reading: it is a finding, `not a set pneuma-decide ships`, so no set sits under `rules/` that no decision runs, and a new set lands with its row in `SHIPPED` ([decide.md](decide.md), reading 84). A set at another version under a shipped name is `hash not the one pneuma-decide compiles in`: the hash covers the id, so a new version is a new hash beside it.
52. **Files kept from elsewhere** (Epic 43). The evidence store came from CER with its test vectors, and two of them are not UTF-8, fifteen are not JSON, and one case folder is named for the store's `epoch` field, all on purpose: the store's tests read them raw. Changing a byte would change what the tests prove, and an allow entry never covers a path or a file that is not UTF-8 (section 4.1). Reading: a fourth list, `scan/kept.toml`, pins each such file by the SHA-256 of its bytes with a reason, and passes only the findings that are about the file as a whole, at line 0, while it keeps those bytes. A change to a kept file fails the scan until its entry is reviewed again, so the list cannot hide a later edit.
53. **The store's crates by name** (Epic 43). Section 9.2's rule once named CER's crates by the prefix `evidence-`. Reading: with the crates copied in as `pneuma-evidence`, `pneuma-coordinate`, `pneuma-log` and `pneuma-store`, the policy lists the four by name, since a prefix `pneuma-` would name every crate; `pneuma-store` owns the SQLite file and takes `rusqlite` as the second allowed use, at the same exact version.

## Done when

- `cargo test --workspace --locked`, in debug and release, passes every case above.
- `cargo run --locked -p pneuma-scan -- leak`, `primes`, `deps`, `purity`, `deletes` and `rules` find nothing in the repository, and the commit scan finds nothing in the step's range.
- Each planted fixture of foundation 7.1's F0.4 row fails with its finding: `tokio` and `std::fs` in a pure crate (S39, S42, S44, S45), a `HashMap` and an `f64` (S45), a word-to-prime table (S47), an unmarked removal (S52), `rusqlite` outside `pneuma-store`'s dependencies and `pneuma-synth`'s dev-dependencies, and at another version there (S38).
- The `purity` job runs on every push and pull request.
- Every part in "Ablation" fails a case when removed.
- `cargo mutants -p pneuma-scan`, over the files each step adds or changes, finds no missed or timed-out mutant apart from those `.cargo/mutants.toml` excludes with a reason.
- Every reading is recorded here.
