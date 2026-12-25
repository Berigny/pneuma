# E50-T01 · Decide whether to explore a browser extension

## Record

```record
trace = "ticket-walk/0"
subject = "task:extension-decision"
context = "epic-50"
goal = "Design section 10's client table and second audit section 3.2. Decide whether to explore a browser extension."
commit = "7d50446d045dface395f554aa44661b2f3f430ca"
path = ["0", "O", "X", "1", "2", "O", "X", "3", "4", "O", "X", "5", "6", "O", "X", "7"]

[[claim]]
id = "rule-50-01"
says = "The owner's decision says whether to explore an extension with a native host for claude.ai and ChatGPT, which sites it may read, what standing its captures could get against paste, and what each site's terms allow."
artifacts = [
  { path = "docs/decisions.md", section = "Explore local browser capture on synthetic pages", sha256 = "47a0e9b0e9c399a1c42b363e63d5c11af234540ec2b8b5037b27acf6522b482a" }
]
captured = [
  { run = "51685523077", job = "scan" },
  { run = "51685523077", job = "vectors", test = "pneuma-rules::plans::every_plan_and_record_holds_the_same_in_rust", report = "1e9777902d0acffa79ee1fab4839bf292f50f24fba1cf01b5a645c14296643e0" }
]
```

## Summary

**Role** reviewer. **Depends on** none.

**Origin** Design section 10's client table and second audit section 3.2. Read the [contract](../epic-50.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Put the design's current paths, the audit's proposal and the sites' terms to the owner.
2. Record the decision and assert `extension-spike-approved` once it is in `docs/decisions.md`.

## Acceptance criteria

- [x] RULE-50-01. The owner's decision says whether to explore an extension with a native host for claude.ai and ChatGPT, which sites it may read, what standing its captures could get against paste, and what each site's terms allow.

## Verification

```sh
hence query explain ready-extension-decision development/epics/epic-50-browser-capture/epic-50-browser-capture.spl
hence task assert '(given extension-spike-approved)' development/epics/epic-50-browser-capture/epic-50-browser-capture.spl --agent reviewer --task extension-decision
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before putting the question. Record the owner's words in `docs/decisions.md` and pin this record at the commit that adds them. A decision is not evidence that anything works: the tickets it unblocks carry that.

## Result

On 2026-12-25 the owner approved the [recommendations](../../../../docs/decisions.md#explore-local-browser-capture-on-synthetic-pages). The decision covers the stated scope only. Reopen if the permitted sources, scope or evidence requirements change. Implementation and measurements have their own tickets.

[CI run 51685523077](https://github.com/Berigny/pneuma/actions/runs/51685523077) passed on main at 7d50446. The scan and plan replay checked the recorded decision. The downstream experiments have their own checks.
