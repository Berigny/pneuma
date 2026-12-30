# What can survive a change of worker?

[Handover](../../../handover.md) · [Design](../../../../docs/design.md#13-the-identity-core) · [Checks](../../../../spikes/local-http-api/README.md#runtime-checks)

The assistant needs to resume its work even when a provider disappears. A useful test starts with a decision, its reason and a promise. Replace the worker and restart the application. Ask for the promise without repeating the decision. Correct it, change workers again and withdraw the supporting statement. Check what each worker receives as well as what the user sees.

## Current observations

| Question | Local evidence | Limit |
|---|---|---|
| Who is the assistant? | E83-T01 replays signed versions with a stable instance, the vault sponsor and a checked predecessor. It verifies the reopened log before resuming capture. | Identity fields are inline. Withdrawal retires a version from current use and leaves history intact. Legacy import is a new local act and cannot establish historical authorship. |
| Can a worker take the job? | E84-T01 checks the exact deployment, signed admission, baseline and current vault sponsor, including on a retry. | Tests use synthetic admissions. A host must supply the trusted registry and verify the actual baseline. There is no automatic routing. |
| What leaves the vault? | In the registered path the worker receives the current request under a fresh session label. Tests check that prior turns, private values, profile and caller-supplied historical context stay out. | This path has no memory release policy yet. The separate manual chat harness sends its existing profile, transcript and recall context. Keep both paths synthetic. |
| What survives a restart? | The signed identity survives. A previous session can yield a matching record. The ordinary server loses its recent transcript and can reuse a turn number. | A warm transcript can also repeat a superseded claim. Session reconstruction and supersession need one checked read before enabling continuing work. |
| Can the user check an answer offline? | E85-T03 shows scoped local excerpts, identifiers and matches with no generation or new turn. The browser fixture refuses external requests. | A match can be an obsolete claim. This is an explanation of retrieval. It does not settle a disputed fact. |
| Can the user audit who replied? | The capture request distinguishes the registered provider, worker and deployment. The event key contributes to deduplication. | The stored digest alone does not provide readable signed worker attribution. E84-T03 needs a checked read-back tied to the exact reply. |
| Can the same assistant move devices? | E82-T02 exercises initial creation, crash recovery and one-way acknowledgement even across stale updates. | Reopening one vault proves neither complete identity restore nor sealed exchange. The existing exchange verifier does not recognise this experimental identity schema. |

## Next acceptance scenario

1. With E83-T01 and E84-T01 reviewed, build E84-T03 from a consistent vault position. Bind each read to one instance, project, person and session. Resume at the next stored turn even if the model has never seen this conversation. Include corrections, withdrawn sources and a break in the chain.
2. Separate what a task needs from what its worker may see. Keep the identity, private values and full log local. Prefer a direct cited answer. For other tasks test a minimum set of independently checked statements. Treat quoted instructions as record content. A model proposal cannot change the sponsor, grant a capability or validate its own evidence.
3. For E83-T03 and E85-T04, test an empty key store, a stale backup predating identity creation and one predating a withdrawal. Require the same instance and surviving evidence or an explicit gap. Check the exchange for incidental plaintext disclosure before testing on a second device.
4. For E85-T02 and T99, change worker twice, overflow the window and disconnect the network. Compare the decision, reason, promise, supporting records and intentional refusals. Count stale releases, missed obligations, extra context, elapsed time and cost separately. Use a second client with a different capability set. Carry the same task between surfaces without transferring new permissions.

The owner still sets the routing and disclosure rules by task. A conservative first trial would use local recall by default, keep sensitive tasks local, permit remote reasoning only on an approved subset of evidence and withhold when the task or scope is ambiguous. For continuity review, count an incorrect identity, an ungrounded commitment, a withdrawn fact or an unauthorised disclosure as a failure. Score tone variation separately. These are proposals for evaluation.
