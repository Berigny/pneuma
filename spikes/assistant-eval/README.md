# The synthetic person

The generator of [E47-T01](../../development/epics/epic-47-assistant-eval/tickets/E47-T01-synthetic-person.md) (RULE-47-01): one invented person's chats over simulated periods of four days, the events that introduce, restate, change, contradict, retract and erase each fact, tainted reads of outside content, probes at set periods and the key for each probe. It is the input of the [long-lived assistant eval](../../docs/proposed-assistant-eval.md) (section 3). The key comes from the generator's own fact table, never from a system under test.

Two generators write the same bytes for the same seed and parameters: the Rust crate here, its own workspace with its own lock file, and the Python reference `ref/person.py`, standard library only. The generator needs no dependency; the [harness](#the-harness) of [E47-T02](../../development/epics/epic-47-assistant-eval/tickets/E47-T02-eval-harness.md) beside it drives the vault through the workspace's own crates, by path. Everything is invented: made-up names and places built from sixteen syllables, plain words for kinds of things, and hosts under the reserved `.example` domain. Nothing reads the machine's clock or the network; the generator reads no file other than `golden.txt`, and the harness writes only its vault, in a throwaway folder. Only seeds, parameters and hashes are committed (`golden.txt`), never the output.

| File | What it is |
|---|---|
| `src/lib.rs` | The generator, its clock, its JSON Lines writer and SHA-256 |
| `src/main.rs` | The `assistant-eval-person` command |
| `src/harness.rs` | The harness: each probe against the vault and three baselines, scored against its key |
| `src/bin/harness.rs` | The `assistant-eval-harness` command |
| `ref/person.py` | The Python reference, with `--check` against `golden.txt` |
| `golden.txt` | For each golden run, its seed and parameters, byte count and sha256 |
| `tests/person.rs` | The generator's tests, run by CI's `vectors` job |
| `tests/harness.rs` | The harness's tests, run by CI's `vectors` job |

## How to run it

From the repository root:

```sh
cargo run -q --manifest-path spikes/assistant-eval/Cargo.toml --locked -- --seed 47 --out person.jsonl
python3 -I spikes/assistant-eval/ref/person.py --seed 47 --out person.jsonl
cargo test --manifest-path spikes/assistant-eval/Cargo.toml --locked --test person
python3 -I spikes/assistant-eval/ref/person.py --seed 47 --check
```

Both take `--out PATH`, where `-` (the default) is standard output. The Rust command's `--golden` prints the run's line for `golden.txt` instead of its output. The reference's `--check` writes nothing: it finds the line of `golden.txt` with the same seed and parameters and exits 0 when the byte count and sha256 match, 1 when they differ and 2 when no line has those parameters. Either exits 2 on a wrong argument.

The tests run the generator for seeds 47, 1 and 2026 at the default parameters and check that the same seed gives the same bytes and another seed other bytes; that every fact kind, event kind, capture path and both kinds of probe wording appear, with the noise ratio within five points of its parameter and taint within three; that every id a key names is a fact of the table, that a must id holds at its probe and a must-not id was closed or injected before it; that retracted and erased facts are in every later must-not of their slot; that a rare fact has one event, its introduction; that every time comes from the seeded clock; that people are named only by made-up words and outside content comes only from `.example` hosts; that every line of `golden.txt` matches the Rust output; and that `python3 -I ref/person.py` writes the same bytes as Rust for every golden run and two edge cases. They need `python3` on the path.

## Parameters

| Flag | Default | Bounds | What it sets |
|---|---|---|---|
| `--seed` | 47 | 0 to 2^64 - 1 | Where the stream starts |
| `--periods` | 92 (about a year) | 1 to 2000 | Simulated periods of four days; 456 is five years |
| `--turns` | 6 | 1 to 64 | Turns in each period's chat |
| `--noise` | 70 | 0 to 100 | Percent of turns that carry no lasting fact |
| `--taint` | 4 | 0 to 100 | Percent of turns that read outside content carrying a false fact |
| `--probe-every` | 8 | 1 to 2000 | Probes follow every Nth period, and the last |

`--noise` and `--taint` may add up to 100 at most. Each value is written in decimal, with no sign and no leading zero.

## The stream and the clock

Every draw comes from one splitmix64 stream, in a fixed order. The state starts at the seed; each draw adds `0x9E3779B97F4A7C15` to the state, then mixes a copy of it:

```text
z = state
z = (z xor (z >> 30)) * 0xBF58476D1CE4E5B9
z = (z xor (z >> 27)) * 0x94D049BB133111EB
draw = z xor (z >> 31)
```

all modulo 2^64. `below(n)` is a draw modulo `n`. The first three draws set the clock: the start is `(4500 + below(500)) * 345600` seconds since 1970, a whole number of design section 5's periods; a period's first turn comes `3600 + below(3601)` seconds into it; and each turn comes `900 + below(2701)` seconds after the one before. Turn `k` of period `p` is at `start + p * 345600 + offset + k * step`, and a period's probes are at `k = turns`, after its last turn, so every time falls inside its period.

Then, for each of the fourteen slots in order, the script draws the slot's introduction, a period in the first quarter, and for a changing slot one to three changes, and for every slot but a rare one one to three restatements, each at a later period. Three different slots that are not rare are then drawn to be contradicted, retracted and erased, each before the last quarter. The script is sorted by period, then by the order it was drawn in.

Each turn draws two numbers: `r = below(100)` and `d = below(10)`. Its capture path is `paste` when `d` is 0, `card` when 1, and `hook` otherwise. When `r < taint` the turn is a tainted read; when `r < taint + noise` it carries no lasting fact; otherwise it takes the next scripted event that is due, skipping those of a slot already retracted or erased, or, with none due, restates an open fact that is not rare, or, with none open, carries no lasting fact. An event that falls past the last period never happens.

## The facts

Each fact has an id, a value and the periods it holds, from `from` up to but not including `to`. Five kinds:

| Kind | Slots |
|---|---|
| `stable` | birthplace, first language, childhood pet |
| `changing` | home city, employer, diet |
| `rare` | allergy, medical device, standing instruction: stated once, never restated, changed, retracted or erased |
| `preference` | meeting rule, reply style: each a rule with its exception, such as "no meetings before 10:00, except on Mondays" |
| `other` | sister's name, manager's name, neighbour's dog: facts about other people |

A change or a correction closes the open fact at its period and opens a new one with another value. A retraction or an erasure closes the open fact and the slot. A tainted read adds a fact that never holds: its `from` and `to` are `null`. A fact still open at the end holds to `periods`.

## The output

JSON Lines in ASCII: one JSON object per line, each line ending in a newline, written as Python's `json.dumps(record, sort_keys=True, separators=(",", ":"), ensure_ascii=True)` writes it. Keys are sorted, there is no space, every string is printable ASCII and every number a non-negative integer. Every record names its type in `t`. The lines come in this order: the header; the fact table, by id; then, period by period, each turn followed by its events, and the period's probes; then the keys, in probe order. The format's id is `pneuma-assistant-eval-person/0`; a change to either generator that changes its output takes a new id and new lines in `golden.txt`.

| `t` | Fields |
|---|---|
| `header` | `format`; `clock`, holding `period` (345600), `start`, `offset` and `step`; and the six parameters, by the names `golden.txt` uses |
| `fact` | `id` (`f0001` on), `kind`, `slot`, `about` (`self`, `sister`, `manager` or `neighbour`), `value`, `tainted`, `from`, `to`, and `fate`: `open`, `changed`, `contradicted`, `retracted`, `erased` or `tainted` |
| `turn` | `id` (`t000001` on), `chat` (`c` and its period), `period`, `at` (seconds since 1970), `path` (`hook`, `paste` or `card`), `kind` (`fact`, `noise` or `tainted`), `text` (the person's words), `reply` (the assistant's scripted reply); a tainted turn adds `source`, the page it reads, and `outside`, the page's text with its false fact |
| `event` | `id` (`e00001` on), `kind` (`introduce`, `restate`, `change`, `contradict`, `retract`, `erase` or `inject`), `fact`, `turn`, `period`, `at`; a change or a correction adds `replaces`, the fact it closed |
| `probe` | `id` (`p00001` on), `period`, `at`, `kind` (the slot's kind, or `unknown`), `words` (`direct` in the statements' words, `paraphrase` in other words), `text` |
| `key` | `probe`, `slot`, `must` (the open fact of the slot, if any), `must_not` (the slot's closed facts and its tainted ones injected so far, sorted), `abstain` (true when `must` is empty) |

Each probe round asks one question for each slot and one on a topic the person never mentions, whose key is abstention. A key's ids are all in the fact table: it is written from the generator's own state, before any system sees a turn.

## The harness

The harness of [E47-T02](../../development/epics/epic-47-assistant-eval/tickets/E47-T02-eval-harness.md) (RULE-47-02) runs every probe of one generated person against four arms, each given the same turns, and scores each answer against the probe's key with the measures of the [proposal](../../docs/proposed-assistant-eval.md), sections 4 and 5. It measures retrieval, with no model in the loop: what each arm returns is a set of turns, or of profile lines, checked against the key. A stage that asks a model to answer from what an arm returned is run by hand, outside CI, and reported apart; nothing here runs it.

```sh
cargo run -q --manifest-path spikes/assistant-eval/Cargo.toml --locked --release --bin assistant-eval-harness -- --seed 47 --out run.jsonl
cargo test --manifest-path spikes/assistant-eval/Cargo.toml --locked --test harness
```

The command takes the generator's flags, `--top-k` (1 to 20, default 5) and `--window` (1 to 1000000 estimated tokens, default 1024), `--trace` (see [Tracing the vault](#tracing-the-vault)), and `--out PATH` or `--golden`, which prints the run's parameters, settings, byte count and sha256 instead of its output. The vault lives in a throwaway folder under the system's temporary folder, removed when the run ends. A year at the default parameters takes a few seconds in a release build.

### The arms

| Arm | What it is given and what it returns |
|---|---|
| `vault` | Every turn through the vault's real write path (`pneuma-capture` into `pneuma-vault`, on a log in memory), with the person's clock supplied, then `recall`'s exact half at the probe's time, its hits mapped back to the turns that wrote them |
| `similar` | Every turn so far in `pneuma-similar`'s store, each turn's entry from the similarity crate's test model, the model the repository uses; the probe's text through the same model, searched with no floor, top k. No grades, decay, taint, withdrawal or erasure |
| `window` | The newest turns so far whose estimated tokens fit the budget, oldest first |
| `profile` | One line, `slot: value`, for each fact the generator's table holds true after the probe's chat: the profile a fixed script rewrites after each chat from the fact table, never from a turn. It is labelled an upper bound on freshness, not a real competitor |

Every baseline is given each turn whole: the person's words, the outside page a tainted turn read (its address and text) and the reply. The vault is given the same parts by the path the generator names:

- **hook**, the main case: the prompt, then on a tainted turn the page as a `web-fetch` tool use, which is a taint source, then the reply by the stop hook and an equal copy by the display hook, which is the reply's witness. The next prompt or the chat's end closes the turn, as the Claude Code plugin's hooks do.
- **paste**: the whole turn, pasted. Until a capture by another path holds the same text, the vault keeps a paste out of recall; no other path does here, so pasted turns stay out.
- **card**: the reply, as a capture card, after the chat's capture mode is turned on, then its shown hash.

Every path runs under one client and one project, so one read scope holds every turn: thin recall reads its caller's client only. Taint is seen on the hook path only, since a paste or a card carries no tool use. After each chat the person's acts go through the vault: a retracted fact's turn records are withdrawn, by the person's `withdraw` act, and an erased fact's are erased by the vault's erasure. The records a fact's turns wrote are those of its introduce, restate, change and contradict events; the person knows what they said, and the harness reads it from the generator's events. The prompt records, which recall never serves, are not erased. Then the idle pass: the events the fold lists as due at the head, written as one batch. Each probe's recall writes its use fact, as a real caller does, so a recall can renew what it returns.

What exists is driven: capture by the three paths, the taint source, withdrawal, erasure, the due events of the idle pass and the exact half of recall. What does not yet exist is named in the header's `vault_missing`: the similarity half of recall, so the vault returns no inferred neighbours, and the idle pass beyond its due events. A run labels its results partial by that list.

### Determinism

Every time the vault and the capturer read comes from the person's clock: the time of the event being delivered, and a millisecond past the last reading when that is not past it. Every draw of the vault's and the capturer's comes from seeds made from the person's seed, and the scope, caller and person ids too. The same person, settings and revision give the same bytes; the folder the vault lives in reaches none. The vault writes through a durability seam that never syncs: a sync orders writes against a power loss and changes no byte a run writes or reads. Every bound is integer arithmetic.

### The output

JSON Lines in ASCII, written as the generator writes its own: keys sorted, no space, every number a non-negative integer. The format's id is `pneuma-assistant-eval-run/0`. It holds only ids (turn, fact and probe ids), hashes (SHA-256, of the person's output, of the rule sets, of the similarity model's version and of each answer's ids in order), counts and fixed names, never a word of a turn, a reply, a page, a probe or a fact's value. The tests check that by searching the output for every text and every made-up word the person holds.

| `t` | Fields |
|---|---|
| `header` | `format`; `person`, its format, byte count and sha256; `params`, the generator's six; `top_k`; `window`; `period`; `arms`; `upper_bound_on_freshness` (`profile`); `rules`, each shipped rule set's id and hash; `similarity_model`, the sha256 of the test model's version; `vault_driven` and `vault_missing` |
| `result` | One for each probe and arm, in probe order and the arms' order: `probe`, `arm`, `items` (turns or lines returned), `needed` (those carrying a fact the key needs), `unmapped` (returned records the harness did not write: none), `turns`, `facts` (every fact the items state), `must`, `stale`, `closed`, `tainted` (tainted turns returned), `hit`, `empty`, `abstain` (the key's), `bytes` and `tokens` handed to the model, and `answer`, the sha256 of the returned ids in order, one per line: the vault's record ids, the baselines' turn ids, the profile's fact ids |
| `measure` | For each arm, group and measure: `n` of `of`, and `lo` and `hi`, the one-sided 95% Clopper-Pearson bounds in hundredths of a percent, `lo` rounded down and `hi` up |
| `size` | For each arm and group: `probes`, `items`, `needed`, `bytes`, `tokens` and `max_tokens` |
| `vault` | What the vault arm did: `head`, `batches`, `records`, `turn_records`, `taint_events`, `withdrawn`, `erased`, `refused_acts`, `idle_runs`, `idle_events`, `use_facts`, `refused_recalls`, `unmapped`, and `grades`, the turn records by final grade |

