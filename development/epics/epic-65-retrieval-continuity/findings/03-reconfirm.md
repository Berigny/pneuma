# Finding 03 · Ask once for a fresh witnessed report

The optional reader made ten offers. It obtained two checked restatements from the six old-source histories and one checked report from four unseen topics. Two offers went unanswered and two were refused. After 23 more four-day periods, two of the three reports still supported an unattended dated answer. The loan had expired.

For a separate historical estimate of interruption costs, see [when an offer would arrive](03-historical-asks.md).

## Paired experiment

The old panel uses the same four Thin-hook shapes, two Collapsed-paste shapes, values and first-miss ages as E64's six-history experiment. The new panel starts with four unseen topics. Each scenario has a matched vault with the same initial history and question for the unattended arm. Both arms run the same checked reader. The optional arm can show one question after the user visibly opts in. That arm then gets the scripted response, if any. The comparison leaves the original 200 historical probes and their scoring separate. [E64 six-history and historical comparisons](../../epic-64-checked-retrieval/findings/03-rare-audit.md)

| Panel | Requests | Unattended answers at offer cut | Offers | Ignored | Refused | Unchecked reply | Disagreeing changed reply | Assisted restatement | Assisted new report |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| Four Thin hooks and two Collapsed pastes | 6 | 0 | 6 | 1 | 1 | 1 | 1 | 2 | 0 |
| Unseen topics | 4 | 0 | 4 | 1 | 1 | 1 | 0 | 0 | 1 |

The unchecked replies were a mismatched read-back and a report with the wrong fixture origin. The disagreeing changed reply was itself witnessed and split the visible evidence. It produced silence. The two accepted restatements supplied new source IDs and their own dates. The old Thin and paste grades supplied no support. The response mix was scripted before scoring. These counts describe the experiment's response denominator and give no population estimate of willingness to reply.

Later reads use both question formulations with the prompt option off. Each cell gives distinct targets and repeated probes. Rebuilding the vault read state reproduced the same answers and source dates at both cuts. Replay checks are excluded from the counts.

| Panel | Unattended arm, +1 / +23 periods | After offers, +1 period | After offers, +23 periods |
|---|---:|---:|---:|
| Old sources | 0/6 · 0/12 at both cuts | 2/6 · 4/12 | 1/6 · 2/12 |
| Unseen topics | 0/4 · 0/8 at both cuts | 1/4 · 2/8 | 1/4 · 2/8 |

The prompt decision receives the visible question, its explicit permission to ask once, the fixture-bound speaker and checked live evidence at that cut. The neutral text contains no value, source ID, assertion of prior capture or refusal reason. The trial binds the pending offer to the synthetic actor and vault, then checks the captured turn containing the exact request and neutral offer. The response's two linked records must verify in the same client, scope and session, both after the offer. Its previous reply must be the offer. An extra prompt or a logged capture gap in that conversation between the offer and the response's read-back vetoes assisted credit. The gap names the scoped capture session in its subject and the client in its inline data. An assisted report must also qualify in the offer period and pass the strict grade, transcript, origin and disagreement checks. Each return carries a speaker, source period and two citations. Score keys enter after those decisions.

## Dialogue and evidence cost

Counts use bytes divided by four, rounded up per message or cited text. Initial requests are common to both arms and include the visible opt-in. The table charges every offer, including ignored and refused ones. Follow-up words and selected evidence are reported separately because the cited prompt repeats the person's words.

| Panel | Initial request tokens | Optional question tokens | Follow-up user turns | Follow-up user tokens | Checked evidence tokens on assisted exits |
|---|---:|---:|---:|---:|---:|
| Old sources | 120 | 102 | 5 | 47 | 50 |
| Unseen topics | 82 | 68 | 3 | 27 | 27 |

The two unanswered offers cost 34 estimated question tokens and zero spoken-response tokens. Repeated or paraphrased requests added no offer. The measurements cover initial and follow-up dialogue and selected evidence. They exclude verification work, model response prose, and later probe traffic.

## Controls and limits

