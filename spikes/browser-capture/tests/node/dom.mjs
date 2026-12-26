// A stand-in for the few parts of a browser's document the synthetic page
// and the extension's scripts use (E50-T03): elements with attributes,
// children and text, a click, and a mutation observer. It lays nothing
// out and parses only the elements of the page's HTML that carry an id.

export function makeDocument(html) {
  const observers = [];
  let scheduled = false;

  function inside(node, target, subtree) {
    for (let at = node; at; at = at.parentNode) {
      if (at === target) {
        return true;
      }
      if (!subtree) {
        return false;
      }
    }
    return false;
  }

  // Tell each observer that watches this change, once per turn of the
  // microtask queue, as a browser batches its records.
  function mutated(node, kind, name) {
    for (const observer of observers) {
      const { target, options } = observer;
      if (!inside(node, target, options.subtree === true)) {
        continue;
      }
      const wanted = kind === "attributes"
        ? options.attributes === true && (!options.attributeFilter || options.attributeFilter.includes(name))
        : options.childList === true;
      if (wanted) {
        observer.pending = true;
      }
    }
    if (!scheduled) {
      scheduled = true;
      queueMicrotask(() => {
        scheduled = false;
        for (const observer of observers) {
          if (observer.pending) {
            observer.pending = false;
            observer.callback([], observer.self);
          }
        }
      });
    }
  }

  class Element {
    constructor(tag) {
      this.tagName = tag.toUpperCase();
      this.parentNode = null;
      this.children = [];
      this.attributes = new Map();
      this.text = "";
      this.listeners = [];
    }
    get className() {
      return this.attributes.get("class") ?? "";
    }
    set className(value) {
      this.setAttribute("class", value);
    }
    getAttribute(name) {
      return this.attributes.has(name) ? this.attributes.get(name) : null;
    }
    setAttribute(name, value) {
      this.attributes.set(name, String(value));
      mutated(this, "attributes", name);
    }
    appendChild(child) {
      child.parentNode = this;
      this.children.push(child);
      mutated(this, "childList");
      return child;
    }
    replaceChildren() {
      for (const child of this.children) {
        child.parentNode = null;
      }
      this.children = [];
      this.text = "";
      mutated(this, "childList");
    }
    get textContent() {
      return this.text + this.children.map((child) => child.textContent).join("");
    }
    set textContent(value) {
      this.replaceChildren();
      this.text = String(value);
    }
    addEventListener(type, listener) {
      this.listeners.push([type, listener]);
    }
    click() {
      for (const [type, listener] of this.listeners) {
        if (type === "click" && !this.attributes.has("disabled")) {
          listener.call(this, { type, target: this });
        }
      }
    }
  }

  class MutationObserver {
    constructor(callback) {
      this.callback = callback;
    }
    observe(target, options) {
      observers.push({ target, options, callback: this.callback, self: this, pending: false });
    }
  }

  // The elements the page's HTML gives an id, with their attributes.
  const byId = new Map();
  for (const [, tag, attributes] of html.matchAll(/<([a-z][a-z0-9]*)((?:\s+[a-z-]+(?:="[^"]*")?)*)\s*>/g)) {
    const element = new Element(tag);
    for (const [, name, value] of attributes.matchAll(/([a-z-]+)(?:="([^"]*)")?/g)) {
      element.attributes.set(name, value ?? "");
    }
    if (element.attributes.has("id")) {
      byId.set(element.attributes.get("id"), element);
    }
  }

  const document = {
    getElementById: (id) => byId.get(id) ?? null,
    createElement: (tag) => new Element(tag),
  };
  return { document, MutationObserver };
}
