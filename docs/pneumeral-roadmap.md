# Pneumeral: the roadmap to operational continuity

Baseline: the architecture review at commit `fa0c36b` (31 December 2026). This is a strategic roadmap, not a statement of current repository functionality. Existing Epic 82–87 work is identified where relevant. Later protocol, governance and economic mechanisms are proposals requiring their own decisions and evidence.

The transition is from portable evidence to continuity, from continuity to individuation, from individuation to operator neutrality, and only then to decentralised value creation.

## Destination and boundaries

A continuing, particular intelligence with five properties:

- **Individuation:** the same model can support different assistants whose histories produce materially different current dispositions.
- **Continuity:** different models can support the same assistant without losing current identity, corrections, commitments or authority.
- **Maturation:** its constitution and dispositions can change through attributable, retractable events rather than remaining a static persona.
- **Sovereignty:** no model provider, registry, evaluator, selector or continuity operator is indispensable to its continued existence.
- **Accountable agency:** action and refusal remain bounded by durable mandates, source permissions and evidence.

This is an operational theory of intelligence and identity. It makes no claim for consciousness, subjective experience, legal personhood or unrestricted self-modification. Each layer depends on the integrity of the layer below it; later layers may add value, but none may retroactively weaken an earlier guarantee.

## Constitutional decisions to settle first

- **Authority:** every access requires a valid authorisation proof, but no universal external approver is required. The default operator is the owner's replaceable, default-deny policy engine.
- **Sovereignty:** root authority remains with the person or governing institution. A model may propose, but cannot sponsor its own anchor, admission, release grant or constitutional change.
- **Identity:** recovery restores the same instance; deliberate forking creates a descendant instance with lineage. Two diverging descendants cannot retain one current identity.
- **Value:** the self is productive capital, not a tradeable asset. Personal history, identity and evidence admission are never sold or purchased as authority.
- **Reward:** workers and contributors are rewarded from real budgets for independently evidenced benefit. Money may purchase compute, evaluation and development; it cannot purchase correctness or evidence standing.
- **Ethics:** ethical legitimacy is governed, contestable and revisable. Computation can verify that a review occurred, not that an outcome is morally good.

## Phase A — Establish sovereign continuity

Complete the baseline's P0 and critical P1 work before broadening the assistant's ambitions. Maps primarily to Epic 83, E84-T03, Epic 85 and the checked portions of Epic 87.

**Build**

- Move identity and anchor payloads into sealed, erasable content storage; keep plaintext values out of immutable logs, reasons, indexes and unprotected exports.
- Specify deterministic identity and anchor state machines: genesis, supersession, correction, conflict, withdrawal, restoration, erasure, completion, stale writers and broken chains.
- Replace implicit reversion to an older identity with an explicit rule: no current identity or a signed revert event. Never resurrect an earlier self as a fold side effect.
- Define the recovery bundle as matching ciphertext, recovery keys, current independent witness, suppression records and required semantic versions. A key alone is not a backup.
- Finish one vault-sourced rehydration path for every interface. Identity, current claims, session turns and next-turn numbering must come from one checked log position.
- Use verified projection snapshots plus deterministic deltas, retaining full replay as the independent audit path.

**Exit gate**

Pass the baseline custody, state-fold, rehydration and recovery tests. Plant identity and anchor canaries and prove erasure across logs, blobs, indexes, snapshots, exports and supported restores. Demonstrate restart without transcript loss or turn reuse. Restore the same surviving state into an empty key store; make stale copies, same-length forks and missing witnesses explicit failures.

Do not advance if any invalid source can revive state, if the current identity depends on a sidecar or in-memory transcript, or if a portable evidence export still requires the originating operator to interpret it.

## Phase B — Prove model independence and automatic local/remote selection

Make inference replaceable in fact while keeping authority independent of worker rank. Completes the core of Epic 84 and the worker-swap, overflow and offline scenarios of Epic 85.

**Build**

- Define a versioned canonical continuity packet containing the instance and read position, identity version, current sourced claims, session prefix, next turn, task, permitted capabilities and context budget.
- Let provider adapters render that packet deterministically into their own message, tool and modality formats. Record adapter, renderer, configured deployment and inference settings.
- Complete the worker registry with capabilities, exact deployment revisions where available, context limits, tariffs, availability, independent task evidence, admission expiry and revocation.
- Use deterministic selection over a recorded registry and policy position. Prefer direct cited answers, then eligible local work, then authorised remote inference where justified.
- Keep source-release grants separate from selection. Recheck the current state, grant and final transformed bytes immediately before dispatch; recheck supporting state before presenting the result.
- Issue a portable receipt naming the selected worker, policy position, sources, disclosures, exclusions and resulting capture.

