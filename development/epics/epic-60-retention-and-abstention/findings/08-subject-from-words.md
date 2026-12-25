# E60-T08 · What the words identify

Eight questions in each [T06 history](06-class-affinity.md) have two different correct people under identical wording. One person worked locally and another worked on a shared assignment. For example, the person who started a survey **for** a clinic could be from another team. A reader with the same text and history cannot distinguish those intentions. A different paraphrase of the same information leaves this problem intact.

## Local comparison

Each day-760 history has 24 answerable questions and 22 controls. We ran each once unchanged and once with fresh wording. Both sets gave the same counts, so the table reports one set. The first two rows give counts **per history**, across seeds 7103, 7207 and 7211. The smaller history has 51 statements and the other two have 99.

| Reader | People right / unresolved / wrong | Answers right / missing / wrong | Controls quiet / false replies | Answers gained / lost against supplied |
| --- | --- | --- | --- | --- |
| Supplied assignment, each | 24 / 0 / 0 | 24 / 0 / 0 | 22 / 0 | 0 / 0 |
| Words alone, each | 5 / 19 / 0 | 5 / 19 / 0 | 22 / 0 | 0 / 19 |
| Assume local, 7103 | 12 / 5 / 7 | 12 / 5 / 7 | 18 / 4 | 0 / 12 |
| Assume local, 7207 | 7 / 15 / 2 | 7 / 15 / 2 | 22 / 0 | 0 / 17 |
| Assume local, 7211 | 6 / 17 / 1 | 6 / 17 / 1 | 20 / 2 | 0 / 18 |

The five correct people were named directly, including one with a corrected fact. All eight rare local requests were missed. Assuming that work for a team means membership increased correct answers but also selected ten wrong people and answered six controls across the three histories. Even a current, verified fact about the wrong person can be a bad answer.

## What changed with better questions

A separate panel asked explicitly about a **team member** and described their action in everyday words. Across both frames all eight positions resolved at day 30 on seed 8369. Ten incomplete, unsupported or ambiguous requests got no reply. Two extra answerable paraphrases outside the grammar were both missed. On the day-760 histories the same eight membership questions resolved 7, 2 and 1 people respectively with no wrong choices. Multiple members can do similar work. These are different histories, so the difference cannot be attributed to age alone.

A regression test uses the same clinic survey question with two visible initiators. Al has a recorded employer and Bo has only a recorded visit. The reader withholds both the employer and the destination because either person could be intended. When both records concern Al, each question resolves correctly. Requiring a unique person before looking for the requested fact removed five false replies from the membership assumption across the three histories.

In a separate alias test, two similar spellings selected different people. A partial spelling, a typo, a choice of names, a shared alias and an alias shadowing a real name were withheld. An alias could only refer to someone already visible. Tainted, withdrawn, erased, other-project and future rows supplied no names.

## How to read the comparison

- [The test](../../../../spikes/assistant-eval/tests/affinity/natural.rs) starts with a verified, scoped snapshot before any question. The synthetic directory supplies each visible person's team, role and available relation. These are scripted attributes of the directory. Learning them from raw records is untested. The reader sees only the request and this directory. Changing task keys, answer values and hidden probe fields leaves the projected inventory and new wording unchanged.
- The supplied comparison uses T06's full assignment lookup. Words alone must resolve one visible person by name, checked alias or the described action and team scope before checking the requested relation. A request **for** a team keeps other teams in contention. Explicit membership restricts the search to that team. The last three rows impose that restriction even when membership was never stated.
- Identification scores the person. A separate check requires the unique current source for that person and relation and scores its exact record. Neither step uses the task key. Only the supplied comparison and scorer use the intended assignment or answer. This measures a full directory scan without a retrieval budget. It gives no speed result or advantage over a recent window.
- The held-out sentences use a small hand-written English grammar and known synonyms. Their source is the original sentence alone. They test recombination within this vocabulary. Broader language coverage, new spellings and real-world accuracy remain open.

Keep ambiguous requests unresolved. When the person can specify a name, membership, date or assignment in their own words, test that narrower request against the visible history. Related work alone cannot confirm identity. No shipped rule, stored format or index changes here.

## Repeat locally

```sh
cargo test --manifest-path spikes/assistant-eval/Cargo.toml --locked --test affinity natural:: -- --nocapture
```

## When the question sets the time range

At day 760 on the two larger [selective histories](09-selective-affinity.md), the combined reader sees only the words. We removed every stored task label before building the role screen. Per history, 5 of the 24 original requests succeeded, 19 were withheld and all 22 controls stayed silent. The paraphrases repeated those results. The five replies cost 57 estimated tokens in total. The six-place limit never bound since identification already required one person. This checks the two readers together. It cannot show a benefit from ranking.

The **same eight** team-member questions found no unique person in either large directory. Adding “In the first 30 days of notes” identified all eight per history at 88 estimated tokens per history. This separate panel asks a narrower question. The phrase limits identification to still-current sources written by day 30. It cannot recover a historical state or revive anything removed by day 760. The full current set still checks a conflicting answer. The qualifier was supplied in words, independently of the answer. The underlying roles and teams remain scripted. Try asking for a missing time range or team when several people fit, and keep the answer empty until the ambiguity clears.

Run the paired test with `cargo test --manifest-path spikes/assistant-eval/Cargo.toml --locked --test affinity words_and_screening -- --nocapture`.
