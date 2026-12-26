// E50-T03: the synthetic page and the extension's scripts, run in Node with
// stand-ins for the browser, against the real host.
//
//   node drive.mjs <spike folder> <host binary> <vault folder> <keys folder> [host flag ...]
//
// The page's scripts and the extension's three scripts are the files a
// browser would load, unchanged. The stand-ins are a small document
// (dom.mjs), the window's message event, the extension's message passing
// and its native port. The port does what the browser does for a native
// messaging host: it starts the program, writes each message as a four-byte
// native-endian length and the message's JSON, and reads the answers the
// same way. The host is the built binary, on real pipes.
//
// The report, one JSON object on standard output, holds what crossed each
// stand-in: every pair the content script sent, every frame the port wrote
// (its size), every answer, and any attempt to reach a network.
//
// No browser runs here. What a browser adds is in the epic's finding.

import { spawn } from "node:child_process";
import { readFileSync } from "node:fs";
import { endianness } from "node:os";
import { join } from "node:path";
import { pathToFileURL } from "node:url";
import vm from "node:vm";

import { makeDocument } from "./dom.mjs";

const [spike, hostBinary, vaultFolder, keysFolder, ...hostFlags] = process.argv.slice(2);
if (!keysFolder) {
  throw new Error("usage: drive.mjs <spike folder> <host binary> <vault folder> <keys folder>");
}
const WAIT_MS = 120_000;
const pageFile = join(spike, "page", "chat.html");
const pageUrl = pathToFileURL(pageFile).href;
const extension = join(spike, "extension");
const manifest = JSON.parse(readFileSync(join(extension, "manifest.json"), "utf8"));
const html = readFileSync(pageFile, "utf8");

// ---- What the report holds -------------------------------------------

const networkCalls = [];
const frames = [];
const pairs = [];
const consoleLines = [];
const host = { name: null, started: 0, exit: null, stderrBytes: 0 };

// ---- Stand-ins --------------------------------------------------------

// Anything that would open a connection is recorded and refused.
function refusing(world, name) {
  return function () {
    networkCalls.push(`${world}: ${name}`);
    throw new Error(`${name} is refused: the spike opens no connection`);
  };
}

function world(name, extra) {
  const sandbox = {
    console: {
      log: (...args) => consoleLines.push(`${name}: ${args.join(" ")}`),
      info: (...args) => consoleLines.push(`${name}: ${args.join(" ")}`),
      warn: (...args) => consoleLines.push(`${name}: ${args.join(" ")}`),
      error: (...args) => consoleLines.push(`${name}: ${args.join(" ")}`),
    },
    TextEncoder,
    TextDecoder,
    setTimeout,
    queueMicrotask,
    fetch: refusing(name, "fetch"),
    XMLHttpRequest: refusing(name, "XMLHttpRequest"),
    WebSocket: refusing(name, "WebSocket"),
    EventSource: refusing(name, "EventSource"),
    importScripts: refusing(name, "importScripts"),
    navigator: { sendBeacon: refusing(name, "sendBeacon") },
    ...extra,
  };
  const context = vm.createContext(sandbox);
  return {
    sandbox,
    global: vm.runInContext("globalThis", context),
    run: (file) => vm.runInContext(readFileSync(file, "utf8"), context, { filename: file }),
    value: (expression) => vm.runInContext(expression, context),
  };
}

// The window's message event: a message posted in one world of the page
// reaches the listeners of every world of it, each seeing its own window
// as the source.
const windows = [];
function joinWindow(w) {
  const listeners = [];
  windows.push({ w, listeners });
  w.sandbox.addEventListener = (type, listener) => {
    if (type === "message") {
      listeners.push(listener);
    }
  };
  w.sandbox.postMessage = (data) => {
    const copy = structuredClone(data);
    setTimeout(() => {
      for (const each of windows) {
        for (const listener of each.listeners) {
          listener({ data: copy, source: each.w.global, origin: "null" });
        }
      }
    }, 0);
  };
}

