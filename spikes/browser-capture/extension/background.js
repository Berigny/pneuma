// E50-T03, the background script. It takes each pair of copies from the
// content script on the synthetic test page, checks that both fit one
// native message, and posts them to the local host as one message per
// reply. It answers the content script with the host's result. It opens no
// connection: a native messaging port is a pipe to a local program the
// browser starts.
(function (root) {
  "use strict";

  // The host's name in its native messaging manifest.
  var HOST = "pneuma_page_capture_spike";
  // The host's limit for one message in either direction, in bytes of
  // UTF-8 JSON, without the length before it (E50-T02).
  var LIMIT = 1048576;
  // The one page a pair is taken from.
  var PAGE = "synthetic-chat";
  var PAGE_PATH = "/spikes/browser-capture/page/chat.html";

  var port = null;
  // The answers owed, oldest first: the host answers each message in turn.
  var owed = [];

  function bytes(text) {
    return new root.TextEncoder().encode(text).length;
  }

  function fromThePage(sender) {
    var url = sender && typeof sender.url === "string" ? sender.url : "";
    return url.slice(0, 8) === "file:///" && url.slice(-PAGE_PATH.length) === PAGE_PATH;
  }

  function connect() {
    if (port !== null) {
      return port;
    }
    port = root.chrome.runtime.connectNative(HOST);
    port.onMessage.addListener(function (answer) {
      var next = owed.shift();
      if (next) {
        next(answer);
      }
    });
    port.onDisconnect.addListener(function () {
      port = null;
      while (owed.length > 0) {
        owed.shift()({ kind: "failed", why: "host-closed" });
      }
    });
    return port;
  }

  root.chrome.runtime.onMessage.addListener(function (message, sender, respond) {
    if (!fromThePage(sender)) {
      respond({ kind: "refused", why: "unknown-sender" });
      return false;
    }
    var texts = message && message.kind === "reply" && message.page === PAGE &&
      typeof message.chat === "string" && typeof message.turn === "string" &&
      typeof message.response === "string" && typeof message.rendered === "string";
    if (!texts) {
      respond({ kind: "refused", why: "bad-message" });
      return false;
    }
    var envelope = {
      kind: "reply",
      page: PAGE,
      chat: message.chat,
      turn: message.turn,
      response: message.response,
      rendered: message.rendered
    };
    // The browser writes the message as JSON. This count is this script's
    // own JSON of it, which is what the test's stand-in port writes.
    var size = bytes(JSON.stringify(envelope));
    if (size > LIMIT) {
      respond({
        kind: "too-large",
        chat: message.chat,
        turn: message.turn,
        response_bytes: String(bytes(message.response)),
        rendered_bytes: String(bytes(message.rendered)),
        frame_bytes: String(size),
        frame_limit: String(LIMIT)
      });
      return false;
    }
    owed.push(respond);
    connect().postMessage(envelope);
    // The answer comes later, when the host has written.
    return true;
  });
})(globalThis);
