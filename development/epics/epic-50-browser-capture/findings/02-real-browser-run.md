# Finding 02 · The page spike in a real browser, by hand

- **Kind** By-hand run of a spike. Synthetic text on a local test page. Nothing here changes a shipped rule, format or default, and nothing under `crates/` changed.
- **Checked** 2026-12-26, on the owner's Mac: a test build of a Chromium browser, version 153.0.8010.12, with Node 22.23.2 and a debug build of the page host. The owner watched one run in a window.
- **Bears on** [E50-T04](../tickets/E50-T04-real-browser-run.md) and RULE-50-04, on section 5 of [finding 01](01-page-spike.md), and on E50-T99's handoff.
- **Not run** No real site, account or conversation. No browser on Windows or Linux. No browser in CI. The person's own browser and profile were not used.

## 1. What ran

`spikes/browser-capture/by-hand/real-browser.mjs` starts the browser with a new profile in a work folder outside the repository, loads the spike's extension unpacked, and opens `page/chat.html` as a local file. The browser starts the built page host itself, over native messaging, and the host writes to a vault in the same work folder. The script presses the page's button once for each of the eleven scripted replies.

The run stays inside [the decision's terms](../../../../docs/decisions.md#explore-local-browser-capture-on-synthetic-pages):

- The browser is driven over a pipe it inherits. No port is opened.
- Every host name is made unresolvable and the browser's background calls are turned off.
- The extension matches the local page alone, as in E50-T03.
- The browser's stand-in keychain is used. The person's keychain is neither read nor asked for.

## 2. What it gave

Three runs on 2026-12-26 gave the same result: one with no window from a copy of the repository, one in a window from the repository, and one with no window from the repository with the script as committed. The last is the [recorded report](../../../../spikes/browser-capture/by-hand/recorded/20261226/report.json), which holds outcomes, counts and sizes and no reply text.

| Scripted replies | Mark on the page | Frames the browser wrote |
|---|---|---:|
| 1 to 7 | `agree` | 7 |
| 8 to 10 | `differ` | 3 |
| 11 | `too-large` | 0 |

- **The same outcomes as the stand-ins.** Each reply's mark on the page is the mark the Node run gives it.
- **The same frames.** Each of the ten frames the browser wrote has the size of the stand-in's frame for that reply, from 104 bytes to 1,044,000 bytes, with both copies the same sizes. For these replies the browser's JSON escaped nothing that the extension's own count had not.
- **The same standing.** Every written copy is a paste that nothing matches: Collapsed, with the counts of one paste and no more.
- **No request but the page's own files.** The page's tab asked for three local files and nothing else. The host wrote nothing to standard error.

`tests/by_hand.rs` holds the recorded report against a run of the Node stand-ins and the built host in CI, reply by reply. It also reads the script as text for the flags above and for anything that listens or connects.

## 3. What this settles from finding 01, section 5

| Item | Settled? | What was seen |
|---|---|---|
| 1. The frame itself | For the eleven scripted replies | The browser's frames are the stand-in's sizes. The limit probes, with control characters, ran in Node only. |
| 4. Timing and worlds | In this browser | The tap was in place before the first response, and the browser accepted a content script in the page's own world. |
| 6. Local files | In part | Loaded from the command line, the extension ran on the local page with no further step. Loading it through the extensions page was not tried. |
| 7. Registering the host | On macOS, for a test build | The manifest in the profile's own folder was found, and the id worked out from the extension folder's path was the one the browser gave. |
| 9. The page's policy line | No | The policy was in force, but nothing tried to connect, so nothing was refused by it. |

Items 2, 3, 5 and 8 are as finding 01 left them: laid-out text, a real response's shape, the background script's life when idle, and more than one tab.

## 4. The first attempt stalled

The first attempt did not use the stand-in keychain. macOS showed a prompt, the page played its replies, and the host never read a frame. Nobody was at the computer to answer. Every later run used the stand-in keychain and none stalled, from inside the owner's Documents folder or outside it. The cause was not isolated further. A browser's first start in a new profile can wait on the person, and a capture path that depends on it would need to handle that.

## 5. What would reverse this

- A run in which a mark on the page, a frame's size or a copy's standing differs from the stand-ins'.
- Any request from the page's tab other than its own three files, or any connection by the browser, the extension or the host during a run.
- A run that needs a port, a real site or the person's own profile.
- This is one browser build on one system. A different result on another build or system does not reverse it; it limits it.