// The native port: the built host on real pipes, framed as the browser
// frames a native message.
function connectNative(name) {
  host.name = name;
  host.started += 1;
  const child = spawn(hostBinary, ["--vault", vaultFolder, "--keys", keysFolder, ...hostFlags], {
    stdio: ["pipe", "pipe", "pipe"],
  });
  const onMessage = [];
  const onDisconnect = [];
  let read = Buffer.alloc(0);
  const length = (buffer) => (endianness() === "LE" ? buffer.readUInt32LE(0) : buffer.readUInt32BE(0));
  child.stdout.on("data", (chunk) => {
    read = Buffer.concat([read, chunk]);
    while (read.length >= 4 && read.length >= 4 + length(read)) {
      const body = read.subarray(4, 4 + length(read));
      read = read.subarray(4 + body.length);
      const answer = JSON.parse(body.toString("utf8"));
      for (const listener of onMessage) {
        listener(answer);
      }
    }
  });
  child.stderr.on("data", (chunk) => {
    host.stderrBytes += chunk.length;
  });
  child.on("close", (code) => {
    host.exit = code;
    for (const listener of onDisconnect) {
      listener();
    }
  });
  host.child = child;
  return {
    postMessage(message) {
      const body = Buffer.from(JSON.stringify(message), "utf8");
      const header = Buffer.alloc(4);
      if (endianness() === "LE") {
        header.writeUInt32LE(body.length, 0);
      } else {
        header.writeUInt32BE(body.length, 0);
      }
      frames.push({ bytes: body.length });
      child.stdin.write(Buffer.concat([header, body]));
    },
    onMessage: { addListener: (listener) => onMessage.push(listener) },
    onDisconnect: { addListener: (listener) => onDisconnect.push(listener) },
  };
}

// The extension's own message passing: a message a content script sends
// reaches the background script's listeners as JSON, with the page as its
// sender, and the first answer goes back.
const backgroundListeners = [];
function sendMessage(message, callback, sender = { url: pageUrl }) {
  const entry = { message: JSON.parse(JSON.stringify(message)), answer: undefined };
  pairs.push(entry);
  let answered = false;
  const respond = (answer) => {
    if (!answered) {
      answered = true;
      entry.answer = JSON.parse(JSON.stringify(answer));
      if (callback) {
        callback(entry.answer);
      }
    }
  };
  for (const listener of backgroundListeners) {
    listener(entry.message, sender, respond);
  }
  return entry;
}

async function until(done, what) {
  const start = Date.now();
  while (!done()) {
    if (Date.now() - start > WAIT_MS) {
      throw new Error(`timed out waiting for ${what}`);
    }
    if (host.exit !== null && host.exit !== 0) {
      throw new Error(`the host ended with ${host.exit} while waiting for ${what}`);
    }
    await new Promise((resolve) => setTimeout(resolve, 5));
  }
}

// ---- The manifest, read as a browser reads it --------------------------

// A match pattern as a test of a URL: `*` in the path is any run of
// characters, and the scheme and the empty host are taken as written.
function matches(pattern, url) {
  const escaped = pattern.replace(/[.+?^${}()|[\]\\]/g, "\\$&").replace(/\*/g, ".*");
  return new RegExp(`^${escaped}$`).test(url);
}

const elsewhere = [
  "https://example.com/spikes/browser-capture/page/chat.html",
  "http://127.0.0.1/spikes/browser-capture/page/chat.html",
  "http://localhost/spikes/browser-capture/page/chat.html",
  "file:///tmp/another/page/chat.html",
  pageUrl.replace(/chat\.html$/, "other.html"),
];
const scripts = { main: [], apart: [] };
for (const entry of manifest.content_scripts) {
  for (const pattern of entry.matches) {
    if (!matches(pattern, pageUrl)) {
      throw new Error(`${pattern} does not match the synthetic page`);
    }
    for (const url of elsewhere) {
      if (matches(pattern, url)) {
        throw new Error(`${pattern} matches ${url}`);
      }
    }
  }
  scripts[entry.world === "MAIN" ? "main" : "apart"].push(...entry.js);
}

// ---- The page, then the extension --------------------------------------

const { document, MutationObserver } = makeDocument(html);

// The page's own scripts, in the order its HTML names them: each a local
// file beside the page, and none written in the page itself.
const page = world("page", { document, ReadableStream, Response });
joinWindow(page);
const pageScripts = [...html.matchAll(/<script\b([^>]*)>([\s\S]*?)<\/script>/g)].map(([, attributes, body]) => {
  const src = /^\s*src="([a-z.]+)"\s*$/.exec(attributes);
  if (!src || body.trim() !== "") {
    throw new Error("the page has a script that is not a local file beside it");
  }
  return src[1];
});
for (const file of pageScripts) {
  page.run(join(spike, "page", file));
}

