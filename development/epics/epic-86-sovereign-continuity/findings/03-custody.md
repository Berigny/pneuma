# Sealed payload custody trial

The synthetic SQLite trial at base `31c738d` writes five independent canaries through the existing vault blob path. Two represent successive identity versions and three represent anchors. Each signed trial descriptor binds the instance, log, sealed carrier record and salted digest. The native store checks the author attestation. The test read checks the vault sponsor, the exact carrier reference and its digest, and the carrier's verified state before opening its payload. The identity successor also links to its predecessor. These are custody reads by record id. Current identity selection belongs to E86-T02. [Fixture](../../../../spikes/local-http-api/tests/sealed_custody.rs)

The trial checks the logical log, live write-ahead log, closed vault and key-store files, ordinary exports and opened index fixture bytes for the five exact UTF-8 canaries. It withdraws one anchor and erases an earlier identity version and another anchor. A withdrawn carrier remains physically readable through the raw blob API while the checked read withholds it. Erasure removes each erased blob and its data key, and the remaining keys cannot open either saved ciphertext. The metadata-only derived index loses both erased entries and its sealed snapshot is opened using the current snapshot key. The old exact-index fixture is unavailable after erasure.

The fixture copies the closed vault to separate folders. It restores the current copy into an empty key store with an independently retained current witness and checks that the sponsor, surviving identity payload and surviving anchor still verify. Recovery material alone cannot open an empty folder. An older copy opens the three suppressed payloads when restored without a witness. Opening that copy with the current witness re-applies two erasures and a withdrawal before the checked read. The log still reports that it was behind. This is a custody repair outcome. It does not establish that the old copy has the latest identity history or that a separately held old copy has been erased.

## Integration boundary

The raw store accepts signed value-free descriptors, and the vault can erase the existing profile's blob carriers. Erasing the descriptor ID directly returns `UnknownRecord`. The spike's existing identity writer puts version fields inline. An additional sealed copy would leave those signed bytes readable. The trial uses existing turn records as custody fixtures and commits their descriptors in separate transactions. The generic turn path is unsuitable for production identity payloads because ordinary recall can select turns. [Identity writer](../../../../spikes/local-http-api/src/identity.rs#L408)

Use the existing sealed blob mechanism behind an intake path that isolates payloads from capture and recall. Put only the carrier ID, salted digest, schema version, instance, predecessor and attribution in the signed application event. Bind the descriptor and carrier before acknowledging publication, refuse incomplete links or unavailable custody, and exercise interruption before and after publication before adopting the path. Erase the carrier through the vault and invalidate any application projection or cache that could serve it. Admit a restored copy for current use only after the independent current witness and replay versions establish the required history.

The canary search checks the enumerated bytes and the fixture's metadata-only indexes. It leaves application index adoption, live migration, concurrent writers at the descriptor boundary, hardware power loss and previously released plaintext outside this trial.

## Reproducer

Local Windows run at base `31c738d` with this fixture. One test passed, `sealed_payloads_follow_suppression_during_witnessed_restore`.

```text
cargo test --offline --locked --manifest-path spikes/local-http-api/Cargo.toml --test sealed_custody
```
