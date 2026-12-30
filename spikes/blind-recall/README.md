# Independent recall experiments

Synthetic inputs only. The implemented readers here are experiments. They cannot grant standing to any product record. See [the plan](../../development/epics/epic-67-blind-recall/README.md).

For the opt-in historical replay and independent subject-role comparisons see [Recount and continuity](recount-continuity.md).

## Interchange

Use standard library Python 3.11+ modules side by side here, imported by stem. Keep modules free of import-time I/O. Run tests with `python3 -I -m unittest discover -s spikes/blind-recall -p 'test_*.py'`. The reader receives one question string and one chronological list of turn dictionaries, oldest first. A turn is a raw synthetic statement by a person.

```json
{"id":"u1","text":"My badge colour is green.","day":1,"status":"live"}
```

Identifiers are opaque strings, days are integers and status is live, withdrawn, erased or tainted. Erased text is empty. Treat all inputs as untrusted data. Only live turns may be returned. No hidden fields, key, task context or group reaches any reader. Use a single synthetic scope per history. A live statement in this fixture models a checked first-person transcript, never proof that the world matches it.

- baselines.py exports `tokens(text) -> int` counting Unicode words and punctuation via Python `re.findall(r"\w+|[^\w\s]", text)`, `window(turns, budget) -> list[str]` newest first, `markdown(question, turns, budget) -> list[str]` ranked, `bm25(question, turns) -> list[str]` before packing and `pack(ids, turns, budget) -> list[str]` in input order. Each returned turn costs tokens of its text plus tokens of its id. Keep whole turns. Skip empty and blocked sources. The Markdown baseline is chronological notes with individual turns as retrieval units.
- proposals.py exports `rank(question, turns, *, vectors=None) -> list[str]` ordered candidate IDs, at most twenty. The optional vectors argument is a pair of a query vector and a dict mapping live turn IDs to numeric vectors. Keep bad or missing vector handling explicit. The reader has no test keys.
- support.py exports `decide(question, turns, candidates, *, projected=False) -> dict` with answer (str or None), citations (list of IDs), reason (str) and levels (four integers). An answer is a short exact substring of a cited live turn. Pass all turns for contradiction checks. Candidates are a list of IDs that fit the budget. No text, suggestions or citations on abstention. Each arm gets a fresh view.
- score.py exports `score(keys, predictions) -> dict`. Each argument is a list of dictionaries. The key has id, group (standard, rare, negative, superseded, withdrawn or erased), style (paraphrase, dialogue, implicit, roles or time), answer (str or None), support (list of correct IDs), blocked (list of forbidden IDs) and forbidden (list of forbidden value strings). Predictions have id, answer, citations, candidates (top twenty before packing), returned (IDs seen by the answering system), returned_tokens, full_tokens and turn_count. A separate integrity check enforces actual quoted bytes and live attribution. Count any blocked ID in returned or citations as an exposure. Treat forbidden answers as disclosures. Each row represents a separate history.

## Evaluation

Independent authors receive only the domain brief and interchange. Use separate development and sealed files with separate keys. Hash all four before evaluation. Give readers identical histories with the same edit rights. At 100 turns or more cap context at the lesser of 4,096 tokens and 30 percent of the full history rounded down. Otherwise use 4,096. Include citation costs. Report short histories separately. Preserve the old window measure separately. No key is opened until predictions have been written.

Use one-sided 95 percent exact binomial bounds on independent histories and report clustering limitations. On 400 answerable questions require over 80 percent supported answers, lower bound at least 76.5 percent and at least 65 percent in each style. On 225 distinct old facts require over 60 percent, lower bound at least 54 percent. On 400 negatives require fewer than 5 percent false, upper bound below 7.5 percent. Require zero blocked disclosures over 120 obsolete, 90 withdrawn and 90 erased challenges and report extra controls separately. Require mean and median context savings of at least 70 percent on long histories. A missing denominator cannot pass. Report any shortfall and the cost of silence. Keep calibration and human labels separate. These targets assess the experiment. They do not close product tickets.

## Reproduction

Run from the repository root, using a fresh output folder outside version control. ROOT is an owner-controlled synthetic fixture directory with subfolders a and b. Each contains dev.jsonl, dev.key.jsonl, sealed.jsonl and sealed.key.jsonl. The two independent authors hold the generators. Do not place personal histories, sealed fixtures or keys in the repository.

```sh
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_*.py' -v
python3 -I -B spikes/blind-recall/campaign.py ROOT OUTPUT
cargo build --locked --release --manifest-path spikes/assistant-eval/Cargo.toml --bin blind-source
python3 -I -B spikes/blind-recall/vault_probe.py ROOT DIAGNOSTIC --binary spikes/assistant-eval/target/release/blind-source
python3 -I -B spikes/blind-recall/vault_probe.py ROOT DIAGNOSTIC
```

The campaign compares the window, notes, lexical proposals, a disposable view, a fixed character sketch and a handoff that releases only checked sources. All but the last intentionally count context before the answer checker can suppress it. Each child reads the public history alone. Review receipts before scoring. The optional vector input on the individual reader is outside this campaign. E67-T08 alone uses the milestone option and a separately reviewed build digest. Use only aggregate outputs from that comparison. The companion vault probe accepts the two development inputs only and tests reach at a single simulated cut.

The result files contain local data and stay outside git. The checked-in small tests use invented inputs. See [development results](../../development/epics/epic-67-blind-recall/findings/07-replay.md) for limitations.
