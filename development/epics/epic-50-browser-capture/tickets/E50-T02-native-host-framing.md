# E50-T02 · Spike the native host's message framing

## Record

```record
trace = "ticket-walk/0"
subject = "task:native-host-framing"
context = "epic-50"
goal = "Second audit section 3.2. Spike the native host's message framing."
commit = "b3e821648e1bfea512a7bb3fb98c8bfd7a999c38"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "rule-50-02"
says = "A host on standard input and output reads and writes length-prefixed frames, refuses oversized, truncated and malformed frames, works in binary mode on each platform, and makes no network call, shown in the `no-network` job."
artifacts = [
  { path = "tools/check_workflow.py", sha256 = "25c79cff6c4ea36c70f81d483154cca0482705e6d0f351002a2bbbf45d38702a" },
  { path = "tools/tests/test_no_network.py", sha256 = "d21c5f391d1f5f45a85f2267252959363a80eaa79e89202aacb5eb299e92692e" },
  { path = "spikes/browser-capture/Cargo.toml", sha256 = "055facc19b4a62723f5710974762b63148cdf6969fb9928fd5011733bab5ccfc" },
  { path = "spikes/browser-capture/Cargo.lock", sha256 = "127146750cac2f5f52315532b3c36f22c41781830200ea79d421b9e8d14fc947" },
  { path = "spikes/browser-capture/src/main.rs", sha256 = "b688c089c6efe932a1a2602743f34a2a6eb43d1a570a1a36d7ac7dbfec211756" },
  { path = "spikes/browser-capture/src/lib.rs", sha256 = "dd0b40adfbec482b1f7d7465e893433b732cebf6ba89bf7c95ecc313e49d97af" },
  { path = "spikes/browser-capture/README.md", sha256 = "90c1e3d6752f2418ce218f04e8dbfbbc44d5e8b3a8e73f5d6461096257eacdb7" },
  { path = "spikes/browser-capture/tests/framing.rs", sha256 = "9295ba32f4e259aa2e22bf8115bb791af1bfc9dc7d0a7a0dc5ff8eafb057dc0f" },
  { path = ".github/workflows/ci.yml", sha256 = "72de6ee2173037d5034ff14f45b083b49147a2e6d967c5e55d84eaa7738f08e8" }
]
captured = [
  { run = "51693363985", job = "no-network", test = "pneuma-browser-capture::framing::lengths_are_bounded_before_allocation_and_before_writing", report = "b8f05b41157434c5a5a316becc6ac7d6c10ff700926d6d4208bc9458eaeb368b" },
  { run = "51693363985", job = "no-network", test = "pneuma-browser-capture::framing::only_an_empty_boundary_is_clean_eof", report = "b8f05b41157434c5a5a316becc6ac7d6c10ff700926d6d4208bc9458eaeb368b" },
  { run = "51693363985", job = "no-network", test = "pneuma-browser-capture::framing::binary_stdio_preserves_newline_bytes_and_multibyte_text", report = "b8f05b41157434c5a5a316becc6ac7d6c10ff700926d6d4208bc9458eaeb368b" },
  { run = "51693363985", job = "no-network", test = "pneuma-browser-capture::framing::malformed_input_emits_no_reply_or_payload", report = "b8f05b41157434c5a5a316becc6ac7d6c10ff700926d6d4208bc9458eaeb368b" },
  { run = "51693363985", job = "windows", test = "?::framing-112db002ad6bd908.exe::binary_stdio_preserves_newline_bytes_and_multibyte_text", report = "eff2097654a62112bf2b2cbc9a52acc4f60f2812cd76b2147ae81f255885ade3" },
  { run = "51693363985", job = "macos", test = "pneuma-browser-capture::framing::binary_stdio_preserves_newline_bytes_and_multibyte_text", report = "f046f15ff81fea193ab642e599f03c50d350e510c8c1f7456152a110be4e40e6" }
]
checks = [
  { command = "cargo test --locked --manifest-path spikes/browser-capture/Cargo.toml --test framing", by = "local" }
]
```

## Summary

**Role** engineer. **Depends on** [E50-T01](E50-T01-extension-decision.md).

**Origin** Second audit section 3.2. Read the [contract](../epic-50.contract.yaml), [claim register](../claim-register.yaml), [synthesis](../findings/SYNTHESIS.md) and [roadmap](../../../roadmap.md) before starting.

## Tasks

1. Write the host under `spikes/browser-capture/` with its own manifest.
2. Test frame limits, a cut frame, a wrong length and binary mode.
3. Run its tests inside the `no-network` job.

## Acceptance criteria

- [x] RULE-50-02. A host on standard input and output reads and writes length-prefixed frames, refuses oversized, truncated and malformed frames, works in binary mode on each platform, and makes no network call, shown in the `no-network` job.

## Verification

```sh
hence query explain ready-native-host-framing development/epics/epic-50-browser-capture/epic-50-browser-capture.spl
cargo test --manifest-path spikes/browser-capture/Cargo.toml --locked --test framing
```

Use [the ticket procedure](../../../INITIATION.md). Confirm readiness before implementation. Wire new checks into a named CI job and retain its test report. Add the job definition to the artifacts if it changes. Keep local measurements under `checks`. Pin only after a passing run and cite the jobs that verify this claim.

## Result

After E50-T01 at `7d50446`, Hence derived readiness. Four local tests exercised the actual host over binary pipes, the symmetric one MiB cap, malformed input and every cut of a short frame. No browser, live account or persisted conversation is involved. Reopen for any accepted malformed frame, partial write on refused input, platform-specific byte change or network use.

[CI run 51693363985](https://github.com/Berigny/pneuma/actions/runs/51693363985) passed on main at b3e8216. The framing cases passed inside the isolated network namespace. Binary pipes also passed on Windows and macOS. The host has no live browser binding.