// The background script, then the content scripts: `tap.js` in the page's
// own world, `content.js` in a world apart that shares the document.
const background = world("background", {
  chrome: {
    runtime: {
      onMessage: { addListener: (listener) => backgroundListeners.push(listener) },
      connectNative,
    },
  },
});
background.run(join(extension, manifest.background.service_worker));

const apart = world("content", {
  document,
  MutationObserver,
  chrome: { runtime: { sendMessage } },
});
joinWindow(apart);
for (const file of scripts.main) {
  page.run(join(extension, file));
}
for (const file of scripts.apart) {
  apart.run(join(extension, file));
}

// ---- The scripted replies, one click each -------------------------------

const scripted = page.value("SCRIPTED_REPLIES.map((r) => ({ name: r.name, response: r.response }))");
const send = document.getElementById("send");
const transcript = document.getElementById("transcript");
const replies = [];
for (let turn = 1; turn <= scripted.length; turn += 1) {
  send.click();
  await until(() => pairs.length === turn && pairs[turn - 1].answer !== undefined, `reply ${turn}`);
  const { message, answer } = pairs[turn - 1];
  const element = transcript.children.find(
    (child) => child.className === "reply" && child.getAttribute("data-turn") === String(turn),
  );
  // The outcome is marked on the reply once the answer is back.
  await until(() => element.getAttribute("data-capture") !== null, `the mark on reply ${turn}`);
  replies.push({
    name: scripted[turn - 1].name,
    scripted: scripted[turn - 1].response,
    message,
    answer,
    mark: element.getAttribute("data-capture"),
  });
}

// ---- The size limit -----------------------------------------------------

// The background script's limit, found from outside it: pairs of growing
// size, sent as the content script sends one. `unit` is one character that
// takes one byte as text and `cost` bytes in the message's JSON.
const LIMIT = 1048576;
const probeChat = "limit-probe";
const overhead = Buffer.byteLength(
  JSON.stringify({ kind: "reply", page: "synthetic-chat", chat: probeChat, turn: "0", response: "", rendered: "" }),
  "utf8",
);
async function probe(turn, name, unit, cost) {
  const room = LIMIT - overhead;
  // The largest count of the unit whose two copies fit. Any room left
  // over is filled with spaces at the rendered copy's end, which the
  // comparison ignores, so the frame is exactly full.
  const fits = Math.floor(room / (2 * cost));
  const spare = room - 2 * cost * fits;
  const pair = (count, pad) => ({
    kind: "reply",
    page: "synthetic-chat",
    chat: probeChat,
    turn: String(turn),
    response: unit.repeat(count),
    rendered: unit.repeat(count) + " ".repeat(pad),
  });
  const full = sendMessage(pair(fits, spare));
  await until(() => full.answer !== undefined, `the ${name} probe`);
  const framesBefore = frames.length;
  // One byte more: one more space at the rendered copy's end.
  const over = sendMessage(pair(fits, spare + 1));
  await until(() => over.answer !== undefined, `the ${name} probe past the limit`);
  // The probes' texts are left out of the report: the test rebuilds them
  // from the unit, the count and the pad.
  for (const entry of [full, over]) {
    entry.message = { chat: entry.message.chat, turn: entry.message.turn };
  }
  return {
    name,
    unit,
    cost,
    fits_bytes: fits,
    pad: spare,
    answer: full.answer,
    over_answer: over.answer,
    over_framed: frames.length - framesBefore,
  };
}
const probes = [
  await probe(1, "plain", "x", 1),
  await probe(2, "line-ends", "\n", 2),
  await probe(3, "control", "\u0001", 6),
];

// A message from any other sender is refused before the host hears of it.
const stranger = sendMessage(
  { kind: "reply", page: "synthetic-chat", chat: probeChat, turn: "9", response: "a", rendered: "a" },
  undefined,
  { url: "https://example.com/spikes/browser-capture/page/chat.html" },
);
stranger.message = { chat: probeChat, turn: "9" };

// ---- The end ------------------------------------------------------------

if (host.child) {
  host.child.stdin.end();
  await until(() => host.exit !== null, "the host's end");
}

process.stdout.write(
  JSON.stringify({
    page: pageUrl,
    page_scripts: pageScripts,
    content_scripts: scripts,
    host: { name: host.name, started: host.started, exit: host.exit, stderr_bytes: host.stderrBytes },
    network_calls: networkCalls,
    frames,
    limit: LIMIT,
    overhead,
    replies,
    probes,
    stranger: stranger.answer,
    console: consoleLines,
  }),
);
