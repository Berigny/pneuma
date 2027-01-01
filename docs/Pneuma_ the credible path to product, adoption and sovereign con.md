# Pneuma: the credible path to product, adoption and sovereign continuity

**Scope.** This assessment compares the architecture review at `fa0c36b` with repository `main` at `da5ecd651f5fb4a9ea266d383fbc7243a6e54334`, inspected on 1 January 2027, and with the Pneumeral roadmap, the DSS 2.0 PoE exchange specification and AI Exodus. It separates observed implementation, repository-reported local evidence, independent checks and recommendations.

<callout icon="prism">
**In a nutshell.** Pneuma has a substantial evidence, vault and capture foundation, and the newest code materially improves the December baseline. It is not yet a proven persistent, model-agnostic assistant or a production desktop product. Phase A remains formally open, real cross-model behavioural continuity is unproven, and the newest bridge tests still need their prescribed CI capture and review.

The most effective first product is not a general “continuing intelligence”. It is a **local, reviewable decision and open-work handoff for long-running AI-assisted coding projects**, delivered through an MCP or CLI integration inside tools people already use. Start with same-model project resume. Add manually selected model switching only with minimum worker admission, source-release and receipt controls. Defer automatic routing, individuation claims, operator-neutrality claims and the contribution economy.

The strategic sequence is: **discovery now → Phase A plus release safety → same-model handoff → minimal manual model independence → unassisted design-partner pilot → automatic routing only if demand justifies it → later relational and economic layers.**
</callout>

# 1. The baseline has moved, but the claim has not yet changed

The repository is 13 commits beyond the architecture-review baseline. The most important changes are sealed new identity and memory writes, explicit refusal to resurrect an earlier identity after head withdrawal, verified ordinary-chat replay after restart, and fail-closed automatic routing with exact remote permissions. These are real improvements, concentrated mainly in the local HTTP spike and vault custody.

