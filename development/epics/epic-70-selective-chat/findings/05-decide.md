# E70-T05 · Which changes improved support?

The comparison uses the [published inputs](../../../../spikes/blind-recall/selective-chat.md) and [local decision function](../../../../spikes/blind-recall/chat_decision.py). Source order, literal spans, scope and permission to cite are checked separately. All earlier user prompts are read. An unavailable row blocks release. The answer is an attributed literal, with no authority delegated to an earlier reply or to a field binding.

## Extended development scripts

The scripts contain 30 answerable questions and 11 required holds. Each strict success requires the keyed value and the keyed source. The first two rows isolate question interpretation under the earlier refusal policy. The last two use the same interpretation and citation choices on the same inputs.

| Change | Supported | Missed | Wrong source | Required holds met | Rare supported |
|---|---:|---:|---:|---:|---:|
| E68 walk | 2 | 28 | 0 | 11 | 0 |
| Interpretations alone | 2 | 28 | 0 | 11 | 0 |
| Exclusion with earlier citation order | 22 | 4 | 4 | 11 | 8 |
| Also prefer direct confirmation | 26 | 4 | 0 | 11 | 8 |
| Also resolve competing questions, exhaustive | 29 | 1 | 0 | 11 | 8 |
| Same checks with field selection | 29 | 1 | 0 | 11 | 8 |

The four source failures quoted a replacement rather than the required later confirmation. The literal was right, but the cited statement included an obsolete value. Preference among eligible citations of the settled answer cannot remove an objection. Of the three extra supported answers from interpretation, two used an explicit relationship to choose between badge colour and badge code. One used a question about hue. The unbound questions stayed unanswered.

The first integrated run answered 22 questions. A closed action that precedes a fresh, unqualified report about a separate object can now pass the exclusion check. That recovered seven answers. The remaining direct miss is a wire tray after a tray was washed. The shared noun blocks exclusion. For an unfamiliar field with no explicit scope the order still matters. Unknown activities, unsupported wording, adverse reports, overlapping names and values can defeat release.

Independent preflight found a missed denial phrased as a different property, an ambiguous earlier question being rewritten to its first alternative, and a lost cross-field doubt. Regression cases now require a settled reading before rewriting. Same or potentially overlapping scopes retain objections even for unfamiliar fields. Explicitly distinct complete paths can separate known properties. Field selection checks report kinds and possible aliases before it omits ordinary assertions. These are bounded grammar assumptions. There is no proof of arbitrary semantic independence.

## Cost and source rights

The reader received 4,551 earlier prompts across the 41 questions. Questions without a unique interpretation stopped before relevance checking. Exhaustive checking visited 4,257 rows. Field lookup selected 623 and the reader restored 62 additional rows for a total of 685 relevance checks. Both readers had 33 holds across those checks. A row visit counts one relevance decision, excluding directory construction, interpretation and final validation. Instrumenting the shared statement parser across the same decisions counted 14,081 calls for exhaustive checking and 7,645 with selection. The integration reuses parses from the current directory build. Every history still has to be acquired, and parsing can recur during binding and citation checks.

Restricting only the right to cite to the last six prompts gave 11 supported, 19 missed and all 11 required holds. Earlier adverse information remained available for every decision. The [server comparison](06-chat.md) has a different baseline where the evidence available to decide also changes.

## Prior wording panel

With original citation rights preserved, the E68 walk and both integrated readers supported 14 of 25 positives and withheld all 23 required cases. All five earlier rare positives and five paraphrased positives still failed. Examples include moving a bench and sorting clamps. No new permission to cite excluded sources was assumed. The eight recovered single mentions come from the two new scripts. The private evaluation was untouched.

The histories were authored separately. The integration was refined after observing them, so these are development measurements. Test transfer with independent activities, paraphrases, objections and aliases before considering adoption.

~~~sh
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_chat_decision.py' -v
python3 -B spikes/blind-recall/chat_decision.py
~~~
