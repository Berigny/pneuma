// E50-T03, the rendered copy and the pairing. This content script runs on
// the synthetic test page alone, apart from the page's own scripts. For
// each reply the page marks as done it reads the text the page rendered,
// pairs it with the response copy `tap.js` posted for the same turn, and
// sends the two to the background script as one message. It reads nothing
// else of the page and opens no connection.
(function (root) {
  "use strict";

  var TAG = "pneuma-e50-t03";
  var PAGE = "synthetic-chat";
  var doc = root.document;
  var transcript = doc.getElementById("transcript");
  if (!transcript) {
    return;
  }
  var chat = transcript.getAttribute("data-chat") || "";
  // Per turn: the copies read so far, and whether the pair was sent.
  var turns = {};

  function turn(id) {
    if (!turns[id]) {
      turns[id] = { sent: false };
    }
    return turns[id];
  }

  // The text the page put on screen for a reply: each line element's text,
  // one line end between lines. This is the document's text, not the
  // browser's laid-out text.
  function rendered(element) {
    var lines = [];
    for (var i = 0; i < element.children.length; i += 1) {
      lines.push(element.children[i].textContent);
    }
    return lines.join("\n");
  }

  // Show a pair's outcome on its reply, now or when the reply is found.
  function mark(id, outcome) {
    var held = turn(id);
    held.outcome = outcome;
    if (held.element) {
      held.element.setAttribute("data-capture", outcome);
    }
  }

  // What the host or the background script said of a pair, as one word.
  function outcome(answer) {
    if (!answer || typeof answer.kind !== "string") {
      return "failed";
    }
    return answer.kind === "result" ? String(answer.compare) : answer.kind;
  }

  function send(id) {
    var held = turn(id);
    if (held.sent || typeof held.response !== "string" || typeof held.rendered !== "string") {
      return;
    }
    held.sent = true;
    var message = {
      kind: "reply",
      page: PAGE,
      chat: chat,
      turn: id,
      response: held.response,
      rendered: held.rendered
    };
    // The texts are kept no longer than the send.
    held.response = null;
    held.rendered = null;
    root.chrome.runtime.sendMessage(message, function (answer) {
      mark(id, outcome(answer));
    });
  }

  root.addEventListener("message", function (event) {
    var data = event.data;
    if (event.source !== root || !data || data.tag !== TAG || typeof data.turn !== "string") {
      return;
    }
    if (data.kind === "response" && typeof data.text === "string") {
      var held = turn(data.turn);
      if (!held.sent && typeof held.response !== "string") {
        held.response = data.text;
        send(data.turn);
      }
    } else if (data.kind === "response-failed") {
      turn(data.turn).sent = true;
      mark(data.turn, "failed");
    }
  });

  // Each reply the page has completed and this script has not yet read.
  function scan() {
    for (var i = 0; i < transcript.children.length; i += 1) {
      var element = transcript.children[i];
      if (element.className !== "reply" || element.getAttribute("data-state") !== "done") {
        continue;
      }
      var id = element.getAttribute("data-turn") || "";
      var held = turn(id);
      if (held.element) {
        continue;
      }
      held.element = element;
      if (typeof held.outcome === "string") {
        element.setAttribute("data-capture", held.outcome);
      }
      if (!held.sent) {
        held.rendered = rendered(element);
        send(id);
      }
    }
  }

  new root.MutationObserver(scan).observe(transcript, {
    subtree: true,
    childList: true,
    attributes: true,
    attributeFilter: ["data-state"]
  });
  scan();
})(globalThis);
