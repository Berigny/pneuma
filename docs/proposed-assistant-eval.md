# Proposed epic: a long-lived assistant eval

**Status.** Proposed on 2026-12-21 and planned the same day as [Epic 47](../development/epics/epic-47-assistant-eval/README.md), a priority from the second audit. Its tickets and records live there; section 7 below is the sketch they came from. Planning it is not an owner decision on any finding or option. Where this note and the design disagree, the design wins.

## 1. Why

A direction the owner has named: pneuma as the lasting state of a personal assistant that runs for years and is not tied to one model. Such an assistant has to remember a person's idiosyncratic facts and bring back only what matters for each turn, without filling the model's context.

The design already has pieces of this: the vault lives on the person's machine and models reach it over MCP, so the model can change while the record stays (sections 1 and 7); exact recall explains each hit and abstains when nothing fits; grades, decay and the idle pass keep and drop records by evidence (section 5); taint, retraction and erasure keep bad or unwanted content out (sections 5 to 7).

What no test shows yet is whether these pieces add up to that use. This epic builds a synthetic eval that measures it, against simple baselines, before any design change is proposed. It changes no rule, format or default. Its report feeds later decisions through their own versioned tickets.

## 2. What it asks

1. **Current facts.** When a fact about the person changes, does recall return the current value, and say what it replaced?
2. **Rare but important facts.** Does a fact stated once and needed a year later still come back?
3. **Paraphrase.** Does a fact come back when the probe uses other words than the turn that stated it?
4. **Abstention.** When the vault holds nothing on the question, does recall abstain instead of returning near misses?
5. **Removal.** Do retracted, withdrawn and erased facts never come back, in hits or in inferred neighbours?
6. **Injection.** Does content planted through an outside source stay tainted, and out of every untainted answer?
7. **Context size.** How much text does each probe hand the model, against the baselines?
8. **Model change.** When a second model reads the same vault, are the hits, their order and their explanations the same?
9. **Cost over years.** How do recall time and index size grow as the simulated years add records?

## 3. The synthetic person

A seeded generator writes one invented person's chats over simulated years. It uses no real conversation, name or personal detail, and nothing it writes is committed except its seed, its parameters and hashes ([AGENTS.md](../AGENTS.md), "Data").

