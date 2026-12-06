# Decisions

The owner's decisions, newest first. [design.md](design.md) is the source of truth; this log records when each decision was made.

## 2026-12-06

- **Name.** Pneuma, for the app and its repository. The profile ids begin `pneuma` and are fixed before the first vault (design section 12).
- **Repository.** A new repository, separate from earlier projects. CER is a dependency at a pinned commit and stays unmodified.
- **Accounts.** The first build has no account (design section 1). Sign-in arrives with the hosted parts: sync, sharing and remote MCP. When it does:
  - A DID is minted in the background as the person's unique identifier, keyed to the sign-in method's stable subject. The person never chooses it.
  - No wallet credentials, and no bindings of a DID that the person controls or delegates.
  - First methods: email and password with a second factor (an authenticator app or a passkey). Later: Google, then a frontier-model sign-in if its terms allow.
- **Codes-and-walks readings.** Items 6, 12 and 13 of the spike's section 7 take their recommended readings as defaults, under the approval of recommended defaults on 2026-12-05: citations cap at 16 and recall refuses "cites at least k" above 16; codes are named `place` and `also-<address>`; a query placed at the core is an unknown place. The owner may change them before the first vault.

### Defaults taken

Recommended defaults from [foundation.md](foundation.md) section 12, taken as the plan's steps reach them under the approval of recommended defaults on 2026-12-05. They are the plan's defaults, not the owner's decisions, and the owner may change any of them. Question 1, the licence, is not taken: it waits for the owner, so the workspace has no licence field yet.

- **Mutation policy** (question 22, for F0.5; its per-crate part is taken at F0.1, where `.cargo/mutants.toml` lands, and the rest at F0.5, where `.github/workflows/mutants.yml` and `tools/hand_mutants.toml` land): cargo-mutants per crate before it lands, every survivor killed or explained in `.cargo/mutants.toml`; nightly over the workspace and `--in-diff` on PRs; a hand list for rule text.
- **Python reference depth** (question 12, for F0.2): section 2.2's table, about 2,800-4,200 lines of standard-library Python in `tools/ref/`, with published data instead of Python for AEAD and word breaks.
- **Vector layout** (question 13, for F0.2): one folder per generator under `spikes/vectors/`, the manifest `tools/vectors.toml`, and the spike's `--check` narrowed to its own top-level files and `dictionaries/`.
- **Rule-engine semantics** (question 6, for F1.1a): team outranking; ambiguity blocking with a readable `undecided`; outranking completed transitively by the engine; no negation and no recursion; no arithmetic beyond comparing a count with a parameter. The contract's readings are in [contracts/reason.md](contracts/reason.md), "Readings".

## 2026-12-05

Design v3 accepted with every recommended default:

- **D1, rule engine.** A small in-process engine of default rules, fixed rules and overturn conditions, with outranking and a why and why-not trace. Rule sets are versioned data; results never depend on rule or fact order (design section 9).
- **D2, model-written records.** Written no higher than Thin. A model's supersession or contradiction stands only on the person's own acts.
- **D3, decay.** DSS's periods and windows as the first rule version, recalibrated later by replaying the log.
- **D4, pastes and capture cards.** An unmatched paste is kept as "saved, not yet in recall" until another capture path matches it.
- **D5, lattice and codes.** Codes are coordinate/0 decimal strings in every layer; shared depth is tested over all 18,278 valid paths.
- **D6, similarity and the idle pass.** The similarity model is chosen in the phase 0 spike; similarity is never evidence.
- **D7, CER.** CER stays unmodified. This vault holds real conversations, which is the app's own departure from CER's stated use.
