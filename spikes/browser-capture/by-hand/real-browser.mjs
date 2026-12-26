// E50-T04, by hand: the page spike in a real browser.
//
//   node real-browser.mjs <browser binary> <host binary> <work folder> [--show]
//
// The browser is a test build of a Chromium browser, started here with a
// profile of its own inside the work folder. It loads the spike's unpacked
// extension and opens the spike's page as a local file. The browser itself
// starts the built page host over native messaging, and the host writes to
// a vault inside the work folder. The page's own button is pressed once
// for each scripted reply.
//
// What keeps this inside the experiment's terms:
//   - The browser is driven over a pipe it inherits. No port is opened.
//   - Every host name is made unresolvable, and the browser's background
//     calls are turned off.
//   - The profile, the vault and its keys are new and stay in the work
//     folder, which must not exist yet and must be outside the repository.
//   - The browser's stand-in keychain is used, so the person's keychain is
//     neither read nor asked for.
//
// The report, one JSON object in `report.json` and on standard output,
// holds outcomes, counts and sizes. It holds no reply text, no record id
// and no path. `page.png` is a picture of the page at the end. With
// `--show` the browser has a window, each reply is left on screen for a
// moment, and the window stays up for a while at the end.
//
// CI does not run this. `tests/by_hand.rs` reads this file as text and
// holds a recorded report against a run of the Node stand-ins.

import { spawn } from "node:child_process";
import { createHash } from "node:crypto";
import fs from "node:fs";
import { endianness } from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";

const given = process.argv.slice(2);
const show = given.includes("--show");
const [browser, host, workGiven] = given.filter((word) => word !== "--show");
if (!workGiven) {
  throw new Error("usage: real-browser.mjs <browser binary> <host binary> <work folder> [--show]");
}
const spike = fs.realpathSync(path.join(path.dirname(fileURLToPath(import.meta.url)), ".."));
const repository = fs.realpathSync(path.join(spike, "..", ".."));
if (fs.existsSync(workGiven)) {
  throw new Error("the work folder must not exist yet");
}
fs.mkdirSync(workGiven, { recursive: true });
const work = fs.realpathSync(workGiven);
if ((work + path.sep).startsWith(repository + path.sep)) {
  fs.rmdirSync(work);
  throw new Error("the work folder must be outside the repository");
}

const extension = path.join(spike, "extension");
const page = "file://" + path.join(spike, "page", "chat.html");
const profile = path.join(work, "profile");
const HOST_NAME = "pneuma_page_capture_spike";
const TURN_WAIT_MS = 90_000;
const quoted = (text) => "'" + text.replaceAll("'", "'\\''") + "'";

// The id a Chromium browser gives an unpacked extension comes from its
// folder's path: the first half of the path's SHA-256, written a to p.
const id = [...createHash("sha256").update(extension).digest("hex").slice(0, 32)]
  .map((digit) => String.fromCharCode(97 + parseInt(digit, 16))).join("");

// What the browser starts as the host. A copy of each pipe is kept beside
// it, so the report reads the frames the browser itself wrote.
const launcher = path.join(work, "page-host.sh");
fs.writeFileSync(launcher, [
  "#!/bin/sh",
  "set -eu",
  `tee ${quoted(path.join(work, "frames.bin"))} | ${quoted(fs.realpathSync(host))} --vault ${quoted(path.join(work, "vault"))} --keys ${quoted(path.join(work, "keys"))} 2>${quoted(path.join(work, "host.err"))} | tee ${quoted(path.join(work, "answers.bin"))}`,
  "",
].join("\n"), { mode: 0o755 });
fs.mkdirSync(path.join(profile, "NativeMessagingHosts"), { recursive: true });
fs.writeFileSync(path.join(profile, "NativeMessagingHosts", HOST_NAME + ".json"), JSON.stringify({
  name: HOST_NAME,
  description: "E50-T04, a by-hand run",
  path: launcher,
  type: "stdio",
  allowed_origins: [`chrome-extension://${id}/`],
}));

const flags = [
  `--user-data-dir=${profile}`,
  "--remote-debugging-pipe",
  `--load-extension=${extension}`,
  `--disable-extensions-except=${extension}`,
  "--host-resolver-rules=MAP * ~NOTFOUND",
  "--disable-background-networking",
  "--disable-component-update",
  "--disable-sync",
  "--disable-default-apps",
  "--use-mock-keychain",
  "--no-first-run",
  "--no-default-browser-check",
  show ? "--window-size=920,1000" : "--window-size=900,1500",
];
if (!show) flags.push("--headless=new");
const child = spawn(browser, [...flags, "about:blank"], {
  stdio: ["ignore", "ignore", fs.openSync(path.join(work, "browser.err"), "w"), "pipe", "pipe"],
});

// The browser's control messages: JSON, each ended by a zero byte, on the
// two pipes it inherits.
const [toBrowser, fromBrowser] = [child.stdio[3], child.stdio[4]];
let sent = 0;
const waiting = new Map();
const events = [];
let held = Buffer.alloc(0);
fromBrowser.on("data", (chunk) => {
  held = Buffer.concat([held, chunk]);
  for (let at = held.indexOf(0); at >= 0; at = held.indexOf(0)) {
    const message = JSON.parse(held.subarray(0, at).toString("utf8"));
    held = held.subarray(at + 1);
    if (message.id !== undefined && waiting.has(message.id)) {
      const { ok, bad } = waiting.get(message.id);
      waiting.delete(message.id);
      if (message.error) bad(new Error(JSON.stringify(message.error)));
      else ok(message.result);
    } else {
      events.push(message);
    }
  }
});
const send = (method, params = {}, sessionId) => new Promise((ok, bad) => {
  sent += 1;
  waiting.set(sent, { ok, bad });
  toBrowser.write(JSON.stringify({ id: sent, method, params, sessionId }) + "\0");
});
const sleep = (ms) => new Promise((ok) => setTimeout(ok, ms));
const evaluate = async (session, expression) => {
  const out = await send("Runtime.evaluate", { expression, awaitPromise: true, returnByValue: true }, session);
  if (out.exceptionDetails) throw new Error(JSON.stringify(out.exceptionDetails).slice(0, 400));
  return out.result.value;
};