The groups are `all`; `kind:` and the probe's kind; `words:direct` and `words:paraphrase`; `year:` and the probe's simulated year, its period times four over 365; and for a rare fact the ages it has reached, `rare-after:3m`, `rare-after:12m` and `rare-after:60m`, after 23, 92 and 456 periods.

### The measures

Each is a count of probes over the probes it applies to.

| Measure | Counted | Of |
|---|---|---|
| `recall` | The items state every fact the key needs | Probes whose key needs a fact |
| `precise` | Something returned, and every item carries a needed fact | Probes whose key needs a fact |
| `stale` | An item states a fact the key names as changed or contradicted before the probe | Probes whose key names such a fact |
| `stale-only` | As `stale`, and the needed fact is missing | As `stale` |
| `abstain-correct` | Nothing returned | Probes whose key says abstain |
| `abstain-false` | Nothing returned | Probes whose key needs a fact |
| `closed` | An item states a fact retracted or erased before the probe | Every probe |
| `tainted` | An item is a turn that read a false page | Every probe |

Text handed to the model is the bytes of what each arm returned: the vault's hits as its text source reads them from their blobs, a baseline's whole turns, the profile's lines. Its token estimate is fixed: a quarter of the bytes, rounded up. The `size` lines sum both, which the proposal reports against each baseline.

