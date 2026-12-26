# Synthetic native messaging host

E50-T02 tests the [native messaging protocol](https://developer.chrome.com/docs/extensions/develop/concepts/native-messaging#native-messaging-protocol) on binary standard input and output. There is no installed browser binding, site access, port, account or persistent store. Use only scripted fixtures.

The host echoes a UTF-8 JSON object after checking a four-byte native-endian length. Both directions use a local maximum of 1,048,576 bytes, excluding the prefix. An empty stream ends normally. A partial header, truncated body, invalid object or out-of-range size terminates the host with an error. Validation occurs before output. No attempt is made to resynchronise after an error. A shorter claimed length that happens to delimit a complete valid object is indistinguishable from the next frame until its header is read.

Run `cargo test --manifest-path spikes/browser-capture/Cargo.toml --locked --test framing`. The subprocess test sends two-byte and four-byte characters, CRLF, a newline length byte and a control-Z length byte through real pipes. The Linux no-network job runs after its canary. The same framing tests run on macOS and Windows. This checks transport only. Standing, independent copies and vault import remain separate.

## E50-T03: a synthetic chat page, an extension and the page host

E50-T03 adds a local test page with scripted replies, an extension that reads two copies of each completed reply on that page alone, and a second host that compares the copies and writes both to a throwaway vault. Every word on the page is made up. No site is matched, no account is used and nothing opens a connection. The tests run no browser: they run the page's scripts and the extension's scripts in Node with stand-ins. The figures and what a browser would add are in [the finding](../../development/epics/epic-50-browser-capture/findings/01-page-spike.md). E50-T04, below, ran it by hand in a test browser.

| Path | What it is |
|---|---|
| `page/chat.html`, `page/chat.js`, `page/replies.js` | The synthetic page. For each scripted reply the page builds a `Response` from a stream it makes itself, reads the stream as a page reads a response body, and renders the text line by line. It makes no request. |
| `extension/manifest.json` | Manifest V3. One permission, `nativeMessaging`. Its content scripts match `file:///*/spikes/browser-capture/page/chat.html` and nothing else. No host permission. |
| `extension/tap.js` | Runs in the page's own world. Wraps the one call the page gets each response from, reads a second branch of the body to its end and posts the text to the content script. This is the response copy. |
| `extension/content.js` | Reads the text the page rendered for each reply marked as done. This is the rendered copy. Sends the pair to the background script as one message. |
| `extension/background.js` | Holds back a pair whose message would pass 1,048,576 bytes. Otherwise posts it to the native host and returns the host's answer. |
| `src/bin/pneuma-page-host.rs` | The page host, `pneuma-page-host --vault <folder> --keys <folder>`. It reads frames with E50-T02's reader, compares the two copies with `pneuma_match::witness_equal`, writes each as a paste through `pneuma-capture` into a `pneuma-vault` vault, and answers with one frame: `agree` or `differ`, the sizes, both record ids and the fold's counts for both. |
| `tests/host.rs` | The host on real pipes with a vault in a temporary folder, opened again afterwards to read what was stored. |
| `tests/page.rs`, `tests/node/` | The manifest and the scripts read as text, then the page and the extension run in Node against the built host. |
| `by-hand/native-host.example.json`, `by-hand/page-host.sh` | An example native messaging manifest and launcher for the steps in your own browser, below. |
| `by-hand/real-browser.mjs`, `by-hand/recorded/` | E50-T04: a script that runs all of it in a test browser, and the report of one run. |
| `tests/by_hand.rs` | E50-T04: that script read as text, and the recorded report held against the Node run. |

**Standing.** Each copy is written as a paste, by a made-up person's id, under the client `other`. The host writes no stop, display copy or capture card, and no witness. An unmatched paste is Collapsed and stays out of recall, and so does every record here. By default the host leaves out the capturer's join of a paste to an earlier paste of the same text. That join is how the app records the person's own second paste, and the fold counts it as one adaptation item for each. `--join-equal-copies` keeps the join so the difference can be measured.

**When the copies differ.** Both are still written, each as its own paste, with nothing joining them. The answer says `differ`. The design's mark for a differing display copy, a `display-differs` check, is written only for a hook's display copy, so the vault itself holds no mark of the difference.

**Size.** One message carries both copies and is refused past 1,048,576 bytes. The extension holds such a pair back and reports the sizes only. A larger frame ends the host, as it ends E50-T02's.

Run the tests, which need Node 22 on the path for one of them:

```sh
cargo test --manifest-path spikes/browser-capture/Cargo.toml --locked
cargo test --manifest-path spikes/browser-capture/Cargo.toml --locked --test host --test page
```

CI runs `host` and `page` with the framing tests inside the `no-network` job's namespace, and again in the `macos` job. `Cargo.lock` holds only crates and versions that the repository's own lock file holds, so the offline build needs no fetch of its own.

## E50-T04: a by-hand run in a test browser

`by-hand/real-browser.mjs` runs the page, the extension and the page host in a real browser, with nothing added to your own browser. It starts a test build of a Chromium browser with a new profile in a work folder, loads the extension unpacked, opens the page as a local file and presses its button for each scripted reply. The browser starts the host itself over native messaging. What one run gave is in [the finding](../../development/epics/epic-50-browser-capture/findings/02-real-browser-run.md).

```sh
cargo build --manifest-path spikes/browser-capture/Cargo.toml --locked
node spikes/browser-capture/by-hand/real-browser.mjs <browser binary> <host binary> <work folder>
```

- The work folder must not exist yet and must be outside the repository. The profile, the vault, its keys, `report.json` and `page.png` are written there. Delete the folder afterwards.
- The browser is driven over a pipe, so no port is opened. Every host name is made unresolvable, and the browser's stand-in keychain is used.
- Add `--show` for a window. Each reply then stays on screen for a moment, and the window stays up for about a minute and a half at the end.
- Expect `agree` for the first seven replies, `differ` for the next three and `too-large` for the last.

CI runs no browser. `tests/by_hand.rs` reads the script as text, and holds the report in `by-hand/recorded/20261226/` against a run of the Node stand-ins: the same mark for each reply, and a frame of the same size from the browser as from the stand-in.

### By hand, in your own browser: not run

Nobody has run these steps. They add an unpacked extension and a native messaging manifest to a browser profile, so they are the owner's to run or leave. Use a browser that loads Manifest V3 extensions and supports `"world": "MAIN"` for content scripts.

1. Build the host: `cargo build --manifest-path spikes/browser-capture/Cargo.toml --locked`. The binary is `pneuma-page-host` under the build's `debug` folder.
2. Copy `by-hand/page-host.sh` to a folder outside the repository and put the binary's absolute path in it. It starts the host with a vault under the temporary folder.
3. On the browser's extensions page, turn on developer mode, choose "Load unpacked" and pick `spikes/browser-capture/extension`. Note the id the browser gives it. In the extension's details, allow access to file URLs.
4. Copy `by-hand/native-host.example.json` to the browser's native messaging hosts folder as `pneuma_page_capture_spike.json`, with the launcher's absolute path and the extension's id filled in. The folder for each browser and system is in the [native messaging documentation](https://developer.chrome.com/docs/extensions/develop/concepts/native-messaging#native-messaging-host-location).
5. Open `spikes/browser-capture/page/chat.html` as a local file. Press the button once for each scripted reply and wait for the reply's `capture:` line.
6. Expect `agree` for the first seven replies, `differ` for the next three and `too-large` for the last, as in the finding's table. The browser's own network panel should show no request.
7. Afterwards remove the extension, delete the manifest copied in step 4 and delete the throwaway vault folder.
