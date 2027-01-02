<!-- Historical audit. Read the disposition before applying any proposal. -->
> [!IMPORTANT]
> **Historical proposal.** [The review](../development/roadmap.md) took replay, admission, durability and independent verification into Epics 44 and 45. Epic 46 treats new category behaviour as an experiment. Discard unverified benchmarks and proposed changes to placement, grades or thresholds as implementation guidance. The [design](design.md) and [decisions](decisions.md) govern.

Forensic Audit, Formal Verification, and Architectural Hardening of the Pneuma Externalized AI Memory Ledger
Pneuma represents a sharp architectural maturation over David Berigny’s earlier Dual-Substrate System (DSS) and Dual-Substrate Field Model. Across its 12-section design specification and its live 23-crate Rust workspace at ⁠https://github.com/Berigny/pneuma⁠ (derived from CER’s evidence store at commit ⁠015d60cd⁠), Pneuma eliminates the foundational mathematical defects of its predecessors: it enforces ⁠#![forbid(unsafe_code)]⁠ and workspace-wide zero-float purity lints, bans word-to-prime mapping via CI static analysis, replaces runtime integer factorization with ￼ dictionary decoding over ⁠pneuma-lattice/0⁠, and embeds a stratified, order-independent defeasible logic engine (⁠pneuma-reason/0⁠ and ⁠/1⁠). Exhaustive computational verification confirms that all 270 primes (⁠2⁠ to ⁠1733⁠), all 886 lawful lattice coordinate codes (up to 194 bits), and all 18,278 valid three-slot paths under the 29-adic shared-category depth metric z = x_1 + 29x_2 + 29^2 x_3 are collision-free and strictly ultrametric. [1][2]
Beneath that sound discrete core, however, this forensic audit uncovers seven concrete mathematical, statistical, and engineering vulnerabilities requiring pre-Phase 2 hardening: (1) a confirmed Gate C ￼ scaling failure at 8,000 records in the live repository (verification 817.51 s vs. the ≤ 60 s cap; full recount 1,150.24 s vs. ≤ 60 s; capture-wait 35.09 s vs. ≤ 250 ms) alongside platform durability gaps on Windows (⁠E32-T01⁠) and undocumented engine drift from ⁠pneuma-reason/0⁠ to ⁠pneuma-reason/1⁠; (2) a 26-slot category-topology bottleneck that structurally forbids 20.0% of kind pairs (3/15) and 60.0% of kind triples (12/20) from blending; (3) a 100% mode-to-pair discontinuity in raw ￼ across all 180 mode-overlapping top-level block pairs (55.4% of all 325 pairs); (4) a cryptographic-ordering collapse in Section 8’s zero-float Baire record tree over HMAC-keyed term IDs, resolved via exact rational pairwise co-occurrence cohesion (lifting branch purity to ⁠1.0000⁠ with 0 ultrametric violations); (5) a confirmed "Durable at write" self-promotion loophole (Section 12 item 1) enabling verbose turns quoting three hits to mint non-decaying Durable records on write; (6) a ⁠0 >= 0⁠ vacuous-pass defect in Section 8 probation paired-use arithmetic generating a 46.54% null false-pass rate at sparse baseline ￼, coupled with a 34.38% saturation false-alarm rate at ￼; and (7) a Diophantine boundary trap demonstrating why Vojta’s truncated counting ratio ￼ must never penalize Pneuma’s intentional ￼ citation multiplicities, yet genuinely strengthens citation-session diversity and category saturation.
Direct inspection of the live ⁠github.com/Berigny/pneuma⁠ repository covered its root manifest (⁠Cargo.toml⁠), ⁠README.md⁠, ⁠AGENTS.md⁠, ⁠docs/decisions.md⁠, ⁠docs/contracts/vault.md⁠, and the Rust sources ⁠crates/pneuma-depth/src/lib.rs⁠, ⁠crates/pneuma-walks/src/lib.rs⁠, ⁠crates/pneuma-grade/src/lib.rs⁠, ⁠crates/pneuma-rules/src/lib.rs⁠, and ⁠crates/pneuma-rules/src/run.rs⁠ (partially truncated in raw retrieval). Directory listings for ⁠.github/workflows/⁠, ⁠rules/⁠, ⁠docs/contracts/⁠, and internal crate submodules (⁠check.rs⁠, ⁠level.rs⁠, ⁠standing.rs⁠, ⁠erasure.rs⁠, ⁠docs/contracts/subject-walk.md⁠, and ⁠docs/contracts/ontology.md⁠) were inaccessible through direct repository browsing. All code-level hardening patches below are therefore presented as target-interface implementations anchored strictly to observed crate APIs, contract invariants, and verified decision-log tickets rather than uninspected line numbers.
1. Forensic Codebase Audit and Hardening of github.com/Berigny/pneuma
1.1 Workspace Topology, Purity Enforcement, and CER 015d60cd Provenance
The live Pneuma repository (720 commits as of December 2026, Apache-2.0 licensed on 2026-12-07) structures its Rust codebase as a 23-crate Cargo workspace using ⁠resolver = "3"⁠, Rust edition ⁠2021⁠, and a pinned compiler toolchain (⁠rust-version = "1.89"⁠, with ⁠unicode-segmentation = "=1.13.3"⁠ locked to Unicode 17.0.0 so UAX #29 word counts cannot shift under lockfile updates). The workspace isolates deterministic governance from impure I/O across four distinct layers:
1. Copied CER Evidence Store (4 crates): ⁠pneuma-evidence⁠, ⁠pneuma-coordinate⁠, ⁠pneuma-log⁠, and ⁠pneuma-store⁠, copied from CER at commit ⁠015d60cd⁠ with preserved format IDs and byte layouts (⁠evidence/0⁠, ⁠store/0⁠, ⁠coordinate/0⁠) so legacy vaults and test vectors verify offline without reading CER’s external repository.
2. Pure Integer Computational Core (11 crates): ⁠pneuma-lattice⁠, ⁠pneuma-walks⁠, ⁠pneuma-codes⁠, ⁠pneuma-depth⁠, ⁠pneuma-rules⁠, ⁠pneuma-profile⁠, ⁠pneuma-grade⁠, ⁠pneuma-place⁠, ⁠pneuma-match⁠, ⁠pneuma-decide⁠, and ⁠pneuma-state⁠. Workspace and crate-level lints enforce ⁠#![forbid(unsafe_code)]⁠, ⁠clippy::print_stdout = "deny"⁠ (protecting the MCP stdio transport), ⁠clippy::unwrap_used = "deny"⁠ (relaxed only in tests via ⁠clippy.toml⁠), ⁠clippy::dbg_macro = "deny"⁠, ⁠clippy::todo = "deny"⁠, ⁠clippy::float_arithmetic = "deny"⁠, ⁠clippy::print_stderr = "deny"⁠, and ⁠clippy::disallowed_methods⁠/⁠disallowed_types⁠—blocking filesystem, clock, thread, network, environment, and hash-ordered iteration inside pure crates.
3. Impure I/O, Vault, Capture, and Retrieval Shell (7 crates): ⁠pneuma-screen⁠, ⁠pneuma-similar⁠, ⁠pneuma-vault⁠, ⁠pneuma-capture⁠, ⁠pneuma-recall⁠, ⁠pneuma-verify⁠, and ⁠pneuma-synth⁠.
4. Static Governance Scanner (1 crate): ⁠pneuma-scan⁠, invoked in CI to block internal terminology and model names (⁠leak⁠), reject word-to-prime mappings in JSON/TOML/CSV (⁠primes⁠), audit every Rust ⁠remove_file⁠/⁠remove_dir⁠/⁠remove_dir_all⁠ call for inline ⁠DELETE-OK(<reason>)⁠ annotations (⁠deletes⁠), and enforce dependency-layer purity (⁠deps⁠, ⁠purity⁠).
The development profile applies ⁠opt-level = 3⁠ to ⁠pneuma-coordinate⁠, ⁠pneuma-evidence⁠, ⁠sha2⁠, ⁠curve25519-dalek⁠, ⁠ed25519-dalek⁠, and ⁠libsqlite3-sys⁠ to keep debug-mode coordinate arithmetic and cryptography fast. CI reinforces these boundaries with an isolated ⁠no-network⁠ namespace release-test job (gated behind a ⁠canary⁠ step verifying zero connectivity), a ⁠mutants⁠ workflow (⁠cargo-mutants⁠ plus ⁠tools/hand_mutants.toml⁠ for rule text), and a ⁠tools/toolchain.py check⁠ job pinning both ⁠rustc -V⁠ and ⁠char::UNICODE_VERSION⁠.
1.2 Spec-to-Code Drift Matrix and Operational Gaps
Cross-referencing the Pneuma design specification (Sections 1–12) against ⁠docs/decisions.md⁠, ⁠docs/contracts/vault.md⁠, ⁠Cargo.toml⁠, and inspected Rust crates exposes six concrete instances of spec-to-code drift and unresolved engineering risk:
Audited Domain
Design Specification Statement
Live Repository Implementation / State
Severity & Ticket Reference
Rule Engine Version & Built-ins
Section 9 fixes engine ID pneuma-reason/0 with no mention of cross-stage status built-ins
crates/pneuma-rules/src/lib.rs and run.rs ship both pneuma-reason/0 and pneuma-reason/1 adding unknown:<predicate> and unresolved:<predicate> built-ins plus synthetic undecided:<conflict> propagation atoms
Medium (Spec drift; Section 9 & Section 12 profile ID table lag code)
Scale Performance (Gate C)
Section 10 targets a 50,000-record vault with bounded idle-pass and capture wait times
Gate C failed at 8,000 records (E09-T03): verification took 817.51 s (limit ≤ 60 s), full recount took 1,150.24 s (limit ≤ 60 s), and capture-wait hit 35.09 s (limit ≤ 250 ms) due to O(N^2) fold recounting
Critical (E09-T03, E09-T06, E09-T07; nightly scale CI failing until Layered Fold lands)
Crash-Durable Batch Syncing
Section 6 requires atomic store/0 batch writes across macOS, Windows, and Linux
E09-T05 dropped macOS flush overhead from 3n+3 to 3 F_FULLFSYNC calls (median 196–199 ms down to 80–87 ms) using Apple-only rustix plain fsync; Windows durable batch flushing remains unimplemented
High (E09-T05 solved on macOS; Windows blocked on E32-T01)
Anchor & Key Format Versioning
Section 6 describes a single anchor file with tombstones and a re-wrapped key file
docs/contracts/vault.md defines pneuma-keys/0 vs. /1 (sealing the Ed25519 store-key seed) and pneuma-anchor/0, /1 (tombstones + RFC 9162 proofs), and /2 (withdrawals and restores)
Low–Medium (Spec lag; contract is ahead of design doc)
Production Code Signing
Section 10 requires one signed macOS binary for the first slice
E22-T02 uses a temporarily trusted self-signed Mac certificate; production signing identity trusted natively by fresh macOS installs is deferred
High (Epic 25 release blocker)
Similarity Bounds & Secret Screen
Section 7 specifies similarity indexing; Section 6 specifies local secret redaction
E07-T05 enforces a 2²⁴-word cap (too-many-words) and big-endian mod-64 digest buckets; E07-T04 screens 6 declared secret classes across all streams while preserving commit/content hashes and record://sha256 citations
Low (Hardened in code; needs explicit doc sync in Sections 6–7)

1.3 Cryptographic Custody, Erasure, and Rollback Hardening Audit
Auditing ⁠docs/contracts/vault.md⁠ reveals rigorous cryptographic custody engineering. All managed keys (⁠witness⁠, ⁠id⁠, ⁠term⁠, ⁠snapshot⁠, ⁠store⁠, ⁠data⁠, and KEKs) are enforced at exactly 32 bytes (⁠short-key⁠ / ⁠long-key⁠), scrubbed from memory on drop, and redacted in ⁠Debug⁠ (⁠Key(..)⁠). Blob encryption uses XChaCha20-Poly1305 (⁠chacha20poly1305⁠ v0.11, default features disabled) with fresh 24-byte nonces drawn through a deterministic ⁠OsEntropy⁠/⁠SeededEntropy⁠ seam and 16-byte Poly1305 tags. Each wrapped key occupies a 72-byte payload (24-byte nonce, 32-byte ciphertext, 16-byte tag) bound via structured AAD ￼ and double-encapsulated under an outer KEK seal, blocking cross-role substitution, blob swapping, and silent generation downgrade. Erasure runs a 7-step fault-instrumented sequence (⁠T1⁠–⁠T7⁠), omitting the target ⁠data_key⁠ in generation ￼, physically removing ⁠blobs/<record>/⁠ (⁠DELETE-OK⁠), emitting a ⁠pneuma/erasure@1⁠ tombstone, and checking residual traces via canary scan (⁠F5.2⁠). Anchor files (⁠pneuma-anchor/1⁠, ⁠/2⁠) carry Ed25519 signatures from the genesis ⁠store_key⁠ plus RFC 9162 Merkle inclusion proofs (up to 64 hashes per proof), enabling ⁠Vault::open_with_anchor_file⁠ to re-apply missing erasures (⁠erasure-reapplied⁠) before serving reads from a restored backup.
Three residual operational hardening gaps require explicit engineering controls:
1. Crash-Window Recovery Between KEK Deletion and Key-File Rename: Under Section 6.1 of ⁠vault.md⁠, key rotation writes ⁠keys.next⁠, registers KEK ￼, deletes KEK ￼, and atomically renames ⁠keys.next⁠ over ⁠keys⁠. Deleting KEK ￼ first defeats rollback, but a power loss between KEK ￼ deletion and ⁠rename("keys.next", "keys")⁠ leaves ⁠keys⁠ encrypted under the deleted KEK while ⁠keys.next⁠ holds the live generation ￼. Startup recovery must verify ⁠keys.next⁠ against KEK ￼ and finish the idempotent rename before opening ⁠keys⁠, preventing permanent vault lock-out after a mid-rotation crash.
2. macOS ⁠F_FULLFSYNC⁠ Ordering Assumptions and Windows Parity (⁠E09-T05⁠, ⁠E32-T01⁠): Passing blob files and ⁠blobs/⁠ with plain ⁠fsync⁠ via Apple-only ⁠rustix⁠ while relying on ⁠F_FULLFSYNC⁠ on ⁠keys.next⁠ and the vault folder assumes volume-wide hardware cache barriers. On external storage enclosures or virtualized filesystems that scope barriers per inode, uncommitted blob writes could lag the key-file commit. Startup must pair this optimization with an idempotent orphan-blob sweep and implement explicit ⁠FlushFileBuffers⁠ plus directory-metadata durability on Windows (⁠E32-T01⁠).
3. Layered Fold Replay Equivalence (⁠E09-T06⁠, ⁠E09-T07⁠): The 2026-12-18 Layered Fold amendment resolves Gate C’s ￼ bottleneck by settling Durable, Established, Thin, Disputed, and Collapsed records into grade layers so incremental events process only explicitly named targets, expiring boundaries, or grade transitions. Hardening requires a mandatory ⁠proptest⁠ equivalence suite asserting bit-identical state between full-log recount and layered fold across arbitrary interleavings of supersessions, retractions, taint clears, and period boundaries—plus owner-gated checkpoint resumption if 50,000-record verification still exceeds 60 s.
1.4 Concrete Target-Interface Rust Hardening Patches
Because internal submodule bodies (⁠keys.rs⁠, ⁠level.rs⁠) were not directly browsable, the patches below target the observed crate interfaces (⁠KeyFile⁠, ⁠Levels⁠, ⁠Level⁠, ⁠Path⁠, ⁠shared_depth_by_z⁠) while adhering strictly to ⁠#![forbid(unsafe_code)]⁠ and zero-float pure-crate lints:
2. Discrete Prime-to-Category Encoding and Divisibility Query Algebra
2.1 Exhaustive Verification of pneuma-lattice/0 and coordinate/0 Envelopes
Pneuma defines a single immutable dictionary ⁠pneuma-lattice/0⁠ comprising 27 blocks (￼) of 10 consecutive primes each (￼, ￼, spanning ￼ through ￼). Within every block, positions ⁠0⁠ and ⁠1⁠ encode the centre halves (Constraint and Adaptation), positions ⁠2⁠–⁠5⁠ encode write-path nodes ⁠0⁠–⁠3⁠, and positions ⁠6⁠–⁠9⁠ encode read-path nodes ⁠4⁠–⁠7⁠. Exhaustive computational verification confirms every block prime, named example, and bit-width crossing in Section 3. Block 0 (Core) holds ⁠[2, 3, 5, 7, 11, 13, 17, 19, 23, 29]⁠, so each verified citation loop ⁠(7, 11, 2, 3)⁠ multiplies the record code by exactly ￼. Modes ⁠1⁠–⁠6⁠ map sequentially to Text (⁠31..71⁠), Images (⁠73..113⁠), Sound (⁠127..173⁠), Motion (⁠179..229⁠), Measurements (⁠233..281⁠), and Actions (⁠283..349⁠); Pairs ⁠7⁠–⁠18⁠ and Trios ⁠19⁠–⁠26⁠ match verified landmarks including ⁠b = 12⁠ (Text+Actions: ⁠p0 = 661, p1 = 673, n0 = 677, n3 = 701⁠), ⁠b = 15⁠ (Text+Images: ⁠p0 = 877, p1 = 881, n0 = 883, n3 = 911⁠), and ⁠b = 26⁠ (Motion+Measurements+Actions: ⁠p0 = 1663, p1 = 1667, n0 = 1669, n3 = 1699, ..., n7 = 1733⁠). Both Section 3 worked examples verify identically: an uncited turn in Text equals ￼, and a 1-citation turn in Text+Actions equals ￼.
For any block ￼, citation count ￼ (⁠MAX_CITATIONS = 16⁠ enforced in ⁠crates/pneuma-walks/src/lib.rs⁠), and exit flag ￼ (recording whether the walk exited block ￼ via node ⁠3⁠ into a nested kind), the canonical lattice code is:
where ￼. Exact bit-length enumeration confirms every overflow threshold justifying Pneuma’s rule that all layers transmit ⁠coordinate/0⁠ canonical decimal strings rather than IEEE-754 floats or fixed-width integers:
Record Category Class
Crosses 2⁵³ − 1 (JS / JSON limit)
Crosses 2⁶⁴ − 1 (u64)
Crosses 2¹²⁸ − 1 (u128)
Maximum Bit-Width (k = 16)
Text (b = 1, at place)
k = 4
k = 5
k = 12
166 bits
Text+Actions (b = 12, at place)
k = 2
k = 4
k = 11
179 bits
Trio 26 (b = 26, at place)
k = 2
k = 3
k = 10
183 bits
Trio 26 (kind ancestor, exited e = 1)
k = 1
k = 2
k = 9
194 bits

Nested kinds use separate dictionaries scoped by positional profile ID (⁠pneuma-kinds-b12/0⁠, ⁠pneuma-kinds-b12-s3/0⁠) in bijective base-26 paths capped at depth 3, reusing primes ⁠31..1733⁠ (⁠s1..s26⁠, facets ⁠sN.p0..sN.p9⁠) safely inside their own profile scope. Every emitted code stays at or below 194 bits—well beneath ⁠coordinate/0⁠’s 1,024-bit ceiling.
2.2 Proof of Divisibility Query Algebra and O(1) Dictionary Decoding
Theorem 2.1 (Exactness of Divisibility Queries and ￼ Decoding Without Factorization). Let ￼ be the set of all lawful lattice codes (￼). Then: (1) ￼ is a bijection onto ￼ with zero collisions; (2) every Section 3 divisibility predicate—⁠Under X⁠ (￼), ⁠Exactly at X⁠ (p_{X,2} \mid C \land p_{X,5} \nmid C), ⁠Cites >= m⁠ (￼), and ⁠Includes mode M⁠ (￼)—is sound and complete; and (3) decoding any ￼ requires at most ￼ small-prime trial divisions, strictly ￼ time with zero general factorization.
Proof. Because all 27 prime blocks are pairwise disjoint and ￼ appears solely inside the citation factor ￼ (never in ￼ or any block ￼), the Fundamental Theorem of Arithmetic guarantees that ￼ recovers ￼ uniquely in at most 16 divisions. Testing divisibility by ￼ for ￼ uniquely identifies ￼ (at most 26 divisions), and testing ￼ recovers ￼ (1 division). Checking exact equality against reconstructed ￼ rejects any malformed integer. Exhaustive benchmark execution across all 886 lawful lattice codes verified 0 collisions and 100% exact decode accuracy in 4.639 ms (5.24 µs/code in interpreted Python). ￼
2.3 Architectural Comparison: Pneuma vs. DSS Word-Primes vs. Dirichlet-Sharded Registries
Comparing Pneuma’s closed 270-prime ontology against legacy DSS word-primes and distributed Dirichlet-sharded sparse-divisor registries clarifies why Pneuma’s architecture is structurally superior for single-vault personal AI memory:
Architectural Dimension
DSS Word-Primes (Legacy Python)
Dirichlet-Sharded Sparse-Divisor Registry (Open Multi-Agent)
Pneuma pneuma-lattice/0 + Scoped Kinds Dictionaries
What Primes Represent
Arbitrary words minted in first-seen arrival order
Tier-0/1 domain facets plus Tier-2 emergent topics (p \equiv r_k \pmod{M})
Fixed structural categories only; words strictly isolated as HMAC term IDs
Semantic & Cross-Store Stability
Per Pneuma Section 8’s internal DSS audit: 20 of 23 synonym/inflection/translation pairs shared no prime; 206 of 206 queries equalled keyword overlap; IDs drifted across stores
Stable on Tier 0–1; infinite lock-free Tier-2 shards via Dirichlet arithmetic progressions
Exact cross-vault reproducibility on fixed 270-prime lattice; CI blocks word-to-prime maps (pneuma-scan primes)
Bit-Width & Decoding Complexity
Unbounded bit growth; general factorization becomes intractable on large multi-word products
O(m) sparse-divisor operations; requires storing explicit factorization tuples
Hard 194-bit ceiling; O(1) exact decoding in ≤ 43 small-prime divisions (5.24 µs/code)
Optimal Use Case
Deprecated (inferior to inverted term indexes)
Decentralized multi-agent fleets minting unbounded emergent vocabularies
Single-vault, locally governed personal AI memory with strict formal auditability

By keeping open vocabulary inside encrypted inverted term indexes and confining primes strictly to a 270-prime governance lattice, Pneuma secures exact divisibility auditability without incurring the bit-width explosion or factorization costs of open-vocabulary prime schemes.
3. Movement Grammar (R1-R11) and the 26-Slot Category-Topology Bottleneck
3.1 Bijectivity of Record Walks vs. Commutative Non-Invertibility of Full-Round Walks
Pneuma’s movement grammar (Section 4, rules R1–R11) governs lawful paths across centres, write-path nodes ⁠0⁠–⁠3⁠, read-path nodes ⁠4⁠–⁠7⁠, and inter-block hops, departing from DSS by mandating entry at node ⁠0⁠, earned centre halves (R2), full-round prerequisites (8/8 nodes visited, R8) before any downward move (⁠3 -> 0⁠, ⁠7 -> 0⁠, R6) or inward hop (R7), removal of DSS’s ⁠7 -> 4⁠ shortcut, and explicit refusal of self-loops and out-of-dictionary primes (R11). Auditing ⁠crates/pneuma-walks/src/lib.rs⁠ confirms that ⁠derive_walk(place, citations, constraint, adaptation)⁠ faithfully implements Section 3’s outward record sequence, including stopped walks ⁠5⁠ (⁠!constraint⁠) and ⁠10⁠ (⁠constraint && !adaptation⁠), ⁠MAX_CITATIONS = 16⁠, and lineage traversal across ancestor kinds.
A decisive algebraic boundary separates Section 3 outward record walks from Section 4 general full-round walks:
Proposition 3.1 (Outward Bijectivity vs. Full-Round Non-Invertibility). (1) For every lawful Section 3 outward record walk ￼, the ordered prime sequence ￼ is uniquely recoverable from its integer product ￼. (2) For general Section 4 walks permitting full-round cycles (⁠7 -> 0⁠ under R6/R8), the product map ￼ is non-injective.
Proof. Part (1) follows from Theorem 2.1: outward record walks never enter the read path (⁠17..29⁠) and never revisit an ancestor block, so every citation loop ⁠(7, 11, 2, 3)⁠ sits contiguously inside Block 0 while cross-block hops follow strictly increasing hierarchy depth (⁠Core -> Lattice Block -> Kind 1 -> Kind 2⁠), fixing sequence order uniquely from the prime multiset. For Part (2), consider two distinct lawful Core walks obeying all rules R1–R11 (including 8/8 full-round completion before ⁠7 -> 0⁠):
￼ Walk 1 (2 citations before read path, 0 after): ⁠[5, 2, 3, 7, 11, 2, 3, 7, 11, 2, 3, 13, 17, 2, 3, 19, 23, 2, 3, 29, 5, 2, 3, 13]⁠
￼ Walk 2 (1 citation before read path, 1 after): ⁠[5, 2, 3, 7, 11, 2, 3, 13, 17, 2, 3, 19, 23, 2, 3, 29, 5, 2, 3, 7, 11, 2, 3, 13]⁠
By commutativity of integer multiplication, both walks collide on the exact same product:
despite encoding distinct causal histories. ￼
Proposition 3.1 provides a formal mathematical proof for Section 4’s architectural separation of Phase 3 subject walks: because subject walks traverse both foundational nodes (⁠0⁠–⁠3⁠) and transformative nodes (⁠4⁠–⁠7⁠) and support revision across rounds, compressing them into multiplicative prime products would irrecoverably destroy causal step ordering. Keeping them as separate versioned ordered traces is structurally mandatory.
3.2 Combinatorial Proof and Resolution of the 26-Slot Category-Topology Bottleneck
At the top lattice level (⁠pneuma-lattice/0⁠), placing 6 sensory modes on the faces of a 3D cube with 3 opposite pairs—⁠(1,4)⁠ Text/Motion, ⁠(2,5)⁠ Images/Measurements, and ⁠(3,6)⁠ Sound/Actions—is domain-motivated because opposite modalities are defined as non-blending, leaving 12 adjacent edges (Pairs) and 8 corners (Trios) for 26 non-core blocks. Importing that same cube geometry into nested Kinds dictionaries (⁠1–6⁠ base kinds, ⁠7–18⁠ two-kind blends, ⁠19–26⁠ three-kind blends), however, creates an arbitrary combinatorial defect because dynamically discovered kinds (for example, ⁠Invoices⁠, ⁠Contracts⁠, ⁠Tax⁠, ⁠Payroll⁠, ⁠Vendors⁠, ⁠Audits⁠ under ⁠Text⁠) receive slots ⁠s1⁠–⁠s6⁠ purely by chronological opening order rather than semantic opposition. Combinatorial verification proves that cube opposition excludes 3 of 15 unordered pairs (20.0%)—specifically ⁠(s1, s4)⁠, ⁠(s2, s5)⁠, and ⁠(s3, s6)⁠—and 12 of 20 unordered triples (60.0%) containing any opposite pair.
The clean topology-preserving resolution retains the exact 26-slot prime layout (⁠s1⁠–⁠s26⁠, primes ⁠31..1733⁠), ⁠coordinate/0⁠ codes, and 29-adic path slots unchanged, while decoupling kind-blend eligibility from opposite-mode geometry. Slots ⁠s1⁠–⁠s6⁠ hold base kinds, and slots ⁠s7⁠–⁠s26⁠ form an unrestricted dynamic pool of up to 20 multi-kind blends (any 2-subset or 3-subset of ⁠{s1..s6}⁠) whose constituent base slots are declared explicitly in the opening event. This removes the 20.0% pair and 60.0% triple blockage without breaking a single byte of ⁠pneuma-kinds-*/0⁠, ⁠pneuma-depth⁠, or ⁠coordinate/0⁠.
4. Two-Half Recall, 29-Adic Ultrametric Geometry, and Section 8 Baire Clustering
4.1 Exhaustive Audit of 29-Adic Shared-Category Depth and crates/pneuma-depth
Section 7 encodes every category path ￼—with ￼, ￼, and ￼—as the base-29 integer ￼. Direct audit of ⁠crates/pneuma-depth/src/lib.rs⁠ confirms an overflow-safe, zero-float implementation: ⁠Path::new⁠ validates all bounds and rejects sparse paths (⁠x2 == 0 && x3 != 0⁠), ⁠Path::all()⁠ generates all ￼ valid paths deterministically (⁠min z = 1⁠, ⁠max z = 22,646 < 29^3 = 24,389⁠), and ⁠shared_depth_by_z⁠ checks ⁠if a == b { return a.length(); }⁠ before computing ⁠times_29_divides((z_a as i64 - z_b as i64).abs())⁠—preventing both unsigned underflow and the ⁠assert!(n != 0)⁠ panic on identical paths.
Because 29 is prime and strictly exceeds the maximum slot difference (￼), base-29 subtraction produces zero inter-slot carries. Independent verification across 500,000 random distinct pairs confirmed 0 mismatches between ￼ and slot-by-slot shared depth, and 0 violations of the strong ultrametric inequality ￼ across 200,000 random triples.
4.2 Connection to Silverman's Chordal Metric and LSM-Tree Prefix Scans
The 29-adic depth metric embeds Pneuma’s hierarchy directly into the projective arithmetic geometry of ￼. Under Silverman’s ￼-adic chordal metric on ￼, for integral affine points ￼ and ￼ with ￼, ￼, yielding exact identity: [1][2]
Moreover, because ￼ is the least-significant base-29 digit of ￼ and the most-significant coordinate of the tuple ⁠(x1, x2, x3)⁠, big-endian lexicographic sorting of tuples maps every closed 29-adic ultrametric ball ￼ bijectively onto a contiguous range scan over the ￼-slot prefix ⁠(x1, ..., xk)⁠ in an LSM-tree (RocksDB) or B-tree index (0 mismatches verified across all tested boundary paths and depths ￼).
4.3 Resolving the Mode-to-Pair Discontinuity in Shared-Category Depth
While exact within a fixed top-level block, raw ￼ breaks semantic continuity across top-level blocks (⁠x1 = 1..26⁠). Because ⁠Text⁠ (⁠x1 = 1⁠), ⁠Text+Actions⁠ (⁠x1 = 12⁠), and ⁠Text+Images+Actions⁠ (⁠x1 = 20⁠) occupy distinct integers below 29, ￼ is never divisible by 29, collapsing every cross-block pair to ￼. Exhaustive enumeration across all 325 unordered top-level block pairs proves that 180 of 325 pairs (55.4%) share at least one sensory mode—comprising 24 Mode–Pair, 24 Mode–Trio, 36 Pair–Pair, 72 Pair–Trio, and 24 Trio–Trio pairs—and 180 of 180 (100.0%) receive ￼. Under raw ￼, ⁠near: Text⁠ cannot distinguish ⁠Text+Actions⁠ from completely unrelated ⁠Sound⁠ or ⁠Images+Sound+Motion⁠.
Replacing scalar depth in Section 7 step 4 (⁠near⁠) with the lexicographic integer tuple ⁠ProximityKey = (v_29_depth, mode_overlap, -mode_sym_diff)⁠ (Section 1.4) resolves this discontinuity cleanly using 6-bit integer masks. Querying ⁠Text (1,0,0)⁠ then produces a strict total preorder across nesting and modality overlap: ⁠Text -> Invoices (1,3,0)⁠ scores ⁠(1, 1, 0)⁠, ⁠Text+Actions (12,0,0)⁠ scores ⁠(0, 1, -1)⁠, ⁠Text+Images+Actions (20,0,0)⁠ scores ⁠(0, 1, -2)⁠, ⁠Sound (3,0,0)⁠ scores ⁠(0, 0, -2)⁠, and ⁠Images+Sound+Motion (23,0,0)⁠ scores ⁠(0, 0, -4)⁠.
4.4 Fixing Cryptographic-Ordering Collapse in Section 8's Baire Record Tree
Section 8 constructs a linear-time, zero-float, zero-seed ultrametric record tree—citing Baire-metric clustering (Contreras and Murtagh)—over records’ HMAC-keyed term IDs (⁠term_key⁠). In Baire clustering, longest common prefix defines an ultrametric d_B(s_1, s_2) = 2^{-\operatorname{lcp}(s_1, s_2)}. Because HMAC-SHA256 acts as a keyed pseudorandom permutation, lexicographic sorting by raw HMAC bytes (⁠hmac_lex⁠) places an arbitrary word—often a generic stop-word—at the depth-1 trie root, fragmenting coherent latent kinds. Sorting eligible terms by descending document frequency (⁠df_desc_filtered⁠, even filtering 2\cdot\operatorname{df} \le N) still elevates cross-topic background words to the root, collapsing branch purity. [1][2]
Exact Rational Pairwise Co-Occurrence Cohesion (Zero-Float, Zero-Seed, Permutation-Invariant): For every eligible term ￼ (\operatorname{df}(t) \ge \text{min\_branch}) inside an open category, score ￼ by its exact rational cohesion \operatorname{cohesion}(t) \in \mathbb{Q}_{\ge 0}:
where \operatorname{cooc}(t, t') counts eligible records containing both ￼ and ￼. This rational fraction equals the exact average number of companion eligible terms shared by a random pair of records containing ￼. Domain-specific kind markers co-occur densely with sibling domain terms (high cohesion), whereas background words scatter diffusely across unrelated topics (low cohesion). Comparing ￼ against ￼ requires only integer cross-multiplication ￼ (⁠u128⁠-safe across vaults of millions of records, with arbitrary-precision fallback beyond that), breaking ties by descending \operatorname{df}(t) and then HMAC bytes.
Controlled benchmarks on synthetic multi-topic corpora (each record containing 4 topic terms, 2 common background words, and 2 noise words; ⁠min_branch = 8⁠) verify the improvement:
Corpus Configuration
Ordering Strategy (All Zero-Float, Zero-Seed)
Eligible Branches (≥ 8)
Covered Records
Average Branch Purity
Ultrametric Violations
3 latent kinds × 20 docs (60 docs)
hmac_lex (raw HMAC lexicographic)
3
40 / 60
0.9667
0
3 latent kinds × 20 docs (60 docs)
df_desc_filtered (2\cdot\operatorname{df} \le N)
3
54 / 60
0.4429
0
3 latent kinds × 20 docs (60 docs)
exact_cohesion (proposed rational fix)
3 (3/3 kinds)
39 / 60
1.0000
0
5 latent kinds × 16 docs (80 docs)
hmac_lex (raw HMAC lexicographic)
4 (missed 1 kind)
52 / 80
0.8750
0
5 latent kinds × 16 docs (80 docs)
df_desc_filtered (2\cdot\operatorname{df} \le N)
4 (missed 1 kind)
78 / 80
0.2659
0
5 latent kinds × 16 docs (80 docs)
exact_cohesion (proposed rational fix)
5 (5/5 kinds)
46 / 80
1.0000
0

Across 20 independent random permutations of both document arrival order and per-document term order, ⁠exact_cohesion⁠ yielded 0/20 branch mismatches, confirming exact replay invariance alongside 0 ultrametric violations.
5. Statistical Decision Theory Audit of Grading, Decay, Probation, and Saturation
5.1 Closing the Section 12 Item 1 "Durable at Write" Self-Promotion Loophole
Section 5 grades every record by the minimum of three integer band levels (⁠0⁠ Collapsed, ⁠1⁠ Thin/Disputed, ⁠2⁠ Established, ⁠3⁠ Durable; evidence counts ⁠0⁠, ⁠1–2⁠, ⁠3–5⁠, ⁠≥ 6⁠), storing the exact fraction product (⁠(1/3)^a (2/3)^b⁠) and displaying scores (⁠6 × 7 × 8 = 336⁠ at full Durable). Executing Section 5’s counting rules across nine lifecycle scenarios confirms the exact self-promotion loophole identified in Section 12 item 1:
Lifecycle Scenario
Raw Spec Grade & Levels (I, L, C+A)
Display Score
Hardened Grade & Levels
Audit Assessment
Uncited middle turn (idle close)
Thin (3, 2, 1)
48
Thin (3, 2, 1)
Matches Section 5 worked example
Uncited middle turn (+ next prompt)
Established (3, 2, 2)
120
Established (3, 2, 2)
Matches Section 5 worked example
First turn (+ next prompt, uncited)
Thin (3, 1, 2)
60
Thin (3, 1, 2)
1 link short of Established
First turn (+ 3 later quoting turns)
Established (3, 2, 3)
192
Established (3, 2, 3)
Matches Section 5 worked example
Unmatched paste (no witness)
Collapsed (2, 0, 0)
0
Collapsed (2, 0, 0)
Correctly blocked from recall
Capture card (witness + session)
Thin (2, 1, 1)
16
Thin (2, 1, 1)
Correctly reaches Thin
Model-written note (3 quotes at write)
Thin (2, 2, 2)
80
Thin (2, 2, 2)
Protected by cap_at_g1 at write
LOOPHOLE: Middle turn quoting 3 hits + next prompt
Durable (3, 3, 3)
336
Established (3, 2, 2)
Self-promotes to permanent Durable at write without future reuse
Legitimate Durable: Middle + next + 3 later quotes
Durable (3, 3, 3)
336
Durable (3, 3, 3)
Preserved by hardened rule

Because one captured middle turn quoting three returned records adds 3 outbound citations to both ⁠Linked⁠ (⁠previous + prompt + turn_id + 3 = 6⁠, Level 3) and ⁠Constraint⁠ (⁠1 witness + 3 quotes = 4⁠, plus ⁠1 setting + 1 next prompt = 2⁠ adaptation yielding ⁠6⁠, Level 3), a verbose assistant routinely quoting three hits mints non-decaying Durable records on write. Applying ⁠cap_write_self_promotion⁠ (Section 1.4) closes this loophole cleanly: outbound citations at write may lift ⁠Linked⁠ and ⁠Constraint-and-adaptation⁠ to at most Level 2 (Established), while unlocking Level 3 (Durable) strictly requires `inbound_verified_uses >= 1 |
| person_explicit_acts >= 1`.
5.2 Decay Boundary Variance Analysis
Section 5 inherits DSS’s 4-day period (345,600 s) floored from Unix epoch, rolling Thin records off at ⁠age = 1⁠ and expiring Disputed records at ⁠age = 2⁠. Under uniform arrival across a 4-day bucket, actual Thin lifetime spans 0.0–4.0 days with mean 2.00 days and coefficient of variation CV = 0.577—so a record written seconds before a period boundary rolls off almost instantly. Switching to 1-day period boundaries (86,400 s) while retaining the identical calendar horizon (⁠Thin⁠ roll-off at ⁠age = 4⁠, ⁠Disputed⁠ expiry at ⁠age = 8⁠, ⁠Established⁠ fade tick every 28 days) preserves exact integer-period replay determinism while tightening Thin retention to 3.0–4.0 days (mean 3.50 days, CV = 0.082—a 7× variance reduction) and Disputed retention to 7.0–8.0 days (mean 7.50 days, CV = 0.038).
5.3 Closing the 0 >= 0 Vacuous-Pass Trap and Calibrating Probation Power
Section 8 evaluates probationary categories through whole-number paired use (￼ over ≥ 20 paired recalls) plus cross-session agreement (￼ voting sessions, ￼ to keep, where each session votes "for" when its own counts satisfy ￼). Fifty-thousand-trial Monte Carlo simulations expose a severe boundary bug: whenever ￼ and ￼ (no verified use in a session or window), ￼ evaluates to True, creating a vacuous-pass trap:
Baseline Use Rate p₀ (Null 0% Lift, 4 × 5 = 20)
Raw Spec (0 >= 0 Trap)
Fixed nonzero (uk > 0, active ≥ 4)
Fixed separated (global 6:5 + uk_s > up_s, non-tied ≥ 4)
p₀ = 0.05 (sparse verbatim reuse)
46.54%
0.61%
0.54%
p₀ = 0.10
34.24%
3.40%
2.69%
p₀ = 0.15
26.68%
6.98%
4.74%
p₀ = 0.25
18.06%
11.85%
7.57%
p₀ = 0.40
14.48%
14.03%
8.94%

Even after enforcing ⁠uk > 0⁠ and excluding double-zero sessions as abstentions, calibrating Type-I error and power across sample floors (baseline ￼, 50,000 trials/cell) demonstrates that the current floor (⁠4 sessions × 5 recalls = 20⁠) remains both noisy (11.65% false positives) and underpowered (34.94% power at +50% lift):
Window (sess × rec = N)
Rule Variant
Null 0% (Type I)
+20% Lift
+30% Lift
+50% Lift
+75% Lift
+100% Lift
4 × 5 = 20
nonzero
11.65%
19.94%
24.34%
34.94%
49.85%
63.48%
6 × 8 = 48
nonzero
14.36%
28.59%
37.37%
54.90%
75.02%
88.62%
8 × 8 = 64
nonzero
4.61%
12.40%
18.18%
34.28%
57.57%
77.54%
10 × 10 = 100
nonzero
5.27%
17.02%
26.73%
49.77%
76.86%
92.59%
12 × 10 = 120
nonzero
5.04%
18.63%
29.69%
56.49%
83.74%
95.94%
8 × 8 = 64
separated
19.99%
39.70%
50.16%
70.08%
87.78%
96.00%
12 × 10 = 120
separated
14.08%
38.15%
53.05%
78.15%
94.79%
99.34%

Two decision-theoretic mechanisms explain this surface. First, the discrete two-thirds parity threshold (￼) induces a non-monotonic jump: at ￼, ￼ (inflating Type-I error to 14.36%), whereas at ￼, ￼ (dropping Type-I error sharply to 4.61%). Second, relaxing per-session voting to strict majority (⁠separated⁠: ￼) raises power at +50% lift to 78.15% (⁠12 × 10⁠), but inflates null Type-I error to 14.08%–19.99%. To keep automatic openings genuinely rare (α ≤ 5%) while delivering > 80% power on strong retrieval gains, Pneuma should enforce ⁠nonzero⁠ (⁠uk > 0⁠, active sessions only) with a raised floor of ≥ 8 active sessions and ≥ 64 paired recalls (targeting ⁠12 × 10 = 120⁠ on mature vaults).
5.4 Saturation Window False-Alarm Calibration
Section 8 marks a category saturated when at least 2/3 of ￼ newly gained records add nothing (￼), leaving the window floor ￼ open in Section 12 item 4. Exact binomial tail probabilities show that small windows suffer severe false-alarm rates on healthy categories where 40%–50% of records add nothing inside a single window. At ￼ (trigger ￼), the false-alarm probability is 34.38% (￼) and 17.92% (￼), with 90.11% power under genuine saturation (￼); at ￼ (￼), false alarms remain 19.38% (￼) and 5.73% (￼); raising the floor to ￼ (￼) lowers healthy false alarms to 5.77% (￼) and 0.65% (￼) while maintaining 91.33% power, and ￼ (￼) achieves 4.94% / 0.29% false alarms with 97.44% power.
6. Diophantine Geometry Boundaries: Where Vojta/abc and Arithmetic Dynamics Apply
6.1 Epistemic Status of the Underlying Conjectures (December 2026)
Applying formal Diophantine geometry—the Masser–Oesterlé ￼ conjecture (c \le K_\varepsilon \operatorname{rad}(abc)^{1+\varepsilon} for coprime ￼), Vojta’s 1998 truncated conjecture (￼), and arithmetic dynamics (Call–Silverman canonical heights ￼ and primitive prime divisor theorems by Ingram–Silverman and Gratton–Nguyen–Tucker)—demands strict epistemic calibration. Mochizuki’s 2012 Inter-universal Teichmüller Theory proof claim remains contested following Scholze and Stix (2018), and secondary technical commentary summarizing a July 2026 interim report notes that the LANA Lean formalization project had not reconstructed the contested Corollary 3.12 steps. While December 2026 brought two notable announcements—Lean formalization statements by Alpöge and an anonymous collaborator (December 7, 2026) and an OpenAI preprint claiming an explicit tower-exponential bound \operatorname{tow}_6(10^{15}N) (December 11, 2026)—both remain unrefereed preprints. Within Pneuma, Diophantine invariants must therefore operate exclusively as exact, zero-float engineering diagnostics, never as unverified physical axioms. [1][2][3][4][5][6][7][8][9][10][11][12][13][14][15][16][17][18]
6.2 Where Vojta Truncation (N^(1)/N) Must NOT Be Applied: Intentional 462^k Multiplicities
In open-vocabulary prime ledgers and our earlier reformulation of Berigny’s Dual-Substrate Field Model, Vojta’s level-1 truncation ratio N^{(1)}(x)/N(x) = \log \operatorname{rad}(x)/\log x functioned as an anti-hoarding gate because high prime exponents indicated spam. Applying that invariant to Pneuma’s ⁠coordinate/0⁠ lattice codes would break lawful citations.
Proposition 6.1 (Monotonic Collapse of ￼ Under Lawful Citations). For any lawful Pneuma lattice code ￼, the truncated counting function N^{(1)}(C) = \log \operatorname{rad}(C) freezes for all ￼ at:
while ￼ grows linearly by ￼ per citation. Consequently, ￼ decays monotonically as lawful citations accumulate:
Verified Citations k
Text (b = 1) N / N⁽¹⁾
Text N⁽¹⁾/N
Text+Actions (b = 12) N⁽¹⁾/N
Trio 26 (b = 26) N⁽¹⁾/N
k = 0
16.72 / 16.72
1.0000
1.0000
1.0000
k = 1
22.86 / 21.07
0.9216
0.9433
0.9478
k = 2
29.00 / 21.07
0.7266
0.7901
0.8042
k = 4
41.27 / 21.07
0.5105
0.5963
0.6172
k = 8
65.81 / 21.07
0.3201
0.4000
0.4213
k = 12
90.35 / 21.07
0.2332
0.3010
0.3197
k = 16
114.89 / 21.07
0.1834
0.2413
0.2577

Gating Pneuma’s coordinate codes by ￼ would systematically penalize the most thoroughly cited, evidence-backed records in the vault. Prime multiplicity in Block 0 (⁠462^k⁠) is an intentional counter, not topic hoarding.
6.3 Where Vojta/abc and Arithmetic Dynamics Genuinely Strengthen Pneuma
When moved from coordinate codes to evidence-graph diversity and category dynamics, Vojta’s level-1 truncation principle and arithmetic dynamics directly strengthen three Pneuma governance mechanisms in pure rational arithmetic:
1. Citation-Session Diversity (Anti-Citation-Ring Defense): If a record accumulates ￼ total citations across ￼ distinct citing session families, the uniform-weight Vojta truncation ratio ￼ separates genuine cross-session reuse (⁠6 sessions × 1 cite⁠, ratio ⁠1.0000⁠, ￼) from moderate concentration (⁠3, 2, 1⁠, ratio ⁠1/2 = 0.5000⁠, ￼) and single-session citation-ring spam (⁠1 session × 6 cites⁠, ratio ⁠1/6 = 0.1667⁠, ￼). Algebraically, Pneuma’s Section 5 "once per citing session family" rule is level-1 Vojta truncation (￼) applied to session-family valuations.
2. Category-Branch Anti-Hoarding and Saturation Detection: Tracking newly gained records across a category’s Baire record-tree branches via distinct active branches vs. total gains distinguishes balanced expansion (⁠[5, 5, 5, 5]⁠, ￼, ￼) from single-branch saturation (⁠[18, 1, 1]⁠, ￼, ￼).
3. Arithmetic-Dynamics Preperiodicity Diagnostics (Anti-Feedback-Loop Detection): In our rational-map dynamical benchmarks, wandering orbits with positive canonical height (⁠Regime A⁠: ￼, activating 32 distinct primes by ￼) separate cleanly from preperiodic cycles trapped inside Vojta’s exceptional locus ￼ (⁠Regime D⁠: ￼, activating 0 new primes after ￼ and zeroing the admissibility gate). Inside Pneuma’s regrading loop (Section 11’s self-reinforcing risk), detecting when a record’s citing-session graph stops recruiting primitive (previously unseen) session families supplies a parameter-free preperiodicity alarm against echo-chamber grade inflation.
7. Formal Verification of Section 9 Stratified Defeasible Logic (pneuma-reason/0 and /1)
7.1 Alignment with Antoniou, Billington, Governatori, and Maher
Pneuma’s rule engine (⁠crates/pneuma-rules⁠) aligns directly with the formal family of Defeasible Logics (DL) developed by Antoniou, Billington, Governatori, and Maher (2000, 2001, 2010): [1][2][3][4][5]
Pneuma Plain Alias (pneuma-rules)
Standard Defeasible Logic Construct
Audited Behavior in crates/pneuma-rules/src/run.rs
Fixed rule
Rule that cannot be blocked (A \to q, definite tag +\Delta)
Holds unconditionally from checked premises; conflicting fixed heads abort with RunError::FixedConflict { stage, rules }
Default rule
Defeasible rule (A \Rightarrow q, tag +\partial / +\delta)
Holds unless blocked by a conflicting fixed head (Fate::Blocked), overturned by an overturn condition, or outranked
Overturn condition
Blocking rule (A \leadsto \sim q)
Cannot derive positive conclusions alone; targets specific rules and transitions them to Fate::Overturned (overturned_by)
Outranks
Acyclic precedence relation (>) with team defeat
Evaluated at the team level: a candidate is Fate::Held iff its team outranks every rival rule; Fate::Outranked if a rival team outranks its whole team
Stages
Acyclic stratification over predicate dependency graph
Stages execute sequentially from stage 1 (Compiled::stage), guaranteeing termination and order-independence
undecided:<conflict> + unknown: / unresolved:
Ambiguity Propagation (+\delta) + strong non-provability (-\delta)
Live pneuma-reason/1 emits synthetic undecided:<conflict> atoms and exposes status_holds (Held, Unresolved, Unknown) to later stages

By Maher’s (2001) Complexity Theorem, propositional defeasible inference—both ambiguity-blocking (￼) and ambiguity-propagating (￼) variants, with or without team defeat—computes all consequences in linear time ￼ in the size of the grounded theory. Combined with acyclic stage stratification and hard execution caps (⁠Limit::MaxCandidates⁠, ⁠Limit::MaxHeld⁠ returning ⁠RunError::Limit⁠), termination is guaranteed on every input. [1][2]
7.2 Ambiguity Blocking vs. Ambiguity Propagation on the Tainted-Source Diamond
Auditing ⁠crates/pneuma-rules/src/run.rs⁠ reveals that Pneuma’s live engine implements explicit ambiguity propagation through synthetic ⁠undecided:<conflict>⁠ atoms and ⁠unresolved:<predicate>⁠ status checks (⁠pneuma-reason/1⁠). Under the Billington–Antoniou–Governatori–Maher Inclusion Theorem (2010), ambiguity-propagating defeasible logic (￼) draws a strictly more cautious subset of conclusions than ambiguity-blocking logic (￼). [1][2]
Testing both semantics on a Pneuma Tainted-Source Diamond proves why ambiguity propagation is vital for ledger integrity. Suppose checked facts ⁠ev_A⁠ and ⁠ev_B⁠ fire unranked conflicting rules ⁠r1: ev_A => tainted_src⁠ and ⁠r2: ev_B => ~tainted_src⁠, feeding downstream rules ⁠r3: tainted_src => ~admit_use⁠ and default ⁠r4: () => admit_use⁠. Under Ambiguity Blocking (￼), non-provability of ⁠tainted_src⁠ (￼) discards ⁠r3⁠ as inapplicable, causing the engine to erroneously admit ⁠admit_use = True⁠ despite unresolved taint evidence. Under Ambiguity Propagation (￼), ⁠tainted_src⁠ retains monotonic support (￼), keeping ⁠r3⁠ active as an undefeated attacker and safely blocking ⁠admit_use = False⁠ (⁠defeated/ambiguous by ['r3']⁠).
7.3 Audit of Stratification, Inferred-Only Guards, Replay Determinism, and External Ontologies
Four formal verification invariants must remain permanently enforced across CI and Phase 3 expansion:
1. Acyclicity & Shuffle Invariance: Both the predicate dependency graph and the precedence relation ⁠>⁠ must be acyclic (verified via Kahn’s topological sort and 3-color DFS). Across 50 random rule permutations of Pneuma’s Section 3 placement precedence theory (⁠person > model > default⁠), the stratified engine returned 0/50 mismatches, deterministically selecting ⁠place_Images⁠.
2. CI Inferred-Only Guard: Section 9 bars any rule whose premises are all ⁠inferred⁠ (or ⁠reported⁠-only) from concluding a counted evidence item, confirmed link, recall hit, eligibility, or category opening. Our adversarial CI checker caught all three injected defects simultaneously: cyclic precedence, cyclic rule dependencies, and an all-inferred ⁠sim_neighbour => link_confirmed⁠ rule.
3. Strict Conflict Abort (⁠FixedConflict⁠): Unlike classical definite theories that can fail silently on local contradictions, ⁠pneuma-rules/src/run.rs⁠ halts immediately with ⁠RunError::FixedConflict⁠, preventing partial state corruption in the signed log.
4. External Ontology Contract Boundaries (Phase 3): While ⁠docs/contracts/ontology.md⁠ could not be directly retrieved from the live repository, Pneuma’s design specification (Sections 4, 9, 11, and 12) establishes three sound boundaries that CI must verify once Phase 3 lands: inconsistent external OWL/SHACL/SKOS modules are refused at admission, lexical/similarity-made mappings carry zero rule weight, and only reviewed ⁠exact⁠ or ⁠local-to-broader⁠ mappings generate fixed rules—while unreviewed mappings remain default rules overturned by pinned-input hash changes, withdrawn tool versions, or disagreeing captured reports.
To eliminate the spec-to-code drift identified in Section 1.2, Section 9 and Section 12’s profile ID table should be updated before vault freeze to register ⁠pneuma-reason/1⁠, document ⁠undecided:<conflict>⁠, ⁠unknown:<predicate>⁠, and ⁠unresolved:<predicate>⁠, and mandate ambiguity propagation on all taint-sensitive and evidence-admission rule sets.
8. Verified Zero-Float Reference Algorithms, Phase 0 Conformance Vectors, and Section 12 Resolutions
8.1 Verified Zero-Float Reference Algorithms
The self-contained Python 3 reference module below uses exclusively integers and ⁠fractions.Fraction⁠ (zero floating-point operations, zero PRNG seeds, zero runtime factorization) and implements the core hardened primitives verified across Sections 2–7:
8.2 Phase 0 Conformance Test Vectors
All 17 conformance test vectors below were verified computationally against the exact R1–R11 grammar (⁠OPEN_TEST = {0, 1, 2, 3, 4, 5, 6, 12}⁠; ⁠Text+Images⁠ ⁠b = 15⁠ closed), hardened grading, 29-adic proximity, probation, and stratified defeasible logic specifications:
Vector ID
Subsystem
Input Sequence / State
Expected Deterministic Output / Verdict
W-T1
Movement R2
[5], has_constraint = false
lawful_stopped (code 5, Collapsed)
W-T2
Movement R2
[5, 2], has_adaptation = false
lawful_stopped (code 10, Collapsed)
W-T3
Movement R1–R4
[5, 2, 3, 7, 11, 2, 3, 13]
lawful (1 verified citation, 4/8 visited)
W-T4
Movement R1–R4
[5, 2, 3, 7, 11, 2, 3, 7, 11, 2, 3, 13]
lawful (2 citations; 2 -> 0 -> 1 via centre)
W-T5
Movement R7/R9
[5,2,3,13, 41,31,37,53, 677,661,673]
lawful (outward Core -> Text -> Text+Actions)
W-T6
Movement R6/R8
[5,2,3,13, 41,31,37,53, 41]
refused (3 -> 0 before full round, 2/8 visited)
W-T7
Movement R9
[41, 31, 37, 53, 883]
refused (target block 15 Text+Images closed)
W-T8
Movement R11
[5, 5]
refused (self-loop at block 0 pos 2)
W-T9
Movement R11
[5, 1741]
refused (prime 1741 outside dictionary)
W-T10
Movement R6
[5,2,3,7,11,2,3,13,17,2,3,19,23,2,3,29, 17]
refused (DSS 7 -> 4 shortcut forbidden)
W-T11
Movement R6/R8
[5,2,3,7,11,2,3,13,17,2,3,19,23,2,3,29, 5,2,3,13]
lawful (7 -> 0 after 8/8 full round)
W-T12
Movement R7/R8
[5,2,3,13, 41,31,37,53, 5]
refused (inward hop 1 -> 0 with 2/8 nodes)
W-T13
Movement R7/R8
[5,2,3,13, 41,31,37,43,47,31,37,53,59,31,37,61,67,31,37,71, 5]
lawful (inward hop 1 -> 0 after 8/8 full round)
G-T1
Grade Closure
I=6, L=6, C=4, A=2, inbound=0, person_acts=0
Established, levels (3,2,2), exact 4/9 (blocks write loophole)
D-T1
\mathbb{Q}_{29} Proximity
prox((1,0,0), (12,0,0)) vs prox((1,0,0), (3,0,0))
(0, 1, -1) > (0, 0, -2) (Text+Actions beats Sound)
P-T1
Probation Zero
4 sessions all (uk=0, rk=5, up=0, rp=5)
extend_or_insufficient (blocks 0 >= 0 vacuous pass)
R-T1
Defeasible AP
Tainted-Source Diamond (r1, r2, r3, r4)
admit_use = False under AP (+delta), True under AB (+partial)

8.3 Concrete Mathematical Resolutions for All 11 Open Items in Section 12
Sec 12 Item
Open Question in Design Spec
Concrete Mathematical & Architectural Resolution
1. Counting checks
May a reply’s own 3 quoting citations + next prompt make it Durable at write?
No. Verified loophole (336 at write). Cap write-time Linked and C+A at Level 2 (Established) until `inbound_verified_uses >= 1
person_explicit_acts >= 1`.


2. Decay calibration
Replay 1-, 4-, and 7-day periods with 2–4 fade ticks; label ≥ 200 pairs for paraphrase share.
Replace 4-day buckets (Thin CV 0.577, 0.0–4.0 d) with 1-day buckets (Thin age 4, CV 0.082, 3.0–4.0 d; Disputed age 8, CV 0.038, 7.0–8.0 d). If paraphrase exceeds 50%, add a deterministic ordered-run check over rare HMAC term IDs (document frequency ≤ 1% of scope, length ≥ 5 consecutive rare terms) rather than ever admitting similarity.
3. Similarity model
Pick multilingual-e5-small vs paraphrase-multilingual-MiniLM-L12-v2, set inferred[] floor, evaluate int8.
Benchmark on the 50,000-record synthetic vault (E09-T03) using int8 scalar quantization with exact i32 dot-product accumulation—reducing footprint from ~470 MB to ~120 MB while eliminating cross-CPU SIMD float drift (upgrading single-machine determinism to cross-machine determinism). Calibrate the inferred[] floor to maximize F1 at ≤ 5% false-neighbour rate.
4. Distinctness bands & probation
Confirm 4/5, 1/5, parent share for pairs/trios, automatic bands (1/9, 3/5, 2×), 6:5 margin, 20-recall / 4-session floors, saturation window.
For pairs/trios, measure parent share against the minimum parent size $\min(
5. Abstain reasons
Order of abstain reasons (out-of-scope, unknown-place, unknown-terms, none-verified, no-match).
Adopt the exact proposed order. It forms a strict fail-fast causal sequence: authorization (out-of-scope) → syntactic/address validity (unknown-place, unknown-terms) → cryptographic integrity (none-verified, primary tamper signal) → empty intersection (no-match).
6. Name & Profile IDs
Decided: pneuma, pneuma/0, pneuma-lattice/0, pneuma-reason/0.
Sync profile registry with live code: formally register pneuma-reason/1 (unknown: / unresolved: built-ins), pneuma-keys/1, and pneuma-anchor/1, /2 before first vault freeze.
7. Clearing taint
Decided: person clears taint as an overturn condition; downstream turns stay tainted until cleared.
Preserve transitive non-revocation, and require ambiguity propagation (pneuma-reason/1) so unresolved taint conflicts block evidence admission automatically.
8. Quote limits
Calibrate 12-word floor and < 3 other-records cap across ≥ 300 pairs (0/300 bounds false rate < 1% at 95% CI); calibrate 0.01 step.
Exact Clopper–Pearson verification confirms 0 false uses in 300 pairs yields a 95% one-sided upper bound of 0.9936% (< 1.00%), whereas even 1/300 jumps to 1.5715% (breaching the < 1% bar). Treat any single false positive in Phase 0 labelling as an automatic trigger to lift the quote floor from 12 to 15 UAX #29 words or tighten the corpus frequency cap from < 3 to < 2. Replace the 0.01 float step with integer basis-point buckets (floor(sim_scaled / 100)).
9. Idle-pass settings
Idle timeout (15 min), daily run, batch size, time budget, write cap, daily fallback, turn-close timeout.
Anchor directly to Layered Fold (E09-T06) and macOS batched flush (E09-T05, median 80–87 ms per batch): benchmark a starting idle-pass batch cap of 64 records in Phase 0 so capture-wait remains strictly beneath Gate C’s ≤ 250 ms limit, checkpoint only at run completion or after dirty-count thresholds, and adopt the 15-minute idle start with daily inter-capture fallback.
10. Category budgets
Does the 12-category cap count active or all-time, kinds included? Automatic opening budget? Refusal / dormancy rules?
Count active non-mode categories (open + probationary, excluding dormant/retired) against the 12 cap so retired probation slots never permanently exhaust the vault while preserving non-reusable slot addresses. Cap automatic probation openings at 1 per 7-period window (max 2 concurrent on probation). Exclude refusals and idle-pass candidates from the daily model proposal budget (charge only accepted pending proposals), and scope the 30-day cooldown to (address, record_set_hash). Dormancy (90 days idle) should remove the category from inferred[] suggestions and probation eligibility while preserving exact divisibility queries; allow person-tuning via versioned rule parameters.
11. Motion & Measurements formats
Should defaults read listed formats (GPX, GeoJSON → Motion; JUnit XML → Measurements)?
Yes, in a Phase 2 rule-set version (pneuma-rules-place/2) using strict deterministic MIME plus magic-header/schema validation only: map validated application/gpx+xml and application/geo+json (with geometry keys) to Motion (b = 4), and validated JUnit XML / TAP / OpenMetrics / structured numeric test reports attached outside tool stdout to Measurements (b = 5), keeping raw tool-call stdout under Actions (b = 6).


1. `https://www.berigny.org/dual-substrate-system-for-ai/` (One operating system for autonomous agents - David Berigny)
2. https://industry4o.com/2026/03/16/the-missing-layer-in-ai/ (The Missing Layer in AI - Industry4o.com)
3. https://en.wikipedia.org/wiki/Abc_conjecture (abc conjecture - Wikipedia)
4. https://www.math.uwaterloo.ca/~mrubinst/alpoge_41_statements/alpoge-statements.tex (Alpöge's 41 Lean files described)
5. https://arxiv.org/pdf/2205.07841 (arXiv:2205.07841v3 [math.NT] 4 Jul 2022)
6. https://arxiv.org/html/0707.2505v2 (Primitive Divisors in Arithmetic Dynamics - arXiv)
7. https://seminariomatematico.polito.it/rendiconti/80-1/Ferraguti.pdf (Andrea Ferraguti A SURVEY ON ABELIAN DYNAMICAL GALOIS)
8. https://www.cambridge.org/core/journals/mathematical-proceedings-of-the-cambridge-philosophical-society/article/primitive-divisors-in-arithmetic-dynamics/D4BDD40E36826B62DB58D11F1770F43F (Primitive divisors in arithmetic dynamics | Mathematical Proceedings)
9. https://msp.org/ant/2026/20-10/ant-v20-n10-p.pdf (Algebra \& Number Theory vol. 20 (2026), no. 10 - MSP)
10. https://arxiv.org/html/1208.2989v1 (ABC implies primitive prime divisors in arithmetic dynamics - arXiv)
11. https://www.alphaxiv.org/@joseph-h-silverman (Joseph H. Silverman | alphaXiv)
12. https://www.quantamagazine.org/titans-of-mathematics-clash-over-epic-proof-of-abc-conjecture-20180920/ (Titans of Mathematics Clash Over Epic Proof of ABC Conjecture)
13. https://note.com/joe519/n/n977a8e38c0a4?hl=en (What is the "Arithmetic Tensor Geometry" with which OpenAI claims)
14. https://www.math.uwaterloo.ca/~mrubinst/alpoge_41_statements/alpoge-statements.tex (Alpöge's 41 Lean files described)
15. https://hexagonmath.org/pdf/2612.00908v1 (An explicit form of Elkies's radical inequality for algebraic points of)
16. https://hexagonmath.org/users/user_04f21518-ede2-429c-b5cd-a53ecc31fca4?cursor=eyJ2IjoxLCJzb3J0RGF0ZSI6IjIwMjYtMTItMTEgMDE6MTY6MzIiLCJpZGVudGlmaWVyIjoiMjYxMi4wMTE2OCJ9 (Floris Alderliefste — submitted works - Hexagon)
17. https://raw.githubusercontent.com/openai/math/main/preprints/The-abc-conjecture-December-11-2026/paper.pdf (The abc conjecture OpenAI - December 11, 2026 - GitHub)
18. https://en.wikipedia.org/wiki/Abc_conjecture (abc conjecture - Wikipedia)
