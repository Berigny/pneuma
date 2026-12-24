# E24-T09 · One trial memory for open chats and devices

## Summary

**Role** engineer. **Target** two options of the [thin MCP trial](../../../../docs/spikes/mcp-thin.md#one-shared-memory): `--shared`, with which open chats take turns with one memory, and `--git URL`, which shares that memory with the person's other devices through a git repository they choose. **Depends on** [E24-T08](E24-T08-trial-setup.md), whose setup command it extends.

**Origin** On 2026-12-23 the owner's second chat was refused because the first was still open. Asked how to make one memory work for every chat, the owner said: "We can use a git repo as an option to use across devices; can you try that and fix lock (as optional too)". Later that day the owner pointed to two earlier projects of theirs "for how it does this by providing a DID for the agent that is minted on the [record] it writes, as the human too", and answered "Yes please" to adding ids, signatures, joining by approval and removal before trying it on two computers. The readings taken are in [decisions, 2026-12-23](../../../../docs/decisions.md#2026-12-23).

This is a trial over scripted text. It settles nothing of [Epic 53](../../epic-53-durable-across-years/README.md): not what may leave the machine in the product ([E53-T01](../../epic-53-durable-across-years/tickets/E53-T01-durability-decision.md)), nor how sync handles conflicting claims, withdrawal and erasure. It changes no crate and no record format: who wrote a record is kept beside the vault, not in it.

## Tasks

1. Open the vault for one call at a time, so open chats take turns, and keep each open chat's entries in the spool until the chat ends.
2. Let recall read the records of every client that writes to the shared memory, and name each hit's client.
3. Seal each hook entry with a key only the person's devices are given, and exchange the sealed entries through a branch of the person's repository.
4. Give the person, and each client on each device, an id, and sign each entry with a key of the device that wrote it. Name the writer in each recall result.
5. Let a device in by a code the person approves on the first device, and put one out so that nothing it sends later is taken.
6. Run git only in processes that never open the vault.
7. Add both options to the setup command, with its updates, uninstall and erasure.

## Acceptance criteria

- [x] With `--shared`, open chats take turns with one memory: a second chat recalls the finished reply of a first that is still open, and a chat drained by several servers is written once and linked.
- [x] With `--shared`, Claude Code and Codex read each other's records, each hit names its client, and a handover stays within the client that asks.
- [x] With `--git`, a second device that was let in recalls what the first captured, in either direction and in either client, and a repository out of reach loses nothing.
- [x] The repository holds only sealed entries, public keys and signed lists of devices: no text, secret key, client, session, id or name of the person.
- [x] Each entry is signed by the device that wrote it and names its author: the person for a prompt, and the client's own id, for the person, for a reply. An entry made, moved or changed by anyone else is not taken, another device of the memory included. Each recalled reply names its author and device.
- [x] A device sends and receives nothing until the first device approves its code, and nobody who can write the repository can let a device in. After a removal, nothing that device sends is taken, it cannot open what the others write, and what it sent before stays.
- [x] Without the options the trial works as before, and a chat refused because another holds the memory says so in plain words.
- [x] The setup command installs, updates, syncs and uninstalls a shared memory, and approves, lists and removes its devices. It erases one only when no other project uses it, says what other devices and the repository keep, and refuses this project's own repository.

## Verification

```sh
cargo test --manifest-path spikes/mcp-thin/Cargo.toml --locked
python3 -B -m unittest discover -s spikes/mcp-thin/tests -p 'test_*.py' -v
```

## Result

**Closed on 2026-12-24 at `71c65be`**, a later merge commit on main that holds this work, which was merged on 2026-12-23 in pull request 60, at merge commit `c3fc430`. CI run [51524839614](https://github.com/Berigny/pneuma/actions/runs/51524839614), main's push run at `71c65be`, passed in every job that ran, the macOS job among them; the nightly timings job was skipped. Its `macos` job ran the thin server's 65 Rust tests and the setup's 24 Python tests, and its `windows` job the same 24 Python tests. The record cites 28 tests by name, in 37 citations: 23 Rust tests from the `macos` job's report, and the setup's five tests of a shared memory from both jobs' reports. The files are pinned as they stood at `71c65be`, after the retry keys of [Epic 58](../../epic-58-memory-checks/README.md) had changed the hook, the code of the device list and these tests' shared helpers. Hence 0.7.0 recorded the completion in the plan.

Not verified. In every cited test a device is a private folder with its own keys, all on one CI machine, and the repository is a folder on that machine. Two real computers, a hosted repository and a live chat on Windows were never run, in CI or by hand. The Rust tests ran on macOS only: on Windows only the setup's Python tests ran. No live chat in either client ran in CI. What was seen by hand on 2026-12-23, below, is as it was and supports nothing.

Not closed: it waits for a CI run that passed. Built on 2026-12-23. Seen by hand that day on one Mac, on scripted text, with two private folders standing for two devices and a repository in a folder: a real Codex chat on the second recalled what a Claude Code chat on the first had said while that chat was open, and the Claude Code chat then recalled the Codex chat's reply. Seen again that day with the second device let in by its code. Not seen: two real computers, a hosted repository, or a live chat on Windows.

## Record

```record
trace = "ticket-walk/0"
subject = "task:shared-memory"
context = "epic-24"
goal = "Open chats, both clients and several devices can use one trial memory, each by the person's choice."
commit = "71c65bef9a25cae31cdba18a6c8545920a76285e"
path = ["0", "O", "X", "1", "2", "O", "X", "3"]

[[claim]]
id = "shared-turns"
says = "With `--shared`, open chats take turns with one memory: a second chat recalls the finished reply of a first that is still open, and a chat drained by several servers is written once and linked."
artifacts = [{ path = "spikes/mcp-thin/src/held.rs", sha256 = "71060c45b0d13eaeb3f3b0514a7311a9770fd512253d6e1c276267af58934cd6" }, { path = "spikes/mcp-thin/src/server.rs", sha256 = "a16c40018135e5cd55508ea1c071b5ca372171ca68c70d74dd72c19aff3982c0" }, { path = "spikes/mcp-thin/tests/shared.rs", sha256 = "45a728bae8d8eb1f53b73d04e4b5d8229a288201c233897c014d8765b817c3d4" }, { path = "docs/spikes/mcp-thin.md", section = "One shared memory", sha256 = "63e50a91f798db756c7e5d17fb7a4e86b78437375fa0f2e25232d6d633a29096" }]
captured = [
  { run = "51524839614", job = "macos", test = "pneuma-mcp-thin::shared::a_second_chat_recalls_what_an_open_first_chat_was_told", report = "5de6bf82e5663f70b97a7972cd0cc99a77a148338fe21f201675a140dd7b87b7" },
  { run = "51524839614", job = "macos", test = "pneuma-mcp-thin::shared::turns_split_between_servers_are_written_once_and_linked", report = "5de6bf82e5663f70b97a7972cd0cc99a77a148338fe21f201675a140dd7b87b7" },
  { run = "51524839614", job = "macos", test = "pneuma-mcp-thin::shared::a_reply_written_early_lacks_only_the_next_prompt", report = "5de6bf82e5663f70b97a7972cd0cc99a77a148338fe21f201675a140dd7b87b7" },
  { run = "51524839614", job = "macos", test = "pneuma-mcp-thin::shared::many_chats_at_once_each_get_their_turn", report = "5de6bf82e5663f70b97a7972cd0cc99a77a148338fe21f201675a140dd7b87b7" }
]

[[claim]]
id = "shared-clients"
says = "With `--shared`, Claude Code and Codex read each other's records, each hit names its client, and a handover stays within the client that asks."
artifacts = [{ path = "spikes/mcp-thin/src/held.rs", sha256 = "71060c45b0d13eaeb3f3b0514a7311a9770fd512253d6e1c276267af58934cd6" }, { path = "spikes/mcp-thin/tests/shared.rs", sha256 = "45a728bae8d8eb1f53b73d04e4b5d8229a288201c233897c014d8765b817c3d4" }]
captured = [
  { run = "51524839614", job = "macos", test = "pneuma-mcp-thin::shared::both_clients_read_one_memory_and_each_hit_names_its_client", report = "5de6bf82e5663f70b97a7972cd0cc99a77a148338fe21f201675a140dd7b87b7" }
]

[[claim]]
id = "shared-devices"
says = "With `--git`, a second device that was let in recalls what the first captured, in either direction and in either client, and a repository out of reach loses nothing."
artifacts = [{ path = "spikes/mcp-thin/src/share.rs", sha256 = "84fd2f871ed1763a0a04f74e1cbafb31f386b061805d18cf25d2e6f7d813dfed" }, { path = "spikes/mcp-thin/src/hook.rs", sha256 = "23480623491e7181df6b971a8f6b7270c5ce5cc3760407a7395ef31856f0bca8" }, { path = "spikes/mcp-thin/tests/shared.rs", sha256 = "45a728bae8d8eb1f53b73d04e4b5d8229a288201c233897c014d8765b817c3d4" }, { path = "spikes/mcp-thin/tests/test_setup.py", sha256 = "60d3e7e87c567c9c69e7258247b46a1ad3d309ce569018cc55c8d808e6b4c875" }, { path = "docs/spikes/mcp-thin.md", section = "One shared memory", sha256 = "63e50a91f798db756c7e5d17fb7a4e86b78437375fa0f2e25232d6d633a29096" }]
captured = [
  { run = "51524839614", job = "macos", test = "pneuma-mcp-thin::shared::a_chat_on_one_device_is_recalled_on_another_in_the_other_client", report = "5de6bf82e5663f70b97a7972cd0cc99a77a148338fe21f201675a140dd7b87b7" },
  { run = "51524839614", job = "macos", test = "pneuma-mcp-thin::shared::a_reply_is_sent_with_no_server_and_received_by_a_running_one", report = "5de6bf82e5663f70b97a7972cd0cc99a77a148338fe21f201675a140dd7b87b7" },
  { run = "51524839614", job = "macos", test = "pneuma-mcp-thin::shared::a_repository_out_of_reach_loses_nothing", report = "5de6bf82e5663f70b97a7972cd0cc99a77a148338fe21f201675a140dd7b87b7" },
  { run = "51524839614", job = "macos", test = "test_setup.Shared.test_two_devices_share_a_memory_through_git", report = "5de6bf82e5663f70b97a7972cd0cc99a77a148338fe21f201675a140dd7b87b7" },
  { run = "51524839614", job = "windows", test = "test_setup.Shared.test_two_devices_share_a_memory_through_git", report = "509bad3db6137807ba1573e0ab42d2f00947cdf8dd07941c42aca0da661db6f7" }
]

[[claim]]
id = "shared-sealed"
says = "The repository holds only sealed entries, public keys and signed lists of devices: no text, secret key, client, session, id or name of the person."
artifacts = [{ path = "spikes/mcp-thin/src/share.rs", sha256 = "84fd2f871ed1763a0a04f74e1cbafb31f386b061805d18cf25d2e6f7d813dfed" }, { path = "spikes/mcp-thin/src/roster.rs", sha256 = "c909ae02afe0924934c18f7c2d0f196e3db2c276a7ef3dc0f9fa974c1b1c472b" }, { path = "spikes/mcp-thin/tests/shared.rs", sha256 = "45a728bae8d8eb1f53b73d04e4b5d8229a288201c233897c014d8765b817c3d4" }]
captured = [
  { run = "51524839614", job = "macos", test = "pneuma-mcp-thin::shared::the_repository_holds_no_text_no_key_and_nothing_of_the_person", report = "5de6bf82e5663f70b97a7972cd0cc99a77a148338fe21f201675a140dd7b87b7" },
  { run = "51524839614", job = "macos", test = "pneuma-mcp-thin::lib::roster::tests::a_seal_opens_only_with_its_key_under_its_own_name", report = "5de6bf82e5663f70b97a7972cd0cc99a77a148338fe21f201675a140dd7b87b7" },
  { run = "51524839614", job = "macos", test = "pneuma-mcp-thin::lib::roster::tests::a_roster_is_read_only_from_its_first_device_and_under_its_number", report = "5de6bf82e5663f70b97a7972cd0cc99a77a148338fe21f201675a140dd7b87b7" }
]

[[claim]]
id = "shared-signed"
says = "Each entry is signed by the device that wrote it and names its author: the person for a prompt, and the client's own id, for the person, for a reply. An entry made, moved or changed by anyone else is not taken, another device of the memory included. Each recalled reply names its author and device."
artifacts = [{ path = "spikes/mcp-thin/src/roster.rs", sha256 = "c909ae02afe0924934c18f7c2d0f196e3db2c276a7ef3dc0f9fa974c1b1c472b" }, { path = "spikes/mcp-thin/src/share.rs", sha256 = "84fd2f871ed1763a0a04f74e1cbafb31f386b061805d18cf25d2e6f7d813dfed" }, { path = "spikes/mcp-thin/src/held.rs", sha256 = "71060c45b0d13eaeb3f3b0514a7311a9770fd512253d6e1c276267af58934cd6" }, { path = "spikes/mcp-thin/tests/shared.rs", sha256 = "45a728bae8d8eb1f53b73d04e4b5d8229a288201c233897c014d8765b817c3d4" }]
captured = [
  { run = "51524839614", job = "macos", test = "pneuma-mcp-thin::lib::roster::tests::an_entry_opens_only_as_its_own_device_signed_it", report = "5de6bf82e5663f70b97a7972cd0cc99a77a148338fe21f201675a140dd7b87b7" },
  { run = "51524839614", job = "macos", test = "pneuma-mcp-thin::lib::roster::tests::ids_have_the_record_formats_own_forms", report = "5de6bf82e5663f70b97a7972cd0cc99a77a148338fe21f201675a140dd7b87b7" },
  { run = "51524839614", job = "macos", test = "pneuma-mcp-thin::shared::what_another_wrote_into_the_repository_is_not_taken", report = "5de6bf82e5663f70b97a7972cd0cc99a77a148338fe21f201675a140dd7b87b7" },
  { run = "51524839614", job = "macos", test = "pneuma-mcp-thin::shared::a_chat_on_one_device_is_recalled_on_another_in_the_other_client", report = "5de6bf82e5663f70b97a7972cd0cc99a77a148338fe21f201675a140dd7b87b7" }
]

[[claim]]
id = "shared-approved"
says = "A device sends and receives nothing until the first device approves its code, and nobody who can write the repository can let a device in. After a removal, nothing that device sends is taken, it cannot open what the others write, and what it sent before stays."
artifacts = [{ path = "spikes/mcp-thin/src/roster.rs", sha256 = "c909ae02afe0924934c18f7c2d0f196e3db2c276a7ef3dc0f9fa974c1b1c472b" }, { path = "spikes/mcp-thin/src/share.rs", sha256 = "84fd2f871ed1763a0a04f74e1cbafb31f386b061805d18cf25d2e6f7d813dfed" }, { path = "spikes/mcp-thin/tests/shared.rs", sha256 = "45a728bae8d8eb1f53b73d04e4b5d8229a288201c233897c014d8765b817c3d4" }, { path = "docs/spikes/mcp-thin.md", section = "One shared memory", sha256 = "63e50a91f798db756c7e5d17fb7a4e86b78437375fa0f2e25232d6d633a29096" }]
captured = [
  { run = "51524839614", job = "macos", test = "pneuma-mcp-thin::shared::a_device_sends_and_reads_nothing_until_the_first_device_lets_it_in", report = "5de6bf82e5663f70b97a7972cd0cc99a77a148338fe21f201675a140dd7b87b7" },
  { run = "51524839614", job = "macos", test = "pneuma-mcp-thin::shared::a_device_joins_with_the_first_ones_code_and_a_refusal_leaves_nothing", report = "5de6bf82e5663f70b97a7972cd0cc99a77a148338fe21f201675a140dd7b87b7" },
  { run = "51524839614", job = "macos", test = "pneuma-mcp-thin::shared::nobody_who_can_write_the_repository_can_let_themselves_in", report = "5de6bf82e5663f70b97a7972cd0cc99a77a148338fe21f201675a140dd7b87b7" },
  { run = "51524839614", job = "macos", test = "pneuma-mcp-thin::shared::a_removed_device_can_neither_send_nor_read_what_comes_after", report = "5de6bf82e5663f70b97a7972cd0cc99a77a148338fe21f201675a140dd7b87b7" },
  { run = "51524839614", job = "macos", test = "pneuma-mcp-thin::lib::roster::tests::a_removed_device_keeps_what_it_sent_and_neither_reads_nor_writes_more", report = "5de6bf82e5663f70b97a7972cd0cc99a77a148338fe21f201675a140dd7b87b7" }
]

[[claim]]
id = "shared-optional"
says = "Without the options the trial works as before, and a chat refused because another holds the memory says so in plain words."
artifacts = [{ path = "spikes/mcp-thin/src/args.rs", sha256 = "db8e45cb69a35345ec915064b38d5bc179faec7ac17048d76e07eb372bfdcf96" }, { path = "spikes/mcp-thin/src/main.rs", sha256 = "e9ef19fd8b566f35d8d2d26e42793f5a4bec969c8b638b6095d7fc33e40119d8" }, { path = "spikes/mcp-thin/tests/stdio.rs", sha256 = "e9dc3387c246aaaa8bd437d294202ae086929a064a41419e2fa4214f67652a94" }, { path = "spikes/mcp-thin/tests/shared.rs", sha256 = "45a728bae8d8eb1f53b73d04e4b5d8229a288201c233897c014d8765b817c3d4" }]
captured = [
  { run = "51524839614", job = "macos", test = "pneuma-mcp-thin::lib::args::tests::each_flag_is_read_once", report = "5de6bf82e5663f70b97a7972cd0cc99a77a148338fe21f201675a140dd7b87b7" },
  { run = "51524839614", job = "macos", test = "pneuma-mcp-thin::stdio::a_code_tab_turn_closed_by_the_next_prompt_comes_back_from_recall_in_each_revision", report = "5de6bf82e5663f70b97a7972cd0cc99a77a148338fe21f201675a140dd7b87b7" },
  { run = "51524839614", job = "macos", test = "pneuma-mcp-thin::stdio::a_second_server_on_the_same_folder_is_refused", report = "5de6bf82e5663f70b97a7972cd0cc99a77a148338fe21f201675a140dd7b87b7" },
  { run = "51524839614", job = "macos", test = "pneuma-mcp-thin::shared::both_clients_read_one_memory_and_each_hit_names_its_client", report = "5de6bf82e5663f70b97a7972cd0cc99a77a148338fe21f201675a140dd7b87b7" },
  { run = "51524839614", job = "macos", test = "pneuma-mcp-thin::shared::a_vault_in_use_is_refused_in_plain_words_without_shared", report = "5de6bf82e5663f70b97a7972cd0cc99a77a148338fe21f201675a140dd7b87b7" }
]

[[claim]]
id = "shared-setup"
says = "The setup command installs, updates, syncs and uninstalls a shared memory, and approves, lists and removes its devices. It erases one only when no other project uses it, says what other devices and the repository keep, and refuses this project's own repository."
artifacts = [{ path = "spikes/mcp-thin/setup.py", sha256 = "6358639dd6719062cf527f9c026bc377547dc94e878405857be08dedb7cad181" }, { path = "spikes/mcp-thin/tests/test_setup.py", sha256 = "60d3e7e87c567c9c69e7258247b46a1ad3d309ce569018cc55c8d808e6b4c875" }]
captured = [
  { run = "51524839614", job = "macos", test = "test_setup.Shared.test_projects_and_clients_share_one_memory_while_their_chats_are_open", report = "5de6bf82e5663f70b97a7972cd0cc99a77a148338fe21f201675a140dd7b87b7" },
  { run = "51524839614", job = "windows", test = "test_setup.Shared.test_projects_and_clients_share_one_memory_while_their_chats_are_open", report = "509bad3db6137807ba1573e0ab42d2f00947cdf8dd07941c42aca0da661db6f7" },
  { run = "51524839614", job = "macos", test = "test_setup.Shared.test_an_update_keeps_the_shared_memory_and_another_name_is_another_memory", report = "5de6bf82e5663f70b97a7972cd0cc99a77a148338fe21f201675a140dd7b87b7" },
  { run = "51524839614", job = "windows", test = "test_setup.Shared.test_an_update_keeps_the_shared_memory_and_another_name_is_another_memory", report = "509bad3db6137807ba1573e0ab42d2f00947cdf8dd07941c42aca0da661db6f7" },
  { run = "51524839614", job = "macos", test = "test_setup.Shared.test_two_devices_share_a_memory_through_git", report = "5de6bf82e5663f70b97a7972cd0cc99a77a148338fe21f201675a140dd7b87b7" },
  { run = "51524839614", job = "windows", test = "test_setup.Shared.test_two_devices_share_a_memory_through_git", report = "509bad3db6137807ba1573e0ab42d2f00947cdf8dd07941c42aca0da661db6f7" },
  { run = "51524839614", job = "macos", test = "test_setup.Shared.test_a_shared_memory_is_erased_only_when_no_other_project_uses_it", report = "5de6bf82e5663f70b97a7972cd0cc99a77a148338fe21f201675a140dd7b87b7" },
  { run = "51524839614", job = "windows", test = "test_setup.Shared.test_a_shared_memory_is_erased_only_when_no_other_project_uses_it", report = "509bad3db6137807ba1573e0ab42d2f00947cdf8dd07941c42aca0da661db6f7" },
  { run = "51524839614", job = "macos", test = "test_setup.Shared.test_this_projects_own_repository_is_refused", report = "5de6bf82e5663f70b97a7972cd0cc99a77a148338fe21f201675a140dd7b87b7" },
  { run = "51524839614", job = "windows", test = "test_setup.Shared.test_this_projects_own_repository_is_refused", report = "509bad3db6137807ba1573e0ab42d2f00947cdf8dd07941c42aca0da661db6f7" }
]
```
