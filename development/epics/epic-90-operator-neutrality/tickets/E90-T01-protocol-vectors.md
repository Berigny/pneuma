# E90-T01 · Open protocol, golden vectors and verifier

## Record

```record
trace = "ticket-walk/0"
subject = "task:protocol-vectors"
context = "epic-90"
goal = "Phase D. Publish the continuity protocol as open, versioned specifications with golden vectors, adversarial scenarios and a verifier, so independent implementations can conform without privileged access."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-90-01"
says = "The protocol, records, packets, worker descriptors, source grants, recovery material and disclosure receipts are open, versioned specifications with golden vectors, adversarial scenarios and a verifier."
artifacts = [
  { path = "docs/contracts/README.md" },
  { path = "docs/pneumeral-roadmap.md" }
]
checks = [{ command = "Not run: waits for E88-T01", by = "local" }]
captured = []
```

## Summary

**Role** engineer. **Target** the open protocol and its conformance suite. **Depends on** E88-T01.

## Tasks

1. Publish the continuity protocol, canonical records, context packet, worker descriptors, source grants, recovery material and disclosure receipts as versioned specifications.
2. Publish independent golden vectors and adversarial scenarios for each state-machine transition and invalid transition.
3. Build a verifier that any independent implementation can run against the vectors, with the build, protocol and rule versions, vector hashes, exclusions and failure counts recorded.
4. Make registries, evaluators, selectors and runtime operators replaceable inputs, with root signing and recovery authority kept with the person or their chosen institution.

## Acceptance criteria

- [ ] RULE-90-01. The protocol, records, packets, worker descriptors, source grants, recovery material and disclosure receipts are open, versioned specifications with golden vectors, adversarial scenarios and a verifier.

## Verification

```sh
HENCE_AGENT=engineer hence task complete protocol-vectors development/epics/epic-90-operator-neutrality/epic-90-operator-neutrality.spl --agent engineer
```

## Result

Not started.
