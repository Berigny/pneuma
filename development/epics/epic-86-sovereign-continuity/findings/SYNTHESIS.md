# Sovereign continuity

The 2026-12-31 architecture review set the target: operational continuity with sovereignty, not just a portable evidence store. The baseline is `fa0c36b`; the full phase text is [docs/pneumeral-roadmap.md](../../../../docs/pneumeral-roadmap.md).

Three findings drive this epic. Identity fields and anchor text must not be plaintext in the immutable log, indexes or unprotected exports: the log proves the event, sealed storage holds the erasable value. "Latest version not withdrawn" is not a state machine: head withdrawal must not implicitly resurrect an earlier self, and ambiguous histories stay unresolved. A recovery key alone is not a backup: the bundle needs matching ciphertext, key generations, an independent current witness, suppression records and semantic versions.

E83 holds the identity-core drafts; E84-T03 holds vault rehydration; E85 holds the continuity scenarios; E87 holds the checked disclosure projections. This epic completes them without changing the foundation's gates.
