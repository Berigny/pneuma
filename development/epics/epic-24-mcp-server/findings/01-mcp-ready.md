# Finding 01 · The foundation leaves library calls ready for the server

- **Kind** Fact from the foundation's deferred items and the design.
- **Checked** 2026-12-08, pneuma at `665f331a000b2d6a1a6dbe2ff657c97d61706f1d`.
- **Bears on** E24-T01 to E24-T04, RULE-24-01 to RULE-24-05 and CLAIM-24-01.

## What was checked

- The MCP server row of [foundation 11](../../../../docs/foundation.md#11-deferred).
- [Write tools](../../../../docs/design.md#write-tools) in design 6, and [Recall](../../../../docs/design.md#7-recall) in design 7.
- [auth.md, section 2](../../../../docs/auth.md#2-the-first-build-no-account).

## What was found

| Point | What is ready, or what the docs say |
|---|---|
| Read calls | Library calls for `recall`, `get`, the brief, the `lineage`, `history`, `places` and `session` views, and `verify`. |
| Codes and refusals | Codes are decimal strings, and refusals are values with `why_not` codes. |
| Stdout | `print_stdout` is denied in the libraries. |
| Write tools | Design 6: `/capture-mode`, `capture_answer`, `card_shown`, `place`, `record_note`, `record_decision` and `record_supersession`. Each write lands at once, and each result carries a short `why`, plus `why_not` codes when refused or not counted. |
| The library | `rmcp` 3.12.1 without its defaults, with server, macros and transport-io; `tokio` 1.54.1 at least; `schemars` 1.2.3. Probed in E22-T01. |
| Transport | Stdio with no login. If a local port is ever opened, it checks `Origin`, binds 127.0.0.1 and needs a per-launch secret. |
| When the server lands | Stdout carries only the protocol, checked by a canary at the most verbose log level; a refusal is a tool result, not a protocol error; codes stay strings in every revision from 2024-11-05 to 2026-07-28. |

## Consequence

The server adds no decision logic: each tool calls its library call and passes the result through. [E24-T04](../tickets/E24-T04-stdout-and-protocol-checks.md) checks the three promises foundation 11 makes for when the server lands.
