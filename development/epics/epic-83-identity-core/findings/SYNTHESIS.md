# Persistent identity core

The owner decided on 2026-12-30 that Pneumeral's main value proposition is a standalone, long-lived assistant whose identity and state live in the Pneuma suite, with inference as a pluggable component. The current spike holds identity in a sidecar `identity.json`: unsigned, unreplayed and unportable. The identity core must instead be signed records in the evidence store, so it replays, retracts, recovers and travels exactly like every other governed record.

The core carries a stable instance UUID, a name, core values, personality traits and operating principles, plus long-term memory anchors: key facts, user preferences and relationship history. Anchors are sourced and graded under Epic 59's source decision; a model-written anchor is a model-written record under E14-T05, never a silent fact. A tainted, withdrawn or erased anchor supports nothing. Identity changes are events that can be retracted, not approvals that block output.

The restore drill in Epic 82 becomes an identity restore drill: after a restore from the recovery key alone, the same instance UUID and every surviving anchor open. Portability across devices uses Epic 53's sealed exchange, with no identity material leaving the machine except by that path.
