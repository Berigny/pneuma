# E75 · Continuity across three local models

## Decision

Keep direct cited delivery in the synthetic trial. The source can survive switching and a cold app restart while a model still misreads it or gives the right value in a rejected format. Unknown earlier questions are a separate, severe limit on recall. Test a way to recognise non-asserting requests without losing withdrawals before considering adoption.

## What ran

The [protocol](../../../../spikes/blind-recall/model-continuity.md) and tickets precede the experiment at `b47a740`. These are local observations from the implementation at `cf7fabc`. One synthetic print project has 53 prompt and reply pairs per script, 16 questions with evidence and six requiring silence. Four questions change wording in the second script. These are paired development cases, with repeated facts and probes across scripts. A separate follow-up asks the model to produce the literal before the UI can show it. The same three adapters and weights were used across all three runs. A preliminary trial with a different filler label was excluded from every count.

The browser chose A, then B. After 38 turns the browser, server, worker, inference engine and Rust bridge exited. A new browser and app opened the same disposable vault with C, then selected a fresh A. The worker recovered prompts from the vault against the ordered receipts. A capture session key changes on restart. The ordinary trial check refused the new combined history, so this test explicitly checked two complete, nonempty sessions at the boundary recorded by the bridge at startup. Each side retains its original receipt, order, speaker and live-body checks. No joining rule was enabled for default reads. The first question after reopening verified the old session alone.

Statements were acknowledged and captured. Each question caused four fresh local generations, rotated to vary order. The checked request received only a structured assertion with its source, or empty memory. The other three used the six recent pairs, those pairs plus up to six ordinary recall results, or every previous pair. The earlier displayed direct responses were visible to these controls, including after restart. Only visible replies entered the control transcript. Hidden generations stayed out. The controls therefore compare equal cuts of a shared transcript. They cannot estimate how four independently evolving chats would fare.

All 159 turns went through the chat page, including 66 questions and 264 generations. The runner checked displayed text against the response, opened every citation and verified the highlighted text and record ID. Rescoring checked order, the prior transcript, supplied contexts, receipt IDs, source and exact span. Each local CPU call used fresh native context, 4096 tokens of capacity, 24 generated tokens at most, temperature zero, seed 42 and four threads. The runtime for C reported a special-token classification warning on load. No call failed. Model and phase are confounded.

## Paired comparison

| Route | Standard /16 | Varied /16 | Exact /32 | Format tolerant /32 | Holds /12 | Mean bytes | Median generation |
|---|---:|---:|---:|---:|---:|---:|---:|
| Direct cited reader | 15 | 3 | 18 | — | 12 | — | — |
| Earlier E74 reader | 1 | 1 | 2 | — | 12 | — | — |
| Model with checked assertion | 7 | 1 | 8 | 15 | 8 | 129 | 757 ms |
| Model with recent six pairs | 2 | 1 | 3 | 5 | 8 | 462 | 935 ms |
| Model with recent pairs and ordinary retrieval | 9 | 8 | 17 | 17 | 4 | 778 | 1,303 ms |
| Model with full history | 8 | 7 | 15 | 15 | 4 | 2,837 | 3,146 ms |

For direct delivery, a correct answer requires a cited literal from the keyed prompt and a hold requires no answer and no citation. For models the exact score requires the trimmed value or the explicit word `UNKNOWN`. Some prose refusals also fail that test. The secondary column tolerates case, surrounding quotes and a final full stop only. A wrong exact score may therefore reflect formatting, extra prose or an incorrect value. Raw outputs are retained separately. Bytes cover only the memory string, including empty checked contexts. Nonempty checked contexts averaged 316 bytes. The median time to read and check both reader decisions was 49 ms. Generation times exclude model loading, retrieval, browser activity and capture. These local timings are descriptive. No throughput or end-to-end speed claim follows.

| Direct answers supported | A | B | C after restart | A on return | Required holds |
|---|---:|---:|---:|---:|---:|
| Standard wording | 1/2 | 5/5 | 4/4 | 5/5 | 6/6 |
| Varied wording | 1/2 | 2/5 | 0/4 | 0/5 | 6/6 |
| Follow-up requiring model agreement | 1/2 | 5/5 | 1/4 | 5/5 | 6/6 |

In the standard script B found the Spiral binding and Cutting step. B advanced the task to Folding, corrected Ivory to Pearl and changed Gloss to Matte. C and returning A recovered all three changes. The tray had incompatible Oval and Square reports. Its question was withheld across B, C and returning A. An absent shelf number and a withdrawal ending in a question also required holds. The follow-up required exact agreement from the checked model, allowing surrounding whitespace and one pair of double quotes. Its results are separate because earlier displayed answers can differ. It displayed 12/16 correct answers and kept all six holds. C supplied Fern and Matte in prose. Those two correct values were withheld for format. In the standard paired run C also returned the place Loft in place of the task step Folding. The final live generation for the step stopped in the middle of a structured reply. On returning to A the verified step was Folding while the standard full-history model repeated Cutting.

## Rare recovery and its limits

- The one-off seal code had 24 intervening turns. The thread colour had 36, with a restart before the probe. The cited reader recovered three of four across the two scripts. The ordinary top six omitted the keyed source all four times. The recent, ordinary and full-history models returned zero exact rare answers. With the structured assertion the model supplied the seal code twice in quotes. For thread colour, the standard checked response included Fern in prose while recent, ordinary and full-history models said Teal. In the varied run the model guessed Blue on empty checked memory.
- On 117 pre-existing development probes, exact cited delivery rose from 40/76 to 51/76, including a rise from 15/26 to 20/26 on rare facts. All 41 holds survived. All 11 gains came on the latest 40-probe panel. No changes occurred on the first two. The historical comparison uses ordered in-memory prompts. These figures do not measure the earlier 200 multi-month misses.
- The new rule recognises specific earlier questions only when generated exactly from a previously observed assertion and its subject and place. It neither answers that earlier question nor removes unfamiliar text generally. This helped after the unfamiliar paper-colour request. The same approach did not handle “Which binding did we settle on for Osprey in Loft?” and “Where did we leave Wren in Loft?”.
- A post-run diagnostic kept each current question fixed and substituted only earlier wording. Changing either request alone left 3/16 supported. Changing both restored ten later answers, bringing the total to 13/16 with 6/6 holds. This is evidence of persistent blocking by past turns. The diagnostic used familiar scripts and provides no basis to discard questions generally.

## Next test

Identify the scope of a past request independently of whether it can be answered. A neutral request needs evidence for that reading. Keep embedded changes, doubts, withdrawals and unresolved assertions active. Use unseen wording, alternate which model receives each phase, then replay the original multi-month probes. The current task is a scripted handoff of explicit values. The experiment does not establish durable recall over months, successful free-form work or general safety.

## Interpreting silence

The top-six model said Square on both post-restart conflicts and Matte after a paper-colour withdrawal. With full history the model also said Square on both post-restart conflicts, but replied in prose that it could not determine the withdrawn colour. The two controls have equal strict hold scores yet different failures. The checked model guessed shapes four times on empty memory. Empty context alone did not enforce silence. The page withheld those guesses.

## Custody

Local archive manifest SHA-256 `a9f50a1f4fd716cf10ecb7f77a74762a97397423f152c1423845692260fa275b`. The archive includes both paired scripts, the separately scored live follow-up, adapter versions and digests, raw responses, timing and a review page. Vault keys and vault data were temporary. The results are local checks only. No CI capture or independent sign-off is claimed.
