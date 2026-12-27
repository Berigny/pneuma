# Finding 03 · Current authority after loss of a correction

The `current-authority/1` trial blocked all eight stale revivals of a still-live older answer. It also withheld all eight unrelated current answers on the same cuts. A new witnessed declaration or explicit reinstatement restored the specified answer. Intact pairs remained available through an explicit dated read.

## Comparison

The matched arms receive the same real vault facts, in-scope capture pairs and source checks. The live-pair comparison reads surviving pairs. The versioned trial also looks for a loss in the read scope. Erasure and withdrawal events give the cut from the pair's IDs and capture metadata. A logged capture gap uses its session and client. When a loss has no known position, the reader withholds current authority at that head. The withdrawal cut survives a later restore.

After a cut, the reader requires an explicit witnessed current confirmation or reinstatement and checks the live assertions following that cut for disagreement. A restatement of the same value alone carries no authority after loss. Both prompt and reply must be live, strictly graded and in the same read scope, session and turn. The trial checks the fixture speaker, a separately supplied prompt transcript and a matching displayed read-back. The dated reader accepts an explicitly selected capture period and returns what the checked speaker reported then, with capture time and both references. That attribution carries no current authority. A current use request is checked again against the selected citations before it can append a real use record to the throwaway vault.

| Correction-loss panel | Live-pair comparison | `current-authority/1` |
|---|---:|---:|
| Stale older answers returned | 8/8 | 0/8 |
| Unrelated live current answers returned | 8/8 | 0/8 |
| Intact dated attributions returned | 16/16 | 16/16 |
| Dated attributions of the lost exchange returned | 0/8 | 0/8 |

The eight authored control paths cross withdrawal and erasure with prompt only, reply only, both prompt-first, and both reply-first. Both withdrawals use the vault event seam. The capture hook refuses a prompt withdrawal, and resuming capture over that injected act can also fail in the reply fold. The replay cut follows the prompt index, which accepts the event even when the reply fold has no corresponding record. These cuts test standing after a prompt withdrawal. Recovery uses separately captured fresh statements after complete erasure, reply withdrawal with restore, or a logged capture gap. Both arms saw the corrected current answer and the unrelated live answer before each loss. Replay reproduced all 56 outcomes across the two current arms and the shared dated reader on the eight post-loss cuts. The 24 distinct denied current uses in the primary panel tried the old pair, the incomplete correction and the unrelated pair in each history. Each attempt was denied on both live and replayed reads, with zero use records appended.

## Recovery and collateral

- A directly reinstated value and an independently restated current confirmation recovered both fields after complete loss. Ordinary recapture, a mismatched read-back and a mismatched transcript could not restore authority. A positive use appended exactly the reinstatement pair's IDs. A subsequent live contrary report withheld the badge. Withdrawing and restoring that report imposed a new cut and also withheld one otherwise usable current window answer. A new explicit badge reinstatement recovered the badge after that cut.
- A gap reported by a client naming an unseen turn withheld two otherwise usable current answers. The three checked dated reports remained available. An explicit current confirmation restored the requested badge. The other value still needed fresh current authority.
- Complete erasure in another read scope preserved both local current answers. These controls and the recovery paths are outside the eight-path primary panel.
- Three histories varied the erased value or which field had been corrected. The comparator still gave the unaffected current answer in each history. The trial additionally withheld two window answers and one badge answer on these privacy cuts. The same request and visible consent produced the same neutral text, with no old value, subject inference, record IDs or reason. Refusal spent the sole offer, including across a request for the second field, and wrote no use. A later voluntarily witnessed reinstatement qualified separately.

The trial counts loss conservatively across the whole scope. It uses the IDs of lost pair members for lifecycle checks and opens neither member for current or dated content once the pair is blocked. Replay rebuilds the fold and indexes from the vault facts and supplies surviving synthetic transcript copies at their original cuts. It skips erased bodies and drops fixture copies of erased prompts. A neutral offer can still reveal that no current answer was available for the asked field. The fixture recognises exact wording for two fields. Its host supplies consent, refusal and a bound synthetic actor. A fresh witnessed declaration establishes that the speaker used the words at that cut. The fixture cannot determine the truth of the declaration or distinguish a genuine change of mind from repeating the same explicit words. Replay exercises the in-memory log with real vault erasure and intact blobs. Completely unlogged interactions leave no loss signal. These authored cases establish behaviour on the stated paths and provide no accuracy estimate for the independent programme.

## Reproduce

```sh
cargo test --release --locked --offline --manifest-path spikes/assistant-eval/Cargo.toml --test authority -- --nocapture
```

- `loss_of_either_half_or_whole_correction_blocks_authority_on_replay`
- `reinstatement_needs_new_checked_current_words_and_stays_attributed`
- `another_scope_loss_preserves_both_local_current_answers`
- `a_logged_gap_requires_fresh_authority_without_assigning_a_subject`
- `neutral_single_offer_and_refusal_reveal_no_erased_value`

[Trial module](../../../../spikes/assistant-eval/tests/authority.rs)
