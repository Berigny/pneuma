# Identity-continuity validation

The owner direction of 2026-12-30 makes continuity an empirical question, not a prompting claim. An identity core gives consistent inputs, but models still drift in tone and judgement, so the scenarios below are measured with the E47/E67 harnesses and synthetic sessions.

The first proof landed on 2026-12-30: `node/test/continuity.test.js` drives one session through two providers in one vault. Both providers receive byte-identical identity strings, posture and rules; the second receives the first turn's prompt and reply as recalled context; and the capture calls attribute the replies `mock-a` then `mock-b`, with the reply's signed event carrying its provider id. This is the smallest artifact of the model-agnostic thesis end to end.

The remaining scenarios keep their limits visible. Overflow re-injection must show that identity and current facts come from the vault, not from whatever survived in a long context. Offline mode means recall without generation works with no network, while local generation stays bounded by E71's finding that a local model reproduced only four of 17 cleared answers — a degraded mode is labelled, never presented as parity. Cross-device continuity reuses E74's restore and sealed exchange and checks the instance UUID and anchors, not just the records.
