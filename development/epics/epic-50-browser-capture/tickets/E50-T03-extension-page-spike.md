# E50-T03 · Spike capture from a synthetic local chat page

## Record

```record
trace = "ticket-walk/0"
subject = "task:extension-page-spike"
context = "epic-50"
goal = "Second audit section 3.2. Spike capture from a synthetic local chat page."
commit = "080249483ae67544f0a6d380f3d20a3af9405396"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-50-03"
says = "On a synthetic local page, the extension reads the completed reply from the response and from the rendered text, the two copies are compared as the design compares witnesses, and the host hands both to a test vault. No real site or account is used."
artifacts = [
  { path = "spikes/browser-capture/README.md", sha256 = "476f91736d2518c2d02572c0451a8a434506bc5bc98774d1331bd22a5496ffdb" },
  { path = "development/epics/epic-50-browser-capture/findings/01-page-spike.md", sha256 = "180692f04036eb7466433fa5d08ec73bf73be671f4ec39145bf93613febd3418" },
  { path = "spikes/browser-capture/page/chat.html", sha256 = "a77bfdf3197b4154d2ede934286027cd1c4aa13b1828233f6fd7995bf74221a5" },
  { path = "spikes/browser-capture/page/chat.js", sha256 = "6fb4f07306ffafb4999ce7a5150fe29854741308e4f74dd7f45d6bb38cee8d3a" },
  { path = "spikes/browser-capture/page/replies.js", sha256 = "fe31eb199abb2d17c250125b436b52671536d3fca0ba9bec72410c2b330af25c" },
  { path = "spikes/browser-capture/extension/manifest.json", sha256 = "0caa295556fe2593971cd8b41195ea5bea391fad581801b96fa8eb9c30643967" },
  { path = "spikes/browser-capture/extension/tap.js", sha256 = "1873a100a40bd59b043897c1fc3bfbfe9d364a407379183186a2a3251b4f67e0" },
  { path = "spikes/browser-capture/extension/content.js", sha256 = "add65d155b384522813790c2da54e9efced8282e2f7954481fb5174169ce9656" },
  { path = "spikes/browser-capture/extension/background.js", sha256 = "918d87fbc8ab6ea7cc032fe9759150c51cbbb33d03facc9f70895f7b8d765070" },
  { path = "spikes/browser-capture/src/bin/pneuma-page-host.rs", sha256 = "1c6d028c8b1c978d5f5caf32163b09444d990397fe4ee217384743c7ad06afcf" },
  { path = "spikes/browser-capture/Cargo.toml", sha256 = "df84274b8ececcc4c7d981a0d8bff43cb7925bf8118bb6021445bcfc40d6197a" },
  { path = "spikes/browser-capture/Cargo.lock", sha256 = "4f9b53665aa561fdf6dc9e2c8c5e7dc41f55ac8d2be3b17dff3a1d00c84c67cd" },
  { path = "spikes/browser-capture/tests/host.rs", sha256 = "425a15c9bd71130edbb8fcac6aca05f6e84b0d77f1527f0a6993419279ba6148" },
  { path = "spikes/browser-capture/tests/page.rs", sha256 = "e889580457acca055db2c71c473121e98694baa687e9a766cbc5f9c9e4c27a70" },
  { path = "spikes/browser-capture/tests/common/mod.rs", sha256 = "3f362a51453b9444d0a471559239a1567863e84e6449cd6ebfcaa7b11a5e81fb" },
  { path = "spikes/browser-capture/tests/node/drive.mjs", sha256 = "c29117a032f77d756dcd7e499804862862e805f6878da06f8fea22ad3a5c7722" },
  { path = "spikes/browser-capture/tests/node/dom.mjs", sha256 = "7970f6931d3bbed678dd89a185a262f850bfac91901340930f016169f0af77d9" },
  { path = "spikes/browser-capture/by-hand/native-host.example.json", sha256 = "3d4b4264966ba03623bb03b3160c7b86ccbf68f3e0407d0f39d8e5a173dbc5ee" },
  { path = "spikes/browser-capture/by-hand/page-host.sh", sha256 = "cb4b81d1d55992f0a3dd12da5f73c2114880070bd75687febea1ab67a8839b75" },
  { path = ".github/workflows/ci.yml", sha256 = "a22064ffe7905f088f6d1ec1f6ff7e5df450259c52f24a4106686984dce40e38" }
]
checks = [
  { command = "hence query explain ready-extension-page-spike development/epics/epic-50-browser-capture/epic-50-browser-capture.spl", by = "local" },
  { command = "cargo test --manifest-path spikes/browser-capture/Cargo.toml --locked", by = "local" },
  { command = "cargo test --manifest-path spikes/browser-capture/Cargo.toml --locked --test host --test page", by = "local" },
  { command = "cargo clippy --manifest-path spikes/browser-capture/Cargo.toml --locked --all-targets -- -D warnings", by = "local" },
  { command = "cargo fmt --manifest-path spikes/browser-capture/Cargo.toml -- --check", by = "local" },
  { command = "python3 -I tools/check_workflow.py", by = "local" }
]
captured = [
  { run = "51886624944", job = "no-network", test = "pneuma-browser-capture::host::a_message_that_is_no_reply_is_refused_by_its_code_and_nothing_is_written", report = "f2bdd3b2f71ae9493d3e4eab4667813f7bd5d11cd07ec4d5244e9f701d0fbc96" },
  { run = "51886624944", job = "no-network", test = "pneuma-browser-capture::host::a_second_delivery_writes_nothing", report = "f2bdd3b2f71ae9493d3e4eab4667813f7bd5d11cd07ec4d5244e9f701d0fbc96" },
  { run = "51886624944", job = "no-network", test = "pneuma-browser-capture::host::a_message_of_the_limit_is_written_and_one_byte_more_ends_the_host", report = "f2bdd3b2f71ae9493d3e4eab4667813f7bd5d11cd07ec4d5244e9f701d0fbc96" },
  { run = "51886624944", job = "no-network", test = "pneuma-browser-capture::host::keeping_the_join_counts_one_adaptation_item_for_each_equal_copy", report = "f2bdd3b2f71ae9493d3e4eab4667813f7bd5d11cd07ec4d5244e9f701d0fbc96" },
  { run = "51886624944", job = "no-network", test = "pneuma-browser-capture::host::the_host_refuses_a_folder_inside_the_repository_and_arguments_it_does_not_know", report = "f2bdd3b2f71ae9493d3e4eab4667813f7bd5d11cd07ec4d5244e9f701d0fbc96" },
  { run = "51886624944", job = "no-network", test = "pneuma-browser-capture::host::a_capture_has_the_standing_of_one_paste_and_no_more", report = "f2bdd3b2f71ae9493d3e4eab4667813f7bd5d11cd07ec4d5244e9f701d0fbc96" },
  { run = "51886624944", job = "no-network", test = "pneuma-browser-capture::host::both_copies_reach_the_vault_as_pastes_and_read_back_byte_for_byte", report = "f2bdd3b2f71ae9493d3e4eab4667813f7bd5d11cd07ec4d5244e9f701d0fbc96" },
  { run = "51886624944", job = "no-network", test = "pneuma-browser-capture::host::the_two_copies_are_compared_as_the_design_compares_a_copy_with_its_reply", report = "f2bdd3b2f71ae9493d3e4eab4667813f7bd5d11cd07ec4d5244e9f701d0fbc96" },
  { run = "51886624944", job = "no-network", test = "pneuma-browser-capture::page::the_manifest_matches_the_local_page_alone_and_asks_for_native_messaging_alone", report = "f2bdd3b2f71ae9493d3e4eab4667813f7bd5d11cd07ec4d5244e9f701d0fbc96" },
  { run = "51886624944", job = "no-network", test = "pneuma-browser-capture::page::the_page_and_the_extension_name_no_site_and_call_nothing_that_connects", report = "f2bdd3b2f71ae9493d3e4eab4667813f7bd5d11cd07ec4d5244e9f701d0fbc96" },
  { run = "51886624944", job = "no-network", test = "pneuma-browser-capture::page::the_page_and_the_extension_run_in_node_and_the_host_writes_both_copies", report = "f2bdd3b2f71ae9493d3e4eab4667813f7bd5d11cd07ec4d5244e9f701d0fbc96" }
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

- [x] RULE-50-03. On a synthetic local page, the extension reads the completed reply from the response and from the rendered text, the two copies are compared as the design compares witnesses, and the host hands both to a test vault. No real site or account is used.

## Verification

```sh
hence query explain ready-extension-page-spike development/epics/epic-50-browser-capture/epic-50-browser-capture.spl
cargo test --manifest-path spikes/browser-capture/Cargo.toml --locked --test host --test page
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

