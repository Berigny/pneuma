# E63-T99 · Review of the retrieval trials

The three comparisons have reproducible denominators and report both gains and losses. They support further trials. They do not justify changing the shipped reader. The strongest result for a long-lived assistant is that a single missing cue can often be supplied without guessing who was meant. The weakest is the availability of independent witnesses to old facts.

## Evidence and decisions

All three tickets were pinned to `ee518f72dc918c475fc725963bf388a679682ee0` from [run 51921272287](https://github.com/Berigny/pneuma/actions/runs/51921272287). Each record names the relevant passing cases in the `vectors` report. The report SHA-256 is `d98404fc480cc2de4f6424cb6e970ebece4ba8b4d9136b6195102fd850f936f9`. The online strict walk verified the records. Each trial ran independently on synthetic data. None needed another trial to supply a result.

| Rule and evidence | What held | What would change the conclusion |
|---|---|---|
| [RULE-63-01](../tickets/E63-T01-question-scope.md) · [scope](01-question-scope.md) | The reader resolved a person before using the requested relation. Of 16 answerable questions, 0 were answered from the ambiguous form, 10 from the scoped form and 14 after at most one clarification. Two remained outside the grammar. All 12 controls stayed silent. | The relation cannot resolve a tied identity. The comparison varies both wording and scope. An unseen synonym or a full name shared by two people could defeat the method. Test those separately. |
| [RULE-63-02](../tickets/E63-T02-rare-sources.md) · [witnesses](02-rare-sources.md) | Independent support recovered 4, 5 and 6 of 12 distinct facts at 23, 92 and 456 periods. Questions recovered were 8, 10 and 12 of 24. Compared with the retained pair, 7, 6 and 5 facts were lost. The disagreement remained in the eligible denominators of 5, 6 and 7. | Independent review found that a copy could appear under observer wording. The revised test recaptures it through that path and refuses it. Two different records alone are insufficient. The fixture binds an origin to both records and cannot authenticate a real source. Withdrawal or erasure of any of four records ends the answer on replay. |
| [RULE-63-03](../tickets/E63-T03-safe-fallback.md) · [silence](03-safe-fallback.md) | The fresh guard returned 20 of 26 correct answers, withholding six on disagreement. It prevented all 28 false responses and withheld all six tainted items. Neither the newer reply alone nor an unsupported import establishes a replacement. | In the earlier histories, withholding outside the list prevented 40 false responses including 24 probes with 41 tainted items, keeping 817 hits. All 94 out-of-list probes were controls. A claim of no lost answers on new wording would contradict the fresh comparison. |

The original four paired histories were replayed locally. Each digest matched the earlier run. CI exercised the live synthetic tests, including erasure of a supporting prompt. Only after the ordinary trace and list placement were selected did the local report consult the keys. Later material was unavailable to the live readers. The fresh controls show zero stale, closed or tainted outputs under the guards on these fixtures. This sample cannot establish a population rate under 5%.

The [review test](../../../tools/test_epic63_review.py) removes each dependency and each required review fact in turn. It challenges CLAIM-63-01 with `comparison-invalid`. Missing inputs prevent closure. Review alone cannot clear a failed comparison. A verified retest and review together can. These are hypothetical inputs to the rule engine. They do not change the plan.

## Receiving work

- E15 should compare the scoped reader on identically named people and independent phrasing. A 97.4% reduction in selected source tokens fell to 60.4% counting inspected role notes, or 52.4% on matched answered requests. Directory construction and answer scanning are still outside that estimate. The 70% target requires a better selection method.
- E16 should test later disagreement as a reason to withhold and track the date of an imported assertion separately from when it arrived. The owner authorised the trials. A decision about how an assistant resolves a disagreement in use remains open.
- E47 should preserve the distinct-fact denominator and mix answerable paraphrases with silence controls. At least eight of twelve were needed to exceed 60%. These twelve targets do not replace the original 200 rare probes. The 20 of 26 result falls short of 80% on this panel. Do not pool the three panels.

Each receiving reviewer decides separately whether to accept a handoff. This review changes no source policy, record format, grade, or inference provider. Model independence beyond the deterministic readers remains unmeasured.
