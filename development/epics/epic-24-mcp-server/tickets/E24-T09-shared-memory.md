# E24-T09 · One trial memory for open chats and devices

## Summary

**Role** engineer. **Target** two options of the [thin MCP trial](../../../../docs/spikes/mcp-thin.md#one-shared-memory): `--shared`, with which open chats take turns with one memory, and `--git URL`, which shares that memory with the person's other devices through a git repository they choose. **Depends on** [E24-T08](E24-T08-trial-setup.md), whose setup command it extends.

**Origin** On 2026-12-23 the owner's second chat was refused because the first was still open. Asked how to make one memory work for every chat, the owner said: "We can use a git repo as an option to use across devices; can you try that and fix lock (as optional too)". The readings taken are in [decisions, 2026-12-23](../../../../docs/decisions.md#2026-12-23).

This is a trial over scripted text. It settles nothing of [Epic 53](../../epic-53-durable-across-years/README.md): not what may leave the machine in the product ([E53-T01](../../epic-53-durable-across-years/tickets/E53-T01-durability-decision.md)), nor how sync handles conflicting claims, withdrawal and erasure. It changes no crate and no record format.

## Tasks

1. Open the vault for one call at a time, so open chats take turns, and keep each open chat's entries in the spool until the chat ends.
2. Let recall read the records of every client that writes to the shared memory, and name each hit's client.
3. Seal each hook entry with a key that stays on the person's devices, and exchange the sealed entries through a branch of the person's repository.
4. Run git only in processes that never open the vault.
5. Add both options to the setup command, with its updates, uninstall and erasure.

## Acceptance criteria

- [ ] With `--shared`, open chats take turns with one memory: a second chat recalls the finished reply of a first that is still open, and a chat drained by several servers is written once and linked.
- [ ] With `--shared`, Claude Code and Codex read each other's records, each hit names its client, and a handover stays within the client that asks.
- [ ] With `--git`, a second device that has the key recalls what the first captured, in either direction and in either client, and a repository out of reach loses nothing.
- [ ] The repository holds only sealed entries: no text, key, client, session or name of the person. A device without the key is refused, and an entry made, moved or changed without it is not taken.
- [ ] Without the options the trial works as before, and a chat refused because another holds the memory says so in plain words.
- [ ] The setup command installs, updates, syncs and uninstalls a shared memory. It erases one only when no other project uses it, says what other devices and the repository keep, and refuses this project's own repository.

## Verification

```sh
cargo test --manifest-path spikes/mcp-thin/Cargo.toml --locked
python3 -B -m unittest discover -s spikes/mcp-thin/tests -p 'test_*.py' -v
```

## Result

Not closed: it waits for a CI run that passed. Built on 2026-12-23. Seen by hand that day on one Mac, on scripted text, with two private folders standing for two devices and a repository in a folder: a real Codex chat on the second recalled what a Claude Code chat on the first had said while that chat was open, and the Claude Code chat then recalled the Codex chat's reply. Not seen: two real computers, a hosted repository, or a live chat on Windows.

## Record

```record
trace = "ticket-walk/0"
subject = "task:shared-memory"
context = "epic-24"
goal = "Open chats, both clients and several devices can use one trial memory, each by the person's choice."
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "shared-turns"
says = "With `--shared`, open chats take turns with one memory: a second chat recalls the finished reply of a first that is still open, and a chat drained by several servers is written once and linked."
artifacts = [{ path = "spikes/mcp-thin/src/held.rs" }, { path = "spikes/mcp-thin/src/server.rs" }, { path = "spikes/mcp-thin/tests/shared.rs" }, { path = "docs/spikes/mcp-thin.md", section = "One shared memory" }]

[[claim]]
id = "shared-clients"
says = "With `--shared`, Claude Code and Codex read each other's records, each hit names its client, and a handover stays within the client that asks."
artifacts = [{ path = "spikes/mcp-thin/src/held.rs" }, { path = "spikes/mcp-thin/tests/shared.rs" }]

[[claim]]
id = "shared-devices"
says = "With `--git`, a second device that has the key recalls what the first captured, in either direction and in either client, and a repository out of reach loses nothing."
artifacts = [{ path = "spikes/mcp-thin/src/share.rs" }, { path = "spikes/mcp-thin/src/hook.rs" }, { path = "spikes/mcp-thin/tests/shared.rs" }, { path = "spikes/mcp-thin/tests/test_setup.py" }, { path = "docs/spikes/mcp-thin.md", section = "One shared memory" }]

[[claim]]
id = "shared-sealed"
says = "The repository holds only sealed entries: no text, key, client, session or name of the person. A device without the key is refused, and an entry made, moved or changed without it is not taken."
artifacts = [{ path = "spikes/mcp-thin/src/share.rs" }, { path = "spikes/mcp-thin/tests/shared.rs" }]

[[claim]]
id = "shared-optional"
says = "Without the options the trial works as before, and a chat refused because another holds the memory says so in plain words."
artifacts = [{ path = "spikes/mcp-thin/src/args.rs" }, { path = "spikes/mcp-thin/src/main.rs" }, { path = "spikes/mcp-thin/tests/stdio.rs" }, { path = "spikes/mcp-thin/tests/shared.rs" }]

[[claim]]
id = "shared-setup"
says = "The setup command installs, updates, syncs and uninstalls a shared memory. It erases one only when no other project uses it, says what other devices and the repository keep, and refuses this project's own repository."
artifacts = [{ path = "spikes/mcp-thin/setup.py" }, { path = "spikes/mcp-thin/tests/test_setup.py" }]
```