Closed at `0802494` (2026-12-26). In [CI run 51886624944](https://github.com/Berigny/pneuma/actions/runs/51886624944) on main the `no-network` job ran the host's eight tests and the page's three inside the network namespace, after its canary, and all passed. The record cites those eleven. The run's macOS job was cancelled before a runner took it, so the workflow's conclusion was failure; the same tests had passed on macOS, Linux and Windows on the pull request's own run at `3975b18`. [Finding](../findings/01-page-spike.md)

- **Agreement.** Of eleven scripted replies, the two copies agree on seven and differ on three: rendered marks, a tab shown as a space, and a space dropped before an inner line end. One is too large for a message and is held back by the extension.
- **Standing.** Every record is a paste that nothing matches: collapsed, with the counts of one paste written with no host. The capturer's join of a second paste of the same text is left out, since a second read is not the person's second paste.
- **Size.** With both copies in one 1,048,576-byte message, the largest reply is 524,238 bytes of text that JSON does not escape.
- **Independence.** The two copies are one response read twice, and both pass through the page's own world.

**Not in the cited run.** No browser. CI runs the page's and the extension's scripts in Node with stand-ins. A by-hand run in a headless test browser on the owner's Mac on 2026-12-26, with the unpacked extension, the browser's own native messaging and the built host, gave the same eleven outcomes and the same message sizes; it is a local check and supports nothing here.

**Reopen if** the host or the vault opens a network connection, the extension matches anything but the local page, a capture gets standing above a paste, or any pinned file changes. Hence 0.7.0 on the owner's Mac.
