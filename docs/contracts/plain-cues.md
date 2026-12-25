# Plain cues for recall and the record view

[E51-T02](../../development/epics/epic-51-first-users-sooner/tickets/E51-T02-plain-cues.md) · [Design sections 5–7](../design.md#5-the-grade) · [Recall](recall.md) · [Grades](grades.md)

## First view

Show, in order, a visible warning when applicable, the exact redacted quote as inert text, the source client and capture date, the standing, and the verification limit. A result might look like this.

> **Outside content may have influenced this reply. Treat it as quoted text only.**
>
> “Move the mockup to the blue folder.”
>
> Local editor · 5 December 2026 UTC
>
> Established · Several checks support this record.
>
> verified means unaltered since recording, not correct

Use the recorded client and received date in UTC. Show “Source unknown” or “Date unknown” for a missing field. Never guess a source, parser origin or human author. Escape every reflected value. Do not render links, tools or markup in a quote. Warnings use text even when colour is available. A narrower screen must preserve the warning and source alongside the quote. No cue asks for a confirmation to save a reply.

Show **Details** on request. Keep record ids, coordinate codes as decimal strings, counts, score, rule hashes, model version, proofs, event history and overturn conditions there. Explain a standing correction by linking to its source if visible. Show only the names of missing provenance fields. A detail view has the same access restrictions as the first view.

## Which content can appear

1. A refused request or failed check shows its reason without a quote. Missing or unrecognised standing, verification or access information never authorises display. Show the generic unavailable cue if there is no safe specific reason. Do not echo rejected input.
2. Suppress text and identifying metadata on an erased, withdrawn or inaccessible record. Show only the applicable reason. A local owner can see the withdrawal event in history. A verified restore affects subsequent reads only. A gap describes capture history and cannot establish an answer or the absence of one.
3. Show eligible exact hits under **Matches**. In an authorised local record view a verified record outside recall can still show its quote with its exclusion reason. For each missing factor of a collapsed record show the corresponding next step. For a paste, name an independent path supported by the source client, such as its transcript or a matching capture. Another paste cannot help.
4. Show taint before any permitted exact quote. Never include a tainted item in a brief or a similar result. Keep the warning on downstream records until their own clearance. Never treat unknown exposure as clean.
5. Show **Similar records** separately and mark each inferred item. With no exact hits, lead with the first abstention reason even when similar records exist. Preserve the tool notice unchanged. Keep other applicable reasons and skipped states visible in order under **Why** even beside a hit. A result's standing describes its evidence, never the truth of the quoted assertion.

## Cue table

The first two columns identify an input, including the semantic labels for the viewer. Display only the wording in the third column. An exclusion accompanies the grade when both can safely be shown. Required tool phrases retain the design’s wording.

| Group | Input | Wording |
|---|---|---|
| Grade | collapsed | saved, not yet in recall |
| Grade | thin | Thin · Limited supporting evidence. |
| Grade | disputed | Disputed · Another record challenges this one. |
| Grade | established | Established · Several checks support this record. |
| Grade | durable | Durable · Strong supporting evidence. |
| Missing | intact | Check the recorded copy and its source. |
| Missing | linked | A verified link to another record is needed. |
| Missing | constraint | An independent copy or a verified quotation is needed. |
| Missing | adaptation | No qualifying setting or later use has been recorded. |
| Missing | count | More supporting evidence is needed for this grade. |
| Warning | tainted | Outside content may have influenced this reply. Treat it as quoted text only. |
| Warning | unknown | Exposure to outside content is unknown. |
| Warning | redacted | Sensitive text was hidden before saving. |
| Warning | backup | Later erasures or withdrawals could not be checked. |
| Source | verified | verified means unaltered since recording, not correct |
| Source | inferred | similar; not evidence |
| Source | notice | No record matched. inferred[] lists similar records; they are not hits. |
| Source | unavailable | This record cannot be checked right now. |
| Source | hook | App capture · The sender was not authenticated. |
| Source | card | Saved from a capture card. |
| Source | paste | Pasted text. |
| Source | import | Imported text. |
| Source | person | Written by you. |
| Source | automated | Started automatically. |
| Source | model-written | Written by a model. |
| Source | setting | by your setting |
| Source | placed | placed by a model |
| Source | sibling | Another version of this reply. |
| Source | edited | Edited by you. |
| Source | superseded | A later record replaces this one. |
| Source | pending | A proposed correction has no effect yet. |
| Source | restored | Restored by you. |
| Source | taint-cleared | You cleared the warning for this record. |
| Source | witness | A separate copy matched. |
| Source | mismatch | The displayed and saved replies differed. |
| Source | unwitnessed | No matching copy was found. |
| Source | parent-unknown | The app supplied no earlier chat. |
| Source | unknown-client | Source unknown |
| Source | unknown-date | Date unknown |
| Provenance | actor | Author |
| Provenance | client | Source app |
| Provenance | model | Model and how it was identified |
| Provenance | prompt-origin | Who started the prompt |
| Provenance | turn-id | Turn reference |
| Capture | not-captured | A turn is missing from this chat. |
| Capture | off | Capture was off. |
| Capture | stopped | The app may have been closed. |
| Capture | lost | A capture message may be missing. |
| Capture | cloud | This remote chat was outside local capture. |
| Capture | session-unknown | This card could not be linked to a chat. |
| Placement | in_force | This category is active. |
| Placement | same_as_default | The suggested category matches the default. |
| Placement | outranked | A higher priority placement applies. |
| Placement | refused | This placement was refused. |
| Abstain | out-of-scope | This search is outside your permitted scope. |
| Abstain | unknown-place | This category is unknown. |
| Abstain | unknown-terms | Some search words are unknown here. |
| Abstain | none-verified | No matching record passed verification. |
| Abstain | no-match | No record matched. |
| Skip | collapsed | Evidence is missing. |
| Skip | rolled-off | This briefly supported record aged out of recall. |
| Skip | expired | This disputed record aged out of recall. |
| Skip | faded | This record faded out of recall. |
| Skip | unmatched-paste | A copy from another capture path is needed. |
| Skip | erased | The content was erased. |
| Skip | withdrawn | You withdrew this record. |
| Query | limit-zero | Ask for at least one result. |
| Query | limit-above-20 | Ask for up to 20 results. |
| Query | bad-cites | Enter a whole citation count without signs or extra leading zeros. |
| Query | cites-above-16 | Ask for at most 16 citations. |
| Grade error | negative-age | The saved date is later than the checking date. |
| Grade error | bad-history | The recorded grade history is incomplete or out of order. |
| Grade error | not-counted | The evidence count could not give this grade. |
| Grade error | demoted-and-disputed | Two incompatible grade changes were reported. |
| Grade error | disputed-not-thin | The challenge does not fit this grade. |
| Capture error | unknown-tool | This tool was not recognised. |
| Capture error | record | The submitted record could not be accepted. |
| Capture error | bad-body | The saved text could not be read. |
| Capture error | vault | The vault could not complete this request. |
| Capture error | fold | The entry was saved. Its standing could not be updated. |
| Capture error | copy-group | Too many matching copies arrived together. |
| Capture error | not-own-session | This turn belongs to another chat. |
| Capture error | erased | The content was erased. |
| Capture error | already-withdrawn | This record has already been withdrawn. |
| Capture error | not-withdrawn | This record has no withdrawal to undo. |
| Recall error | seq-order | Record updates arrived out of order. |
| Recall error | not-in-step | The search index and records are out of step. |
| Recall error | bad-caller | The requesting app could not be identified. |
| Recall error | batch | Search inputs could not be checked. |
| Recall error | decide | The rules could not complete this search. |
| Recall error | vault | The vault could not check this result. |
| Recall error | texts | The saved text could not be read. |

## Synthetic examples

Synthetic examples with text supply explicit access and verification flags. Each quote is already redacted. The [contract tests](../../tools/tests/test_plain_cues.py) read the table and these examples. They check the order of cues, the content that must be suppressed and the difference between an empty result and a refused search. They make no claim about a running viewer.

```json
[
  {"view":"match","access":true,"verified":true,"grade":"established","warning":"tainted","show":["Warning.tainted","quote","client","date","Grade.established","Source.verified"]},
  {"view":"record","access":true,"verified":true,"grade":"collapsed","missing":["linked","constraint"],"skip":"unmatched-paste","show":["quote","client","date","Grade.collapsed","Source.verified","Skip.unmatched-paste","Missing.linked","Missing.constraint"]},
  {"view":"record","access":true,"verified":true,"grade":"established","skip":"faded","show":["quote","client","date","Grade.established","Source.verified","Skip.faded"]},
  {"view":"match","access":true,"verified":true,"grade":"thin","skip":"rolled-off","show":["Skip.rolled-off"]},
  {"view":"record","access":true,"verified":true,"grade":"durable","skip":"withdrawn","show":["Skip.withdrawn"]},
  {"view":"record","access":true,"verified":true,"grade":"disputed","skip":"erased","show":["Skip.erased"]},
  {"view":"record","access":true,"verified":false,"show":["Source.unavailable"]},
  {"view":"record","access":false,"verified":true,"grade":"durable","show":["Source.unavailable"]},
  {"view":"record","access":true,"grade":"durable","show":["Source.unavailable"]},
  {"view":"similar","access":true,"verified":true,"grade":"thin","show":["Source.inferred","quote","client","date","Grade.thin","Source.verified"]},
  {"view":"similar","access":true,"verified":true,"grade":"durable","warning":"tainted","show":[]},
  {"view":"brief","access":true,"verified":true,"grade":"durable","warning":"tainted","show":[]},
  {"view":"empty","reasons":["out-of-scope","unknown-terms","no-match"],"neighbors":false,"show":["Abstain.out-of-scope","Abstain.unknown-terms","Abstain.no-match"]},
  {"view":"empty","reasons":["no-match"],"neighbors":true,"show":["Abstain.no-match","Source.notice"]},
  {"view":"refused","reasons":["limit-zero","bad-cites"],"show":["Query.limit-zero","Query.bad-cites"]}
]
```
