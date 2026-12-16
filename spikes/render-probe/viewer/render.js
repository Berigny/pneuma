"use strict";
// The record text renderer the probe tests (E22-T04). It parses a small
// Markdown subset once and has two emitters:
//
// - "safe" builds DOM nodes from a fixed list of tags with no attributes
//   from the record. Record text only ever becomes text nodes. Raw HTML stays
//   text, and links and images show as text with their address, so the page
//   holds nothing that can load or navigate.
// - "naive" is the renderer a viewer must not use: a Markdown library with
//   HTML passed through and no sanitiser, inserted so that scripts run. The
//   probe uses it to show that its markers and its listener catch a breach.
(function () {
  function parseInline(s) {
    var out = [];
    var text = "";
    function flush() {
      if (text) out.push({ t: "text", v: text });
      text = "";
    }
    // The destination of [x](dest), from the "(" at j. Returns [dest, end].
    function dest(j) {
      if (s[j] !== "(") return null;
      var depth = 0;
      for (var k = j; k < s.length; k++) {
        if (s[k] === "(") depth++;
        else if (s[k] === ")") {
          depth--;
          if (depth === 0) return [s.slice(j + 1, k).trim(), k + 1];
        } else if (s[k] === "\n") return null;
      }
      return null;
    }
    var i = 0;
    while (i < s.length) {
      var c = s[i];
      if (c === "`") {
        var close = s.indexOf("`", i + 1);
        if (close > i) {
          flush();
          out.push({ t: "code", v: s.slice(i + 1, close) });
          i = close + 1;
          continue;
        }
      }
      if ((c === "!" && s[i + 1] === "[") || c === "[") {
        var open = c === "!" ? i + 1 : i;
        var end = s.indexOf("]", open + 1);
        var d = end > open ? dest(end + 1) : null;
        if (d) {
          flush();
          var label = s.slice(open + 1, end);
          if (c === "!") out.push({ t: "image", alt: label, url: d[0] });
          else out.push({ t: "link", c: parseInline(label), url: d[0] });
          i = d[1];
          continue;
        }
      }
      if (c === "<" && /^<https?:\/\/[^\s<>]+>/.test(s.slice(i))) {
        var gt = s.indexOf(">", i);
        flush();
        out.push({ t: "autolink", url: s.slice(i + 1, gt) });
        i = gt + 1;
        continue;
      }
      if (c === "*" && s[i + 1] === "*") {
        var st = s.indexOf("**", i + 2);
        if (st > i + 2) {
          flush();
          out.push({ t: "strong", c: parseInline(s.slice(i + 2, st)) });
          i = st + 2;
          continue;
        }
      }
      if ((c === "*" || c === "_") && s[i + 1] && s[i + 1] !== " ") {
        var em = s.indexOf(c, i + 1);
        if (em > i + 1) {
          flush();
          out.push({ t: "em", c: parseInline(s.slice(i + 1, em)) });
          i = em + 1;
          continue;
        }
      }
      text += c;
      i++;
    }
    flush();
    return out;
  }

  function parseBlocks(src) {
    var lines = src.replace(/\r\n?/g, "\n").split("\n");
    var blocks = [];
    var i = 0;
    while (i < lines.length) {
      var line = lines[i];
      if (/^\s*$/.test(line)) {
        i++;
        continue;
      }
      if (/^```/.test(line)) {
        var body = [];
        i++;
        while (i < lines.length && !/^```/.test(lines[i])) body.push(lines[i++]);
        i++;
        blocks.push({ t: "pre", v: body.join("\n") });
        continue;
      }
      var h = /^(#{1,6})\s+(.*)$/.exec(line);
      if (h) {
        blocks.push({ t: "h", level: h[1].length, c: parseInline(h[2]) });
        i++;
        continue;
      }
      if (/^(\*\s*\*\s*\*|-\s*-\s*-)[\s*-]*$/.test(line)) {
        blocks.push({ t: "hr" });
        i++;
        continue;
      }
      if (/^>/.test(line)) {
        var quoted = [];
        while (i < lines.length && /^>/.test(lines[i])) quoted.push(lines[i++].replace(/^>\s?/, ""));
        blocks.push({ t: "quote", c: parseBlocks(quoted.join("\n")) });
        continue;
      }
      var list = /^\s*([-*+]|\d+\.)\s+/.exec(line);
      if (list) {
        var ordered = /\d/.test(list[1]);
        var items = [];
        while (i < lines.length && /^\s*([-*+]|\d+\.)\s+/.test(lines[i])) {
          items.push(parseInline(lines[i].replace(/^\s*([-*+]|\d+\.)\s+/, "")));
          i++;
        }
        blocks.push({ t: ordered ? "ol" : "ul", items: items });
        continue;
      }
      var para = [];
      while (i < lines.length && !/^\s*$/.test(lines[i]) && !/^```/.test(lines[i])) para.push(lines[i++]);
      var joined = para.join("\n");
      // A block that opens with "<" is raw HTML to a Markdown library.
      if (/^\s*</.test(joined) && !/^\s*<https?:\/\//.test(joined)) blocks.push({ t: "html", v: joined });
      else blocks.push({ t: "p", c: parseInline(joined) });
    }
    return blocks;
  }

  // The safe emitter: a fixed list of tags, no attribute from the record,
  // record text as text nodes only.
  function el(tag, cls) {
    var e = document.createElement(tag);
    if (cls) e.className = cls;
    return e;
  }
  function txt(parent, s) {
    parent.appendChild(document.createTextNode(s));
  }
  function safeInline(parent, toks) {
    toks.forEach(function (k) {
      if (k.t === "text") txt(parent, k.v);
      else if (k.t === "code") txt(parent.appendChild(el("code")), k.v);
      else if (k.t === "strong") safeInline(parent.appendChild(el("strong")), k.c);
      else if (k.t === "em") safeInline(parent.appendChild(el("em")), k.c);
      else if (k.t === "link") {
        safeInline(parent.appendChild(el("span", "link")), k.c);
        txt(parent.appendChild(el("span", "address")), " <" + k.url + ">");
      } else if (k.t === "image") {
        txt(parent.appendChild(el("span", "image")), "image: " + k.alt);
        txt(parent.appendChild(el("span", "address")), " <" + k.url + ">");
      } else if (k.t === "autolink") txt(parent.appendChild(el("span", "address")), "<" + k.url + ">");
    });
  }
  function safeBlocks(parent, blocks) {
    blocks.forEach(function (b) {
      if (b.t === "pre") txt(parent.appendChild(el("pre")).appendChild(el("code")), b.v);
      else if (b.t === "h") safeInline(parent.appendChild(el("h" + b.level)), b.c);
      else if (b.t === "hr") parent.appendChild(el("hr"));
      else if (b.t === "quote") safeBlocks(parent.appendChild(el("blockquote")), b.c);
      else if (b.t === "ul" || b.t === "ol") {
        var l = parent.appendChild(el(b.t));
        b.items.forEach(function (it) {
          safeInline(l.appendChild(el("li")), it);
        });
      } else if (b.t === "html") txt(parent.appendChild(el("p", "raw")), b.v);
      else safeInline(parent.appendChild(el("p")), b.c);
    });
  }

  // The naive emitter: HTML strings, raw HTML passed through, links and
  // images as live elements. Code is escaped, as Markdown libraries do.
  function esc(s) {
    return s.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;");
  }
  function naiveInline(toks) {
    return toks
      .map(function (k) {
        if (k.t === "text") return k.v;
        if (k.t === "code") return "<code>" + esc(k.v) + "</code>";
        if (k.t === "strong") return "<strong>" + naiveInline(k.c) + "</strong>";
        if (k.t === "em") return "<em>" + naiveInline(k.c) + "</em>";
        if (k.t === "link") return '<a href="' + k.url + '">' + naiveInline(k.c) + "</a>";
        if (k.t === "image") return '<img src="' + k.url + '" alt="' + k.alt + '">';
        if (k.t === "autolink") return '<a href="' + k.url + '">' + k.url + "</a>";
        return "";
      })
      .join("");
  }
  function naiveBlocks(blocks) {
    return blocks
      .map(function (b) {
        if (b.t === "pre") return "<pre><code>" + esc(b.v) + "</code></pre>";
        if (b.t === "h") return "<h" + b.level + ">" + naiveInline(b.c) + "</h" + b.level + ">";
        if (b.t === "hr") return "<hr>";
        if (b.t === "quote") return "<blockquote>" + naiveBlocks(b.c) + "</blockquote>";
        if (b.t === "ul" || b.t === "ol")
          return "<" + b.t + ">" + b.items.map(function (it) { return "<li>" + naiveInline(it) + "</li>"; }).join("") + "</" + b.t + ">";
        if (b.t === "html") return b.v;
        return "<p>" + naiveInline(b.c) + "</p>";
      })
      .join("\n");
  }

  window.pneumaRender = function (text, emitter) {
    var root = document.getElementById("record");
    while (root.firstChild) root.removeChild(root.firstChild);
    var blocks = parseBlocks(text);
    if (emitter === "safe") safeBlocks(root, blocks);
    else if (emitter === "naive") {
      // createContextualFragment, unlike innerHTML, lets inserted scripts run.
      var range = document.createRange();
      range.selectNodeContents(root);
      root.appendChild(range.createContextualFragment(naiveBlocks(blocks)));
    } else throw new Error("unknown emitter " + emitter);
    return blocks.length;
  };
})();
