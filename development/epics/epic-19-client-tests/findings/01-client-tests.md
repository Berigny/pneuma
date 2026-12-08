# Finding 01 · Client tests stay outside the foundation

- **Kind** Fact from the design and the foundation's mapping.
- **Checked** 2026-12-08, pneuma at `665f331a000b2d6a1a6dbe2ff657c97d61706f1d`.
- **Bears on** E19-T01, E19-T02, E19-T03, RULE-19-01, RULE-19-02, RULE-19-04 and CLAIM-19-02.

## What was checked

- "Clients" in [design 10, phase 0](../../../../docs/design.md#phase-0-decisions-contract-spikes).
- The Clients row of [foundation 8.1](../../../../docs/foundation.md#81-phase-0-items), and "Client adapters" in [foundation 11](../../../../docs/foundation.md#11-deferred).
- Question 8 in [foundation 12](../../../../docs/foundation.md#12-open-questions-for-the-owner), and the [2026-12-06 entry](../../../../docs/decisions.md#2026-12-06) in decisions.md.
- [Shown](../../../../docs/design.md#shown) and [Copy per client](../../../../docs/design.md#copy-per-client) in design 6, and the third risk in [design 11](../../../../docs/design.md#11-risks).

## What was found

| Test | Where it stands |
|---|---|
| Displayed text against Stop's message, byte for byte, in Claude Code and Desktop | The foundation models a display copy that differs, with synthetic events (F8.1a). No real client has been tested. |
| Hook latency, automated prompts, repeated Stops and rewinds | Modelled with synthetic events (F8.1a, F8.1b). No real client has been tested. |
| Which clients keep attached files, and their declared types | Not tested. |
| A reply from the claude.ai and ChatGPT copy buttons against the same reply in that client's export; what the hotkey reads | Not tested. |
| Witness and quote normalisation | Question 8's default, taken on 2026-12-06: CRLF and CR become LF and runs of U+0020 become one; witnesses also trim U+0020 and LF at both ends. The evidence set states both as parameters, so a change is a new version of the set. |

## Consequence

Every client test needs a real client on the Mac, so it runs here on scripted synthetic chats ([AGENTS.md](../../../../AGENTS.md#data)). Design 11 calls the display-hook witness untested, and [E19-T01](../tickets/E19-T01-claude-code-hooks.md) is its first test. A difference beyond the witness normalisation either changes it by a new evidence-set version, which the owner records, or leaves that path without a witness item ([E19-T05](../tickets/E19-T05-capture-paths-record.md)).
