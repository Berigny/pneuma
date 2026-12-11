# Follow a reporting requirement into code and design

**Competency question.** When a reporting evidence requirement changes,
which implementation and design patterns need review, and which evidence
shows whether they meet the revised requirement?

This is a fictional example in the Clean Energy Regulator reporting domain. Use one durable requirement
identifier and record distinct revisions, API releases and component
versions. Link the requirement revisions, implementation, pattern and tests
through checked typed relations. Include a distinct entity with the same
display name and a test for the wrong release to exercise join boundaries.

| Recorded snapshot | Expected outcome |
|---|---|
| Baseline | The earlier requirement permits saving and submitting without an evidence reference. The checked API and upload pattern behave accordingly. |
| Revised requirement and API | The fixed requirement permits saving a draft without a reference and requires a verified reference at submission. The default uses an uploaded receipt. The policy permits a verified existing reference from an approved source. Checked API evidence covers those outcomes and a refusal to submit without any verified reference. |
| Revised requirement with the design-system kind | Checked guidance on the older upload pattern still says the reference is optional at submission. The impact query reports a review finding for that pattern and identifies the API evidence that already meets the revised requirement. |
| Revised snapshot with the pattern evidence omitted | The pattern's behaviour is unknown. A separately scoped inventory check may report the absent evidence entry. |
| Proposed and then observed correction | The proposal leaves Actualisation open. A later observed version of the component explains the verified reference requirement at submission and supports Actualisation for that version. |

The baseline and revised snapshots must replay after the design-system kind
is added. A recorded conclusion includes the requirement and artifact
versions, applicable constraint or exception, evidence and the rule trace.
An observation of the rendered component or an equivalent checked artifact
supports Actualisation for the corrected guidance.
