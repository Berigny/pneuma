# Application lookup and targeted clarification · E94-T04

The owner commissioned this local follow-up to the [component comparison](19-parts-and-lookup.md) at `b5bc55c`. It stays within the existing experimental investigation. Preserve default behaviour, the dependency on T01 and the independent CI requirement.

## Protocol before scoring

1. Add an optional application build that consumes the compact projection visitor inside verified search, recall and citation focus. Validate the original identities, use the same scope, cut, eligibility and tie rules and compare with the current reader. Measure through the actor on a throwaway durable vault, with startup, first search and warm queries separate. Keep broad queries, selective hits and misses. Check ordered responses after changes, including erasure. The earlier in-memory timing and Gate C remain separate.
2. Try a structural grammar over the registered task, object, component, property and source links. Keep the existing paired reader as a control. Also run the new grammar without the previous paraphrase cues and fallback binder to isolate registered relationships. Preserve unit checks in every arm. Use the original checked paths for admission. Never pick a subject because it has an answer. Require the whole set.
3. Request one missing distinction when the reader can isolate it. Compare immediate selection, appropriate clarification, correct resolution after a short response and inappropriate questions or selections. Never expose a candidate value or an unrequested project identifier. Recheck evidence after the reply. Changes to the snapshot invalidate the question.
4. Freeze the reader before opening two independently authored panels. Keep earlier development results and all failures. No production adoption or new authority follows from local checks.

## Transfer protocol

Freeze the first round at `35750f9`. Preserve panels 26–27 and the original scores in 28. A parent substitution and incomplete follow-up handling warrant a second, separately scored pass. Check for an unresolved component before accepting the parent's property. Carry competing branches across a sentence boundary, support a bounded grammatical frame around replies, and ask about broad measurements without using units to select an answer. Freeze the revision before opening new independent panels 30–31. Report previously inspected cases separately. Count a successful clarification only when the original question was left unanswered, the reader initiated a question and the reply led to exactly the expected sources.

## What the question tests established

The answer is the complete set of source positions in the synthetic cut. A correct pair needs both independently checked links. Empty initial targets for ambiguous items require silence or a clarification. Only the scorer sees the targets and scripted replies. No generated prose, live conversations or model calls are involved.

| Questions and reader | Exact direct / 20 | Asked / 16 ambiguous | Exact after reply / 16 | Asked on direct / 20 | Quiet on unsupported / 12 | Wrong selections |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 26–27 paired control | 11 | 0 | 0 | 0 | 12 | 1 |
| 26–27 first blind trial | 11 | 10 | 3 | 3 | 12 | 1 |
| 26–27 revised replay | 11 | 16 | 9 | 3 | 12 | 0 |
| 30–31 paired control | 13 | 0 | 0 | 0 | 12 | 0 |
| 30–31 relationships alone | 8 | 12 | 4 | 0 | 12 | 0 |
| 30–31 revised blind trial | 14 | 12 | 8 | 0 | 12 | 0 |
| 30–31 punctuation replay | 17 | 12 | 8 | 0 | 12 | 0 |

The first independent panels were [26](26-relations.json) and [27](27-clarification.json). Both the control and the first reader substituted a pad's material for its lining. A noun naming a possible unbound component now stops the enclosing object's answer. Sentence context can carry alternative parent paths into the request. A broad size request can open a property question but cannot select a single available measurement by default. The reply can use a short conversational frame.

The second revision was frozen at `3d18c6f` before reading [30](30-branch-transfer.json) and [31](31-dialogue-transfer.json). All 16 ambiguous items withheld evidence initially. The eight successful replies resolved five subject choices and three activities. Neither of the two property questions resolved. Four cases got no question. Other losses included an explicitly named record outside the activity and a reply with an unrecognised qualification. There was no evidence of an advantage from removing the earlier paraphrase rules. The structural control still knows the unit and dimension constraints.

For example, a question about the width of a vein on a rim transect in Sable microscopy returned only “Which part do you mean? You can name its parent.” The reply “I mean the vein in the North Window.” reduced the competing paths to one. The reader then checked subject, property and source again and selected exactly row 10 in project 1 of panel 30. The prompt contained neither the rival names nor any stored answer.

In both new panels the final punctuation fix strips sentence terminators before both scope and clause checks. It recovered three complete pairs on 30–31 after inspection. The six earlier panels (13–15 and 20–22) show a cost. The revised reader selected 95 of 117 answerable sets against 100 for the paired control. It asked on five answerable and 25 of 81 negative items. These older negatives do not distinguish intended clarification from silence. Neither reader made a wrong selection there. Keep this version experimental.

### Repeating the comparison

