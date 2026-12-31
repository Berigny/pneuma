# Pneuma

A free desktop app that keeps a signed, checkable record of a person's AI conversations. The vault stays on the person's machine: no account, no network use.

Pneuma copies replies from bytes on the machine, writes each capture at once to a signed log, grades it by its evidence, and gives models recall over MCP that explains every hit or abstains. Its evidence store is its own, copied from CER's at commit `015d60cd` ([NOTICE](NOTICE)); it reads no other repository.

**The name.** In Stoic physics, pneuma is the active breath that holds passive matter together and keeps a thing the same thing over time. Here CER's store is the matter.

## Status

The foundation is in development. The [Windows desktop trial](docs/spikes/mcp-thin.md#windows-desktop-trial) installs a local plugin for synthetic data only. See the [audit roadmap](development/roadmap.md), [next tickets](development/status.md) and [desktop handoff](development/desktop-handoff.md) for checks, limits and next work.

The codes-and-walks spike ([docs/spikes/codes-and-walks.md](docs/spikes/codes-and-walks.md)) is in Rust under `crates/`: the lattice and its dictionaries, loaded through the evidence store's `pneuma-coordinate`; movement rules and derived walks; codes, queries and factor rows; shared depth. `cargo test` checks them against `spikes/vectors/` and runs the Node round trip; `cargo test --release` adds the all-pairs depth test. `rust-toolchain.toml` pins the Rust release they build with; `rustup toolchain install`, run in the repository, installs it.

## Direction

Pneumeral is becoming a standalone, long-lived assistant: identity and state live in the Pneuma suite, and inference is a pluggable component. The strategic roadmap is [docs/pneumeral-roadmap.md](docs/pneumeral-roadmap.md): portable evidence → continuity → individuation → operator neutrality → decentralised value creation, each with its own exit gate. [development/handover.md](development/handover.md) lists the parallel implementation batches.

## Documents

- [docs/design.md](docs/design.md): the design.
- [docs/pneumeral-roadmap.md](docs/pneumeral-roadmap.md): the strategic roadmap and its exit gates.
- [docs/decisions.md](docs/decisions.md): the owner's decisions, with dates.
- [docs/auth.md](docs/auth.md): the plan for accounts and sign-in, which arrive with the hosted parts.
- [docs/foundation.md](docs/foundation.md): the plan for the Rust foundation, with its steps in [docs/foundation-steps.json](docs/foundation-steps.json).
- [docs/spikes/codes-and-walks.md](docs/spikes/codes-and-walks.md): the codes-and-walks spike.
- [docs/contracts/](docs/contracts/README.md): how each part's contract and its vectors are written, with a [template](docs/contracts/TEMPLATE.md) for a new one.
- [AGENTS.md](AGENTS.md): rules for anyone, person or agent, who changes this repository.

## Licence

Apache-2.0: see [LICENSE](LICENSE). The owner chose it on 2026-12-07 ([docs/decisions.md](docs/decisions.md)). CER, where the evidence store came from, is Apache-2.0 as well. Any binary pneuma ships carries the repository's `NOTICE`, with CER's notice, and the licence notices of every other dependency ([docs/foundation.md](docs/foundation.md), sections 4.3 and 11).
