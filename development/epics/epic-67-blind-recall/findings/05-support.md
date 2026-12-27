# E67-T05 · Checking a short answer against its source

The raw reader and disposable view get the same question, live history and candidate IDs. The raw reader scans the complete relevant cut for that question. The view groups parsed statements by subject and relationship for one read. Both inspect the complete cut for competing statements and use the same checks. Neither keeps parsed material or verification across calls.

The prototype supports explicit first-person properties, home and workplace, an employer, and where the person keeps an item. It treats qualifying words in the property or item name as part of its scope. An ordinary current statement and a compatible explicitly dated report use different modes. A dated request can quote a statement captured on the requested day and still available in the supplied history. Other days contribute no statements to that decision. Current answers describe the person's supported report under the fixture's assumptions. A live transcript does not establish outside truth.

The checks report four levels in this order.

| Check | 0 | 1 | 2 | 3 |
|---|---|---|---|---|
| Time | No row at this cut | Form cannot support this mode | Time or assertion unresolved | Form valid in this mode |
| Witness | No row at this cut | Source unavailable | Empty live source | Nonempty checked synthetic transcript |
| Identity | No parsed binding | Different binding | Matching subject without a clear value | Matching first-person assertion and relationship |
| Replacement and doubt | No applicable assertion | Incomplete or unresolved history | Another assertion is supported | This assertion alone is supported |

A result requires all four levels at 3 for the same candidate. Levels on a refusal describe the first supplied candidate. The answer text comes from the exact value span and cites one live turn whose ID is in the packed candidates. An explicit replacement must identify a uniquely supported predecessor by its exact value. A later capture alone cannot retire the earlier statement. An opposing live source outside the candidates can prevent an answer, and an agreeing repeat supplies no extra authority. Refusals contain a fixed reason and no text or citation.

## Local comparison

The 18 named synthetic tests compare the complete returned dictionaries across both arms. They cover a Unicode source span, disagreement and negation outside the candidates, scoped names and property qualifiers, unresolved and explicit replacements, repeated assertions, dated versus current reads, loss and restoration of either half of a replacement, and changes to live text under the same ID.

The follow-up exercises denials outside the shortlist, contractions, role and date qualifiers and negated questions. Both modes refuse a still-live earlier home after an explicit denial. A trailing day can support a matching dated request only.

## Limits

The frozen interchange gives one synthetic scope and uses live status to model a checked first-person transcript. The experiment cannot authenticate the speaker, infer a scope omitted from the text or recover a replacement whose source is gone. It treats every unavailable turn in the relevant cut as opaque, even when the loss was actually unrelated. A recent recapture does not repair that gap. Dated requests can still quote a checked report from an unaffected day. The finite grammar can miss paraphrases of both questions and objections. The fixtures test recognised forms and specific unresolved forms, with no estimate of recall or false approvals on independent histories. The comparison measures decision parity, with timing and sealed accuracy left to separate work.

## Reproduce

```sh
python3 -I -B -m unittest discover -s spikes/blind-recall -p 'test_support.py' -v
```
