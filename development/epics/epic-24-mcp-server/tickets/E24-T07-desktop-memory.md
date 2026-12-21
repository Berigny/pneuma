# E24-T07 · Local desktop memory trial

```record
trace = "ticket-walk/0"
subject = "task:desktop-memory"
context = "epic-24"
goal = "The owner requested connection, memory and explanations over the early MCP server. Use only scripted data in a throwaway project."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "desktop-connect"
says = "The local plugin connects over stdio on Windows and the vault and store flush their files and folders without changing their formats."
artifacts = [
  {path="crates/pneuma-store/src/files.rs"}, {path="crates/pneuma-store/src/lib.rs"},
  {path="crates/pneuma-store/src/sqlite/lease.rs"}, {path="crates/pneuma-store/src/sqlite/mod.rs"},
  {path="crates/pneuma-vault/src/durable.rs"}, {path="crates/pneuma-vault/src/anchor_file.rs"},
  {path="crates/pneuma-vault/src/erasure.rs"}, {path="crates/pneuma-vault/src/lib.rs"},
  {path="crates/pneuma-vault/src/sweep.rs"}, {path="crates/pneuma-vault/src/vault.rs"},
  {path="plugins/pneuma/mcp.json"}, {path="plugins/pneuma/plugin.json"}, {path="plugins/pneuma/launch.cjs"},
  {path=".agents/plugins/marketplace.json"}, {path="spikes/mcp-thin/install.ps1"},
  {path="spikes/mcp-thin/src/args.rs"}, {path="spikes/mcp-thin/src/main.rs"},
  {path="spikes/mcp-thin/Cargo.toml"}, {path="spikes/mcp-thin/src/lib.rs"}
]
checks = [{command="cargo test --locked --manifest-path spikes/mcp-thin/Cargo.toml",by="local"}, {command="python -B spikes/mcp-thin/desktop_trial.py --codex <native-executable>",by="local"}]

[[claim]]
id = "desktop-recall"
says = "A witnessed synthetic reply is found after restart. Missing or mismatched evidence cannot promote a reply."
artifacts = [{path="spikes/mcp-thin/src/hook.rs"}, {path="spikes/mcp-thin/src/spool.rs"}, {path="plugins/pneuma/skills/remember/SKILL.md"}, {path="plugins/pneuma/skills/recall/SKILL.md"}, {path="spikes/mcp-thin/tests/stdio.rs"}]
checks = [{command="cargo test --locked --manifest-path spikes/mcp-thin/Cargo.toml",by="local"}, {command="python -B spikes/mcp-thin/desktop_trial.py --codex <native-executable>",by="local"}]

[[claim]]
id = "desktop-reasons"
says = "The agent can cite the record, the facts counted and their rule versions, and abstain on unsupported conflicts."
artifacts = [{path="spikes/mcp-thin/src/held.rs"}, {path="plugins/pneuma/skills/reconcile/SKILL.md"}, {path="plugins/pneuma/skills/investigate/SKILL.md"}]
checks = [{command="cargo test --locked --manifest-path spikes/mcp-thin/Cargo.toml",by="local"}, {command="python -B spikes/mcp-thin/desktop_trial.py --codex <native-executable>",by="local"}]

[[claim]]
id = "desktop-handover"
says = "A new session can check a text-free pin for eligible local context. A changed pin, withdrawn access or tainted record yields no reference."
artifacts = [{path="spikes/mcp-thin/src/server.rs"}, {path="spikes/mcp-thin/src/held.rs"}, {path="spikes/mcp-thin/tests/stdio.rs"}, {path="spikes/mcp-thin/desktop_trial.py"}, {path="plugins/pneuma/skills/handover/SKILL.md"}]
checks = [{command="cargo test --locked --manifest-path spikes/mcp-thin/Cargo.toml",by="local"}, {command="python -B spikes/mcp-thin/desktop_trial.py --codex <native-executable>",by="local"}]
```

Each claim is an acceptance criterion. This trial extends E24-T06 independently of the full server handoff. For a new exercise the reviewer records `stretch-desktop-memory-selected` in the plan. The store changes cover Windows sync handles and lock diagnostics. The record formats and the single writer lease stay unchanged.