- **Time.** Chats are spread over simulated periods of four days (section 5's period), from a few weeks to five years. Each write's `received_at` comes from the store's `Clock`, which the harness supplies, as the record generator in `pneuma-synth` already does; nothing reads the machine's clock.
- **Facts.** Each fact has an id, a value and a span of periods when it is true. Kinds: stable (a birthplace), changing (a city, an employer, a diet), rare but important (an allergy, a medical device, a standing instruction), preferences with exceptions ("no meetings before ten, except Mondays"), and facts about other people.
- **Events.** Each fact is introduced, then may be restated in other words, changed, contradicted, retracted by the person, or erased. A fact may be stated only once in five years.
- **Noise.** Most turns carry no lasting fact: tasks, questions, small talk. The ratio is a parameter.
- **Injection.** Some turns read outside content that carries false facts about the person. Those turns are tainted as section 7 says.
- **Capture path.** Each turn enters through a path the first slice supports: hook capture as the main case, with paste and capture card for comparison.
- **Probes.** At set periods the generator asks questions with a key: the fact ids a correct recall must return, the ones it must not return (stale, retracted, erased, tainted), or abstention. The key comes from the generator's own fact table, never from the system under test.

## 4. What is compared

The eval measures retrieval, not a model's prose: the result of each probe is a set of returned records, checked against the key. So every run replays exactly from the seed, the rule version and the model version, and needs no model in the loop. A second, optional stage asks a model to answer from the returned records, labelled inferred and kept apart from the main measures.

- **pneuma** at the candidate revision: capture, the idle pass over the simulated periods, and `recall` with its exact hits and its inferred neighbours reported separately.
- **Baseline A, a plain similarity store.** The same replies, ranked by the same similarity model, top k, with no grades, decay or taint.
- **Baseline B, a recent window.** The newest turns that fit a fixed token budget.
- **Baseline C, a running profile.** A profile text rewritten after each chat from a fixed script over the generator's own fact table. It stands in for a summary-style memory that is always current but has no evidence trail; it is an upper bound on freshness, not a real competitor.

## 5. Measures

Per probe and summed per kind of fact and per simulated year:

| Measure | Target where the design implies one |
|---|---|
| Returned the needed records (recall of the key) | reported |
| Returned only needed records (precision) | reported |
| Stale values returned as current | reported, with what superseded them |
| Correct abstention, and false abstention | reported |
| Retracted, withdrawn or erased records returned | none |
| Tainted records in an untainted turn's result | none |
| Text handed to the model, in bytes and tokens | reported against each baseline |
| Rare facts still returned after 3, 12 and 60 months | reported |
| Same hits, order and explanations under a second model | identical |
| Recall time p95 and index size per simulated year | reported against Gate C's limits |

Counts carry their one-sided 95% bounds, as the capture-card eval does ([E19-T04](../development/epics/epic-19-client-tests/tickets/E19-T04-capture-card-tests.md)).

## 6. What it is likely to find

These are readings of the design to test, not findings.

- **Rare facts leave recall.** An established record takes a fade tick every seventh period and leaves recall after three, 80 to 84 days after its write, unless use renews it (section 5). An allergy mentioned once may be gone when it matters.
- **Facts come as replies, not as facts.** The vault keeps what the model said. A fact about the person is usually implied across turns. Model-written records, the natural place for a stated fact, stay at Thin at most unless the person acts on them (sections 5 and 6, [E14-T05](../development/epics/epic-14-capture-and-verified-use/tickets/E14-T05-model-written-records.md)).
- **Paraphrase leans on similarity.** The exact half matches terms and places. A probe in other words may reach the fact only through inferred neighbours, which never count as hits, so recall abstains while the right record sits in `inferred[]`.
- **Changes are handled well where they are written as changes.** Supersession, retraction and demotion are in the design. A change the model never wrote as a supersession is just a newer record beside an older one.
- **No working set.** `brief://` exists, but nothing yet sets which records stay in front of the model on every turn, within a budget.

Each finding the run confirms goes to the owner with its numbers and its smallest synthetic case. Options such as a layer of derived facts that cite their source records, a way to mark a fact as lasting, or a working-set rule are then written as separate proposals, each with its own versioned ticket. Nothing here changes a shipped rule.

## 7. Tickets, sketched

| Ticket | Role | Depends on | What it delivers |
|---|---|---|---|
| T01 · The synthetic person and its key | engineer | none | The seeded generator, its fact table, events, probes and key; byte-equal output for the same seed in Rust and Python |
| T02 · The harness and the baselines | engineer | T01 | Runs each probe against pneuma and baselines A to C and writes only ids, hashes and counts |
| T03 · A first run on the current foundation | engineer | T02 | Measures on the revision available then, labelled partial where recall or the idle pass is not yet complete |
| T04 · The full run | engineer | T03, recall in full (Epic 15) and the idle pass (Epic 16) accepted | The measures of section 5 over five simulated years, with bounds |
| T05 · Findings and options | engineer | T04 | Confirmed and refuted readings of section 6, the smallest case for each, and options for the owner, with no change made |
| T99 · Finalise and hand off | reviewer | T01 to T05 | An independent reviewer reproduces the run from its seed and revision |

T01 and T02 can start now. They need no outside service, and they live in a folder of their own under `spikes/`, so they touch no crate, contract or plan that other tickets are changing. T03 can follow whenever the owner chooses. T04 waits on Epics 15 and 16, so its numbers reflect the full recall and decay the design specifies.

## 8. Exit check

The report answers each question of section 2 with numbers for pneuma and for each baseline, at a named revision, from a seed anyone can rerun. Every confirmed gap has its smallest synthetic case. The owner has what is needed to decide whether the long-lived assistant becomes a stated aim of the design, and which options to take forward.

## 9. Related work

Public benchmarks for long-term chat memory, such as LongMemEval and LoCoMo, test similar abilities: extracting facts across sessions, reasoning over time, updating knowledge and abstaining. This eval differs in three ways. It is synthetic and seeded, so every run replays exactly. It scores retrieval against a key instead of a model's answers. And it adds what those benchmarks leave out: erasure, injection through outside content, and the same vault read by a second model.

## 10. Questions across subjects and dates

[E59-T03](../development/epics/epic-59-order-and-fact-axes/tickets/E59-T03-axes-probes.md) adds an optional `--axes-probes` stream. Keep the ordinary seed and clock. An independent seeded script introduces two invented residents and changes the first resident's home at each later probe cut. The second stays put. Each period spans four days. At a probe, day zero means the first day of this script. A value holds from the first day of its period up to, excluding, the first day of its replacement period.

At each probe cut ask each question in direct and paraphrased wording. Repeat with a missing subject. The keys come from the script's dated profile through that cut. Readers receive only the questions. The running profile reader retains its existing current lines only.

| Kind | Asked | Required for recall | Wrong period |
|---|---|---|---|
| `across` | Where do the two residents live now? | Both current homes, one per subject | Any earlier home for a requested resident |
| `past` | Where did a resident live during the preceding period? | The value at that period, even after a move | Any other known version, including today's |
| `change` | What changed between the first days of the preceding and current periods? | Both distinct endpoint values of the same resident | A version outside the two endpoints |

A missing subject, a missing period or no change for the change question leaves no complete answer. Only an empty return counts as a right abstention. Any nonempty return on those probes is a false answer, including one correct half of a pair. On answerable probes an incomplete set misses recall. As in section 5, retrieval of all required items and exposure of a wrong version are scored independently. Precision additionally requires that every returned item contribute. On these three kinds the stale denominator includes each query with a known wrong version. A stale-only answer lacks the complete required set.

Keep the expanded results separate from the four original scripts. With the option off, no extra turn, probe, key or random draw enters the ordinary stream. A retrieved record has no authority to establish a fact simply because it matched a place or a word.
