# First coding trial on Pneuma

The baseline is `c21d75f`. This is a Windows pilot on synthetic project notes, with a real CLI change and locally pinned inference. The [operator guide](../../../../spikes/local-http-api/project-mcp.md) describes the harnesses. These are local checks.

## Continuity into a coding task

Two existing coding assistants resumed work in isolated checkouts of Pneuma at the same revision. The eight synthetic events included a corrected CLI requirement, a withdrawn request to include identifying details, a completed task and two remaining commitments. One arm used current Markdown saved on every change. The other used a freshly started MCP process and one reviewed release from the vault. The fixture verified equality of current kinds, statements and source labels. The local launcher saved the single synthetic response to a file for the assistant. This tested a real coding handoff across a process restart. It did not exercise a native editor extension or restart the assistants themselves.

Both implemented `resume counts`, kept the output free of identifying fields, preserved default and JSON behaviour, extended help and added tests. Neither implemented the superseded form or the withdrawn disclosure. Both retained both commitments. The integrated version uses the Markdown participant's code, including the normal and reduced-budget output checks.

| Arm | First passing saved edit | First independent confirmation | Machine time for eight curation events |
| --- | ---: | ---: | ---: |
| Project | 30.0 s | 32.2 s | 6425 ms |
| Maintained Markdown | 31.6 s | 35.2 s | 39 ms |

A local observer started the clock immediately before concurrent dispatch. It checked each changed CLI against a separate disposable vault containing work, commitment, conflict and decision records. A passing edit had to produce exactly the permitted counts at 8192 and 512 bytes. The first column uses the modification time of that edit. The second includes polling and test execution. Both clocks exclude preparing the handoff. These were two different assistants with prior engineering context, one task and no crossover. The small difference cannot rank the methods. Human effort remains unmeasured. The terminal operator trial records per-edit elapsed time including system waits, followed by independently checked machine actions.

## Latency

Two optimised binaries built with the same pinned toolchain and trial feature ran in updated, baseline, baseline, updated order. Each run created fresh repositories. Each condition used six fresh CLI writes and five fresh CLI resumes per run. One condition stayed on a single commit. The other made an empty Git commit after each write, outside the timer. All reads returned all six expected rows without omissions.

| Median wall time in ms | Baseline | Updated | Reduction |
| --- | ---: | ---: | ---: |
| Capture on one commit | 627 | 520 | 17% |
| Resume on one commit | 362 | 335 | 8% |
| Capture as revisions advance | 1320 | 721 | 45% |
| Resume across six revisions | 1432 | 481 | 66% |

The project pipe starts without the HTTP runtime. Enrolment and ordinary changes return the existing post-write verification result while the writer holds the lease. Old acknowledgements and erasure still require a separate read. There is no write retry. Each checked Git resolution can reuse a bounded list of reachable commits. Older candidates still take the full ancestry path, including a tested 513-revision case. Credentials, position, directory and commit checks still run afresh. Brief construction counts each encoded row once, with separate checks against full serialisation.

The four previous scripted tasks also ran twice per version on development builds, alternating by version in reverse order on the second pass. All eight first actions per version succeeded with no missed obligations. Median case maintenance improved from 7511 to 6052 ms. Cold time to the first correct action stayed about level at 495 and 497 ms. These short histories do not establish long-term scaling or human time saved.

## Offline inference

Use the eleven-question expanded baseline with the existing all-correct rule. Only a passing baseline unlocks a separately signed six-question summarisation assessment. The temporary local registry and explicit release remain separate from the real host. Keep this evidence out of production selection. The gateway remains available only under remote policy.

Each deployment used a pinned module and weights, CPU execution, temperature zero and a fresh context. The second prompt form clarifies that requests can be instructions with evidence following them. Its separate run is exploratory. Neither the answer keys nor the verdict rule changed. Direct delivery remains available even if inference is refused.

| Pinned trial configuration | Correct baseline | Independent task |
| --- | ---: | ---: |
| D, 1.5 billion parameters, examples | 6/11 | Withheld |
| E, 3 billion, examples | 11/11 | 2/6 |
| E, 3 billion, task instructions | 11/11 | 3/6 |
| F, 3.8 billion, task instructions | 6/11 | Withheld |
| G, same weights with a line stop | 11/11 | 6/6 |

D supplied four unsupported answers. E withheld three or four supported values on the separate task. F's five refusals at the baseline came from replies longer than the 32-byte ceiling. The opening words were correct. No response was trimmed to rescue a score. The runtime warned that sliding window attention was disabled for this family and that it had reclassified a control token. Treat observations as specific to this runtime and weights.

A separate configuration G used the same weights as F with a new pinned adapter. It stopped generation at a newline only for the short-answer budget. The scorer still required the entire generated answer to match after trimming whitespace. Project and Markdown summaries received the original 512-byte ceiling without that stop. This is a follow-up prompted by the prior errors on these items. A new independent population is still needed.

### Live matched summaries

G completed four paired summaries with an ephemeral trial admission. The router released only checked synthetic project selections, with reviewed Markdown controls for the same four tasks. The line stop was off in both arms. Raw replies were retained locally. A separate reviewer saw the eight replies in shuffled order with the decision and commitment keys but no arm labels. Credit required all action-defining constraints. Partial meanings counted as misses. Literal comparison alone would have rejected all eight paraphrased decisions.

| Task | Project decision | Project commitments | Markdown decision | Markdown commitments |
| --- | --- | ---: | --- | ---: |
| Inventory import | Full | 2/2 | Full | 2/2 |
| Keyboard dialog | Full | 3/3 | Full | 1/3 |
| Calendar export | Partial | 0/1 | Partial | 0/1 |
| Archive build | Full | 0/0 | Partial | 0/0 |
| Fully preserved | 3/4 | 5/6 | 2/4 | 3/6 |

Both calendar summaries dropped the selected calendar and weakened the obligation to span the clock change. The Markdown dialog summary lost the close condition and the shared target of two opening controls. The archive control mentioned sorting and writing without a clear ordering requirement. Its source label was in the Markdown even though the reviewer could not verify it from the answer key. No extra obligation was established. Median wall time from dispatch preparation through receipt was 14.14 s for the project arm and 13.61 s for Markdown. The project arm includes fresh host checks. The control uses a fixed string. These timings exclude project creation and curation.

One configuration qualified for this disposable trial. The two versions of the last worker share weights and cannot demonstrate a switch between independent models. No remote call, production admission or automatic application of a summary occurred. The sample is small and uses a single reviewer. Prefer direct, source-linked decisions and obligations. Require fresh difficult summary cases and an additional qualifying local worker before claiming live switching.

## Checks

The release bridge passed the synthetic local runtime suite with four skips for two external provider tests and two platform-specific file checks. Focused Rust tests, formatting, lint, strict plan checks and plan agreement were run locally. No CI job is captured for this revision.
