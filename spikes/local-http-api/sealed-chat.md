# Sealed profiles, declarations and ordinary chat

The local HTTP application uses this path in its default build. Use scripted data in a disposable vault. The listener trusts the local host. It has no account boundary or device unlock enforcement. Keep the bridge on loopback. A caller with access to the local bridge can operate the local profile.

## Trying it

Start the [bridge and page](README.md#running-locally) with a fixed chat server `PORT`. Keep the vault, key directory, browser profile and loopback origin the same across restarts. Choose the offline worker for synthetic checks. Send ordinary questions, including multiline text. The page keeps only a random conversation label for resumption. Reloading restores up to six verified question and reply pairs in reverse chronological order. New chat rotates the label. Ending a session also closes it in the bridge. Neither operation erases the old vault data.

Explicit declarations use these local chat commands.

```text
remember preference ink = indigo
correct preference ink = teal
recall preference ink
withdraw preference ink
remember commitment parcel = bring the sample
recall open
complete commitment parcel
```

Keys start with a lowercase ASCII letter and contain up to 32 lowercase letters, digits or hyphens. Values are single lines up to 512 UTF-8 bytes. Other classes are `fact`, `relationship` and `work`. Open items are work and commitments. A second remember for the same key refuses the write. Use an explicit correction to change or replace a withdrawn declaration. Completion closes a work key. No previous value takes over when its successor is withdrawn or erased.

These declarations are scoped to a conversation. They outlast the six visible pairs. Recall returns the current declaration and its identifiers directly. An owner declaration records what was entered. It supplies no independent truth grade or model use credit. Neither ordinary prose nor a worker response creates an anchor. The compatibility endpoint accepts only the last user turn for this path and refuses declaration writes. Supply a stable `session_id` to resume. Omission creates a fresh label.

## Publication and replay

- The existing evidence envelope holds a sponsor-signed application descriptor. New identity writes use `identity/0@sealed-1` to keep the original assertion lane, including when extending an old inline chain. `anchor/0` uses its own lane. It records the identity version, keyed scope and slot, operation and previous slot revision. Both lanes require the exact predecessor and adjacent owner attestation. A withdrawal or completion has no value. The carrier id and salted digest bind each new value.
- The existing vault seals a non-indexed, automated prompt carrier in a reserved scope. It has no chat key, session lineage or captured-text framing. Normal chat, search, recall and the controlled reader exclude the private bodies. The application publishes the carrier, descriptor and signature in one log transaction after durable blob and key writes. A rejected transaction leaves no published carrier. The ordinary startup sweep handles unreferenced files. The actor checks the committed prefix on reopen. The byte formats of the evidence store, log and coordinates are unchanged.
- `chat-session/1` checks the signed profile, vault tip, complete numbered chain, prompt origins, pair links, integrity and suppression. It binds the next turn to the checked vault, head, instance, identity, sponsor, person, client, scope and session. A gap, tainted or withdrawn reply, missing payload or stale position prevents continuation. There is no fallback to process memory. The limit is 2,047 completed pairs. A full verification pass has a cost that still needs long-history measurement.
- The page shows the six most recent pairs. The ordinary local worker receives up to 300 characters per message as labelled prior conversation. Session history is context only. The previous unscoped keyword search no longer feeds this path. The separate verified-use experiment still requires its bridge feature and opt-in. Automatic, registered and external workers receive the current task only. Local declaration commands bypass inference and scoring. The leaderboard receives no transcript text for verified chat. Provider attribution in a separate signed event is still pending.

## Recovery and erasure

Stop the bridge before these operations. Use the same `--vault` and `--keys` options as for startup.

1. On a trusted current installation, add `--save-position <new-file>`. Keep the resulting versioned witness independently of the vault and keys. It identifies this exact head. Refresh it after changes, including withdrawals or erasures. It contains no chat or profile values.
2. Retain the matching closed ciphertext copy, key generations and recovery material including suppression history. When serving an already recovered copy, start with `--restore-position <trusted-file>`. The bridge checks the exact position under the writer lease before startup recovery and verifies the live identity again before serving. A different head, fork, unavailable version, bad witness or missing keys refuses startup. Ordinary startup alone cannot detect that an entire installation was rolled back. Never generate the trusted witness from the copy under examination.
3. To erase a single sealed version offline, add `--erase-payload <descriptor-id>`. Use the identity record id or the declaration record id shown by recall. Keep the id before withdrawal. This resolves only a checked signed binding, destroys that carrier through vault erasure and checks replay. It cannot erase copies elsewhere, including previously released text. Withdrawal only suppresses a value. Other versions have separate payloads.

Older inline events and legacy profile files may already contain readable values. This integration neither rewrites them nor claims retroactive protection. Migration and independent device exchange need separate verification. A key alone, a stale witness or a complete old copy held separately cannot establish current state.

## Checks

Run the local HTTP workspace tests with default features and with `trial-read`. Set `PNEUMA_VERIFIED_BRIDGE` to the built executable and `PNEUMA_UI_BROWSER` to an installed test browser channel for the Node suite. The Windows vault tests use the Python standard library to read the synthetic writer's locked control files in full. The existing optional CI job includes the private chat tests alongside custody checks. Use both early selection and selective chat to run the bridge and browser checks together. Only a passing CI capture can support ticket closure.
