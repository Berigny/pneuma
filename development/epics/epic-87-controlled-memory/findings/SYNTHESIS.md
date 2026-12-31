# Controlled memory trial findings

## What was checked

The synthetic trial separated the real vault and interface tests from the worker-selection tests. No external inference ran. [Reproduction instructions](../../../../spikes/local-http-api/README.md#controlled-memory-trial) describe the opt-in listener.

| Scenario | Observation | Boundary |
| --- | --- | --- |
| Cold session replay | Three stacks preserved the signed identity and prompt citations across two interfaces. The corrected route survived. The withdrawn marker and closed commitments stayed out. | A dedicated session accepts explicit commands. The test does not measure interpretation of ordinary conversation. |
| Lost evidence | Actual erasure of a correction blocked the session. The prior value did not return. | Conservative refusal also hides unrelated facts in a damaged session. |
| Worker switching | Two scripted deployments used one compatibility endpoint. Each received one permitted value in a fresh session. The selector received only the task. | Signed synthetic admission and an injected selector used a fixture bridge. Deployment with live providers or a ranking service remains untested. |
| Fresh recovery | A second directory recovered the original commitment, its source and the next turn. A retained trusted head rejected an older copy and a same-length fork. | The tested restore entry checks the vault under one lease. A stale backup cannot reconstruct missing events. Recovery requires a matching copy and independent custody of the current witness. |
| Surface changes | A text client and a simulated device client saw the same current claims. A request for a physical action was refused. | No physical device, permissions system or account service participated. |

## Independent review before CI

A separate reader identified a gap between the last source check and the registry's asynchronous baseline verification. The registry now calls a source and grant check immediately before dispatch. Another check withholds a changed response. The host also enforces the size of the transformed prompt, requires a separately pinned adapter for local privileges and suppresses corrections after a withdrawal of a never-seen key. The tests cover these changes. A host must use a dedicated single-writer bridge. There is no distributed transaction with an external service and a sent prompt cannot be recalled.

## Evidence and exclusions

The local run passed 48 default Rust tests, 65 with the trial feature, and 129 Node tests. Two full Node reruns with separate empty data directories passed after a concurrent key creation fix. The Rust totals overlap. The two live-provider browser tests were skipped. Formatting, lint and plan checks are local evidence only. No ticket has a CI pin here.

The view is derived from authenticated person prompts each time. It creates no new store format, signed anchor event or model-authored claim. Each completed turn stores a source instruction and a short acknowledgement. Detailed model attribution and verified-use credit for released material remain outside this trial. The host must supply checked baselines and source-specific grants. Heuristic privacy screening is limited. The listener is local and unauthenticated. Replay is bounded and has no performance claim for lifelong histories.

## Next evidence

Exercise a host-provided selector against the same denied and allowed cases, with real sponsor custody and a synthetic vault. Establish independent retention of the restore witness, then measure replay cost and scoped recovery after a missing source. Keep E83–E85 handoffs and E87-T99 separate until their own evidence is pinned.
