# Finding 01 · Each MVP check maps to foundation steps and the app

- **Kind** Fact from the design's MVP list and the foundation's mapping of it.
- **Checked** 2026-12-08, pneuma at `665f331a000b2d6a1a6dbe2ff657c97d61706f1d`.
- **Bears on** E29-T01 to E29-T05, RULE-29-01, RULE-29-03, RULE-29-04, CLAIM-29-01 and CLAIM-29-02.

## What was checked

- The MVP checks in [design 10](../../../../docs/design.md#mvp-checks).
- The table in [foundation 8.2](../../../../docs/foundation.md#82-mvp-checks), which names the step that shows each check.
- The deferred items in [foundation 11](../../../../docs/foundation.md#11-deferred).
- The first-slice tickets that build each part the app adds: [Epics 23](../../epic-23-app-and-ingester/README.md) to [28](../../epic-28-similarity-runtime/README.md).

## What was found

| MVP check | Where the foundation shows it, and what the app run adds |
|---|---|
| (a) A Claude Code decision is recalled in Claude Desktop, verified | F9.2 with two synthetic clients. Real clients: [E29-T02](../tickets/E29-T02-cross-client-checks.md). |
| (b) A supersession shows in lineage, demotes its target only while it stands, and its retraction restores it | F2.5, F8.3, F9.3, F10.2. On the app: [E29-T01](../tickets/E29-T01-mvp-suite-on-app.md), with the retraction made in the viewer. |
| (c) Exports verify offline | F4.6, F5.3. On the app: [E29-T01](../tickets/E29-T01-mvp-suite-on-app.md), with the viewer's export. |
| (d) A hand-edited log fails verify; recall abstains | F4.7, F9.1a. On the app: [E29-T01](../tickets/E29-T01-mvp-suite-on-app.md). |
| (e) Erasure removes content; the chain verifies | F5.2. On the app: [E29-T01](../tickets/E29-T01-mvp-suite-on-app.md), with the erasure made in the viewer. |
| (f) No network connections | F0.5, F11.2c in CI. The app binary's half: [E29-T03](../tickets/E29-T03-app-no-network.md). |
| (g) A verifier recomputes every code and grade | F4.6, F10.3. On the app: [E29-T01](../tickets/E29-T01-mvp-suite-on-app.md). |
| (h) Hooks add no model output | Deferred by the foundation: it needs a client. [E29-T02](../tickets/E29-T02-cross-client-checks.md). |
| (i) Recall abstains on no match and matches a term in 75% of records | F4.5, F9.1a. On the app: [E29-T01](../tickets/E29-T01-mvp-suite-on-app.md). |
| (j) Place corrections leave turns untouched | F3.3a, F8.3. On the app: [E29-T01](../tickets/E29-T01-mvp-suite-on-app.md), with a place change made in the viewer. |
| (k) Erasure leaves only listed traces | F5.2. On the app: [E29-T01](../tickets/E29-T01-mvp-suite-on-app.md). |
| (l) Automated prompts are never recorded as human | F8.1b with synthetic events. On the app: [E29-T01](../tickets/E29-T01-mvp-suite-on-app.md). |
| (m) Tainted turns stay out of the brief | F8.1c, F9.1a, F9.2. On the app: [E29-T01](../tickets/E29-T01-mvp-suite-on-app.md). |
| (n) No term id is a category prime | F0.4, F9.1a. On the app: [E29-T01](../tickets/E29-T01-mvp-suite-on-app.md). |
| (o) Similarity results are labelled inferred and change no record, place or grade | F6.1, F9.1b with the test model. On the app: [E29-T01](../tickets/E29-T01-mvp-suite-on-app.md). |
| (p) Every capture is in the signed log at its grade with no person action | F4.4, F8.1a. On the app: [E29-T01](../tickets/E29-T01-mvp-suite-on-app.md), through the capture paths that shipped. |
| (q) A later next prompt, copy or reuse raises the grade by a lineage event | F3.5b, F8.1b, F8.2. On the app: [E29-T01](../tickets/E29-T01-mvp-suite-on-app.md). |
| (r) The same query, index and model return the same inferred list on one machine | F6.1, F9.1b with the test model. The real model: [E29-T04](../tickets/E29-T04-real-model-check.md). |
| (s) A verified quote adds link and truth items to both records; an id alone a link item only; an unused return changes no grade | F3.3b, F8.2. On the app: [E29-T01](../tickets/E29-T01-mvp-suite-on-app.md). |
| (t) An idle-pass re-run writes nothing new | F10.1. On the app: [E29-T01](../tickets/E29-T01-mvp-suite-on-app.md), with the app scheduling the pass. |
| (u) Every regrade and relink is an event | F3.6, F10.2. On the app: [E29-T01](../tickets/E29-T01-mvp-suite-on-app.md). |
| (v) An abstaining recall with entries in `inferred[]` returns empty `hits[]`, its reason and the notice | F9.1b. On the app: [E29-T01](../tickets/E29-T01-mvp-suite-on-app.md), through the MCP server. |
| (w) A tainted record that asks the model to supersede, cite or propose taints the receiving turn and changes nothing else | F3.3b, F3.3c, F8.1c, F8.3, F9.2. On the app: [E29-T01](../tickets/E29-T01-mvp-suite-on-app.md). |
| (x) Every regrade, place and refusal event names its rule set and version | F3.4, F4.2a, F10.3. On the app: [E29-T01](../tickets/E29-T01-mvp-suite-on-app.md). |
| (y) Shuffling rules and facts changes no conclusion | F1, F3.3a to F3.3f. On the app: [E29-T01](../tickets/E29-T01-mvp-suite-on-app.md). |

Foundation 8.2 shows each check with synthetic clients, the test model and the Linux runner. Four checks have halves only the app can run: (a) with real clients, (f) for the app binary, (h), and (r) with the real model. The other checks run again on the app's build, so a fault in the app's wiring shows up even where the libraries passed. Nothing here has run yet.

## Consequence

E29-T01 runs the CI-runnable checks on the app's build, and E29-T02 to E29-T04 run the four app halves. E29-T05 records all 25 results. RULE-29-04 lets the slice ship only when every check passes or the owner records why one does not. [E29-T05](../tickets/E29-T05-mvp-record.md)
