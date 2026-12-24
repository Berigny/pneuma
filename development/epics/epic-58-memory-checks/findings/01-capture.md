# Finding 01 · Retrying a finished turn

[The scripted cases](../../../../spikes/mcp-thin/tests/capture_custody.rs) send synthetic hooks to the binary and inspect its replies over stdio. Each server test uses its own temporary vault. The upgrade case exercises the entry reader directly. Run them from the checkout with `cargo test --locked --manifest-path spikes/mcp-thin/Cargo.toml --test capture_custody`.

## What went wrong

At `8d2e896` the adapter used the spool filename for every delivery. Reading the same file twice found its first receipt. Running the hook again made another file. A completed turn sent again after restart wrote a second Thin reply. In a shared chat, sending the stop again advanced the log from 14 to 18. Both copies passed integrity checks.

[The delivery keys](../../../../docs/spikes/mcp-thin.md#delivery-keys) let a retry of a new `codex-cli` turn reach its first receipt. The test compares the log position across verify calls before any read adds a use event. It also checks the following cases.

| Case | Expected observation |
|---|---|
| Complete delivery after restart | Three entries consumed, zero added turns, same log position and one eligible original. |
| Repeat while open | A second process drains the original files and a fresh stop. The log stays at the first position. The same answer on a second turn has a distinct id. |
| Edited answer | Two different final replies in one drain have separate records and both texts can be read. How siblings link across restarts remains unmeasured. |
| Scope | A private server for the other client cannot recall or fetch the reply. Shared recall names the original client. A handover still belongs to that client. |
| Withdrawal | A synthetic person withdraws the reply through the capture library. Redelivery creates no turn. Recall is empty and `get`, `why` and `handover` refuse with `withdrawn`. |
| Two prompts in one turn | A second prompt with different text under the same turn id is moved aside as `second-prompt-in-turn` and counted. One reply is saved. A retry of all four entries adds no record, keeps the log position and names the prompt again. |
| Upgrade | Earlier prompt, stop and transcript deliveries still use their original event ids. A new delivery marker needs a turn id and the matching adapter. A signed and sealed stop retains that marker when opened. |

The capturer keeps one prompt for a turn. A second prompt under the open turn's id writes nothing whatever its text, with either kind of delivery key, so before this check the drain consumed it with no record and no code. The entry now stays in the spool's `rejected` folder in plain text. Saving it as a record would need a change to that rule of the [capture contract, section 4.1](../../../../docs/contracts/capture.md#41-open-turns), which is the owner's to decide. The check holds only the prompts one server has drained, so a different prompt arriving after a restart is still taken as a second delivery. Whether a host sends two prompts under one turn id is for the live trial to measure.

A stable session and turn identify the delivery only within the configured client. Two identical replies under that same identity are indistinguishable. A new call cannot reconstruct an earlier filename after the adapter changes. Entries lacking a stable turn id keep the old behaviour. The signed device attribution test belongs to [E24-T09](../../epic-24-mcp-server/tickets/E24-T09-shared-memory.md). The capture-card host measurement belongs to [E49-T04](../../epic-49-capture-card-reliability/tickets/E49-T04-host-rerun.md).

Before resuming a shared trial, finish open chats and upgrade every project, client and sync device together. A mixed set of readers can treat a marked entry once by filename and once by turn. The [vault map](../../../../docs/contracts/vault.md) keeps delivery keys for live blobs. Redelivery after erasure remains unverified, including replay of a retained plain-text spool. Withdrawal leaves the blob in place.

## Later live trial on Windows

Use the [project setup](../../../../docs/spikes/mcp-thin.md#one-command-setup) from the checkout in PowerShell. The following paths give this exercise two fresh project folders and one private trial folder. The second project tests isolation. Keep the project settings and every hook local to these throwaway folders.

```powershell
$trial = Join-Path $env:TEMP ("pneuma-check-" + [guid]::NewGuid())
$trialHome = Join-Path $trial "private"
$writer = Join-Path $trial "writer"
$other = Join-Path $trial "other"
New-Item -ItemType Directory -Path $writer, $other
python spikes/mcp-thin/setup.py --home $trialHome install $writer --client codex --shared
python spikes/mcp-thin/setup.py --home $trialHome install $other --client codex
```

1. Open only the writer project in a fresh client chat. Check the project server and hook paths shown by the host. Use the normal project and hook approvals. Prompt twice in separate turns with “Reply with exactly this sentence. Open the Amberdock depot first.” Compare each final visible answer with that sentence. Close the chat and restart the client.
2. In a fresh writer chat, ask the client to call `recall` with query `amberdock`, fetch each returned id with `get`, and call `verify`. Inspect the tool results before the reader's own reply is saved. Expect two distinct ids, both from `codex-cli`, matching final texts and a passing report. If a reply differed, count it separately. A missing final observation leaves that comparison unmeasured.
3. Open the other project separately. On its first turn use the same query and ask for `get` on one of the writer's ids. Expect zero hits and a refusal. Retain only the build revision, host version, counts, match results, checks and refusal reasons.
4. Close both projects. Disconnect the trial in the same PowerShell session. The setup command asks before erasing the temporary trial records.

```powershell
python spikes/mcp-thin/setup.py --home $trialHome uninstall $writer --client codex --erase-records
python spikes/mcp-thin/setup.py --home $trialHome uninstall $other --client codex --erase-records
```

A new human prompt creates a new turn. Repeat delivery of a particular hook and the person's withdrawal are exercised in the scripted fixture, since the trial exposes neither operation as a tool. Erasing a trial folder exercises setup cleanup only. The live exercise needs a separate observation.
