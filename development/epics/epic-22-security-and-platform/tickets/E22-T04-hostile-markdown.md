# E22-T04 · Test hostile markdown rendering

## Summary

**Role** engineer. **Target** `spikes/render-probe/`: a rendering prototype for record text, and synthetic hostile records it must render inert. **Depends on** [E18-T99](../../epic-18-mac-workspace/tickets/E18-T99-finalise.md); inside this plan it is a root task (`no-deps-hostile-markdown`).

## Tasks

1. Write synthetic records with a script tag, inline event handlers, a `javascript:` link, remote images, a link to a remote page, an iframe and raw HTML.
2. Render each in the prototype, in the kind of web view the viewer will use, with remote loads blocked.
3. Check that no script runs, by a marker each script would set.
4. Check with a network log on the Mac that nothing remote loads.
5. Record each case's outcome with the web view and macOS versions.

## Acceptance criteria

- [x] RULE-22-03. Every planted case renders inert.
- [x] RULE-22-03. No case sets its marker, and the network log shows no request.

## Verification

On the owner's Mac, from the repository root:

```sh
sw_vers -productVersion
ls spikes/render-probe/cases
```

Open each case in the prototype with the network log running, as the prototype's README says, and record the outcomes. Then `HENCE_AGENT=engineer hence task complete hostile-markdown development/epics/epic-22-security-and-platform/epic-22-security-and-platform.spl --agent engineer`.

## Notes

