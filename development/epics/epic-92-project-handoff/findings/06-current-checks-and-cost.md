# Current checks, inspection latency and priced offline trials

## What remains for the coding handoff

All eleven engineering tickets have local implementations. Each still requires its own passing CI evidence at the reviewed revision and the ticket walk. None is pinned by this report. The final review depends on all eleven even if a subset of their cases passes.

| Ticket | Remaining evidence or product work |
| --- | --- |
| T01, T02, T03 | Verify enrollment, explicit changes and the reviewable brief across fresh clients and branches. Measure the steps an unaided user needs. |
| T04 | Exercise access, revocation, lock, loss, restore and erasure with the intended distribution. Separate link metadata still needs a recovery and deletion policy. |
| T05 | Repeat qualified handoffs on new tasks. Actual paid-provider pricing and unattended remote use remain outside this trial. Continue this in parallel with same-worker resume. |
| T06, T11 | Measure human curation, first correct actions and rework in a crossover against each person's maintained handoff. The scripted result still favours Markdown. |
| T07, T08 | Verify bounded Git observation and link drift on more repositories and platform configurations. Investigate the remaining process startup cost. |
| T09, T10 | Review precedence, uncertain mappings, receipt provenance, replacement and delivery. Establish the separate verifier's provisioning and revocation procedures before production use. |
| T99 | Independently review the combined journey, withdrawal, ambiguous history, conflict and failure cases after the engineering evidence is established. |

The Phase A gate E86-T01 to T04 and T99 covers sealed state, transitions, recovery and replay. Packaging, access and support drills are release prerequisites before professional data. E88-T01 to T03 and T99 covers portable rendering, admission and release receipts for a later worker-independence claim. A local switch does not meet that gate.

## Inspection

The host brackets the linked read with two observations using one disposable Git directory. It compares branch state, enrollment, scope, Git configuration and changes again before accepting the result. There is no cross-request cache. A bounded metadata batch checks blob IDs and modes at intermediate revisions. Exceptions use the strict tree reader. Two links may be read concurrently.

On this Windows host the same synthetic tree advanced 32 commits with no linked changes. The same script ran three reads per implementation, old first, with a new project open each time. The comparison uses the implementation at `cf0ada2` as the baseline. OS caches remain. Times are in milliseconds.

| Implementation | Inspection samples | Median inspection | Median including project open |
| --- | --- | ---: | ---: |
| Previous | 4895, 5052, 4853 | 4895 | 5265 |
| Current | 1889, 1952, 1878 | 1889 | 2259 |

The separate eleven-case restart comparison measured median resume at 2250 ms against 3225 ms in the previous run. It took one correct action and held nine times appropriately. The extra hold on restoration remained. Stale advice, incorrect actions, missed obligations and planted-marker disclosures were zero. A stale synthetic check reported a different revision. A failed check reported an unsuccessful run or job. Maintained Markdown still met all eleven expectations at a median 2 ms for resume. These are machine timings on seen cases. There is no human time-saving claim.

## Verification

A separate verifier checked [run 53114754411](https://github.com/Berigny/pneuma/actions/runs/53114754411) at `3250eb8a9eabe7be17d539a359a0b33c27c37086`. The rust report contained two successful observations of `pneuma-rules::routing_trial::only_a_complete_set_of_checked_constraints_allows_a_route`. The report digest was `85698ee136f6ecedbe8d14ea18b29180aa98efbe4e181e2e888bafffb2c09289`. A temporary test authority signed the extract, verified it against the exact revision and got a revision mismatch against `cf0ada2`. This exercises receipt verification only. No signing key was enrolled on the development pilot and this run supports no new ticket closure.

## Four local workers

Two distinct smaller candidates failed the extended qualification both times. The two previous qualifiers each passed eleven baseline and six task cases twice. Each run used the same synthetic project, fresh admissions and observed adapter token counts. Pricing was simulated in USD millionths, with output tokens priced at twice input. We reversed the order of all four tariffs for the second run. The two cheaper but unqualified candidates received no project material. The second turn in each run followed a simulated cooldown and a fresh project open.

| Run and turn | Worker | Input rate per million tokens in USD | Input / output tokens | Simulated charge in millionths of USD | Seconds | After-turn job value / 336 |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| First, 1 | L | 0.25 | 302 / 45 | 98 | 12.19 | 292 |
| First, 2 | G | 0.333333 | 337 / 34 | 135 | 13.28 | 280 |
| Reversed, 1 | G | 0.50 | 337 / 33 | 202 | 12.21 | 258 |
| Reversed, 2 | L | 1.00 | 302 / 44 | 390 | 12.75 | 210 |

Cost mode picked the lower quote among independently eligible workers in each run. A separate deterministic test changed only the prices to verify the ordering. All four summaries retained the batch constraint, duplicate fixture and rejected-row count. The job value uses an estimated request cost and the configured ceiling. It is distinct from the measured synthetic charge, the task success score and record grades. No record grade was observed. Neither run incurred provider fees. Hardware and electricity costs were unmeasured. Runtime warnings included a token type override and a disabled sliding attention option. Validate on fresh deployments before generalising.
