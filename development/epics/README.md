# Pneuma development epics

Start with the [roadmap](../roadmap.md) and [ticket procedure](../INITIATION.md). The [archive](../archive/README.md) holds the index for Epics 01–08, 18 and 43. Their original paths remain part of the evidence. Numbers 10–12 stay reserved.

The two groups above the app establish the evidence required for the first slice. Work within each group follows the SPL dependencies. A reviewer accepts each incoming handoff. Read a ticket's record before relying on its claims.

## Priority work from the second audit

Planned on 2026-12-21. See the roadmap's [section 0](../roadmap.md#0-priority-work-from-the-second-audit) for the order and the audit's disposition. Decision tickets need the owner.

| Epic | Entry | Exit check |
|---|---|---|
| [47 · Long-lived assistant eval](epic-47-assistant-eval/README.md) | E47-T01 now. E47-T04 needs E15 and E16. | Each question of the proposal answered with numbers for the vault and three baselines, rerunnable from its seed. |
| [48 · Compact exact index for Gate C](epic-48-compact-index/README.md) | E48-T01 now. Hands to E09-T03. | Index memory at most 300 MB at 50,000 records, with recall byte-equal and the snapshot loading within 2 s. |
| [49 · Capture-card reliability](epic-49-capture-card-reliability/README.md) | The owner's decision on folding repeats. | Each host's single-capture rate recorded against 95% after folding and the post-turn check. |
| [50 · Browser capture with no network](epic-50-browser-capture/README.md) | The owner's decision to explore. | A recorded decision on an extension capture path from synthetic spikes. |
| [51 · A first user sooner](epic-51-first-users-sooner/README.md) | Owner decisions on an early trial and on process tiers. The build also needs E09. | A trial run or declined, and the process split decided. |
| [52 · Lasting facts for a long-lived assistant](epic-52-lasting-facts/README.md) | E47-T03's findings and the owner's decision. | Each prototype tested and measured by Epic 47, with the owner's decision on which move to the product. |
| [53 · Durability across years and devices](epic-53-durable-across-years/README.md) | The owner's decision. | A recorded decision on an external timestamp service and on sync before accounts, from offline-verified spikes. |

## Work from the third audit

Planned on 2026-12-23. See the roadmap's [section 0b](../roadmap.md#0b-work-from-the-third-audit) for the order and the audit's disposition. Decision tickets need the owner.

| Epic | Entry | Exit check |
|---|---|---|
| [54 · A smaller index snapshot, opened in pieces](epic-54-snapshot-in-pieces/README.md) | E54-T01 now. The format needs the owner's decision. | A load's peak and time at 50,000 records within the decided limits, with recall byte-equal and a wrong piece refused. |
| [55 · Place paths in order and a finer near](epic-55-place-paths/README.md) | E55-T01 to T03 now. The prototypes need the owner's decision and E15. | Every pair of a place and a path agrees with the slot-by-slot answer, and the finer order is compared on and off for the owner. |
| [56 · A stable order of terms and finer saturation counts](epic-56-term-order-and-saturation/README.md) | Now, as reference code. Hands to E46-T03 and E30-T06. | Two bounded candidate orders, a window rule that moves no branch and level counts, each rerunnable. |
| [57 · Patterns from a comparable tool](epic-57-borrowed-patterns/README.md) | The owner's decision. | A recorded decision on each pattern, with figures from each approved spike and nothing copied. |
| [58 · Memory checks across capture, recall and evidence](epic-58-memory-checks/README.md) | Four independent synthetic checks. | Reproducible client, provenance, fact and conflict cases with explicit exclusions. |

## Work from the fourth audit

Planned on 2026-12-25. See the roadmap's [section 0d](../roadmap.md#0d-work-from-the-fourth-audit) for the order and the audit's disposition. It starts with [E52-T07](epic-52-lasting-facts/tickets/E52-T07-prototype-rerun.md), widened the same day. Decision tickets need the owner.

