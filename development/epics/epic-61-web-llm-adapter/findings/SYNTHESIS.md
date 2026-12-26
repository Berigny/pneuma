# What the isolated adapter establishes

[E61-T01](../tickets/E61-T01-adapter-spike.md) checks one in-process endpoint against [scripted responses](../../../../spikes/web-inference-adapter/tests/adapter.rs). The [protocol](../../../../docs/spikes/web-inference-adapter.md) gives the supported options, validation subset and refusal shape. The isolated CI job reports the names of these checks. The default tests use no browser or network. No response supplies a witnessed fact.

[E61-T02](../tickets/E61-T02-browser-provider.md) separately requires a disposable browser and a synthetic page. Mock results cannot establish browser behavior or performance against real providers. Before handoff, the reviewer checks both sets of pins and the exclusion of live inputs, ledger writes and secrets.
