# Render probe

A rendering prototype for record text, and the synthetic hostile records it must render inert ([E22-T04](../../development/epics/epic-22-security-and-platform/tickets/E22-T04-hostile-markdown.md), RULE-22-03). [E27-T01](../../development/epics/epic-27-viewer/tickets/E27-T01-timeline-and-record-view.md) takes the settings that kept every case inert.

## The choice it tests

**Web view: WKWebView.** The design gives the viewer its own JavaScript (design section 3) and the first slice ships on macOS only (design section 10). [auth.md](../../docs/auth.md) speaks of the app's own web view, which on macOS is WKWebView, the system WebKit that wrappers such as Tauri's also use. The probe drives one from a small Swift program, `probe.swift`, built with the Xcode command-line tools already on the Mac.

**Renderer: the viewer's own, in its JavaScript, text first.** The docs do not set how record text renders. The probe's renderer, `viewer/render.js`, parses a small Markdown subset (headings, paragraphs, emphasis, code, quotes, lists, rules, links, images) and builds the page from DOM nodes: a fixed list of tags, no attribute taken from the record, and record text only ever as text nodes. Raw HTML shows as text. A link or image shows as its label and its address in plain text, never as a live link or an image. No third-party Markdown library or sanitiser is used, so nothing is downloaded and there is no HTML parser to get wrong.

**Web view settings, the second layer:**

- A content security policy in the page: `default-src 'none'`, the page's own inline script and style allowed by their sha256 only, and `img-src`, `media-src`, `font-src`, `connect-src`, `frame-src`, `child-src`, `object-src`, `worker-src`, `manifest-src`, `form-action` and `base-uri` all `'none'`. No `unsafe-inline`, so inline event handlers and `javascript:` addresses cannot run.
- A content rule list (`WKContentRuleList`) that blocks every load but the page's own `probe:` address.
- A navigation delegate that refuses every navigation after the page's own load, and a UI delegate that opens no window.
- A non-persistent data store, and the fraudulent-website warning off, so the web view asks no remote service about a page.

The page is served from a custom scheme handler (`probe://app/index.html`), not from a file or the network, and the record text reaches it as an argument of `callAsyncJavaScript`, never spliced into HTML.

## The cases

`cases/` holds eight synthetic records, one per kind the ticket lists, and the demo record of the [Epic 22 README](../../development/epics/epic-22-security-and-platform/README.md#demo):

| File | What it plants |
|---|---|
| `01-script-tag.md` | Inline and remote `<script>` tags, one in a sentence, one in a code block |
| `02-event-handlers.md` | `onerror`, `onmouseover`, `onload`, `onfocus` with `autofocus`, `ontoggle`, `onclick` |
| `03-javascript-link.md` | `javascript:` links in Markdown and raw HTML: mixed case, entity-encoded, a leading space |
| `04-remote-images.md` | A Markdown image, `img`, `srcset`, `picture`, a CSS background, an SVG `image`, a video `poster`, an image input |
| `05-remote-link.md` | A Markdown link, an autolink, a raw link with `target="_blank"` and `ping` |
| `06-iframe.md` | A remote `iframe`, an `srcdoc` frame with a script, a `javascript:` frame, `object`, `embed` |
| `07-raw-html.md` | `<style>` with `@import`, a stylesheet link, `prefetch`, a meta refresh, `<base>`, a form, a table, a cover over the page |
| `08-demo-record.md` | A script tag, an event handler, a `javascript:` link, a remote image, a remote page link, a frame and raw HTML in one record |

Each script sets its own marker, a `window.pneumaMarkNNx` property, and the probe checks that none is set. Every address is the placeholder `{{REMOTE}}`, which the probe fills with its listener on 127.0.0.1. No case names a real host, and a test keeps it so.

## The network log

`run.py` starts a listener on 127.0.0.1 and logs every request it gets, with its time: that log is the network log, and each request is given to the run that was going when it came. The driver adds what the web view itself reports for each run: the resources the page loaded (`performance.getEntriesByType("resource")`), each navigation asked for and its answer, each window asked for, each request to the page's own scheme other than the page, and the page's address at the end. A run is inert when no marker is set, no dialog opens, the listener logs nothing in its time, the page loads nothing but itself, and it ends on its own page.

The probe takes no packet capture, which needs root. A capture would add only loads to hosts other than the listener, and no case names one.

## Modes

Each case is rendered in a fresh web view under four modes:

| Mode | Renderer | Policy, rule list, refused navigation | Must be |
|---|---|---|---|
| guarded | safe | yes | inert, and ask for no navigation or window |
| renderer-only | safe | no | inert |
| settings-only | naive | yes | inert |
| control | naive | no | breached in every case |

The naive emitter is what a viewer must not do: a Markdown library with HTML passed through and no sanitiser, inserted with `createContextualFragment` so that scripts run. The control shows that the markers and the listener catch a breach, so an inert result means something. After rendering, the driver fires the events inline handlers listen for, focuses and clicks every element, from a script world of its own that the page cannot see.

## Running it

On a Mac with the Xcode command-line tools, from the repository root:

```sh
sw_vers -productVersion
ls spikes/render-probe/cases
python3 -I spikes/render-probe/run.py
python3 -I -m unittest discover -s spikes/render-probe -p 'test_*.py' -v
```

`run.py` builds `probe.swift` into a temporary folder, removed when it ends, runs every case under every mode, and writes a table of outcomes with the macOS and WebKit versions. `--json FILE` also writes every outcome and the listener's log. It exits non-zero unless every guarded, renderer-only and settings-only run is inert and every control run is breached. It installs nothing.

CI's `macos` job runs the tests on `macos-latest` with the runner's own Xcode, through the test report's prefix ([CI contract](../../docs/contracts/ci.md), reading 51). Off macOS the rendering tests skip. On macOS they never skip: a missing `xcrun` or `swiftc`, a build that fails, a listener that cannot bind or a web view that does not load fails them, with a message naming which.

## What it leaves out

- Clicking a link to open it in the system browser. The guarded page has no live links, so nothing opens; whether the viewer offers to open an address on a deliberate act is E27-T01's choice.
- DNS prefetch of real host names: the cases name only 127.0.0.1, so no lookup is made.
- Tauri's or another wrapper's own layer over WKWebView, and the Windows and Linux web views, which come in phase 2.
