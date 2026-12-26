# E50-T04 · Run the page spike in a real browser by hand

## Record

```record
trace = "ticket-walk/0"
subject = "task:real-browser-run"
context = "epic-50"
goal = "Owner's request of 2026-12-26. Keep the real-browser run of the page spike as a by-hand script and a finding."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-50-04"
says = "A by-hand script runs the page spike in a browser with the unpacked extension, the browser's own native messaging and the built host, opening no port. A recorded run gives the outcome and the frame size that the Node stand-ins give for every scripted reply. No real site or account is used."
artifacts = [
  { path = "spikes/browser-capture/by-hand/real-browser.mjs" },
  { path = "spikes/browser-capture/by-hand/recorded/20261226/report.json" },
  { path = "spikes/browser-capture/tests/by_hand.rs" },
  { path = "spikes/browser-capture/README.md" },
  { path = "development/epics/epic-50-browser-capture/findings/02-real-browser-run.md" },
  { path = ".github/workflows/ci.yml" }
]
checks = [
  { command = "hence query explain ready-real-browser-run development/epics/epic-50-browser-capture/epic-50-browser-capture.spl", by = "local" },
  { command = "node spikes/browser-capture/by-hand/real-browser.mjs <browser binary> <host binary> <work folder>", by = "local" },
  { command = "cargo test --manifest-path spikes/browser-capture/Cargo.toml --locked --test by_hand", by = "local" },
  { command = "cargo clippy --manifest-path spikes/browser-capture/Cargo.toml --locked --all-targets -- -D warnings", by = "local" },
  { command = "python3 -I tools/check_workflow.py", by = "local" }
]
```

## Summary

**Role** engineer. **Depends on** [E50-T03](E50-T03-extension-page-spike.md).

**Origin** The owner's request of 2026-12-26, in [the decisions](../../../../docs/decisions.md#keep-the-real-browser-run-of-the-page-spike-as-a-by-hand-script). Read the [contract](../epic-50.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Keep the script that ran the page spike in a test browser, with the unpacked extension, the browser's own native messaging and the built host, in a profile and a vault of its own outside the repository.
2. Record one run's report: outcomes, counts and sizes, with no reply text.
3. Test in CI that the script opens no port and that the recorded run gives what the Node stand-ins give. Write the finding.

## Acceptance criteria

- [ ] RULE-50-04. A by-hand script runs the page spike in a browser with the unpacked extension, the browser's own native messaging and the built host, opening no port. A recorded run gives the outcome and the frame size that the Node stand-ins give for every scripted reply. No real site or account is used.

## Verification

```sh
hence query explain ready-real-browser-run development/epics/epic-50-browser-capture/epic-50-browser-capture.spl
cargo test --manifest-path spikes/browser-capture/Cargo.toml --locked --test by_hand
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

Built on 2026-12-26. The record is unpinned until a CI run passes. [Finding](../findings/02-real-browser-run.md)

- **The run.** In a test build of a Chromium browser on the owner's Mac, each of the eleven scripted replies got the mark the Node stand-ins give it: seven `agree`, three `differ`, one `too-large`. Each of the ten frames the browser wrote has the stand-in's size, and every written copy is a paste that nothing matches.
- **What CI checks.** The script's text, for its flags and for anything that listens or connects, and the recorded report against a run of the stand-ins. CI runs no browser, so the run itself is a local check.
- **Not run.** No real site, account or conversation. No browser on Windows or Linux, and not the person's own browser or profile.
