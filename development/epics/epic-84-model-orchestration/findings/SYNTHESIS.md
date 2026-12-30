# Model abstraction and orchestration

The owner direction of 2026-12-30 makes inference a replaceable engine under a persistent identity. The spike already has a uniform provider interface (API, browser and offline providers behind one `complete` call), per-turn provider selection, and a capture call that names the provider. Two gaps remain: session history lives in the Node server's memory, and the provider registry carries no capability or cost metadata.

The orchestrator is a thin, deterministic layer. It analyses a request only by declared rules — domain, complexity and latency requirements stated as configuration — and routes to the registered backend that fits. It never asks a model to judge its own suitability, and similarity never admits a route. The signed log already attributes each reply's event to its provider id as of 2026-12-30; Epic 85-T01 proves a mid-session swap with identical identity inputs and recalled context across two providers.

Rehydration means the next model's context is rebuilt from the vault: the identity core, the relevant recall, and the session's turns read back from the log rather than from a server's memory or a model's own context window. The offline path stays honest: recall without generation works with no network, while local generation is limited by the E71 measurements.
