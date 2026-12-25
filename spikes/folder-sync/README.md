# Offline folder exchange experiment

[E53-T03](../../development/epics/epic-53-durable-across-years/tickets/E53-T03-folder-sync.md) tests two local devices that already hold a synthetic copy of the same memory and need to learn about later changes. For one-time sharing of checkable evidence, use the existing [offline export](../../docs/contracts/verify.md#8-an-export). Folder exchange adds delivery of later checkpoints and a rule for refusing stale views. The [owner's decision](../../docs/decisions.md#try-sealed-folder-exchange-and-defer-timestamps) limits it to a synthetic experiment.

Run the following command from the repository root. It creates throwaway SQLite vaults, local verification folders and an exchange folder. There is no daemon, network client, live folder argument or hosted service. Supplying no destination writes nothing.

```sh
cargo test --manifest-path spikes/folder-sync/Cargo.toml --locked --test sync -- --nocapture
```

## What crosses the folder

Each device starts with the [verifier's three-turn synthetic fixture](../../crates/pneuma-verify/tests/common/mod.rs). The repeated fixture deliberately reproduces the same logical vault, store signer and original evidence ids on both machines. Route keys are separate temporary keys drawn locally with the vault's system entropy. Pairing is supplied in memory by the test. Each device writes an ordinary checkpoint and exports its log to a private folder.

Only a sealed file per delivery crosses the exchange. It contains the existing export's manifest, single canonical segment and verification sidecar. The test uses the vault's authenticated encryption with a fresh nonce and the route label bound to the message. Filenames, sizes and delivery times can be visible. No blob files, private backup directories, secret material or unsealed keys are exchanged. There is no transfer of new private text. A device can recall only content it already holds.

The receiver authenticates the file, writes only three fixed names in a private temporary directory and runs the existing export verifier, store segment checks and store import. It reconstructs the complete anchor from the verified store, checks the paired log id and store key, and takes only the signed prefix. The two trailing entries have to be the checkpoint and its witness. It checks profile ids against canonical sealing and deduplicates by id. Each route retains its longest verified prefix. An older delivery cannot replace it. A fork on one route is refused. Distinct branches can be inspected for conflicting place claims. Without a common extension, there is no serving view.

## What the experiment leaves open

The [findings](../../development/epics/epic-53-durable-across-years/findings/03-folder-sync.md) cover actual withdrawal and erasure reapplication on a local backup before indexing. The receiver's verified positions live for the test process only. Durable protection against rollback after losing those positions, independent device enrolment and revocation, multi-segment or concurrent transfers, untrusted input resource limits and reconciling divergent histories remain open. This is a test of the stated cases, with no production sync or external timestamping.
