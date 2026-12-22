# Finding 01 · Proposal: what to prototype for a long-lived assistant's memory

- **Kind** Proposal. The owner accepted all six recommendations on 2026-12-23 ([decisions](../../../../docs/decisions.md#lasting-facts-which-prototypes-go-ahead)). Nothing here changes a shipped rule, format or default.
- **Checked** 2026-12-22, pneuma at `74e9b75` (main, the merge of E47-T03), against [E47-T03's first run](../../epic-47-assistant-eval/findings/01-first-run.md).
- **Bears on** [E52-T01](../tickets/E52-T01-facts-proposal.md) and RULE-52-01; for E52-T02 to E52-T07, E15-T01, E15-T02, E49 and E50.

The target is the share of a person's questions, over years, that the vault answers with the fact they need. In the first run the vault answered 351 of 1046 probes over four runs (two seeds, one and three simulated years), against 618 for the recent window and all 1046 for the running profile, an upper bound. This proposal accounts for every miss, ties each prototype to the misses it should remove, routes the misses no prototype covers, and asks the owner to decide what goes ahead.

## 1. Where the misses are

E47-T03's trace puts each probe that needs a fact under the first cause that holds. Summed over the four runs:

| Cause | Probes | Share of misses |
|---|---|---|
| The person pasted it, and the paste is Collapsed, so never recalled | 192 | 28% |
| The person's own words hold a query term, but only the reply is served | 190 | 27% |
| Established, but faded after three fade ticks (84 days) | 141 | 20% |
| In recall and holds a term, but cut by the limit of 20 hits | 93 | 13% |
| Thin, a first or last turn or a card, rolled off after one period (four days) | 52 | 8% |
| Neither the record nor the person's words hold a query term | 27 | 4% |
| **Missed** | **695** | |
| Returned | 351 | |

Two further findings are not misses but bear on accuracy: the vault returned a superseded value beside the current one in 5 of 33 probes in seed 47's year, because a change of value is only a newer turn; and a hit carries no taint label, though design section 7 says returned text comes back "with its taint label".

## 2. Every finding, and where it goes

| Finding | Share | Response | Where |
|---|---|---|---|
| The person's words are never served | 27% | Serve the prompt with the reply it answered, by the link the turn already holds (section 3) | New prototype **[E52-T08](../tickets/E52-T08-prompt-pairs.md)**, then E15-T01 if the owner moves it to the product |
| Pastes are Collapsed and never recalled | 28% | A paste with no second copy cannot be checked, so the design holds it at Collapsed. A second copy of the same reply would let it be checked | Owner decision (section 5, question 4); E50's extension reads the reply twice |
| Established facts fade at 84 days | 20% | A lasting class that takes no fade ticks | **E52-T04**, as planned |
| One common word fills the 20 hits | 13% | Recall's full order: terms matched, then the rarest term, before the record id. 1888 of 2082 hits in seed 47's year held one query term | **E15-T01**, already planned (recall contract, section 4.2); E52-T07 measures it on the harness |
| First and last turns and cards roll off in four days | 8% | Lasting facts derived from them (E52-T02, E52-T04); the counting replay checks whether one link short should cost this much | **E52-T02**, **E52-T04**, and E44-T05's counting replay |
| No shared term | 4% | Similarity proposes derived facts, which the rules confirm | **E52-T06**, and E15-T02's similarity half |
| A hit carries no taint label | | Recall's answer lacks what design section 7 already requires, so this is a fix, not a choice | **E15-T01**, an added acceptance criterion |
| A change of value is only a newer turn | 5 of 33 | Facts with valid time and record time | **E52-T03**, last: changes the person makes as withdrawals already work (0 retracted or erased facts returned in any run) |
| Nothing decides what stays in front of the model | | A budgeted working set | **E52-T05**, as planned |
| A card has no prompt, and a page read before a card is not seen | | A local server never sees the person's prompt (design section 6) | Owner decision (section 5, question 5); E49 and E50 |

## 3. Prompts and replies

The owner's direction (2026-12-22): a prompt and the agent's reply need a direct relationship, and the prompt should be minted too.

**What pneuma does now.** On the hook path the prompt is minted already. Each new prompt is a `Prompt` record of its own, its text sealed in a blob and screened for secrets like a reply, written in the same store batch as the turn that answers it or before it, and its id is its content hash. The turn record names its prompt in a `prompt` field, so a reply points to its prompt by content hash, and the grade counts that link (design section 5, the Linked check). Three things are missing:

1. Recall never serves a prompt: `INDEXED` in `pneuma-recall` holds turns, notes, decisions and supersessions only. This is the 27% above.
2. A capture card and a paste have no prompt record. A card's local server never sees the prompt; a paste holds whatever the person copied.
3. A prompt does not name its replies, and cannot: it is written first and its id is its content. The reverse link is a lookup over the turns' `prompt` fields, which the index can hold.

**How the DSS codebase does it** (`dss-codebase`, read 2026-12-22; nothing in pneuma reads or depends on it):

- The backend writes the prompt and the reply as two entries in one batch, after the reply has streamed, and enriches both in the background.
- The pair is joined by a naming convention (the prompt's key is the reply's with a `-user` suffix) and a coordinate on the reply. The prompt has no field naming its reply. One prompt, one reply; only the final regeneration is kept.
- Ids come from the entity's name and the clock, not the content. A content hash of each text sits in an unsigned envelope; a turn-level HMAC over both hashes is checked but, by default, not enforced.
- Prompts are indexed and retrieved like replies, and the history returns the two interleaved. Search does not return the pair as a unit, and a prompt entry can be indexed with reply text from its metadata.
- No secret screening on either text before it is stored.

**What to keep and what to take.** Pneuma's link is already the stronger one: a content-hash reference from the reply to its prompt, written in one batch, screened, and counted in the grade. What DSS has and pneuma lacks is retrieval of the person's own words. The prototype takes that and keeps pneuma's link:

- **E52-T08, prompt pairs (proposed).** A candidate index, outside the shipped recall, that also holds each `Prompt` record's redacted text. A query term found in a prompt returns the turn that names that prompt, with the prompt attached, as one answer; every reply version that names the prompt is a sibling under it, as design section 6 keeps them. A prompt whose reply was not captured is returned alone and labelled. The prompt never takes the reply's grade or the reply's taint label, or the other way round, and nothing is indexed under a record that is not its own text. Measured by E52-T07 against the 27%.
- **The card path.** A prompt passed to the capture tool by the model is the model's account of the prompt, not the person's words, so it cannot be minted as a prompt: design section 5's Intact check takes provenance "from the client's own data, never typed by the person or passed by a model". The person's prompt reaches the vault only where the host gives it: Claude Code's prompt hook does already; Claude Desktop does not today (E19's phase 0 records what hosts pass); in a browser, E50's extension could read the person's text from the page.

## 4. Order

Smallest change for the largest share first, each measured by E52-T07 against the misses it targets:

1. The taint label on hits (E15-T01), a fix to match the design.
2. E52-T02, derived facts citing exact spans, which E52-T03 to E52-T06 build on, and **E52-T08**, prompt pairs, which needs only the prompt records that exist.
3. E52-T04, the lasting class.
4. E52-T05, the working set.
5. E52-T06, the paraphrase bridge.
6. E52-T03, valid time, last.

Pastes and cards wait on the owner's decisions below and on E50.

## 5. Decisions asked of the owner

1. **Go ahead with E52-T02 to E52-T06, and add E52-T08 (prompt pairs)**, each in a spike outside the shipped rules, with the epic's limits: no stored byte changes, similarity never admits a fact, a tainted, withdrawn or erased record supports nothing, integers only, every result replayable from the log.
2. **The taint label on hits** is added to E15-T01 as a fix, since design section 7 already requires it.
3. **Prompts in the shipped recall** are decided after E52-T07 measures E52-T08. Moving it would change design section 7 and `INDEXED`, and it would get its own ticket in Epic 15.
4. **Pastes.** Either a Collapsed paste stays out of recall until a second copy can check it (the design as written, with E50 as the way to a second copy), or a Collapsed paste is served labelled as unchecked. The first keeps the design; the second could answer up to 192 of the 1046 probes (18% of them, 28% of the misses) with text nothing has checked.
5. **Cards' prompts.** Which route to try for the person's prompt where a card is the capture path: none for now, the host's own prompt where a host passes it, or the browser extension.
6. **RULE-52-01** is read as: every finding of E47-T03 is routed to a prototype, a ticket or a decision, not only every prototype tied to a finding. This proposal is written to that reading.

The owner's answers go in `docs/decisions.md`, then E52-T01 asserts `lasting-facts-approved`.