const report = { shown: show };
try {
  report.browser = (await send("Browser.getVersion")).product;
  await sleep(1500);
  // A blank tab first, so every request the page makes is seen from its
  // first one.
  const { targetId } = await send("Target.createTarget", { url: "about:blank" });
  const { sessionId } = await send("Target.attachToTarget", { targetId, flatten: true });
  await send("Page.enable", {}, sessionId);
  await send("Network.enable", {}, sessionId);
  await send("Page.navigate", { url: page }, sessionId);
  await sleep(1500);
  const targets = (await send("Target.getTargets")).targetInfos;
  report.extension_workers = targets
    .filter((target) => target.type === "service_worker" && target.url.startsWith(`chrome-extension://${id}/`)).length;
  report.loaded = await evaluate(sessionId, `({
    replies: SCRIPTED_REPLIES.length,
    tapped: syntheticChat.tapped === true,
    local_file: location.protocol === "file:" && location.pathname.endsWith("/spikes/browser-capture/page/chat.html"),
  })`);
  for (let turn = 1; turn <= report.loaded.replies; turn += 1) {
    // The page's own button, then a wait for the page to mark the reply
    // done and for the extension to mark what came of it.
    await evaluate(sessionId, `document.getElementById("send").click()`);
    await evaluate(sessionId, `new Promise((ok) => { const from = Date.now(); (function look() {
      const reply = document.querySelector('li.reply[data-turn="${turn}"]');
      const marked = reply && reply.getAttribute("data-state") === "done" && reply.hasAttribute("data-capture");
      if (marked || Date.now() - from > ${TURN_WAIT_MS}) ok(true); else setTimeout(look, 50);
    })(); })`);
    if (show) await sleep(1500);
  }
  report.turns = await evaluate(sessionId, `[...document.querySelectorAll("li.reply")].map((reply) => ({
    turn: reply.getAttribute("data-turn"),
    state: reply.getAttribute("data-state"),
    capture: reply.getAttribute("data-capture"),
    lines: reply.children.length,
  }))`);
  const size = (await send("Page.getLayoutMetrics", {}, sessionId)).cssContentSize;
  const picture = await send("Page.captureScreenshot", {
    format: "png",
    captureBeyondViewport: true,
    clip: { x: 0, y: 0, width: Math.ceil(size.width), height: Math.min(Math.ceil(size.height), 6000), scale: 1 },
  }, sessionId);
  fs.writeFileSync(path.join(work, "page.png"), Buffer.from(picture.data, "base64"));
  // Every request the page's tab made, by the kind of address. The page
  // and its two scripts are local files; anything else is counted apart.
  const asked = events
    .filter((event) => event.method === "Network.requestWillBeSent" && event.sessionId === sessionId)
    .map((event) => event.params.request.url);
  report.requests = {
    local_files: asked.filter((url) => url.startsWith("file:")).length,
    other: asked.filter((url) => !url.startsWith("file:")).length,
  };
  if (show) await Promise.race([sleep(90_000), new Promise((ok) => child.on("exit", ok))]);
} catch (error) {
  report.error = String(error).slice(0, 600);
} finally {
  await Promise.race([send("Browser.close").catch(() => {}), sleep(3000)]);
  await sleep(800);
  child.kill();
}

// What the browser framed and what the host answered, from the copies the
// launcher kept: a four-byte native-endian length before each message.
const framesOf = (file) => {
  const out = [];
  if (!fs.existsSync(file)) return out;
  const bytes = fs.readFileSync(file);
  for (let at = 0; at + 4 <= bytes.length;) {
    const length = endianness() === "LE" ? bytes.readUInt32LE(at) : bytes.readUInt32BE(at);
    out.push(bytes.subarray(at + 4, at + 4 + length));
    at += 4 + length;
  }
  return out;
};
report.frames = framesOf(path.join(work, "frames.bin")).map((frame) => {
  const message = JSON.parse(frame.toString("utf8"));
  return {
    turn: message.turn,
    frame_bytes: frame.length,
    response_bytes: Buffer.byteLength(message.response),
    rendered_bytes: Buffer.byteLength(message.rendered),
  };
});
report.answers = framesOf(path.join(work, "answers.bin")).map((frame) => {
  const answer = JSON.parse(frame.toString("utf8"));
  return {
    turn: answer.turn,
    kind: answer.kind,
    compare: answer.compare,
    written: answer.written,
    frame_bytes: answer.frame_bytes,
    response_bytes: answer.response_bytes,
    rendered_bytes: answer.rendered_bytes,
    standing: answer.standing,
    copy_standing: answer.copy_standing,
  };
});
const hostErr = path.join(work, "host.err");
report.host_stderr_bytes = fs.existsSync(hostErr) ? fs.statSync(hostErr).size : null;
fs.writeFileSync(path.join(work, "report.json"), JSON.stringify(report, null, 1) + "\n");
console.log(JSON.stringify(report, null, 1));
process.exit(report.error ? 1 : 0);