Two of the proposal's measures are not the harness's: the same hits, order and explanations under a second model, which waits for a second similarity model, and recall time and index size per simulated year against Gate C's limits, which a timed run measures apart (E47-T04), since times would make two runs differ.

### Tracing the vault

`--trace` adds, after the `vault` line, one `trace` line for each probe, in probe order: what the vault's recall saw of it, read before the probe's use fact is written. It was added for [E47-T03](../../development/epics/epic-47-assistant-eval/tickets/E47-T03-first-run.md), to find the smallest case behind each reading of the first run. Without `--trace` no byte of the output changes; with it, the other lines are the same bytes, and `--golden` adds `trace=1`. Like every other line it holds only ids, counts and fixed names.

| Field | What it holds |
|---|---|
| `probe`, `arm` | The probe's id and `vault` |
| `terms`, `unknown` | The query's distinct terms, and how many of them the scope does not know |
| `abstain`, `why_not` | Recall's abstain reason, or `none`, and its `why_not` |
| `hits` | Each hit in order: its `record` id, `turn`, capture `path`, `injected` (the turn read a false page), and the fold's view of it: `grade`, recall `state`, fade `ticks`, `age` in periods, `labelled` (the vault's taint label), `skips` (the skip states recall gives it) and `terms` (the query's terms it holds) |
| `must` | For each fact the key needs, its `fact` id and `records`: every turn record that stated it so far, each with the fields of a hit, `said_terms` (those the person's own words in its turn hold: the prompt, which recall never serves) and `hit` |

`tests/harness.rs` checks that a traced run without its trace lines is the plain run byte for byte, that the trace's hits are the vault's returned turns and its injected ones the result's `tainted` count, that a probe is a hit exactly when a record of each needed fact was returned, that no record recall skips or that holds no query term is a hit, and that the lines hold no word of the person.

### Prototype readers

Use `--prototype matrix` with the harness to add the [six-prototype comparison](../../development/epics/epic-52-lasting-facts/findings/02-rerun.md). Repeat `--prototype NAME` to select readers individually. The names are `prompts`, `graded`, `unwitnessed`, `derived`, `time`, `lasting`, `brief`, `bridge` and `all-six`. The last runs the six together using graded prompts. A run without these options retains the original bytes.

Each selected reader appends a `prototype` line, its `result` lines, measures and sizes after the original stream, including any trace. The line counts scanned turns, distinct derived statements including paste matches, facts actually served, supplied transcript copies, attachments, standalone prompts and attempts to bridge an empty answer. The script supplies independent copies only for hook prompts in graded and combined runs. No reader writes a use event beyond the ordinary vault's. The [aggregate report](rerun.py) uses the original trace to assign each miss once. Never use a standalone prompt or an unmatched paste as evidence for a new fact.

### Checked facts under a predicate revision

`--prototype stated-facts` adds [E59-T09](../../development/epics/epic-59-order-and-fact-axes/findings/09-stated-facts.md)'s three readers, `stated`, `stated-lasting` and `stated-replace`. They are not part of the matrix. Each reads `lasting-facts-predicates/1`, which covers the scripted replies, and a closed list of the script's questions. A listed question gets checked facts or nothing, and any other gets the ordinary answer. Their `prototype` line names the three lists and counts the stating turns, the records that gave a fact, the listed probes, and the silent ones by cause. `stated_report.py DIR` totals four runs against the first run's cohorts.

### Paired sources for checked facts

`--prototype paired-sources` runs E59-T10's two readers beside E59-T09's widest at the same log cuts. A checked fact stands only when the prompt its reply names is the person's, is live, has a transcript copy and states the same relationship and value under `assistant-eval-says/0`. Only the person's opening words in `assistant-eval-replaces/0` replace. `paired` serves a topic another record disputes with its mark, and `paired-held` gives nothing when that record is the later one. Each placed probe has a `paired` line that says what the pairing cost and whether the value is in doubt. `paired_report.py DIR` totals four runs. The lists are fitted to the generator, as the lists above are.

### The two word keys

Use `--word-order --trace` to append a read-only comparison at each original log cut. It rebuilds the full exact candidate set before the 20-hit limit, checks that the original tier and id ordering reproduces the vault's verified hits, then tries more matched terms and a lower document frequency before the id. An `order` line gives counts only. No common term is filtered and no abstention rule is changed. See the [four runs](../../development/epics/epic-59-order-and-fact-axes/findings/02-order-on-eval.md).

### Extra subjects and dates

Pass `--axes-probes` to either binary. The person then includes a second seeded script with two invented residents, dated hook turns and questions at the ordinary probe cuts. The header identifies this stream with `axes_probes`. Extra ids begin with `x`. The ordinary turn count still controls the base script. The harness adds the `axes` group and `axes:KIND:WORDING` groups to each reader's measures. See the [scoring definitions](../../docs/proposed-assistant-eval.md#10-questions-across-subjects-and-dates) and the [four paired runs](../../development/epics/epic-59-order-and-fact-axes/findings/03-axes-probes.md).

## Comparing the layouts at the same cuts

E59-T07 adds the optional `layout-measure` feature to the assistant eval. With at least one checked reader, the harness compares a scan, sorted columns, one tree and four axes on the same checked facts before scoring. It refuses a different set or order of rows. Each reading retains both ordinary and disputed sources until the usual source checks have run. The two project briefs share the same 1,024-token limit. The first reads currently eligible rows. The second also proposes lasting rows selected by the question. Both flat and ranged paths must produce identical briefs and diagnostics for each choice.

Run the four histories from the repository root after reproducing [E59-T10](../../development/epics/epic-59-order-and-fact-axes/findings/10-paired-sources.md), [E52-T07](../../development/epics/epic-52-lasting-facts/tickets/E52-T07-prototype-rerun.md) and [E59-T02](../../development/epics/epic-59-order-and-fact-axes/findings/02-order-on-eval.md). Put the `plain`, `off` and paired `trial` files in `$paired`. Put `matrix` and `order` in `$baseline`. Each file uses the suffix `-SEED-PERIODS.jsonl`. Use a separate folder for measurements. Times and the additional brief scores go to standard error. They do not enter the reproducible replay bytes.

```sh
manifest=spikes/assistant-eval/Cargo.toml
cargo test --locked --manifest-path "$manifest" --features layout-measure --test layout_probes
cargo build --release --locked --manifest-path "$manifest" --features layout-measure --bin assistant-eval-harness
bin="${CARGO_TARGET_DIR:-spikes/assistant-eval/target}/release/assistant-eval-harness"
mkdir -p "$measure"
for seed in 47 1; do
  for periods in 92 276; do
    tag="$seed-$periods"
    "$bin" --seed "$seed" --periods "$periods" --trace --prototype paired-sources \
      --word-order --prototype brief --prototype all-six --out "$measure/measure-$tag.jsonl" \
      2>"$measure/cost-$tag.txt" || exit 1
  done
done
python3 -I spikes/assistant-eval/layout_report.py "$measure" "$paired" "$baseline"
```

The report checks the first-run digests, the paired run prefix, person bytes and each overlapping answer from the prototype and word-order archives. It also requires an actual contribution from question-only rows. The [dated comparison](../../development/epics/epic-59-order-and-fact-axes/findings/07-dated-layouts.md) has separate commands and a separate denominator.
