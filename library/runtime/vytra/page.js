// The page of a window of `std.vytra`. The program sends the whole tree each time, and only what is
// different changes here, so that the focus, the cursor and the scroll stay where they are.
"use strict";
const aion = (() => {
  const send = (text) => {
    const host = window.webkit?.messageHandlers?.aion ?? window.chrome?.webview;
    host.postMessage(text);
  };

  // What the person did and the program does not know yet. It gets one at a time, and the next one
  // only once the page shows what the last one changed: the numbers of actions are those of a tree.
  const waiting = [];
  let isBusy = true;

  const next = () => {
    while (!isBusy && waiting.length > 0) {
      const { node, name, value } = waiting.shift();
      const number = node.aion[name];
      if (node.isConnected && number !== undefined && !node.aion.disabled) {
        isBusy = true;
        send(number + "\n" + value);
      }
    }
  };

  const ask = (node, name, value) => {
    const last = waiting[waiting.length - 1];
    if (name === "change" && last?.node === node && last.name === name) {
      // Only the last text counts.
      last.value = value;
    } else {
      waiting.push({ node, name, value });
    }
    next();
  };

  const make = (tag, classes, ...children) => {
    const node = document.createElement(tag);
    node.className = classes;
    node.append(...children);
    return node;
  };

  const setText = (node, text) => {
    if (node.textContent !== text) node.textContent = text;
  };

  let fields = 0;

  // How each kind of element is made and changed. The node keeps in `aion` what it shows, and in
  // `inside` where its children go.
  const kinds = {
    text: {
      make: () => make("p", "aion-text"),
      change(node, { text, muted }) {
        setText(node, text);
        node.classList.toggle("aion-muted", !!muted);
      },
    },
    title: {
      make: () => make("h1", "aion-title"),
      change: (node, { text }) => setText(node, text),
    },
    button: {
      make() {
        const node = make("button", "vytra-btn");
        node.type = "button";
        node.addEventListener("click", () => ask(node, "click", ""));
        return node;
      },
      change(node, { text, primary, ghost, disabled }) {
        setText(node, text);
        node.classList.toggle("vytra-btn--primary", !!primary);
        node.classList.toggle("vytra-btn--ghost", !!ghost);
        node.disabled = !!disabled;
      },
    },
    field: {
      make() {
        const id = "field" + ++fields;
        const label = make("label", "vytra-field__label");
        const input = make("input", "vytra-input");
        const hint = make("span", "vytra-field__hint");
        label.htmlFor = input.id = id;
        hint.id = id + "-hint";
        input.spellcheck = false;
        input.autocomplete = "off";
        const node = make("div", "vytra-field", label, input, hint);
        Object.assign(node, { label, input, hint });
        input.addEventListener("input", () => ask(node, "change", input.value));
        input.addEventListener("keydown", (event) => {
          if (event.key === "Enter" && !event.isComposing) ask(node, "enter", "");
        });
        input.addEventListener("compositionstart", () => { node.isComposing = true; });
        input.addEventListener("compositionend", () => { node.isComposing = false; });
        return node;
      },
      change(node, { text, value, hint, error, placeholder, secret, disabled }) {
        const { input } = node;
        setText(node.label, text);
        setText(node.hint, error ?? hint ?? "");
        node.hint.hidden = !(error ?? hint);
        node.hint.classList.toggle("vytra-field__hint--error", !!error);
        input.type = secret ? "password" : "text";
        input.placeholder = placeholder ?? "";
        input.disabled = !!disabled;
        if (error) input.setAttribute("aria-invalid", "true");
        else input.removeAttribute("aria-invalid");
        if (node.hint.hidden) input.removeAttribute("aria-describedby");
        else input.setAttribute("aria-describedby", node.hint.id);
        // What the person has written since then comes to the program next.
        const isAhead = node.isComposing || waiting.some((one) => one.node === node && one.name === "change");
        if (!isAhead && input.value !== value) {
          const place = input.selectionStart;
          input.value = value;
          if (document.activeElement === input) input.setSelectionRange(place, place);
        }
      },
    },
    row: { make: () => make("div", "aion-row"), change() {} },
    column: { make: () => make("div", "aion-column"), change() {} },
    card: {
      make: () => make("section", "vytra-surface vytra-card"),
      change(node, { text }) {
        if (!text) {
          node.heading?.remove();
          node.heading = undefined;
          return;
        }
        if (!node.heading) {
          node.heading = make("h2", "vytra-card__title");
          node.prepend(node.heading);
        }
        setText(node.heading, text);
      },
    },
  };

  const change = (node, tree) => {
    node.aion = tree;
    kinds[tree.kind].change(node, tree);
    changeChildren(node, tree.children ?? []);
  };

  // Gives each child the node that showed it before: first those with the same text, then any of
  // the same kind. A field is never the same as one with another label.
  const changeChildren = (parent, trees) => {
    const olds = [...parent.children].filter((node) => node.aion);
    if (olds.length === 0 && trees.length === 0) return;
    const same = new Map();
    for (const node of olds) {
      const key = node.aion.kind + "\n" + node.aion.text;
      if (!same.has(key)) same.set(key, []);
      same.get(key).push(node);
    }
    const free = new Set(olds);
    const nodes = trees.map((tree) => {
      const node = same.get(tree.kind + "\n" + tree.text)?.shift();
      free.delete(node);
      return node;
    });
    trees.forEach((tree, i) => {
      if (nodes[i] || tree.kind === "field") return;
      for (const node of free) {
        if (node.aion.kind === tree.kind) {
          nodes[i] = node;
          free.delete(node);
          break;
        }
      }
    });
    for (const node of free) node.remove();
    let at = parent.heading ? parent.heading.nextSibling : parent.firstChild;
    trees.forEach((tree, i) => {
      const node = nodes[i] ?? kinds[tree.kind].make();
      if (node === at) at = at.nextSibling;
      else parent.insertBefore(node, at);
      change(node, tree);
    });
  };

  const root = document.getElementById("root");

  // The page is the window of a program: what a browser does with it by itself is left out.
  const isText = (target) => target.closest?.("input") || String(getSelection()) !== "";
  addEventListener("contextmenu", (event) => { if (!isText(event.target)) event.preventDefault(); });
  for (const name of ["dragover", "drop"]) {
    addEventListener(name, (event) => { if (!event.target.closest?.("input")) event.preventDefault(); });
  }

  return {
    start: () => send("ready"),
    show(tree) {
      const focused = document.activeElement;
      changeChildren(root, [tree]);
      // A node that goes to another place loses it.
      if (focused !== document.activeElement && focused.isConnected) focused.focus();
      isBusy = false;
      next();
    },
  };
})();
aion.start();