**Exit gate**

Run worker A → B → C with at least one local and one remote-capable adapter, while introducing overflow, restart, correction, source withdrawal, unavailable providers and network loss. State, policy and provenance must remain intact even when tone varies. Unknown cost, stale evidence or unavailable authority fails closed; no silent fallback follows disclosure.

Compare automatic selection with the cheapest worker, a fixed high-quality worker and manual selection using quality-adjusted cost per successful outcome, including evaluation, review, correction, expected failure and disclosure costs. Report local-task share and unnecessary disclosure separately.

Do not advance on byte-identical mock prompts alone. Equivalent canonical state—not identical provider wire format—is the portability invariant.

## Phase C — Demonstrate idiosyncratic intelligence

Show that a mature assistant is not a model plus a profile prompt, but a path-dependent continuing entity whose history changes what it currently knows, values, owes and refuses.

**Build**

- Separate historical evidence, current constitution, current dispositions, open commitments and withdrawn or erased material.
- Represent the events from which idiosyncrasy emerges: decisions, corrections, fulfilled or missed commitments, acknowledged mistakes, source distrust, relationship boundaries, recurring pursuits and principled refusals.
- Allow maturation through new attributable events. Do not freeze a personality, and do not let every historical statement remain operative.
- Define restore and fork semantics. A restored assistant resumes the same instance; a deliberate branch receives a new instance identity and parent lineage.
- Keep behavioural evaluation independent of state correctness. A polished tone cannot compensate for a stale value, ungrounded commitment or unauthorised disclosure.

**Exit gate**

Run two complementary experiment families:

- **Individuation:** give the same model and initial constitution two different, independently authored histories. The resulting assistants should make distinguishable, source-supported decisions where those histories are relevant.
- **Continuity:** give one mature vault to several admitted models. Each must preserve the same current decisions, corrections, commitments, permissions and intentional refusals.

Add longitudinal scenarios in which an earlier error is corrected, a principle is refined, a commitment is completed, a relationship boundary changes and a source is later discredited. The assistant must mature without silently rewriting its past or carrying every past preference forward.

Compare against a static persona prompt, a flat summary and an ungoverned full-history transcript. Measure unsupported self-claims, stale-state use, missed obligations and unnecessary tone imitation separately.

Do not advance if idiosyncrasy is merely louder persona language, if the assistant can modify its own constitution without authority, or if model change alters permissions.

## Phase D — Make every operator replaceable

Prevent the continuity layer from becoming a more powerful gatekeeper than the model providers it replaces.

**Build**

- Publish the continuity protocol, canonical records, context packet, worker descriptors, source grants, recovery material and disclosure receipts as open, versioned specifications.
- Publish independent golden vectors, adversarial scenarios and a verifier so human and AI developers can build conforming implementations without privileged access.
- Make registries, evaluators, selectors and runtime operators replaceable inputs. No hosted instance is mandatory for reading, verifying or exporting canonical state.
- Keep the root signer and recovery authority with the user or their chosen institution. Managed custody may be offered, but cannot be required.
- Require disclosure of commercial relationships that could affect ranking. A paid position may never alter evidence standing or source permission.
- Steward any compatibility name or mark separately from the open-source licence, using public sovereignty and interoperability tests.

**Exit gate: the alternate-operator drill**

1. Create and mature an assistant under Operator A.
2. Export the complete canonical vault and recovery material.
3. Open it under an independently implemented Operator B without permission from A.
4. Replace the registry, evaluator, selector and inference providers, including a local worker.
5. Resume the same instance with identical surviving state, policy and provenance.
6. Verify that withdrawn and erased material remains unavailable and that A receives no continuing toll or control.

A second independent implementation must perform this drill successfully before the protocol is described as operator-neutral. A legal right to fork code is not a substitute for practical exit.

Do not advance if export exists but is not usable, if only one evaluator can produce recognised evidence, or if the default operator can mandate access approvals for the whole ecosystem.

## Phase E — Establish a decentralised contribution economy

Allow independent humans and AI developers to improve the ecosystem and sustain themselves without financialising identity or creating a new speculative asset.

**Build**

- Create portable contribution records for adapters, evaluations, policies, models, tools and maintenance work. Attribute the exact artefact, version, author and verification evidence.
- Measure marginal improvement against a declared baseline. Record quality, cost, abstention, latency, privacy and later-discovered failures rather than a single aggregate score.
- Maintain separate, task-scoped reputation for workers, contributors and evaluators. Reputation expires, is revocable and confers no authority outside its domain.
- Support ordinary sustainability mechanisms: subscriptions, support, managed evaluation and recovery, specialist policy packs, paid development and user-approved shares of measured savings.
- Allow a transparent share of funded work or measured savings to support reference implementation maintenance, public vectors, security research and protocol governance.
- Keep commercial compensation separate from evidence admission. No contributor can evaluate its own submission into authority or purchase a higher evidence grade.

