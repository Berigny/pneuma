# Finding 03 · What an offline peer can serve

The [synthetic exchange](../../../../spikes/folder-sync/README.md) moved sealed, signed export data through a temporary folder. The receiving device had the same initial content in a separate private vault. Both devices used the same synthetic store identity. Two pre-paired routes let the receiver distinguish independent deliveries. No device discovery, remote storage or account was involved.

## Replaying the backup

Each lifecycle test starts with a closed local backup and a verified prefix covering 27 entries. The later checkpoint covers 30 entries, including the two earlier checkpoint entries and the new act or tombstone. These positions count entries covered by the signature, excluding the final checkpoint and witness. Each serving attempt restores a fresh copy of the same private backup, confirms that its prefix agrees, then calls the vault's [anchor reapplication](../../../../docs/contracts/vault.md#17-erasure-across-a-restore) before reading content.

| Verified delivery | Position retained | Lookup of the middle turn | In exact index | Returned by ordinary recall |
|---|---:|---|---|---|
| Old backup alone, before knowledge of the change | 27 | Yes | Yes | Yes |
| Withdrawal after old, or withdrawal first | 30 | No | No | No |
| Erasure after old, or erasure first | 30 | No | No | No |
| Old copied back after either later state, including on a separate route | 30 | No | No | No |

The view folds the restored vault before building the index and skips withdrawn, erased or tainted turns before opening their blobs. The check uses the actual exact index and recall with a shared synthetic query term. The target's original evidence id is still present in the verified history. A withdrawal writes the original act id again and hides the record. Erasure re-applies the verified tombstone. Neither operation implies that copies on unreachable machines have disappeared. Before position 30 is delivered the peer cannot know about it.

## Conflict and damaged delivery

The two offline devices independently claim different places for the same canonical turn. Both delivery orders, including repeats, give the same set of ids, with both claim ids retained and the place undecided. The comparison treats unlike concurrent human claims as unresolved. It supplies no general merge rule for other claims. The receiving view refuses to serve divergent branches. A divergent continuation on the same route is rejected without replacing the prior claim.

A damaged segment in an authenticated envelope and a truncated file both fail to advance the receiver. The test also checks the absence of selected known plaintext and the exchange key in the shared bytes. This is a regression check over one small fixture. It does not establish safety for arbitrary endpoints or data.

Reproduce with `cargo test --manifest-path spikes/folder-sync/Cargo.toml --locked --test sync -- --nocapture`. Reopen if the checkpoint position regresses, a blocked record enters the index, a conflict takes a winner by arrival order, verification fails open or the exchange scope widens. E38 still requires a separate production decision.
