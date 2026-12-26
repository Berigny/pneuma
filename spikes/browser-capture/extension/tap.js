// E50-T03, the response copy. This script runs in the page's own world on
// the synthetic test page alone. It wraps the one call the page gets each
// response from, takes a second branch of the response's body, reads that
// branch to its end, and posts the completed text to the extension's
// content script. The page reads its own branch as before.
//
// It opens no connection. Both branches are one response read twice, so
// the two copies the extension sends are not independent of each other.
(function (root) {
  "use strict";

  var TAG = "pneuma-e50-t03";
  var chat = root.syntheticChat;
  if (!chat || typeof chat.respond !== "function" || chat.tapped === true) {
    return;
  }
  var original = chat.respond;

  // The whole body as text: UTF-8, decoded across the pieces, so a
  // character cut by a piece's end is read whole.
  function text(body) {
    var reader = body.getReader();
    var decoder = new root.TextDecoder("utf-8");
    var out = "";
    function step() {
      return reader.read().then(function (read) {
        if (read.done) {
          return out + decoder.decode();
        }
        out += decoder.decode(read.value, { stream: true });
        return step();
      });
    }
    return step();
  }

  chat.respond = function (turn) {
    var response = original.apply(this, arguments);
    var copy = response.clone();
    text(copy.body).then(function (completed) {
      root.postMessage({ tag: TAG, kind: "response", turn: String(turn), text: completed }, "*");
    }, function () {
      root.postMessage({ tag: TAG, kind: "response-failed", turn: String(turn) }, "*");
    });
    return response;
  };
  chat.tapped = true;
})(globalThis);