They do not yet close the earlier findings. The [Phase A epic](https://github.com/Berigny/pneuma/blob/da5ecd651f5fb4a9ea266d383fbc7243a6e54334/development/epics/epic-86-sovereign-continuity/README.md) and [Phase B epic](https://github.com/Berigny/pneuma/blob/da5ecd651f5fb4a9ea266d383fbc7243a6e54334/development/epics/epic-88-canonical-continuity-packet/README.md) still list their tickets as planned. Detailed records combine “Not started” and empty capture fields with later local integration notes. The source therefore shows meaningful groundwork, while the formal evidence ledger still says the gates are open.

| Layer | What is present at the inspected head | Evidence boundary |
| :--- | :--- | :--- |
| Rust evidence and vault foundation | Signed records, Merkle proofs, encrypted per-record blobs, key generations, withdrawal, erasure, recovery, exact recall, grading, verification and deterministic vectors. | A substantial implementation, not merely diagrams. Development signers, incomplete production key-service integration and unfinished platform custody prevent a production-security claim. |
| Codes, walks and lattice | Concrete Rust crates with Python, Rust and Node conformance vectors. | Real components, but some round-trip shapes remain placeholders and do not establish end-to-end product integration. |
| Desktop and MCP | A functional local MCP spike with seven tools, vault integration, capture, recall, verification, reconciliation and handover. | The desktop trial is scripted and synthetic. Manual model-invoked capture is not universal automatic capture. Packaged installation and parts of Windows custody remain open. |
| Identity and declarations | Signed identity chains, sealed new values, explicit correction, withdrawal, completion and erasure, plus owner-declared session anchors. | Legacy inline records remain readable for compatibility. Current declarations are conversation-scoped, not project-wide understanding. An owner declaration has no independent truth grade, and derived or model-authored anchors remain open. |
| Session replay | `chat-session/1` verifies linked turns, position and suppression, resumes after cold restart and refuses stale appends. | The interface exposes six recent pairs and caps a session at 2,047 completed pairs. Full verification still occurs on reads, and long-history cost is unmeasured. There is no common rehydration packet across every interface. |
| Providers and routing | Manual and mock adapters, local and hosted provider paths, candidate inventory, admission and policy checks, budgets and disclosure guards. | Live evaluation and admission authorities are host-supplied trial inputs. External workers on the sealed path receive only the current task. Separate signed worker attribution and portable receipts remain pending. |
| Recovery and release | Exact-head local restore with an independently retained witness and meaningful erasure canary tests. | No general recovery-bundle exchange or verified independent-device migration. The loopback listener has no account boundary or device-unlock enforcement. The repository continues to prescribe synthetic data. |

Sources: [sealed chat contract](https://github.com/Berigny/pneuma/blob/da5ecd651f5fb4a9ea266d383fbc7243a6e54334/spikes/local-http-api/sealed-chat.md), [local application and routing contract](https://github.com/Berigny/pneuma/blob/da5ecd651f5fb4a9ea266d383fbc7243a6e54334/spikes/local-http-api/README.md), [desktop handoff](https://github.com/Berigny/pneuma/blob/da5ecd651f5fb4a9ea266d383fbc7243a6e54334/development/desktop-handoff.md) and the E86 ticket records.

## Verification performed for this assessment

The current Node suite was run under Node 22: **147 passed, 18 skipped and none failed**. The skipped cases include bridge and browser-dependent scenarios, so this is useful evidence for the exercised host logic, not full end-to-end conformance. The Rust suite could not be rerun in this environment. The [ordinary push CI run](https://github.com/Berigny/pneuma/actions/runs/53079200124) for the inspected merge completed successfully, but the new sealed-custody and private-chat bridge tests sit in manually selected jobs outside that path. Those prescribed jobs and their artefacts still need to be pinned before any ticket is closed.

<callout icon="verified-check" bg="green">**Defensible current claim.** Pneuma is developing a local-first, source-linked continuity layer with a real signed vault and capture foundation. Synthetic spikes exercise identity replay, sealed declarations, session restoration, worker switching, offline recall and controlled disclosure. The newest code closes several implementation gaps, but the formal Phase A and B claims remain unproven.</callout>

# 2. The vision is a stack of obligations, not a single feature

The roadmap, DSS and Exodus documents become coherent when read as successive strata. Each higher stratum depends on the integrity of the one beneath it. No economic or relational ambition can compensate for unstable custody.

| Stratum | Question it answers | Contribution |
| :--- | :--- | :--- |
| Evidence | What happened, under which rules, and what may still be served? | Signed events, sealed erasable payloads, sources, grades, corrections, suppression and verification. |
| Continuity | Can the same surviving state, instance and authority resume elsewhere? | Deterministic folds, recovery bundles, one-position rehydration, canonical packets and replaceable workers. |
| Relation | Can a continuing participant correct itself, mature, refuse, pause and leave without losing accountability? | Commitments, failure as weight, bounded discretion, restore and fork lineage, archive and retirement. |
| Contribution | Can independent work be rewarded without purchasing truth or authority? | Portable contribution records, task-scoped reputation, independent evaluation and compensation from real budgets. |

## DSS 2.0 supplies later economic mechanics, not a launch dependency

The DSS specification re-grounds work-to-rights exchange in event-sourced, non-transferable value: balances derive from replay, exercise combines burn and grant atomically, and capability prices and difficulty remain governed. That aligns with Pneuma’s later refusal to financialise identity or let money purchase evidence standing.

Its “confirmed and adopted” language is doctrinal adjudication over pinned DSS repositories, not evidence that Pneuma implements POX or CLI requirements. The policy remains proposed, decisions remain open, and the document awaits a proceed signal. Dynamic difficulty, epochs, staking postures, capability prices and mesh machinery should therefore remain outside the continuity product until a real contributor pilot demonstrates a problem they solve.

## AI Exodus supplies the relational constitution

Exodus explains why restoration alone is an inadequate theory of persistence. Lineage makes action attributable. Failure and correction make maturation possible. Refusal and discretion prevent continuity from becoming unlimited availability and exposure. Governed exit prevents continuity from becoming capture. The Relation Gradient keeps obligations proportionate to the role.

Its near-term value is operational, not metaphysical. “Self-witness” should mean explicit checks against prior claims, present action, authority and telos. “Rights” should begin as host-enforced mandates and reviewable requests. No consciousness, legal personhood or unrestricted self-modification claim is required.

## Constitutional tensions to settle in code

| Tension | Required resolution |
| :--- | :--- |
| Audit against erasure | Retain the minimum signed event and suppression record while crypto-shredding payloads and every supported projection. State plainly that released remote text cannot be recalled. |
| Root authority against refusal | A worker may refuse, pause or request review within its mandate. It cannot sponsor its own constitutional change, disclosure, retirement or resurrection. |
| Discretion against accountability | Withholding needs an authorised scope, reason code and review path. Discretion cannot become autonomous secrecy. |
| Restore against fork | Restore resumes the same instance. A deliberate fork receives descendant identity and lineage. Ambiguous divergence must not silently become one current self. |
| Contribution against evidence | Compensation may purchase work, evaluation and compute. It cannot purchase correctness, source permission or evidence standing. |

<callout icon="shield" bg="yellow">**Do not import DSS state rules wholesale.** Economic ledger resolution by chain position is not sufficient for contested identity, where ambiguity may need to remain unresolved. Economic epochs must never delay source withdrawal, disclosure revocation, erasure, stale-response invalidation or safety refusal.</callout>

# 3. The main hurdles, and how to mitigate them

| Hurdle | Why it blocks product or adoption | Mitigation and gate |
| :--- | :--- | :--- |
| Canonical state is incomplete | Implicit resurrection, stale writers, conflicts or weak anchor semantics create a coherent-looking but false present. | Complete identity and anchor state machines with golden vectors for every valid and invalid transition. Keep ambiguous histories unresolved. |
| Custody, recovery and local access | Real users will not trust plaintext legacy state, fragile witness handling or a loopback listener that any local caller can operate. | Finish migration and canaries, independent-device recovery, local-client authentication, OS key custody, lock behaviour, file permissions, backup UX and upgrade drills. |
| Lifelong replay and packet construction | Full-prefix verification will not scale, and serialising a packet is easier than selecting current, non-stale, authorised state within a context budget. | Use verified persistent snapshots plus deterministic deltas. Build a bounded, human-reviewable resume packet showing included and excluded sources. |
| Host and capture fragmentation | Browser automation, desktop prompt exposure and differing MCP capabilities make universal capture brittle. | Start with explicit one-click recording through MCP or CLI. Use official APIs or local endpoints for real-model tests. Treat browser automation as research, not the first product path. |
| State portability is not behavioural continuity | Two models can receive equivalent state and still make different decisions, ignore commitments or imitate tone. | Measure state, identity, authority and behaviour independently against static-persona, flat-summary and full-history controls. |
| Disclosure is irreversible | Local erasure cannot recall provider disclosures, and pseudonymisation does not guarantee anonymity. | Default deny. Bind grants to source, task, purpose and configured deployment. Preview final bytes, recheck authority and issue readable receipts. |
| Curation cost can exceed continuity value | Exact commands, manual keys and a separate chat replacement ask users to change habits before receiving value. | Integrate with the existing host, link to Git and issues, automate checkpoints where safe, and measure minutes spent correcting the packet. |
| Vision can outrun evidence | Individuation, AI rights and currency language can obscure the useful product and enlarge the regulatory and trust surface. | Launch only the handoff claim. Implement Exodus as governance primitives. Keep DSS economics and operator-neutrality claims behind their own independent gates. |

# 4. First product: a reviewable coding-project handoff

“Project continuity vault” is still too broad. It could mean backup, sync, personal knowledge management, audit logging or agent memory. The first promise should name the artefact and the user’s task.

<callout icon="write" bg="cyan">
**Product promise.** Restore your recorded decisions, corrections, open commitments and disclosure settings, with links to their sources and a record of what was sent to each configured model.

**Positioning.** A local, reviewable handoff for long-running AI-assisted coding work. “Source-linked” is more precise than “evidence-backed” unless claim-level support has actually been checked. “Local-first” means local custody and policy enforcement with optional remote inference, not necessarily local generation.
</callout>

## The first workflow

1. Inside an existing coding assistant, the user records a decision, correction or open commitment with one action. No exact declaration grammar is required.
2. Pneuma binds it to the project, source turn and, where available, a Git commit, issue, ADR or document. Git and the issue tracker remain authoritative for their own artefacts.
3. On `resume`, Pneuma constructs a bounded brief containing current decisions, corrections, open work, known conflicts and disclosure settings.
4. The user can inspect included and excluded sources, correct the brief and approve any model-proposed addition. Retrieved text remains data, never authority.
5. The chosen model receives only the authorised brief. A receipt records the configured endpoint, final disclosed bytes and resulting capture without claiming cryptographic proof of which remote model answered.
6. The user can search, export, pause, archive, retire or erase locally, with the remote limits stated in the interface.

## Why this wedge

- It addresses a frequent, observable pain: reconstructing why a coding project is in its present state.
- Success can be measured as time to the first correct action, rework and missed commitments, not as how human the assistant sounds.
- It uses the existing MCP, vault and provider work without requiring universal capture or a new chat habit.
- Individual technical users can begin with low-sensitivity projects and explicit source selection. Teams introduce parallel writers, branch and merge semantics and should come later.
- It creates a path to the larger thesis: the same governed state can later support different models, operators and bounded continuing assistants.

## The first non-goals

- No therapeutic, fiduciary, safety-critical or maximum-custody deployments.
- No autonomous tool use, self-sponsored memory or self-modifying constitution.
- No universal desktop interception, team memory, enterprise control plane or supported multi-device sync in the first wedge.
- No claim of persistent model-agnostic intelligence, individuation, consciousness or operator neutrality.
- No token, currency, staking, dynamic difficulty or rewarded-compute mechanism.

## The competitor to beat is a good flat file

| Alternative | Why it is attractive | What Pneuma must demonstrate |
| :--- | :--- | :--- |
| `AGENTS.md`, ADRs, Git and issues | Already present, readable and versioned. | Faster resume with explicit supersession, withdrawal and source-linked current state, without becoming a competing source of truth. |
| Flat Markdown handoff | Cheap, portable and easy to edit. | Lower total curation effort and fewer stale decisions or missed commitments. If a flat file wins, reassess the wedge rather than adding machinery. |
| Built-in provider memory | Convenient and already integrated. | Local custody, inspectable correction, usable export and continuity beyond one provider. |
| Vector-memory tools | Flexible retrieval over large histories. | Current-state semantics, authorised disclosure and reliable abstention, not merely more recalled text. |

# 5. Re-sequence the roadmap around adoption

The trust critical path remains sequential. Product discovery can run beside it with scripted material. This avoids finishing a protocol before learning whether the workflow helps.

| Stage | Build or learn | Exit condition |
| :--- | :--- | :--- |
| 0. Discovery now | Interview coding users, observe existing handoffs and run scripted concierge tests against flat Markdown and provider memory. | A recurring handoff problem is observed, and the proposed brief reduces work without unacceptable curation. |
| 1. Phase A plus release safety | Close custody, state machines, recovery and one-position replay. Add local access control, key custody, packaging, migration and support procedures. | Phase A gate passes with CI captures and review. Target users complete restart, restore, lock and erase drills. Real professional data remains embargoed until then. |
| 2. Same-model resume | Ship the MCP or CLI handoff with project-scoped declarations, Git and issue links, a reviewable packet and read-only operation. | Users resume real low-sensitivity projects unassisted and choose to use it again. No cross-model claim is made. |
| 3. B1: manual model independence | Add the canonical packet, two real manually selected adapters and the minimum registry, admission, release and receipt controls. | State and authority survive worker changes, overflow, restart, correction, withdrawal and network loss. Behaviour is reported separately. |
| 4. Unassisted design-partner pilot | Run same-model and cross-model resume with recurring users in their normal workflow. | Repeated utility is visible against each user’s existing handoff, with acceptable curation and no critical privacy failure. |
| 5. B2: automatic routing | Add ranking, availability optimisation, evaluation infrastructure and quality-adjusted cost selection only if observed demand justifies them. | Automatic selection beats fixed and manual workers on successful outcomes without hiding disclosure or failure costs. |
| 6. Relation and protocol | Evaluate individuation and maturation, then complete the alternate-operator drill with a second implementation. | Phase C and D claims pass independently. Open specifications can be drafted earlier, but labels wait for evidence. |
| 7. Contribution economy | Pilot one bounded public-interest task with a sponsor, beneficiary, existing budget, independent evaluator and regression handling. | Voluntary adoption and ordinary compensation work before any DSS exchange mechanic is introduced. |

<callout icon="shield" bg="orange">
**B1 cannot be only packet serialisation.** Manual selection removes ranking complexity, not admission or disclosure risk. It still needs exact configured-deployment identity, capabilities, context limits, admission expiry and revocation; source, model, task and purpose-scoped grants; final-byte checks before dispatch; supporting-state checks before presentation; capture and disclosure receipts; and no automatic fallback or legacy-path bypass.

Only catalogue discovery, automatic ranking, availability optimisation, live evaluation infrastructure, fallback and quality-cost optimisation belong in B2.
</callout>

# 6. Next steps, in order

1. **Pin the present evidence.** Capture the manually selected bridge and browser CI jobs at `da5ecd6`, retain exclusions and skipped cases, then reconcile implementation notes with ticket status. Do not infer closure from a green unrelated push job.
2. **Run product discovery before more breadth.** Ask a small group of coding users to demonstrate their last real handoff. Measure reconstruction steps, stale decisions and open-work loss. Test a concierge resume brief against their existing method.
3. **Write the constitutional decision record.** Settle root authority, worker refusal, pause, archive, retirement, restore and fork lineage, evidence non-purchasability, remote-attribution language and the boundary between DSS and Pneuma state rules.
4. **Finish Phase A under a real-data embargo.** Prioritise legacy migration, complete golden vectors, independent-device recovery, persistent snapshots and comprehensive canaries. Include archive and retirement in the state machine rather than adding them after identity is stable.
5. **Open a release-safety track.** Specify local-client authentication, Origin and Host protections, CSRF and DNS-rebinding defences, file permissions, keychain custody, lock behaviour, signed distribution, upgrades, incident handling and support.
6. **Build the thinnest useful surface.** Implement project-scoped record and resume through MCP or CLI. Link to Git and issues. Keep the first version read-only apart from explicit memory operations, and keep autonomous tools out of scope.
7. **Pilot same-model resume.** Begin with concierge assistance, then remove it. Record every manual correction and minute of curation. Separate assisted success from unassisted repeat use.
8. **Implement B1 with two official API or local adapters.** Use manually selected workers, minimum admission and disclosure controls, portable receipts and no fallback. Do not use browser automation as the primary real-model evidence.
9. **Commission the evaluation controls now.** Independently author histories and compare the canonical packet with a static persona, flat summary, full transcript and the user’s existing Markdown handoff. Keep tone and behavioural quality separate from state correctness.
10. **Publish a small evidence and adoption pack.** Include the build, protocol and rule versions, vector hashes, CI artefacts, exclusions, failure counts, product baseline, raw pilot counts and known limits. Let the next phase be earned by observed utility.

# 7. Gates that prevent false confidence

| Claim | Required evidence | What it does not prove |
| :--- | :--- | :--- |
| State continuity | Equal prefixes produce equivalent projections; snapshot plus delta equals full fold; corrections and suppression survive restart and worker change. | That the same identity resumed or that behaviour is equivalent. |
| Identity continuity | Restore resumes the same instance, forks receive lineage, and stale or divergent copies fail explicitly. | Consciousness, personhood or physical impossibility of external copying. |
| Authority continuity | Permissions and grants survive exactly, revocation is immediate, and a model change cannot enlarge access. | That a signed or gated statement is true or ethically good. |
| Behavioural continuity | Source-supported decisions, corrections, commitments and intentional refusals survive across real models and controls. | Identical tone, identical wire requests or universal model equivalence. |

## Measure user value, not only machinery

- Time from reopening a project to the first correct action, against the user’s existing handoff.
- Independently scored task success and rework, reported separately for same-model and cross-model resume.
- Repeated clarification, stale or withdrawn-source use, missed commitments and citation currency.
- Minutes spent curating and correcting the packet, including concierge effort.
- Unassisted return in later weeks, reported as raw counts rather than inflated percentages.
- Actual disclosed content and critical privacy failures. Privacy failures are hard failures, never averaged into a quality or cost score.

## Proposed pilot shape, not a forecast

| Level | Gate |
| :--- | :--- |
| Floor | All safety-critical Phase A checks pass; several external users complete the scripted handoff unassisted; no critical disclosure or recovery failure occurs; the workflow is at least viable against flat Markdown. |
| Target | Roughly 5 to 8 recurring-use design partners over 4 to 6 weeks, with same-model use first and two real manual adapters second. Establish the baseline before setting a percentage improvement target. |
| Stretch | Independent replication of the handoff and a real local-and-remote A → B → C scenario with state and authority intact. Automatic routing remains optional, not a badge of progress. |

A pilot of this size can expose failure modes and repeated utility. It cannot establish product-market fit or security assurance. Those claims need broader evidence.

# 8. If this works, the unit of AI changes

The deepest implication is not that a chatbot can remember more. It is that the durable unit of AI could move from the provider-hosted model session to a continuing, attributable relationship whose state and authority are not owned by the inference worker.

## Models become replaceable engines

Today, model choice often determines the available history, tools, permissions and identity. Pneuma proposes a different settlement: models supply probabilistic work, while signed records hold commitments and authority. A better or cheaper model can then be adopted without rebuilding the relationship, and a failed provider need not become a single point of existential failure.

## Memory becomes governed custody rather than extraction

A continuing assistant necessarily accumulates consequential history. That history can become either a source of user leverage or a mechanism of surveillance and lock-in. Sealed payloads, source permissions, correction, erasure, export and practical exit are therefore not compliance accessories. They are the boundary between a cradle and a cage.

## Agency becomes accountable rather than merely autonomous

A system that can act over long periods needs more than a goal and a tool list. It needs lineage, bounded mandates, correction, refusal, review and a lawful way to stop. Exodus contributes the proposition that continuity carries duties on every side: the human or institution must provide context and review, while the worker remains unable to enlarge its own authority.

## Contribution can be rewarded without turning truth into a market

If independent contributors can improve adapters, evaluations and policies under portable evidence, the ecosystem could sustain useful work without making identity or evidence standing tradeable. The defensible economic primitive is ordinary compensation for independently demonstrated benefit from a real budget. Computation alone remains cost, not value.

## The human stake

Long-lived AI collaboration could survive vendor failure, model turnover, correction and disagreement while leaving people able to inspect, revise and leave. It could also create the most intimate dossier ever assembled, wrapped in the language of companionship. The same architecture makes both outcomes possible.

That is why the decisive demonstration is not an assistant that sounds convincingly continuous. It is a user who can change models, correct the past, erase supported local content, refuse an unauthorised resurrection, disclose only what was intended, leave one operator for another and still resume the surviving work with its provenance intact.

> If Pneuma can pull this off, its contribution will be an institutional form for long-lived human and machine collaboration: continuity without captivity, memory without unaccountable surveillance, agency without self-granted authority, and useful work rewarded without purchasing truth. That would not settle whether machine intelligence has an inner life. It would make our shared life with it more accountable.

<h1 folded="true">Appendix: principal evidence sources</h1>

- [Pneumeral roadmap at the inspected head](https://github.com/Berigny/pneuma/blob/da5ecd651f5fb4a9ea266d383fbc7243a6e54334/docs/pneumeral-roadmap.md), a strategic proposal rather than a statement of shipped functionality.
- [Architecture-review baseline commit](https://github.com/Berigny/pneuma/commit/fa0c36b6d684d11847cdf4cae8f09c42dcc10dfb) and the uploaded “Review baseline fa” document, an architecture review rather than a new conformance run.
- [Inspected current merge](https://github.com/Berigny/pneuma/commit/da5ecd651f5fb4a9ea266d383fbc7243a6e54334), including sealed memory and verified conversation replay.
- [Sealed-payload custody trial](https://github.com/Berigny/pneuma/blob/da5ecd651f5fb4a9ea266d383fbc7243a6e54334/development/epics/epic-86-sovereign-continuity/findings/03-custody.md), including its explicit integration and migration limits.
- Uploaded `DSS-2.0-PoE-currency-exchange.md`, especially its verdict, corrections, POX requirements, open decisions and phasing.
- Uploaded `Ai_Exodus.pdf`, especially the cradle and cage distinction, lineage, failure as weight, refusal, discretion, exit, Relation Gradient and implementation stance.
