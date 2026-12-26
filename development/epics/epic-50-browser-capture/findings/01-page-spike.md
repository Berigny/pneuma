# Finding 01 · The page spike: two copies of a scripted reply, compared and written as pastes

- **Kind** Spike result. Synthetic text on a local test page. Nothing here changes a shipped rule, format or default, and nothing under `crates/` changed.
- **Checked** 2026-12-26, locally on macOS with Node 22.23.2 and the pinned Rust release, debug builds. No CI run is cited here. The ticket cites one when it closes.
- **Bears on** [E50-T03](../tickets/E50-T03-extension-page-spike.md) and RULE-50-03, and on E50-T99's handoff.
- **Not run** No browser ran any part of this. The by-hand steps in the [spike's README](../../../../spikes/browser-capture/README.md) were not run. Nothing ran on Windows or Linux before CI.

## 1. What was built

All of it is under `spikes/browser-capture/`.

1. **A synthetic chat page** (`page/`). One HTML file and two scripts. It plays eleven scripted replies, one per press of a button. For each it builds a `Response` from a stream it makes itself, reads that stream as a page reads a response body, and renders the text as it arrives. No request is made. The page's own policy line tells a browser to allow no connection.
2. **An extension** (`extension/`). Manifest V3, one permission (`nativeMessaging`), no host permission. Its content scripts match the page's own file path and nothing else. `tap.js` runs in the page's world, takes a second branch of each response body and reads it to its end: the response copy. `content.js` reads the text the page rendered once the page marks a reply as done: the rendered copy. `background.js` posts the pair to the native host as one message per reply.
3. **The page host** (`src/bin/pneuma-page-host.rs`). It reads frames with E50-T02's reader and its 1,048,576-byte limit, compares the two copies with `pneuma_match::witness_equal`, writes both to a throwaway vault and answers with one frame.
4. **Tests** (`tests/host.rs`, `tests/page.rs`, `tests/node/`). The host on real pipes with a vault in a temporary folder. The page's scripts and the extension's scripts, unchanged, run in Node with stand-ins for the document, the window's message event, the extension's message passing and the native port. The stand-in port starts the built host and frames each message as the browser's documentation describes. After each run the test opens the vault again and reads the stored copies back.

## 2. Choices where the ticket was silent

**How the response copy is made with no network.** The page builds a `Response` from a `ReadableStream` of the reply's UTF-8 bytes, in pieces of five bytes, so pieces end inside characters. The extension wraps the one call the page gets its responses from, clones the response and reads the clone. On a real site the call to wrap would be the site's own request, and the body would be the site's wire format. The spike touches neither.

**What the rendered copy is.** The text of the document's line elements for the reply, joined by line ends. It is not the browser's laid-out text. The page renders as plain HTML flow would show it: one line per line end, each run of spaces and tabs as one space, nothing at a line's two ends, no blank lines before the first line or after the last, and `**bold**` and `` `code` `` marks rendered and not shown.

**Which library calls, and which source.** `Vault::<SqliteLog>::init` and `open` with a `FileKeyStore`, as the thin MCP spike opens its vault. `Capturer::on_event(HookEvent::PasteReceived(..))` for each copy, under `Client::Other`, by a made-up person's id. The record's path is `paste`. Each copy is one write batch of its own, so a failure between the two would leave the response copy alone in the vault. The host writes no stop, no display copy, no capture card, no witness of its own and no check. No storage format is new and no stored byte changed.

**Standing.** A paste that no capture by another path matches is Collapsed and out of recall (design section 5, "Witnesses"). Every record the host writes is that and no more. A test writes one paste through the capturer with no host and holds every copy's counts and grade against it.

**The join that was left out.** The capturer joins a paste to an earlier paste of the same text. That is the app's record of the person's own second paste, and the fold counts one adaptation item for each of the two. Two reads of one response by an extension are not an act of the person, so the host leaves that rule out (`Capturer::without_rule(CaptureRule::PasteRepeat)`, the removal seam the capture crate already has) and writes each copy alone. With `--join-equal-copies` the host keeps the rule. Measured both ways:

| | Grade | Constraint | Adaptation | Matched | Witness records |
|---|---|---|---|---|---|
| One paste, written with no host | Collapsed | 0 | 0 | no | 0 |
| Each copy, default | Collapsed | 0 | 0 | no | 0 |
| Each of two equal copies, with the join kept | Collapsed | 0 | 1 | no | 1 per pair |
| Each of two differing copies, with the join kept | Collapsed | 0 | 0 | no | 0 |

With the join kept the grade does not move, but the count does, and a later match by another path would start from it. The default is the stricter reading of "no more standing than a paste". It has a cost: the vault holds both copies but no record that they were compared. That is in the host's answer only.

**When the copies differ.** Design section 6 has a differing display copy written as a sibling with no witness, and the difference marked. The spike writes both copies, each as its own paste, with nothing joining them. The mark, a `display-differs` check, is written by the capturer only for a hook's display copy, and the spike must not claim to be one. So the vault holds no mark, and the answer says `differ`. Writing the response copy alone would have been the other choice. It was not taken because the ticket's rule has the host hand both copies to the vault.

**Too large for one message.** The background script holds the pair back and answers with the sizes and `too-large`. Nothing is framed and nothing is written. A frame past the limit ends the host with nothing written for it, as it ends E50-T02's host.

## 3. Figures

### 3.1 Agreement, per scripted reply

From the Node run through the built host. Sizes are bytes of UTF-8. The message is the JSON the stand-in port framed.

| Reply | What it tests | Response | Rendered | Message | Outcome |
|---|---|---|---|---|---|
| plain | One line | 39 | 39 | 182 | agree |
| multibyte | Characters of two, three and four bytes, cut by the stream's pieces | 68 | 68 | 240 | agree |
| crlf | CRLF, a lone CR, a blank line | 63 | 61 | 236 | agree |
| trailing | Spaces and line ends before the first word and after the last | 31 | 23 | 161 | agree |
| spaces | Runs of spaces between words | 38 | 28 | 170 | agree |
| empty | No text | 0 | 0 | 104 | agree |
| long | 7,150 lines, near the limit | 514,799 | 514,799 | 1,044,000 | agree |
| marked-up | Bold and code marks, rendered and not shown | 37 | 31 | 172 | differ |
| tab | A tab, shown as one space | 22 | 22 | 149 | differ |
| inner-space | A space before a line end inside the reply, dropped when shown | 24 | 23 | 154 | differ |
| too-long | 7,200 lines | 518,399 | 518,399 | 1,051,301 | too-large, held back |

Seven of the ten pairs that reached the host agree and three differ. These counts describe the scripted page and its renderer. They say nothing about how often a real site's two texts would agree.

The witness normalisation names only CR, LF and U+0020 ([match contract](../../../../docs/contracts/match.md), section 2). It takes up line-end differences, runs of spaces and anything at the two ends. It does not take up a rendered mark, a tab, a no-break space or a space before a line end inside the text. The host's own tests add a no-break space and a change of case, both `differ`.

### 3.2 Size limits

One message carries both copies. Its size is the envelope plus each copy as a JSON string. The envelope is 100 bytes for an 11-character chat id and a one-digit turn, and four more for the page's 15-character chat id. The limit is 1,048,576 bytes.

| Text | Bytes in the message per byte of text | Largest reply that fits, per copy | One byte more |
|---|---|---|---|
| No character that JSON escapes | 1 | 524,238 | held back, no frame |
| Line ends only (also quotes and backslashes) | 2 | 262,119 | held back, no frame |
| Other control characters only | 6 | 87,373 | held back, no frame |

Each row was run through the built host from a message of exactly 1,048,576 bytes, and both copies read back from the vault. A message of 1,048,577 bytes written straight to the host ends it, with a code on standard error, no answer and nothing written.

So with both copies in one message a plain reply of about half a mebibyte fits, and a reply of ordinary prose with line ends a little less: the long scripted reply is 514,799 bytes and its message is 99.6% of the limit. Sending each copy in its own message would double this. That was not built.

The limit is this spike's own, the same in both directions (E50-T02). The browser's [documentation](https://developer.chrome.com/docs/extensions/develop/concepts/native-messaging#native-messaging-protocol) gives 1 MB for a message from the host and 64 MiB for a message to the host. Neither was measured.

### 3.3 The manifest and the scripts, read as text

- Permissions: `nativeMessaging` only. No host permission, no optional permission, no key beyond the seven the test lists.
- Match patterns: `file:///*/spikes/browser-capture/page/chat.html`, twice. The permitted live-site list is empty.
- No address of any site and no call that opens a connection in `page/` or `extension/`. No use of cookies, history, web requests, tabs, storage or scripting.
- In the Node run no stand-in for a network call was reached, and the background script refused a pair from another sender before the host heard of it.
- Eight faults planted by hand each failed a test: plain equality in place of the witness comparison, the join kept, the page check dropped, a decoder that breaks cut characters, a limit one byte too high, the sender check dropped, replies read before they were done, and a renderer that keeps its spaces.

## 4. What this shows about the two copies

- The two copies are one response read twice. The response copy is taken in the page's own world and reaches the content script by a window message. A page's script can send that message itself, and can change what it renders. Both copies are in the page's hands. Agreement shows that the page rendered what it received. It shows nothing about where the reply came from. This is the decision's "Reading the same response twice does not make it independent", seen in code.
- Agreement is fragile outside plain text. Any rendering of marks makes the two texts differ, and so do a tab and a no-break space. A capture path that needs the two to agree would need either the page's raw text for both or a wider normalisation, and the second is a change to a rule.
- The paste path already gives the right standing with no new rule. A copy written this way is saved, not in recall, until a capture by another path matches it.

## 5. What a browser would add that the stand-ins do not show

1. **The frame itself.** In a browser the browser writes the frame. Here the stand-in writes the script's own JSON. If the browser's JSON escapes more characters, the extension's count is low and the host sees a larger frame than the extension allowed. The host's count is the one to trust.
2. **Laid-out text.** A browser's rendered text depends on layout, styles and hidden elements. The spike reads the document's text. A real page may also draw only the part of a long reply that is on screen.
3. **The response's real shape.** A real response is the site's wire format, often small pieces of structured data, not the reply's text. Turning it into the reply's text is unbuilt.
4. **Timing and worlds.** Whether the tap is in place before the page's first response, whether the page's own policy lets a script run in its world, and which browser versions accept `"world": "MAIN"`.
5. **The background script's life.** A browser may stop it when idle. Whether an open native port keeps it running, and what happens to answers owed when it stops, was not seen.
6. **Local files.** The person must allow the extension on file URLs. The page's origin is opaque, so its window messages carry no usable origin.
7. **Registering the host.** The manifest's place differs by browser and system, its allowed origin is the extension's id, and the browser passes that origin as an argument. On Windows the registry and the pipes' binary mode come in. E50-T02 covers the pipes there, not this host.
8. **More than one tab.** Each port starts its own host. A second host on the same vault would be refused by the log's writer lease. Not exercised.
9. **The page's policy line** is enforced only by a browser.

## 6. What was not run, and what would reverse this

- No browser, no unpacked extension, no registered host. No real site, account or conversation.
- Nothing on Windows. Nothing on Linux, and no release build, before CI. Locally nothing but the stand-ins and the text scan holds the tests off a network. CI's `no-network` job runs them inside its namespace.
- The browser's own message limits and its JSON were not measured.
- Reopen the result if a browser run shows a copy the host stores that the page did not show or the response did not hold, a frame past the limit accepted, any request from the page, the extension or the host, a match on any address but the test page, or a record written by a path other than `paste`.
