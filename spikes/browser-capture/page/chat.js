// The synthetic chat page's own script (E50-T03). It plays the scripted
// replies one at a time. For each it builds a response whose body is a
// stream made here, in the page, reads that stream as a page reads a
// response body, and renders the text as it arrives. No request is made:
// a Response built from a stream asks nothing of any network.
(function (root) {
  "use strict";

  var doc = root.document;
  var replies = root.SCRIPTED_REPLIES;
  var transcript = doc.getElementById("transcript");
  var button = doc.getElementById("send");
  var played = 0;
  var busy = false;

  // The response of a turn, counted from 1: the reply's bytes in pieces of
  // `chunk` bytes, each piece handed over when the reader asks for it.
  function respond(turn) {
    var reply = replies[turn - 1];
    var bytes = new root.TextEncoder().encode(reply.response);
    var size = reply.chunk || 5;
    var at = 0;
    var body = new root.ReadableStream({
      pull: function (controller) {
        if (at >= bytes.length) {
          controller.close();
          return;
        }
        controller.enqueue(bytes.slice(at, at + size));
        at += size;
      }
    });
    return new root.Response(body, {
      headers: { "content-type": "text/plain; charset=utf-8" }
    });
  }

  // The lines the page shows for a text, as plain HTML flow would show
  // them: a line per line end, each run of spaces and tabs as one space,
  // nothing at a line's two ends, and no blank lines before the first
  // line or after the last.
  function shown(text) {
    var lines = text.split(/\r\n|\r|\n/).map(function (line) {
      return line.replace(/[ \t]+/g, " ").replace(/^ | $/g, "");
    });
    while (lines.length > 0 && lines[0] === "") {
      lines.shift();
    }
    while (lines.length > 0 && lines[lines.length - 1] === "") {
      lines.pop();
    }
    return lines;
  }

  // A line's pieces: **bold** and `code` are rendered, and their marks are
  // not shown.
  function pieces(line) {
    var out = [];
    var mark = /\*\*([^*]+)\*\*|`([^`]+)`/g;
    var from = 0;
    var found = mark.exec(line);
    while (found !== null) {
      if (found.index > from) {
        out.push({ tag: "span", text: line.slice(from, found.index) });
      }
      out.push(found[1] !== undefined
        ? { tag: "strong", text: found[1] }
        : { tag: "code", text: found[2] });
      from = found.index + found[0].length;
      found = mark.exec(line);
    }
    if (from < line.length) {
      out.push({ tag: "span", text: line.slice(from) });
    }
    return out;
  }

  function render(element, text) {
    element.replaceChildren();
    shown(text).forEach(function (line) {
      var row = doc.createElement("div");
      row.className = "line";
      pieces(line).forEach(function (piece) {
        var part = doc.createElement(piece.tag);
        part.textContent = piece.text;
        row.appendChild(part);
      });
      element.appendChild(row);
    });
  }

  function item(kind, turn) {
    var element = doc.createElement("li");
    element.className = kind;
    element.setAttribute("data-turn", String(turn));
    transcript.appendChild(element);
    return element;
  }

  // Play the next scripted prompt and its reply. The response comes from
  // `syntheticChat.respond`, looked up at each call.
  function play() {
    if (busy || played >= replies.length) {
      return;
    }
    busy = true;
    played += 1;
    var turn = played;
    item("prompt", turn).textContent = replies[turn - 1].prompt;
    var element = item("reply", turn);
    element.setAttribute("data-state", "streaming");
    var reader = root.syntheticChat.respond(turn).body.getReader();
    var decoder = new root.TextDecoder("utf-8");
    var text = "";
    function step() {
      return reader.read().then(function (read) {
        if (!read.done) {
          text += decoder.decode(read.value, { stream: true });
          render(element, text);
          return step();
        }
        text += decoder.decode();
        render(element, text);
        element.setAttribute("data-state", "done");
        busy = false;
        if (played >= replies.length) {
          button.setAttribute("disabled", "");
        }
        return undefined;
      });
    }
    step();
  }

  root.syntheticChat = { respond: respond };
  button.addEventListener("click", play);
})(globalThis);