- The early empty request gave silence before permission. The same opt-in question gave identical neutral text with empty evidence and with either of two old values tainted or erased. The same checked response then qualified in all five cases and cited only its own records, including when the fresh value differed from the hidden one. A request naming someone other than the bound speaker gave silence. An opt-in on a genuinely unseen topic can still use the one offer. Three of the four unseen-topic offers produced no checked report.
- The E64 gap check can suppress a dated answer already supported by live evidence. The opt-in produced the same silence for either erased later value and supplied no extra offer. A live conflicting observer can change offer presence. With the person's checked report held fixed, the reader returned a dated report with an agreeing observer and made a neutral offer with a conflicting observer. Offer presence can therefore reveal whether the live evidence permits an answer. Full output-availability privacy across storage states remains unmeasured.
- A different actor using the same display name and an independent vault for the same actor both produced eligible reports in the same period, at later log positions. A separate session in the original vault produced an eligible report on the same topic, too. None could spend the original pending offer. A different scope and an intervening turn in the same session also prevented credit. The continuing original chain resolved the offer after rejected foreign attempts, including after replay of the read state.
- Refusal consumed the opportunity. Later paraphrases stayed quiet across replay while the conversation remained open. A later voluntarily supplied witnessed statement became available on an unattended read as a dated report, outside the assisted exit. A recorded reply of “Same as before” supplied no usable statement.
- A captured refusal prompt without a read-back left the offer as the later report's previous reply. The intervening prompt blocked assisted credit after replay, including after erasure of the refusal text. The later checked report remained available on an unattended read with its own date and citations.
- A response named an unseen prior turn and the capturer wrote a `not-captured` record before the read-back. The later report still pointed to the offer and met the evidence checks. After replay, the logged gap vetoed assisted credit and the report qualified independently on an unattended read. A gap under another scope's session key left the original offer usable.
- A mismatched read-back and a witness arriving after the assisted cut supplied no admitted answer at that cut. The later witness made its report available only on a later unattended read and replay. A checked changed report remained disputed against the live contrary evidence. A fresh checked report after its prior record had been erased could be returned with its own date and citations. It did not record a replacement.
- Withdrawal or erasure of either fresh half blocked both delayed reads and replay. The original Thin record could not take over. The temporary loan report was held at +1 and expired at +23. These safety controls are separate from the ten measured scenarios.

The experiment uses authored questions and responses, one conversation per measured scenario, synthetic permission and identity bindings, vault-checked source bytes and recorded cuts. The temporary vault path identifies the fixture instance. The capture order check uses log positions and metadata. It conservatively blocks credit for any extra captured prompt or logged gap in the same conversation. A completely unlogged user act leaves no evidence for this check, and a prompt or gap written after the read-back falls outside the checked interval. The one-period deadline excludes otherwise checked late responses from assisted credit. A process restart loses this trial's pending state. Real consent and authentication, user burden beyond message counts, long-run prompting rates and product integration remain unmeasured. The measured 3/10 assisted exits do not increase the historical unaided recall rate.

## Reproduce

```sh
cargo test --locked --manifest-path spikes/assistant-eval/Cargo.toml --test rare_retention -- --nocapture
```

The Windows run passed 17 tests, including ten E65 cases. Before the corresponding fixes, the cross-actor history, the prompt-only refusal and the logged capture gap each allowed an assisted exit. The older E64 tests continue to run in the same binary. [Test module](../../../../spikes/assistant-eval/tests/rare_retention/reconfirm.rs)

- `reconfirm::pending_offer_rejects_another_vault_or_conversation`
- `reconfirm::pending_offer_requires_its_scope_and_direct_capture_predecessor`
- `reconfirm::pending_offer_rejects_a_report_after_a_prompt_only_refusal`
- `reconfirm::pending_offer_rejects_a_logged_capture_gap_after_replay`
- `reconfirm::neutral_offer_does_not_depend_on_an_unavailable_value`
- `reconfirm::a_live_conflicting_observer_can_change_offer_presence`
- `reconfirm::a_late_witness_counts_at_the_later_cut_and_a_new_value_needs_its_own_pair`
