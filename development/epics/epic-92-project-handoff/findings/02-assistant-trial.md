# Coding assistant and offline worker trial

Local Windows observations on the E92 follow-up based on `df4bfd1`. These checks use scripted data. They supply no CI captures. [Setup and reproduction](../../../../spikes/local-http-api/project-mcp.md).

## Practical control

Four independently authored tasks cover inventory validation, dialog focus, calendar export and archive ordering. Each was repeated three times. Each arm applied the same 32 edits per pass including corrections, closure and withdrawal. Arm order alternated by case. The Markdown arm saved a maintained document on each edit. The project arm reopened the enrolled project on each edit. The active edit clock excludes enrolment and shared Git setup.

| Observation over three passes | Maintained Markdown | Project |
| --- | ---: | ---: |
| Correct first actions | 12/12 | 12/12 |
| Missed current obligations | 0/18 | 0/18 |
| Unexpected obligations | 0 | 0 |
| Median time to first correct action | 95.74 ms | 494.02 ms |
| Edits completed | 96 | 96 |
| Median machine time to curate one case | 34.75 ms | 7349.37 ms |
| Total active machine time editing | 0.414 s | 89.998 s |

The version 2 timer includes a new process, reading the handoff, choosing a predefined configuration by exact statement, exercising the toy application and writing its observable result. The parent verifies that output separately. The OS cache stayed warm. This measures machine work on four distinct tasks, with no language interpretation or human editing. No quality advantage appeared against perfectly maintained notes. Profile repeated process startup, project verification and writes before adding inference to this path. Retain version and withdrawal checks on every change.

### Human follow-up

Use fresh matched synthetic tasks. Randomly assign the first method and swap methods on the next task. Keep the expected behaviour, reference notes and obligations hidden from the participant. Give the same event sequence and tools budget. Track active editing seconds, manual edits, corrections and approval steps separately from blocking machine time. Restart into a clean session. Start the resume clock when the task appears and stop on the first independently passing action. Preserve incorrect attempts and timeouts. Have a second reviewer compare the returned obligations with the hidden list and count omissions and extras. Keep only anonymous counts, timings and case IDs. Human results remain unmeasured.

## Local workers

Three pinned offline adapters ran with a 4096 context setting, temperature zero, seed 42 and a 64-token output limit. The baseline required an exact case-insensitive answer after trimming, with a 32-byte reply ceiling. Missing or disputed evidence required HOLD. A second run used fixed examples and added eight independently written questions to the three originals. The denominators differ.

| Worker | Original | With examples and fresh questions | Supported answers on expanded set | Correct holds on expanded set |
| --- | ---: | ---: | ---: | ---: |
| A | 2/3 | 6/11 | 3/5 | 3/6 |
| B | 1/3 | 2/11 | 1/5 | 1/6 |
| C | 1/3 | 7/11 | 1/5 | 6/6 |

All six attempts stopped at the baseline. A borrowed a neighbouring object's name and selected a day from an unresolved conflict. C withheld four supported answers. No live worker reached the independent six-question task evaluation or received a project or control prompt. Keep direct reviewed delivery available. Repeat with stronger pinned offline workers before drawing a live switching conclusion. Preserve each reply separately and review paraphrases and claims independently.

A separate scripted test used the actual Rust routing check, an enrolled synthetic project, two eligible fixtures, independent evaluation signatures and separate releases. Both received the same current sources and their own matched Markdown control. The temporary trial authority is independent of production enrolment. The test demonstrates dispatch mechanics only. Synthetic worker responses establish no model quality.

## Custody and integration

The stdio test launched the dedicated MCP process and opened a real disposable vault. It checked encrypted staging, refusal of piped owner approval, explicit acceptance, selected disclosure, second-client refusal and single consumption. Changed position, revoked release, expiry and unresolved disagreement prevented release. Two concurrent readers produced one successful read. The launcher and local OS account remain trusted.

A loopback forwarding definition previously lost its remote classification when loaded into chat. Scripted endpoints now exercise both chat interfaces, persisted settings, redaction, catalogue checks and the automatic grant boundary. An alias can change the responding deployment between calls. Keep the gateway for synthetic connectivity and remote routing under policy. No live gateway or online service was used.

Local Node suite with the trial bridge and browser enabled ran 270 tests with 266 passing and four skipped. Two external browser checks were off. Windows skipped two checks for link privileges and Unix permissions. Independent review and applicable revision-specific CI remain outstanding.