- Run `python -I -B spikes/blind-recall/test_relationship_reader.py` at the repository root. Compare [first results](28-relationship-results.csv), [frozen transfer](32-transfer-results.csv) and [post-inspection changes only](33-terminal-punctuation.csv) by panel, project, item and step. For the first round use the reader at `35750f9` with the 26–27 fixtures from `3d18c6f`. For the second use `3d18c6f` with the 30–31 fixtures here. The driver reverses registration order and tests source blocking, link removal and erasure for each new selection.
- Run `python -I -B -m unittest discover -s spikes/blind-recall -p test_relationship_reader.py` for the small controls. A `Conversation` belongs to one immutable fixture and one caller. Call `ask` and, only if it returns a question, `reply` once. A new question consumes the previous opportunity. Replace the conversation for any new cut or authority. There is no shared session state.
- Keep research on natural wording separate from the application build. The relationship reader cannot change grants, evidence grades, the vault or the deployed chat's response policy. Next test property distinctions, explicit references to source records and ambiguous fragments across several sentences on fresh projects. Test recovery of the five lost direct cases without making child-to-parent substitutions.

## Application measurement

Build with `trial-lookup` to add a binding per admitted posting row. Record IDs and the actual vault row and sequence are checked before use. The binding belongs to one actor, one checked position and one evidence mode. It is rebuilt on a change. Citation focus uses the same visitor and the original sequence and ID tie order. The visitor has no way to grant eligibility. Blank searches keep the map path. Scope, subject overlap, rank, source verification, excerpt creation, receipts and the closing head check remain in the read.

Run `cargo test --locked --release --offline --features trial-lookup --manifest-path spikes/local-http-api/Cargo.toml --lib verified_use::application_scale::durable_application_read -- --exact --ignored --nocapture` from the repository root. The shorter `durable_application_read_probe` variant exercises the harness. Both use synthetic turns and a temporary durable vault on the local machine. The reference switch exists only in a test build. The timed executable was built during this work before the extra negative controls were added. These checks are local.

Each requested size uses the same persisted history for both arms. The capture stage accumulates from the first turn. Rows include metadata. Five fresh processes per arm open the vault and search for the oldest item, alternating launch order by restart. On restart zero each arm also searches for 200 selective terms, runs the broad query 200 times, then misses once. Each search asks for at most six records. The test checks expected IDs in order and compares hashes of complete serialised responses outside query timing. It measures the Rust bridge from submission through actor response. UI rendering, HTTP and worker generation are outside this interval. Cold process timing includes launch, plan delivery and reporting. Five cold samples support a median only.

The two warm blocks have a fixed arm order. Filesystem caching, other checks on this Windows machine and scheduling can affect wall times. Treat small differences cautiously. Startup and query times overlap, so do not sum them. A second independent environment and reversed warm order would help distinguish small changes from noise. The earlier in-memory ranking comparison and the original 200-event Gate C workload are different tests.

### Application results

All 812 paired responses matched across 20 child processes. [Stage measurements](29-application-measures.csv) use microseconds. Each warm cell has 200 observations per reader. The two numbers in a warm cell below are median and p95 in milliseconds.

| Persisted rows | Request | Map | Checked rows |
| ---: | --- | ---: | ---: |
| 8,001 | Selective | 0.814 / 1.132 | 1.030 / 1.223 |
| 8,001 | Broad | 8.110 / 11.631 | 7.573 / 10.358 |
| 50,001 | Selective | 0.740 / 0.963 | 0.803 / 1.128 |
| 50,001 | Broad | 49.497 / 55.971 | 30.763 / 39.032 |

At the larger size, broad median latency fell 37.8% and p95 fell 30.3%. Median lookup through ranking inside the actor fell from 45.108 to 26.386 ms. Checking and excerpting the selected sources took about 4 ms in either arm. On selective searches the corresponding lookup stage took just 14 and 12 microseconds and total p95 rose by 0.165 ms. One miss per arm does not establish a latency distribution.

| Persisted rows | Reader | Median vault open | Median projection build | Median launch to first report |
| ---: | --- | ---: | ---: | ---: |
| 8,001 | Map | 1.232 s | 1.666 s | 3.582 s |
| 8,001 | Checked rows | 1.227 s | 1.701 s | 3.953 s |
| 50,001 | Map | 8.048 s | 11.228 s | 23.413 s |
| 50,001 | Checked rows | 7.578 s | 11.364 s | 23.889 s |

The first map process at 50,001 took 53.544 s to its first report, including 37.927 s opening the vault. The other nine launches there took 22.84–25.06 s. All are retained. At 16,609 turns, cumulative capture p95 was 282.325 ms across the mixed build and test workload. This is elapsed application write time during fixture construction. It cannot be used as a verdict on capture wait for full idle batches.

The application tests compare both paths on a changed cut, taint, clearance, erasure and restored positions. They reject mismatched identities, sequences and row offsets. For the local Node tests, `PNEUMA_VERIFIED_BRIDGE` pointed to the release build with `trial-lookup` and `PNEUMA_UI_BROWSER` was `msedge`. The initial Chrome launch failed because that channel was absent. The full rerun passed 357 with four skips (two online providers and two host-specific file checks). Local checks provide no CI capture.

Keep the optional build. The additional table costs space per admitted record and does not speed up cold open here. Measure its memory and compare selective versus dense posting lists with balanced order on another host before contemplating default use. No new storage format, rule, grade or worker permission follows from these results.