Hostile markdown is a security check of [design 10, phase 0](../../../../docs/design.md#phase-0-decisions-contract-spikes), and the last row of [foundation 8.1](../../../../docs/foundation.md#81-phase-0-items) leaves it outside.

The docs do not set how the viewer renders record text. The prototype records the choice it tests, and [E27-T01](../../epic-27-viewer/tickets/E27-T01-timeline-and-record-view.md) takes the settings that kept every case inert.

Records are synthetic, made for the test ([AGENTS.md](../../../../AGENTS.md#data)).

## Result

Built and run on the owner's Mac on 2026-12-16. No CI run has passed yet.

**Versions.** macOS 26.5.2 (25F84) on an Intel Mac (x86_64); WebKit 21624 (bundle version 21624.2.5.11.8), the system WKWebView; Xcode 26.5 (17F42), Swift 6.3.2.

**The choice tested.** WKWebView, the macOS web view the viewer's JavaScript will run in, driven by `spikes/render-probe/probe.swift`. Record text is rendered by the viewer's own renderer, `viewer/render.js`: a small Markdown subset built as DOM nodes from a fixed list of tags, with no attribute from the record and record text only as text nodes; raw HTML shows as text, and links and images show as their label and address in plain text. The web view adds a content security policy with no `unsafe-inline` and every load source `'none'`, a content rule list that blocks every load but the page's own, a navigation delegate that refuses every navigation after the page's own load, no new windows, a non-persistent data store and the fraudulent-website warning off. The [probe's README](../../../../spikes/render-probe/README.md) lists the settings E27-T01 takes.

**The network log.** A listener on 127.0.0.1, the only host the cases name, logs every request with its time, and each request is given to the run that was going when it came. The driver adds the web view's own report: resources loaded, navigations and windows asked for, requests to the page's scheme, and the page's address at the end. No packet capture was taken (it needs root); no case names any other host.

**Outcomes.** `python3 -I spikes/render-probe/run.py`, each case in a fresh web view under four modes. Guarded is the setting under test; renderer-only and settings-only each keep one layer; the control has neither and shows the markers and the listener catch a breach. "Refused" counts navigations the delegate refused.

| Case | guarded | renderer-only | settings-only | control |
|---|---|---|---|---|
| 01 script tag | inert | inert | inert | markers 01a, 01b, 01c; 2 listener hits |
| 02 event handlers | inert | inert | inert | markers 02a to 02f; 2 listener hits |
| 03 `javascript:` link | inert | inert | inert | markers 03a to 03d |
| 04 remote images | inert | inert | inert | 8 listener hits |
| 05 remote page link | inert | inert | inert, 3 refused | 1 listener hit (the `ping`); 3 navigations; 1 window refused |
| 06 iframe | inert | inert | inert, 2 refused | markers 06a, 06b; 4 listener hits; 3 navigations |
| 07 raw HTML | inert | inert | inert, 1 refused | the remote page's marker; 4 listener hits; 1 navigation |
| 08 demo record | inert | inert | inert, 2 refused | markers 08a, 08b, 08d and the remote page's; 3 listener hits; 1 navigation |

Under guarded, no marker was set, no dialog opened, the listener logged no request, the page loaded no resource and asked for no navigation or window, and each case showed in full as text, with every marker name and address visible. The listener's 24 requests all came during control runs. The probe's tests (`python3 -I -m unittest discover -s spikes/render-probe -p 'test_*.py' -v`) passed, 15 of 15, on this Mac.

**CI.** CI's `macos` job runs the probe's tests in the step "The render probe's tests", after the thin MCP spike's, through the test report's prefix, so a record can cite them in `test-report-macos` ([CI contract](../../../../docs/contracts/ci.md), reading 51). On macOS the tests never skip: if the runner lacks `xcrun` or `swiftc`, cannot build the driver, cannot listen on 127.0.0.1 or cannot load a web view, they fail and say which.

## Closed

**Closed on 2026-12-16.** Pull request 36's CI and mutants runs passed 29 of 29 checks, with the render probe's tests in the `macos` job (CI contract reading 51). Merged to main as `16601ec`, whose CI run 49762225114 passed 10 of 10 jobs; the record is pinned at that commit. Both claims cite the probe's tests by name in the `macos` job's `test-report-macos`, run on `macos-latest`'s WKWebView there. The plan's task `hostile-markdown` is complete.

## Record

Checked by `development/tools/plan_walk.py` ([ticket records](../../../ticket-records.md)). At close: pin at the commit CI passed with `plan_walk.py --at <commit> --pin`, and cite the run under `captured`.

```record
trace = "ticket-walk/0"
subject = "task:hostile-markdown"
context = "epic-22"
goal = "Record text with script, remote images, links and raw HTML renders inert: no script runs and nothing remote loads."
commit = "16601ec446a34dffbb75e2ee3a1e687620ef856b"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-22-03-inert"
says = "Every planted case renders inert."
artifacts = [{ path = "spikes/render-probe/viewer/render.js", sha256 = "563a6dd8dbf446b535ffb3b34a5ec43037511e538f118eab44e741d18bbb1c04" },
             { path = "spikes/render-probe/probe.swift", sha256 = "1b23300e9c96c8fef8e3323d4ab6abbd034afd07b3f5dc2b2fd4f87c18963a09" },
             { path = "spikes/render-probe/run.py", sha256 = "076df1ffaf0c6afa5d008dd3fe208d8c876039371b139b80b9adc87fe6b43ce5" },
             { path = "spikes/render-probe/test_render_probe.py", sha256 = "d5bf883112e21669542fbe98ecc29b158fd505bad67c833bc7fa382dc5701e32" },
             { path = "development/epics/epic-22-security-and-platform/tickets/E22-T04-hostile-markdown.md", section = "Result", sha256 = "1302f83f4224f9a3a93cb3ce0b8a8747d389f62ba151002429eb486abb72a8ac" }]
checks = [{ command = "python3 -I -m unittest discover -s spikes/render-probe -p 'test_*.py' -v", by = "local" }]
captured = [
  { run = "49762225114", job = "macos", test = "test_render_probe.TestRender.test_guarded_cases_render_inert", report = "e5d32f0487571dce3509d7b4d47945199a5a75f95d5a549c1576cbe4689ad568" },
  { run = "49762225114", job = "macos", test = "test_render_probe.TestRender.test_renderer_alone_keeps_cases_inert", report = "e5d32f0487571dce3509d7b4d47945199a5a75f95d5a549c1576cbe4689ad568" },
  { run = "49762225114", job = "macos", test = "test_render_probe.TestRender.test_web_view_settings_alone_keep_cases_inert", report = "e5d32f0487571dce3509d7b4d47945199a5a75f95d5a549c1576cbe4689ad568" },
  { run = "49762225114", job = "macos", test = "test_render_probe.TestRender.test_control_breaks_out_in_every_case", report = "e5d32f0487571dce3509d7b4d47945199a5a75f95d5a549c1576cbe4689ad568" },
  { run = "49762225114", job = "macos", test = "test_render_probe.TestRender.test_safe_rendering_shows_the_record_as_text", report = "e5d32f0487571dce3509d7b4d47945199a5a75f95d5a549c1576cbe4689ad568" },
  { run = "49762225114", job = "macos", test = "test_render_probe.TestCases.test_each_kind_the_ticket_lists_is_planted", report = "e5d32f0487571dce3509d7b4d47945199a5a75f95d5a549c1576cbe4689ad568" },
  { run = "49762225114", job = "macos", test = "test_render_probe.TestCI.test_ci_s_macos_job_runs_the_probe_s_tests", report = "e5d32f0487571dce3509d7b4d47945199a5a75f95d5a549c1576cbe4689ad568" },
]

[[claim]]
id = "rule-22-03-no-marker-no-request"
says = "No case sets its marker, and the network log shows no request."
artifacts = [{ path = "spikes/render-probe/run.py", sha256 = "076df1ffaf0c6afa5d008dd3fe208d8c876039371b139b80b9adc87fe6b43ce5" },
             { path = "spikes/render-probe/test_render_probe.py", sha256 = "d5bf883112e21669542fbe98ecc29b158fd505bad67c833bc7fa382dc5701e32" },
             { path = "development/epics/epic-22-security-and-platform/tickets/E22-T04-hostile-markdown.md", section = "Result", sha256 = "1302f83f4224f9a3a93cb3ce0b8a8747d389f62ba151002429eb486abb72a8ac" }]
checks = [{ command = "python3 -I spikes/render-probe/run.py", by = "local" }]
captured = [
  { run = "49762225114", job = "macos", test = "test_render_probe.TestRender.test_guarded_page_asks_for_nothing", report = "e5d32f0487571dce3509d7b4d47945199a5a75f95d5a549c1576cbe4689ad568" },
  { run = "49762225114", job = "macos", test = "test_render_probe.TestRender.test_listener_logs_only_control_runs", report = "e5d32f0487571dce3509d7b4d47945199a5a75f95d5a549c1576cbe4689ad568" },
  { run = "49762225114", job = "macos", test = "test_render_probe.TestRender.test_control_sets_markers_of_each_script_kind", report = "e5d32f0487571dce3509d7b4d47945199a5a75f95d5a549c1576cbe4689ad568" },
  { run = "49762225114", job = "macos", test = "test_render_probe.TestCases.test_every_script_sets_a_marker", report = "e5d32f0487571dce3509d7b4d47945199a5a75f95d5a549c1576cbe4689ad568" },
  { run = "49762225114", job = "macos", test = "test_render_probe.TestCases.test_cases_name_no_host_but_the_listener", report = "e5d32f0487571dce3509d7b4d47945199a5a75f95d5a549c1576cbe4689ad568" },
]
```
