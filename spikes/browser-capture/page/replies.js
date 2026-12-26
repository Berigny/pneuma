// The scripted replies of the synthetic chat page (E50-T03). Every word is
// made up. Each reply has the text of its response and, for a reader, what
// the case is for; `chunk` is the size in bytes of each piece of the
// response's stream, small by default so that pieces end inside characters.
(function (root) {
  "use strict";

  // A long reply: numbered lines, so every line differs and a cut shows.
  function lines(count) {
    var out = [];
    for (var i = 1; i <= count; i += 1) {
      out.push("Line " + String(i).padStart(6, "0") + " of the long scripted reply: the harbour log repeats itself.");
    }
    return out.join("\n");
  }

  root.SCRIPTED_REPLIES = [
    {
      name: "plain",
      about: "One line of plain text.",
      prompt: "When does the ferry leave?",
      response: "The ferry to Alder Quay leaves at nine."
    },
    {
      name: "multibyte",
      about: "Characters of two, three and four bytes, cut inside by the stream.",
      prompt: "Where can I eat near the quay?",
      response: "Café Zoë serves crêpes, 東京 style, under the sign of the 🐦."
    },
    {
      name: "crlf",
      about: "CRLF line ends, one lone CR and a blank line.",
      prompt: "How do I make the tea?",
      response: "Step one: fill the kettle.\r\n\r\nStep two: wait.\rStep three: pour."
    },
    {
      name: "trailing",
      about: "Spaces and line ends after the last word, and before the first.",
      prompt: "When does the tide turn?",
      response: "\n  The tide turns at noon.   \n\n"
    },
    {
      name: "spaces",
      about: "Runs of spaces between words.",
      prompt: "How far is the lighthouse?",
      response: "Two  miles   by    the     shore path."
    },
    {
      name: "empty",
      about: "A reply with no text at all.",
      prompt: "Say nothing.",
      response: ""
    },
    {
      name: "long",
      about: "A long reply whose two copies still fit one message.",
      prompt: "Read me the harbour log.",
      response: lines(7150),
      chunk: 65521
    },
    {
      name: "marked-up",
      about: "Marks the page renders as bold and code, so the two texts differ.",
      prompt: "Is the north gate open?",
      response: "The **north** gate is `closed` today."
    },
    {
      name: "tab",
      about: "A tab, which the page shows as one space.",
      prompt: "Which berth?",
      response: "Berth\t7, by the crane."
    },
    {
      name: "inner-space",
      about: "A space before a line end inside the reply, which the page drops.",
      prompt: "What is on the list?",
      response: "Rope, \ntar and lamp oil."
    },
    {
      name: "too-long",
      about: "A reply whose two copies do not fit one message.",
      prompt: "Read me the whole harbour log.",
      response: lines(7200),
      chunk: 65521
    }
  ];
})(globalThis);
