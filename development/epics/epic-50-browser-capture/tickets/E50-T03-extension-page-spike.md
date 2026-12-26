# E50-T03 · Spike capture from a synthetic local chat page

## Record

```record
trace = "ticket-walk/0"
subject = "task:extension-page-spike"
context = "epic-50"
goal = "Second audit section 3.2. Spike capture from a synthetic local chat page."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-50-03"
says = "On a synthetic local page, the extension reads the completed reply from the response and from the rendered text, the two copies are compared as the design compares witnesses, and the host hands both to a test vault. No real site or account is used."
artifacts = [
  { path = "spikes/browser-capture/README.md" },
  { path = "development/epics/epic-50-browser-capture/findings/01-page-spike.md" },
  { path = "spikes/browser-capture/page/chat.html" },
  { path = "spikes/browser-capture/page/chat.js" },
  { path = "spikes/browser-capture/page/replies.js" },
  { path = "spikes/browser-capture/extension/manifest.json" },
  { path = "spikes/browser-capture/extension/tap.js" },
  { path = "spikes/browser-capture/extension/content.js" },
  { path = "spikes/browser-capture/extension/background.js" },
  { path = "spikes/browser-capture/src/bin/pneuma-page-host.rs" },
  { path = "spikes/browser-capture/Cargo.toml" },
  { path = "spikes/browser-capture/Cargo.lock" },
  { path = "spikes/browser-capture/tests/host.rs" },
  { path = "spikes/browser-capture/tests/page.rs" },
  { path = "spikes/browser-capture/tests/common/mod.rs" },
  { path = "spikes/browser-capture/tests/node/drive.mjs" },
  { path = "spikes/browser-capture/tests/node/dom.mjs" },
  { path = "spikes/browser-capture/by-hand/native-host.example.json" },
  { path = "spikes/browser-capture/by-hand/page-host.sh" },
  { path = ".github/workflows/ci.yml" }
]
checks = [
  { command = "hence query explain ready-extension-page-spike development/epics/epic-50-browser-capture/epic-50-browser-capture.spl", by = "local" },
  { command = "cargo test --manifest-path spikes/browser-capture/Cargo.toml --locked", by = "local" },
  { command = "cargo test --manifest-path spikes/browser-capture/Cargo.toml --locked --test host --test page", by = "local" },
  { command = "cargo clippy --manifest-path spikes/browser-capture/Cargo.toml --locked --all-targets -- -D warnings", by = "local" },
  { command = "cargo fmt --manifest-path spikes/browser-capture/Cargo.toml -- --check", by = "local" },
  { command = "python3 -I tools/check_workflow.py", by = "local" }
]
```

## Summary

**Role** engineer. **Depends on** [E50-T02](E50-T02-native-host-framing.md).

**Origin** Second audit section 3.2. Read the [contract](../epic-50.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Serve a synthetic chat page from a local file with scripted replies.
2. Capture both copies and compare them with the design's normalisation.
3. Write both to a throwaway vault through the host and report agreement and size limits.

## Acceptance criteria

- [ ] RULE-50-03. On a synthetic local page, the extension reads the completed reply from the response and from the rendered text, the two copies are compared as the design compares witnesses, and the host hands both to a test vault. No real site or account is used.

## Verification

```sh
hence query explain ready-extension-page-spike development/epics/epic-50-browser-capture/epic-50-browser-capture.spl
cargo test --manifest-path spikes/browser-capture/Cargo.toml --locked --test host --test page
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

Record the revision, evidence, exceptions, unrun checks and conditions that would reverse the conclusion here at review.
