# E70-T02 · Competing checked interpretations

`propose(question)` uses the question alone. It passes through ordinary supported phrasing, rewrites the supported `hue` forms to `badge colour`, and offers `badge colour` and `badge code` for `badge detail`. Each rewrite is checked with `phrasing.ask`. It preserves the explicit path, including labels that happen to contain the same words as the rewritten field. `choose(question, turns)` returns one proposed question or `None`. [Protocol](../../../../spikes/blind-recall/selective-chat.md) · [Implementation](../../../../spikes/blind-recall/readings.py)

For an ambiguous question the selector scans the complete supplied cut. An eligible `badge detail` report must name the same scope and subject role and carry the original literal value at the span reported by `phrasing.read`. The closed relationship labels cover `colour`, `color`, `code` and their explicit badge counterparts. Similar display names remain distinct. Abbreviations supply no relationship. An exact literal repeat agrees. Differently spelled competing declarations can withhold even when each spelling is supported on its own.

The resolver considers denials, doubts, explicit replacements and partial paths, including missing middle qualifiers. An unavailable turn stays opaque and leaves a gap in the single synthetic read scope. A correction needs an earlier live report of its literal predecessor. Restating a retired relationship can raise doubt. For each interpretation, `lens_rules.evaluate` runs the existing passes. A missing binding leaves a source gap, a supported but disputed reading falls to the doubt overturn, and a settled explicit correction also takes the transition passes.

## Local checks

All 14 named tests passed. The authored controls cover question-only proposals, real rule-engine outcomes for unsupported and overturned alternatives, a checked transition, repeats, denials, abbreviations, opaque unavailable turns, distinct near names and exact Unicode spans. A binding conflict outside the answer shortlist blocks interpretation. In a separate control the interpretation is settled and an off-list conflicting answer still blocks release under the existing checker. The tests also show that a binding alone cannot supply the answer and that an unknown objection remains visible to the final checker. [Tests](../../../../spikes/blind-recall/test_readings.py)

The grammar covers two interpretations of one field and a small set of paraphrases. It leaves unparsed narration to the final checker, which needs the complete evidence cut. The fixtures model a checked speaker and live eligibility. They measure neither outside truth nor vault authority, transfer to unfamiliar wording, or speed on extended histories.

## Reproduce

```sh
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_readings.py' -v
```
