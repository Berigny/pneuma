# E50-T04 · Run the page spike in a real browser by hand

## Record

```record
trace = "ticket-walk/0"
subject = "task:real-browser-run"
context = "epic-50"
goal = "Owner's request of 2026-12-26. Keep the real-browser run of the page spike as a by-hand script and a finding."
commit = "f0ad79b10bf01cf90a2dc67930a7f1c8d0057574"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-50-04"
says = "A by-hand script runs the page spike in a browser with the unpacked extension, the browser's own native messaging and the built host, opening no port. A recorded run gives the outcome and the frame size that the Node stand-ins give for every scripted reply. No real site or account is used."
artifacts = [
  { path = "spikes/browser-capture/by-hand/real-browser.mjs", sha256 = "21becd6b436670c7ce6dd71565c1cc222a0b035db18c12c1491cf883166bb782" },
  { path = "spikes/browser-capture/by-hand/recorded/20261226/report.json", sha256 = "58d425824bca5559a3d9e46b4ffa9dd625ab80b34fb32d86a407fb9851866959" },
  { path = "spikes/browser-capture/tests/by_hand.rs", sha256 = "9729610a5c1b9e600909b183203a0fcba3e916c25ca9ac2cc094edde463d2b99" },
  { path = "spikes/browser-capture/README.md", sha256 = "d25d0101c6637d61d0e4743e3fc45dcd90f4645605eb9bd78d5f1660850c5c82" },
  { path = "development/epics/epic-50-browser-capture/findings/02-real-browser-run.md", sha256 = "5196144cf930f1b79ae908bdd0c6633378c5b70d851e908d73524c1b8f0796fb" },
  { path = ".github/workflows/ci.yml", sha256 = "b366efaddef9d0e07219162cd0daa64e6673c1c216d606467de1ccb6337f72e7" }
]
checks = [
  { command = "hence query explain ready-real-browser-run development/epics/epic-50-browser-capture/epic-50-browser-capture.spl", by = "local" },
  { command = "node spikes/browser-capture/by-hand/real-browser.mjs <browser binary> <host binary> <work folder>", by = "local" },
  { command = "cargo test --manifest-path spikes/browser-capture/Cargo.toml --locked --test by_hand", by = "local" },
  { command = "cargo clippy --manifest-path spikes/browser-capture/Cargo.toml --locked --all-targets -- -D warnings", by = "local" },
  { command = "python3 -I tools/check_workflow.py", by = "local" }
]
captured = [
  { run = "51912419410", job = "no-network", test = "pneuma-browser-capture::by_hand::the_by_hand_script_opens_no_port_and_keeps_to_a_folder_of_its_own", report = "819b62d042749cf852a4b0959ff4cb428c1008aa46a999d96bdcf4228f8d80b1" },
  { run = "51912419410", job = "no-network", test = "pneuma-browser-capture::by_hand::the_recorded_browser_run_gives_what_the_stand_ins_give", report = "819b62d042749cf852a4b0959ff4cb428c1008aa46a999d96bdcf4228f8d80b1" }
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

- [x] RULE-50-04. A by-hand script runs the page spike in a browser with the unpacked extension, the browser's own native messaging and the built host, opening no port. A recorded run gives the outcome and the frame size that the Node stand-ins give for every scripted reply. No real site or account is used.

## Verification

```sh
hence query explain ready-real-browser-run development/epics/epic-50-browser-capture/epic-50-browser-capture.spl
cargo test --manifest-path spikes/browser-capture/Cargo.toml --locked --test by_hand
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

Closed at `f0ad79b` (2026-12-26). In [CI run 51912419410](https://github.com/Berigny/pneuma/actions/runs/51912419410) on main the `no-network` job ran both tests of `by_hand` inside the network namespace, after its canary, and both passed. The record cites those two. The run's macOS job was cancelled before a runner took it, so the workflow's conclusion was failure; the same two tests had passed on macOS on the pull request's own run at `f46f238`. [Finding](../findings/02-real-browser-run.md)

- **The run.** In a test build of a Chromium browser on the owner's Mac, each of the eleven scripted replies got the mark the Node stand-ins give it: seven `agree`, three `differ`, one `too-large`. Each of the ten frames the browser wrote has the stand-in's size, and every written copy is a paste that nothing matches.
- **What CI checks.** The script's text, for its flags and for anything that listens or connects, and the recorded report against a run of the stand-ins. CI runs no browser, so the run itself is a local check.
- **Not run.** No real site, account or conversation. No browser on Windows or Linux, and not the person's own browser or profile.

**Reopen if** a run of the script needs a port, a real site or the person's own profile, a browser run gives a mark, a frame size or a standing the stand-ins do not, the page's tab asks for anything but its own files, or any pinned file changes. Hence 0.7.0 on the owner's Mac.
