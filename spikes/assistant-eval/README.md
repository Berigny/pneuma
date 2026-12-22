# The synthetic person

The generator of [E47-T01](../../development/epics/epic-47-assistant-eval/tickets/E47-T01-synthetic-person.md) (RULE-47-01): one invented person's chats over simulated periods of four days, the events that introduce, restate, change, contradict, retract and erase each fact, tainted reads of outside content, probes at set periods and the key for each probe. It is the input of the [long-lived assistant eval](../../docs/proposed-assistant-eval.md) (section 3). The key comes from the generator's own fact table, never from a system under test.

Two generators write the same bytes for the same seed and parameters: the Rust crate here, its own workspace with its own lock file and no dependencies, and the Python reference `ref/person.py`, standard library only. Everything is invented: made-up names and places built from sixteen syllables, plain words for kinds of things, and hosts under the reserved `.example` domain. Nothing reads the machine's clock, the network or a file other than `golden.txt`. Only seeds, parameters and hashes are committed (`golden.txt`), never the output.

| File | What it is |
|---|---|
| `src/lib.rs` | The generator, its clock, its JSON Lines writer and SHA-256 |
| `src/main.rs` | The `assistant-eval-person` command |
| `ref/person.py` | The Python reference, with `--check` against `golden.txt` |
| `golden.txt` | For each golden run, its seed and parameters, byte count and sha256 |
| `tests/person.rs` | The tests, run by CI's `vectors` job |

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
