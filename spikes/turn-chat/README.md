# Turn by turn chat

[Experiment and measurements](../../development/epics/epic-66-turn-recall/findings/01-chat.md)

Compare two readers on a ten-turn synthetic chat. The Rust binary owns a temporary vault, capture stream, fold, exact index and graded prompt index. It accepts only a step signal and the reply to a fixed prompt. The Node client sends the current question and selected prior excerpts to a stateless provider. Each reply completes the turn before the next read. No packages to install for Node 22 or later.

## Run from the repository root

Use a release build. If you set `CARGO_TARGET_DIR`, use the binary there instead. The two scripts start fresh vaults each time.

```sh
cargo build --locked --release --manifest-path spikes/assistant-eval/Cargo.toml --bin turn-recall
cargo test --locked --release --manifest-path spikes/assistant-eval/Cargo.toml --lib harness::chat
export CHAT_EXE="$PWD/spikes/assistant-eval/target/release/turn-recall"
node --test spikes/turn-chat/trial.test.mjs
node spikes/turn-chat/trial.mjs offline "$CHAT_EXE" /tmp/one.json
node spikes/turn-chat/trial.mjs measure "$CHAT_EXE" /tmp/many.json
```

On Windows use the executable ending in `.exe` and output paths outside the repository. The integration test needs `CHAT_EXE`. Each command compares two reads at the same cut before measuring separate chats. The offline provider extracts the last word of each selected statement. It cannot infer a missing answer.

## Inspect the chat

The optional viewer needs the preview layout at the pinned commit of [PR 103](https://github.com/Berigny/pneuma/pull/103). Fetch its objects if absent. No merge or checkout of the PR is needed. The viewer reads only its markup and stylesheet. The result is a self-contained, read-only local replay.

```sh
git fetch origin refs/pull/103/head
node spikes/turn-chat/viewer.mjs /tmp/replay.html /tmp/many.json
```

Open the result, move between turns with the arrow keys, and select a quoted source to jump back to its capture. The sidebar times are for the displayed turn of the first run. Header figures cover all ten turns. The report also includes raw local samples, one array per run with one row per turn. The four columns are normal read, shared read, normal complete turn and shared complete turn, all in nanoseconds.

## Optional API run

Only the manual [comparison](../../.github/workflows/turn-chat.yml) on main uses the Actions secret `PNEUMERAL`. Supply a supported Messages API model identifier at dispatch. Each reader makes ten separate calls with a 32-token output limit, no redirect or retry and no previous provider messages. The job may incur provider costs. No key goes to the browser, vault child, reports or ordinary CI. Only predefined tag words and acknowledgements survive the response filter. Any other response counts as a miss. A transport failure stops the trial.

Download `turn-comparison` within seven days and add its `chat.json` after the local report path to compare the two replays. Do not load personal records. The transcript, local reports and generated page stay out of git.
