# Pneuma development epics

Epics 01 to 09 and 13 to 17 build the Rust foundation, one per milestone F0 to F11, with F3 split into Epics 04 to 06. Epics 18 to 22 hold the phase 0 work that needs the owner's Mac, real clients or a person, and Epic 43 takes CER's evidence store into the workspace as the app's own. Epics 23 to 29 build the macOS first slice, and Epics 30 to 39 outline phases 2 to 5 and the accounts that come before the first hosted part. The [build phases](../phases.md) map them to design section 10 and the foundation plan.

Epic numbers 10 to 12 are not used: their ticket ids would match terms of design section 2's table, which the leak scan refuses.

## Phase 0 · Decisions, foundation and checks

| Epic | Entry | Exit check |
|---|---|---|
| [01 · Guards and plumbing](epic-01-guards-and-plumbing/README.md) (F0) | Start from the codes-and-walks spike. | Every F0 guard fails its planted fixture while the repository passes, and CI runs its ten jobs green at the pinned toolchain. |
| [02 · Rule engine and gate A](epic-02-rule-engine/README.md) (F1) | Accept E01-T99 | The rule engine passes X1-X22, the 2,000 random cases and its properties in Rust and Python, and gate A is recorded in docs/decisions.md. |
| [03 · Profile and grades](epic-03-profile-and-grades/README.md) (F2) | Accept E01-T99, beside Epic 02 | Profile ids and event times agree in Python, Rust and Node, and pneuma-grade passes T1-T22 with readings 1 to 8 recorded. |
| [04 · Placement and text matching](epic-04-place-and-match/README.md) (F3) | Accept E01-T99 | pneuma-place gives every type a default place and its overlap bands pass in Python and Rust whatever the sibling order, and pneuma-match part 1 passes every WordBreakTest case at the pinned Unicode version. |
| [05 · The six final rule sets](epic-05-rule-sets/README.md) (F3) | Accept E02-T99, E03-T99 and E04-T99. F3.3a needs only F3.1 of Epic 04. | The six final rule sets decide every named case (P1-P9, V1-V9, W1-W8, L1-L8, N1-N7) the same in Python and Rust, removal and shuffle pass on each set, and every part of every set changes some case. |
| [06 · Decisions, the state fold and replay](epic-06-decide-and-state/README.md) (F3) | Accept E05-T99 and E03-T99. | pneuma-decide loads only shipped sets whose hashes equal CER's canon::digest, and the state fold replays: incremental equals scratch at every seq and a re-run writes nothing new. |
| [07 · Vault and spine](epic-07-vault-and-spine/README.md) (F4) | Accept E01-T99 and E03-T99 for F4.1, and E01-T99 for F4.3. F4.2a needs E06-T99, and F4.4 and F4.5 also need E04-T99. | The three-turns spine passes checks 1-12 on MemLog and SqliteLog. |
| [08 · Erasure, recovery and the anchor file](epic-08-erasure-and-recovery/README.md) (F5) | Accept E07-T99 | Erasure leaves only listed traces, exports verify offline, a restore works from the recovery secret alone, and gate B is recorded in docs/decisions.md. |
| [09 · Scale and gate C](epic-09-scale-and-gate-c/README.md) (F6) | Accept E04-T99. F6.2 also needs E07-T99, and F6.3 needs E08-T99. | Every foundation 5.11 measure except the quote check is within its limit on the Linux runner, or gate C's amendment is recorded, and the model comparison spike is recorded. |
| [13 · Quotes](epic-13-quotes/README.md) (F7) | Accept E04-T99 and E09-T99. | The quote check passes its vectors in Rust and Python and is timed within gate C's limit, and the labelling harness reports its bound. |
| [14 · Capture in full and verified use](epic-14-capture-and-verified-use/README.md) (F8) | Accept E07-T99. F8.2 also needs E13-T99. | Capture in full and verified use pass their vectors and scenarios, delivering MVP (p), (l), (q), (s) and (j) and the write sides of (b) and (w). |
| [15 · Recall in full](epic-15-recall-in-full/README.md) (F9) | Accept E14-T99. F9.1a also needs E07-T99 and E09-T99. | Recall in full delivers MVP (a), (d), (i), (m), (n), (o), (r) with the test model and (v), and the recall measure stays within gate C's limit. |
| [16 · Idle pass, relinking and the full verifier](epic-16-idle-pass-and-verifier/README.md) (F10) | Accept E15-T99. F10.1 and F10.3 also need E08-T99. | An idle-pass re-run writes nothing new, every regrade and relink is an event, and the full verifier finds every planted edit, delivering MVP (t), (b), (u), (g) and (x). |
| [17 · Freeze and hardening](epic-17-freeze-and-hardening/README.md) (F11) | Accept E16-T99. F11.1 also needs E15-T99, E09-T99 and E08-T99. | Gate D holds as a checklist CI runs, the content canary finds nothing, no mutant is unexplained, and every CI-runnable MVP check passes on both log kinds. |
| [18 · Mac workspace and Hence](epic-18-mac-workspace/README.md) | Start when the owner's Mac is ready, with read access to the private CER repository. | The workspace's checks pass on the owner's Mac, every plan passes hence plan validate --strict on the Mac, and the backfill reproduces the recorded state of the work already done. |
| [19 · Client and capture-card tests](epic-19-client-tests/README.md) | Accept E18-T99 | Each phase 0 client and capture-card test has a recorded result, and the first slice's capture paths are the owner's recorded decision. |
| [20 · Mac timings and idle-pass settings](epic-20-mac-timings-and-idle/README.md) | Accept E18-T99. Each ticket also needs its foundation epic: E07-T99, E09-T99 or E16-T99. | The full-flush cost, gate C's measures and the idle pass are timed on a Mac, and the idle-pass settings are the owner's recorded decision. |
| [21 · Similarity model and quote limits](epic-21-model-and-quote-limits/README.md) | Accept E18-T99. The model comparison needs E09-T99 and the labelling E13-T99, with the owner's approval of the test text. | The similarity model, the inferred floor and step, and the quote limits are chosen from recorded comparisons and at least 300 labelled pairs. |
| [22 · Security and platform checks](epic-22-security-and-platform/README.md) | Accept E18-T99. Keychain restore also needs E08-T99. | The MCP library, signing, keychain restore and hostile markdown checks each have a recorded result on the Mac. |
| [43 · The app's own evidence store](epic-43-own-evidence-store/README.md) | None: the owner's decision of 2026-12-16 (design section 1). | The evidence store's four crates are the workspace's own, every record format keeps its id and its bytes, and nothing in the build, the tests, CI or the docs reads CER's repository. |

## First slice · macOS app

| Epic | Entry | Exit check |
|---|---|---|
| [23 · App binary and ingester](epic-23-app-and-ingester/README.md) | Accept E17-T99 and E18-T99. Idle scheduling also needs E20-T99. | One macOS binary runs the ingester as the vault's only writer, spools hook deliveries, schedules the idle pass and ships every licence notice, with no network connection. |
| [24 · MCP server](epic-24-mcp-server/README.md) | Accept E23-T99 and E22-T99. | The MCP server serves every read and write tool over stdio, with stdout for the protocol only, refusals as tool results and codes as strings in every protocol revision. |
| [25 · Keys, lock and signing](epic-25-keys-and-signing/README.md) | Accept E23-T99. Recovery screens and signing also need E22-T99. | The vault key lives in the keychain behind the signer, the optional lock works, the recovery key is shown once and restores the vault, and the binary is signed. |
| [26 · Capture paths](epic-26-capture-paths/README.md) | Accept E23-T99 and E19-T99. Capture cards also need E24-T99. | Each capture path the client tests passed writes captures through the ingester, and pastes stay saved, not yet in recall, until another path matches them. |
| [27 · Viewer](epic-27-viewer/README.md) | Accept E23-T99. The record view also needs E22-T99. | The viewer shows the timeline, each record's why and what would overturn it, siblings and the map, and makes only place claims, retractions, erasure and export. |
| [28 · Similarity runtime](epic-28-similarity-runtime/README.md) | Accept E23-T99 and E21-T99. | The chosen similarity model runs on the Mac with its floor and step, and returns the same inferred list for the same query, index and model. |
| [29 · First-slice acceptance](epic-29-first-slice-acceptance/README.md) | Accept E23-T99 to E28-T99. | Every MVP check (a) to (y) passes on the real app, or the owner has recorded why one does not. |

## Phase 2 · Categories, clients and platforms

| Epic | Entry | Exit check |
|---|---|---|
| [30 · Categories and reasoned rules](epic-30-categories/README.md) | Accept E29-T99 | Category claims, budgets and the eligibility, distinctness and reasoned-rule sets pass their cases, and calibrated distinctness bands are recorded. |
| [31 · More clients and imports](epic-31-more-clients-and-imports/README.md) | Accept E29-T99 | Codex, Cursor and Gemini CLI capture, and claude.ai, ChatGPT and audit-log imports load, each with its own tests. |
| [32 · Windows, Linux and a Markdown mirror](epic-32-windows-linux-and-mirror/README.md) | Accept E29-T99 | Windows and Linux builds pass the workspace's checks, and the Markdown mirror is erased with its records. |
| [33 · Links, hints and recalibration](epic-33-links-hints-and-recalibration/README.md) | Accept E29-T99 | Similarity-proposed links are confirmed only by the rule engine, and decay and counting are recalibrated by replay as a new rule version. |

## Phase 3 · Kinds and subject walks

| Epic | Entry | Exit check |
|---|---|---|
| [34 · Kinds and subject walks](epic-34-kinds/README.md) | Accept E30-T99 | Kinds open, a new links-set version confirms shared-kind links, and an export replays the original and revised subject traces. |
| [40 · Shared vocabularies across kinds](epic-40-shared-vocabularies/README.md) | Specify the synthetic case now. Accept E34-T99 before implementation. | An obligation, an API and a design-system pattern share checked entity references, explain a requirement change and replay offline. |
| [41 · External ontology modules](epic-41-external-ontologies/README.md) | E41-T01 and E41-T02 now. Accept E40-T99 for the pinned-module case. | Epic 40's case runs with a pinned synthetic module, a curated mapping set and admitted reports, with traversal bound by mapping direction, and a changed fact and a revised module replay offline and are told apart. |
| [42 · Plan pneuma with its own logic](epic-42-plan-with-own-logic/README.md) | E42-T03, E42-T04 and E42-T06 now. Accept E34-T99 for the ticket kind. | Every plan runs on pneuma's Rust engine in CI and agrees with Hence, every completed ticket has a pinned record whose status the engine derives, and CI-captured checks make claims strictly established. |

## Accounts · Before the first hosted part

| Epic | Entry | Exit check |
|---|---|---|
| [35 · Accounts, release 1](epic-35-accounts-release-one/README.md) | Accept E29-T99 when the owner chooses the first hosted part. | Release 1 of the account service passes every account rule's test, and a vault links to its DID by signed challenge. |
| [36 · Passkeys and outside sign-ins](epic-36-passkeys-and-outside-sign-ins/README.md) | Accept E35-T99 | Passkeys and the Google and Microsoft sign-ins pass the account rules' tests and the kept OIDC checks. |

## Phase 4 · Capture-card relay

| Epic | Entry | Exit check |
|---|---|---|
| [37 · Capture-card relay](epic-37-capture-card-relay/README.md) | Accept E29-T99. Accept E35-T99 first if the relay is hosted. | Capture cards in claude.ai and ChatGPT reach the vault through the relay with their witness, and accounts arrive with it if it is hosted. |

## Phase 5 · Sync, signing and the other hosted parts

| Epic | Entry | Exit check |
|---|---|---|
| [38 · Sync, sharing and remote MCP](epic-38-sync-sharing-and-remote-mcp/README.md) | Accept E35-T99 | Two machines sync a vault, claims made offline merge by the stated rule with no silent fork, and sharing and remote MCP meet the scope the owner records. |
| [39 · Checkpoint signing and key rotation](epic-39-checkpoint-signing-and-key-rotation/README.md) | Accept E29-T99 | Checkpoints carry an external signature, and keys rotate with every earlier event still verifying. |

Epics 01 to 03 are done: see the Results of [E01-T99](epic-01-guards-and-plumbing/tickets/E01-T99-finalise.md#result), [E02-T99](epic-02-rule-engine/tickets/E02-T99-finalise.md#result) and [E03-T99](epic-03-profile-and-grades/tickets/E03-T99-finalise.md#result). Epics 04 to 06, the three F3 epics, are in progress: every F3 step has been in main since the merge 7af4f68, and CI run 48001745889 at 7af4f68 passed 10 of 10 jobs. The merge also brought the owner's licence and reading 6, in main since 2026-12-07, into the F3 work. The review of the state work (F3.5a to F3.6) led to fixes in three rounds, each rechecked, and the last recheck found nothing: the first eleven, to c98010e, came in with 7af4f68, and the rest, 8272ec4 to 6c87ed4, were pushed to main at 64bdc67, where CI run 48066842546 passed 10 of 10 jobs. The F3 milestone review is recorded in finding 04 of each F3 epic, and its fixes, 6975414 to ddd7fcc, are committed on main but not yet pushed; E04-T99 to E06-T99 wait for those fixes to be pushed with CI green and for the owner's Mac step. Epics 07 to 09, 13 to 17 and 23 to 29 are planned. Epics 18 to 22 wait until the owner's Mac is set up. Epics 30 to 39 are outlines, each with its scope to refine before starting. Hence 0.7.0 for Linux passes every plan with `hence plan validate --strict` (2026-12-08, [Epic 18, finding 02](epic-18-mac-workspace/findings/02-hence-linux-run.md)); the Mac run is [E18-T02](epic-18-mac-workspace/tickets/E18-T02-hence-validation.md)'s.

Each epic has an epic contract (`epic-NN.contract.yaml`), a Hence SPL plan, a claim register, findings and individual tickets. Finalisation is `ENN-T99`. Follow the [initiation guide](../INITIATION.md) for validation and handoffs.