| Epic | Entry | Exit check |
|---|---|---|
| [59 · Recall's order and a fact index on four axes](epic-59-order-and-fact-axes/README.md) | The limited index trial is approved. Measure alongside plain columns and a tree. | The order and the index measured on the eval beside plain columns and one tree, a decision on each source of facts, and every figure byte-equal with the switches off. |
| [60 · Retention and abstention](epic-60-retention-and-abstention/README.md) | Reuse the original histories and fresh seeds. | Separate lost support from missed retrieval and compare correct answers, stale versions and silence with the plain window. |

## Restore scale and check evidence

| Epic | Entry | Exit check |
|---|---|---|
| [09 · Scale and gate C](epic-09-scale-and-gate-c/README.md) (F6) | E09-T07 and E09-T08 follow E09-T06. E09-T09 supplies the thin snapshot path. All three feed the E09-T03 rerun. | Repeat the complete Linux scale run and account for every limit under foundation 5.11. |
| [44 · Replay and evidence admission](epic-44-replay-and-admission/README.md) | Four independent synthetic checks. E16-T99 and E21-T99 before finalisation. | Version compatibility, recovery, replay, grade choices and all 17 audit examples reviewed before Gate D. |

## Finish the foundation and review it

| Epic | Entry | Exit check |
|---|---|---|
| [13 · Quotes](epic-13-quotes/README.md) (F7) | Accept E04-T99 and E09-T99. | The quote check passes its vectors in Rust and Python and is timed within gate C's limit, and the labelling harness reports its bound. |
| [14 · Capture in full and verified use](epic-14-capture-and-verified-use/README.md) (F8) | Accept E07-T99. F8.2 also needs E13-T99. | Capture in full and verified use pass their vectors and scenarios, delivering MVP (p), (l), (q), (s) and (j) and the write sides of (b) and (w). |
| [15 · Recall in full](epic-15-recall-in-full/README.md) (F9) | Accept E14-T99. F9.1a also needs E07-T99 and E09-T99. | Recall in full delivers MVP (a), (d), (i), (m), (n), (o), (r) with the test model and (v), and the recall measure stays within gate C's limit. |
| [16 · Idle pass, relinking and the full verifier](epic-16-idle-pass-and-verifier/README.md) (F10) | Accept E15-T99. F10.1 and F10.3 also need E08-T99. | An idle-pass re-run writes nothing new, every regrade and relink is an event, and the full verifier finds every planted edit, delivering MVP (t), (b), (u), (g) and (x). |
| [19 · Client and capture-card tests](epic-19-client-tests/README.md) | Accept E18-T99 | Each phase 0 client and capture-card test has a recorded result, and the first slice's capture paths are the owner's recorded decision. |
| [20 · Mac timings and idle-pass settings](epic-20-mac-timings-and-idle/README.md) | Accept E18-T99. Each ticket also needs its foundation epic: E07-T99, E09-T99 or E16-T99. | The full-flush cost, gate C's measures and the idle pass are timed on a Mac, and the idle-pass settings are the owner's recorded decision. |
| [21 · Similarity model and quote limits](epic-21-model-and-quote-limits/README.md) | Accept E18-T99. The model comparison needs E09-T99 and the labelling E13-T99, with the owner's approval of the test text. | The similarity model, the inferred floor and step, and the quote limits are chosen from recorded comparisons and at least 300 labelled pairs. |
| [22 · Security and platform checks](epic-22-security-and-platform/README.md) | Accept E18-T99. Keychain restore also needs E08-T99. | The MCP library, signing, keychain restore and hostile markdown checks each have a recorded result on the Mac. |
| [17 · Freeze and hardening](epic-17-freeze-and-hardening/README.md) (F11) | Accept E08, E09, E15, E16 and E44 handoffs. | Gate D checklist, content canary, workspace mutants and MVP suite on both log kinds. |
| [45 · Independent review before the app](epic-45-rigour-review/README.md) | Accept E21 for calibration, E19, E20 and E22 for platform review, then E17 for final review. | The reviewed foundation revision and selected host paths have reproducible evidence. |

## Build and accept the Mac app

| Epic | Entry | Exit check |
|---|---|---|
| [23 · App binary and ingester](epic-23-app-and-ingester/README.md) | Accept E17, E18 and E45. E20 also supplies idle settings. | The app has one ingester, durable spooling, idle scheduling and licence notices. |
| [24 · MCP server](epic-24-mcp-server/README.md) | Accept E23-T99 and E22-T99. | The MCP server serves every read and write tool over stdio, with stdout for the protocol only, refusals as tool results and codes as strings in every protocol revision. |
| [25 · Keys, lock and signing](epic-25-keys-and-signing/README.md) | Accept E23-T99. Recovery screens and signing also need E22-T99. | The vault key lives in the keychain behind the signer, the optional lock works, the recovery key is shown once and restores the vault, and the binary is signed. |
| [26 · Capture paths](epic-26-capture-paths/README.md) | Accept E23-T99 and E19-T99. Capture cards also need E24-T99. | Each capture path the client tests passed writes captures through the ingester, and pastes stay saved, not yet in recall, until another path matches them. |
| [27 · Viewer](epic-27-viewer/README.md) | Accept E23-T99. The record view also needs E22-T99. | The viewer shows the timeline, each record's why and what would overturn it, siblings and the map, and makes only place claims, retractions, erasure and export. |
| [28 · Similarity runtime](epic-28-similarity-runtime/README.md) | Accept E23-T99 and E21-T99. | The chosen similarity model runs on the Mac with its floor and step, and returns the same inferred list for the same query, index and model. |
| [29 · First-slice acceptance](epic-29-first-slice-acceptance/README.md) | Accept E23-T99 to E28-T99. | Every MVP check (a) to (y) passes on the real app, or the owner has recorded why one does not. |

## Prepare and deliver phase 2

| Epic | Entry | Exit check |
|---|---|---|
| [46 · Category experiments after the review](epic-46-category-experiments/README.md) | Accept E45. Can run alongside the first slice. | Test probation, saturation, overlap, branching, budgets and formats before category implementation. |
| [30 · Categories and reasoned rules](epic-30-categories/README.md) | Accept E29 and E46. Review scope before implementation. | Category rules, growth, budget and distinctness checks pass with approved settings. |
| [31 · More clients and imports](epic-31-more-clients-and-imports/README.md) | Accept E29-T99 | Codex, Cursor and Gemini CLI capture, and claude.ai, ChatGPT and audit-log imports load, each with its own tests. |
| [32 · Windows, Linux and a Markdown mirror](epic-32-windows-linux-and-mirror/README.md) | Accept E29-T99 | Windows and Linux builds pass the workspace's checks, and the Markdown mirror is erased with its records. |
| [33 · Links, hints and recalibration](epic-33-links-hints-and-recalibration/README.md) | Accept E29-T99 | Similarity-proposed links are confirmed only by the rule engine, and decay and counting are recalibrated by replay as a new rule version. |

## Kinds, subject walks and shared vocabulary

| Epic | Entry | Exit check |
|---|---|---|
| [34 · Kinds and subject walks](epic-34-kinds/README.md) | Accept E30-T99 | Kinds open, a new links-set version confirms shared-kind links, and an export replays the original and revised subject traces. |
| [40 · Shared vocabularies across kinds](epic-40-shared-vocabularies/README.md) | Reuse the synthetic case. Accept E34-T99 before E40-T09. | An obligation, an API and a design-system pattern share checked entity references, explain a requirement change and replay offline. |
| [41 · External ontology modules](epic-41-external-ontologies/README.md) | Reuse E41-T01 to E41-T04. Accept E40-T99 for the pinned-module case. | Epic 40's case runs with a pinned synthetic module, a curated mapping set and admitted reports, with traversal bound by mapping direction, and a changed fact and a revised module replay offline and are told apart. |
| [42 · Plan pneuma with its own logic](epic-42-plan-with-own-logic/README.md) | Accept E34 for E42-T05. Reuse the existing plan walker. | The ticket kind and reviewed records replay with the shipped rules. |

## Optional services, relay and later signing

| Epic | Entry | Exit check |
|---|---|---|
| [35 · Accounts, release 1](epic-35-accounts-release-one/README.md) | Accept E29-T99 when the owner chooses the first hosted part. | Release 1 of the account service passes every account rule's test, and a vault links to its DID by signed challenge. |
| [36 · Passkeys and outside sign-ins](epic-36-passkeys-and-outside-sign-ins/README.md) | Accept E35-T99 | Passkeys and the Google and Microsoft sign-ins pass the account rules' tests and the kept OIDC checks. |
| [37 · Capture-card relay](epic-37-capture-card-relay/README.md) | Accept E29-T99. Accept E35-T99 first if the relay is hosted. | Capture cards in claude.ai and ChatGPT reach the vault through the relay with their witness, and accounts arrive with it if it is hosted. |
| [38 · Sync, sharing and remote MCP](epic-38-sync-sharing-and-remote-mcp/README.md) | Accept E35-T99 | Two machines sync a vault, claims made offline merge by the stated rule with no silent fork, and sharing and remote MCP meet the scope the owner records. |
| [39 · Checkpoint signing and key rotation](epic-39-checkpoint-signing-and-key-rotation/README.md) | Accept E29-T99 | Checkpoints carry an external signature, and keys rotate with every earlier event still verifying. |

## Independent spikes

| Epic | Entry | Exit check |
|---|---|---|
| [61 · Web-inference adapter (isolated spike)](epic-61-web-llm-adapter/README.md) | None. | The spike builds in its own workspace, its mock-backed tests pass, and its protocol response shape and metadata are documented. |
| [62 · Online inference chat bridge](epic-62-chat-bridge/README.md) | Owner agreement to scope. | A custom chat UI routes prompts to Playwright-driven online inference providers, returns replies and writes both prompt and reply to a throwaway vault. |
| [63 · Long-lived retrieval](epic-63-long-lived-retrieval/README.md) | Independent synthetic trials. | Measure identity, single mentions and silence separately with all losses visible. |
| [64 · Checked retrieval across long histories](epic-64-checked-retrieval/README.md) | E59-T07 and E63 comparisons. | Measure supported rare recall, same-name collisions, replacements and the cost of selective lookups. |
| [65 · Retrieval as evidence changes](epic-65-retrieval-continuity/README.md) | E64 findings. | Test incremental indexing, reconfirmation, continuity after erasure and naturally worded questions. |
| [66 · Turn by turn chat](epic-66-turn-recall/README.md) | E65 findings. | Measure selected prior statements in a bounded chat trial. |
| [67 · Independent recall and continuity](epic-67-blind-recall/README.md) | E59 through E66 findings. | Test discovery, checks, continuity, costs and silence on independent synthetic histories. |
| [68 · Assertion understanding](epic-68-assertion-walk/README.md) | E67 comparison. | Compare flat checks with nested subject walks and indexed visits. |
| [69 · Selective continuity](epic-69-selective-continuity/README.md) | E67 correction loss. | Test live corrections and independent boundaries after loss. |
| [70 · Selective recall in extended chat](epic-70-selective-chat/README.md) | E68 and E69, local chat. | Compare relevance, interpretations, silence and context costs. |
| [71 · Early selection and independent inference](epic-71-early-selection/README.md) | E70 | Check object relationships, body opens and actual inference. |
| [72 · Paired chat](epic-72-paired-chat/README.md) | Local HTTP spike | Read prompts, replies and related records together. |

## Onboarding and setup

| Epic | Entry | Exit check |
|---|---|---|
| [82 · Onboarding and setup (Mac & Windows)](epic-82-onboarding-setup/README.md) | E82-T02 to T05 in the local spike. Production packaging waits for Epic 23 and the owner's signing identity. | Fresh-Mac and fresh-Windows onboarding needs no terminal, stays offline except opted-in providers, and includes a restore-from-recovery-key drill; feeds Epic 29. |

## The model-agnostic assistant runtime

Owner direction of 2026-12-30: Pneumeral is a standalone, long-lived assistant whose identity and state live in the Pneuma suite, with inference as a pluggable component. The substrate and its gates are unchanged.

| Epic | Entry | Exit check |
|---|---|---|
| [83 · Persistent identity core](epic-83-identity-core/README.md) | Owner decision on a new signed identity record kind and a design amendment. | Identity records with a stable instance UUID and governed anchors replay, retract, restore and travel to another device. |
| [84 · Model abstraction and orchestration](epic-84-model-orchestration/README.md) | The spike's provider interface. E84-T03 also needs E83-T01. | Deterministic routing per task, session rehydrated from the vault on every turn, and each output attributed to its model in the signed event. |
| [85 · Identity-continuity validation](epic-85-continuity-validation/README.md) | E85-T01's proof landed on 2026-12-30. | Measured continuity across model swaps, overflow, offline use and device migration, with losses and exclusions recorded; feeds Epic 29. |
| [87 · Controlled memory](epic-87-controlled-memory/README.md) | Independent local trials. | Session replay, source controls, portable identity and worker privacy. |

## Cited answers and continuity

| Epic | Entry | Exit check |
|---|---|---|
| [73 · Cited answers](epic-73-cited-answers/README.md) | E71 and paired chat | Measure verified delivery, relationships and interpretation. |
| [74 · Scoped objections](epic-74-scoped-objections/README.md) | E73 cited answers | Measure safe recovery around quantities and distinct subjects. |
| [75 · Cross-model continuity](epic-75-model-continuity/README.md) | E74 control | Test rare recall, switching and cold restart in chat. |
| [76 · Intent and continuity](epic-76-intent-continuity/README.md) | E75 control | Test earlier requests, four axes and longer handoffs. |
| [77 · Conversational meaning](epic-77-conversational-meaning/README.md) | E76 control | Check turn intent and claim scope before answering. |
| [78 · Goal evaluation](epic-78-goal-evaluation/README.md) | E77 control | Evaluate record quality and task selection independently. |
| [79 · Domain performance](epic-79-domain-performance/README.md) | E78 control | Check verified use, foundation domains and provider histories. |
| [80 · Verified maturation](epic-80-verified-maturation/README.md) | E79 control | Persist checked uses and measure property and source decisions. |
| [81 · Recount and continuity](epic-81-recount-continuity/README.md) | E80 control | Recount verified uses, distinguish target roles and resume capture sessions. |

## Roadmap phases (docs/pneumeral-roadmap.md)

The [strategic roadmap](../../docs/pneumeral-roadmap.md) sets the phases and their exit gates. Foundation epics and gates are unchanged. Research spikes (E46–E81) are a separate measurement track, not on the critical path; E62's throwaway-vault scope was retired earlier, and no other epic is archived on this pass.

| Epic | Phase | Exit check |
|---|---|---|
| [86 · Sovereign continuity](epic-86-sovereign-continuity/README.md) | A: sealed custody, identity state machine, recovery bundle, one-position projection | Custody canaries, explicit identity transitions, restore into an empty key store with failure cases, snapshot-plus-delta equal to a full fold. |
| [88 · Canonical continuity packet](epic-88-canonical-continuity-packet/README.md) | B: canonical packets, worker registry, deterministic selection and disclosure receipts | A → B → C with overflow, restart, correction, withdrawal and network loss, and quality-adjusted cost comparison. |
| [89 · Idiosyncratic intelligence](epic-89-idiosyncratic-intelligence/README.md) | C: individuation, maturation, restore and fork | Individuation and continuity against static-persona and flat-summary controls, with maturation and fork semantics. |
| [90 · Operator neutrality](epic-90-operator-neutrality/README.md) | D: open protocol, conformance suite, alternate-operator drill | A second independent implementation resumes the same instance with identical state, policy and provenance. |
| [91 · Decentralised contribution economy](epic-91-contribution-economy/README.md) | E and F: contribution records, reputation, bounded beneficial-work pilot | Independent evaluation and compensation from a real budget, with later-regression handling and no financialising identity. |
| [92 · Reviewable coding project handoff](epic-92-project-handoff/README.md) | Parallel synthetic product trial | Resume across Git worktrees with scoped capture, a bounded review, guarded worker selection and independent controls. |
| [93 · Shared foundation retrieval](epic-93-shared-retrieval/README.md) | Current application priority | One scoped reader for chat, project work and authorised releases. |
| [94 · Foundation hardening](epic-94-foundation-hardening/README.md) | Supporting review | Verify walk invariants and profile cold replay before changing retrieval or custody. |