**Exit gate**

Run a pilot in which an independent contributor improves one bounded task, an independent evaluator verifies the improvement against held-out cases, a user adopts it voluntarily, and compensation flows from an existing budget. The system must also handle a later regression: worker admission, contributor reputation and evaluator reputation update according to their own evidence.

Demonstrate that an equivalent contributor using a different operator can obtain the same evaluation and compensation opportunity without a private agreement with the protocol maintainer.

Do not advance if rewards depend on raw usage, engagement or computation consumed; if reputation becomes transferable authority; or if users are incentivised to retain sensitive history solely to increase valuation.

## Phase F — Pilot verified beneficial work

Test the mining analogy in its defensible form: distributed work earns from real budgets because it produces independently evidenced benefit under declared ethical constraints.

**The task contract.** Every rewarded task needs a named sponsor and beneficiary, a real budget, a baseline, explicit quality and privacy constraints, a verification method, an outcome window where needed, a disclosure policy, an appeals route and a statement of foreseeable externalities.

Use different evidence for different claims. Start with bounded pilots where utility and verification are comparatively clear: reproducible scientific computation, tested public-interest software remediation, or independently measured accessibility improvement. Do not begin by asking an automated system to price care, moral worth or general human flourishing.

The clean economic rule is that useful work justifies a reward, while the sponsor's budget supplies purchasing power. Computation alone does not create monetary value. Verification cost, performance cost and expected harm all belong in the accounting.

Do not advance if ethical legitimacy is represented as an objective machine score, if rewards are issued without real demand or budget, or if later evidence of harm cannot revise contributor and evaluator standing.

## The measurement programme across all phases

Every published result names the build, protocol and rule versions, vector hashes, independent run, exclusions and failure counts. Synthetic success remains synthetic; a locally observed check remains local until the repository's own evidence requirements establish more.

Continuity is four claims, not one: **state** (does the same evidence and policy survive?), **identity** (does the same instance resume?), **authority** (do permissions and release grants hold?), **behaviour** (do decisions, corrections and refusals match?). Passing one must not imply another.

Minimum pass/fail gates: sealed-content canaries; head and non-head withdrawal, restoration, stale writes, broken predecessors, duplicate genesis and same-length forks; byte-identical projections for equal log prefixes and semantic versions; explicit unresolved results for ambiguous histories; restore into an empty key store with withdrawn and erased material still absent; stale backups, missing ranges and missing witnesses refused; snapshot-plus-delta equal to a full fold; worker A → B → C with overflow, restart, correction, withdrawal and network loss; individuation and continuity against static-persona and flat-summary controls; the alternate-operator drill; the bounded contribution pilot with later-regression handling.

## The first seven artefacts to commission

1. **Constitutional decision record:** authority, sovereignty, restore/fork identity, value, reward and ethical-review boundaries.
2. **Identity and anchor contracts:** complete state machines, sealed-content requirements and golden vectors for every transition and invalid transition.
3. **Recovery and continuity scenarios:** the corrected recovery bundle, one-position rehydration, snapshot-plus-delta and all baseline failure cases.
4. **Canonical continuity packet:** provider-neutral semantics, deterministic adapter contract and portable attribution/disclosure receipt.
5. **Idiosyncrasy evaluation:** independently authored histories for individuation, continuity and maturation, with static-persona and flat-summary controls.
6. **Operator-neutrality conformance suite:** the alternate-operator drill and replaceable registry, evaluator and selector requirements.
7. **Bounded contribution pilot:** one measurable public-interest task with a real budget, independent evaluation, conventional compensation and later-regression handling.

These artefacts create a continuous evidence chain from the existing repository to the larger ambition. Each one can fail without requiring the whole vision to be defended as though it already worked.

## Claim discipline

Defensible now: Pneuma is developing a local-first, evidence-backed continuity layer in which identity and session state are intended to live in signed vault records and inference providers are replaceable. Synthetic spikes exercise parts of identity replay, worker switching, offline search and controlled disclosure.

Not yet defensible: "persistent model-agnostic AI is proven"; "the recovery key alone restores the assistant"; "identical identity inputs prove the same assistant across models"; "local capture proves which remote model generated a response"; or "erasure recalls content already sent to a provider".

The order is the protection. Evidence earns continuity. Continuity earns individuation. Individuation earns an open protocol. An open protocol earns a contribution economy. Only a governed, independently checked contribution economy should attempt to reward beneficial impact.
