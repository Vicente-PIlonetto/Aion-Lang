// The page of a window of `std.vytra`. The program sends the whole tree each time, and only what is
// different changes here, so that the focus, the cursor and the scroll stay where they are.
"use strict";
const isimud = (() => {
  const send = (text) => {
    const host = window.webkit?.messageHandlers?.isimud ?? window.chrome?.webview;
    host.postMessage(text);
  };

  // What the person did and the program does not know yet. It gets one at a time, and the next one
  // only once the page shows what the last one changed: the numbers of actions are those of a tree.
  const waiting = [];
  let isBusy = true;
  let version = 0;
  // What it was sent last. If the view changed by itself before the program read it, it goes again.
  let sent;

  const next = () => {
    while (!isBusy && waiting.length > 0) {
      const one = waiting.shift();
      const { node, name, value } = one;
      const number = node.isimud[name];
      if (node.isConnected && number !== undefined && !node.isimud.disabled) {
        isBusy = true;
        sent = one;
        send(version + " " + number + "\n" + value);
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

  let ids = 0;

  const labeled = (node, input, label) => {
    label.htmlFor = input.id = "input" + ++ids;
    Object.assign(node, { input, label });
    return node;
  };

  // Gives a node one button for each name, of which one is chosen.
  const setNames = (parent, names, makeOne) => {
    while (parent.children.length > names.length) parent.lastChild.remove();
    while (parent.children.length < names.length) parent.append(makeOne(parent.children.length));
    names.forEach((name, i) => setText(parent.children[i], name));
  };

  // The arrows go from one name to the next one, and choose it.
  const moveWith = (keys, node, list) => list.addEventListener("keydown", (event) => {
    const { names, selected } = node.isimud;
    const step = { [keys[0]]: -1, [keys[1]]: 1 }[event.key];
    const to = event.key === "Home" ? 0 : event.key === "End" ? names.length - 1
      : step && (selected + step + names.length) % names.length;
    if (to === undefined) return;
    event.preventDefault();
    list.children[to]?.focus();
    ask(node, "change", String(to));
  });

  const toasts = document.body.appendChild(make("div", "vytra-toast-region"));

  // How each kind of element is made and changed. The names that a node gets here must not be those of
  // the page, such as `title`, `before` and `part`. The node keeps in `isimud` what it shows, and in
  // `inside` where its children go.
  const kinds = {
    text: {
      make: () => make("p", "isimud-text"),
      change(node, { text, muted }) {
        setText(node, text);
        node.classList.toggle("isimud-muted", !!muted);
      },
    },
    title: {
      make: () => make("h1", "isimud-title"),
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
      make({ lines }) {
        const input = make(lines ? "textarea" : "input", "vytra-input");
        const hint = make("span", "vytra-field__hint");
        const label = make("label", "vytra-field__label");
        input.spellcheck = false;
        input.autocomplete = "off";
        const node = labeled(make("div", "vytra-field", label, input, hint), input, label);
        node.hint = hint;
        hint.id = input.id + "-hint";
        input.addEventListener("input", () => ask(node, "change", input.value));
        input.addEventListener("keydown", (event) => {
          if (event.key === "Enter" && !event.isComposing && !lines) ask(node, "enter", "");
        });
        input.addEventListener("compositionstart", () => { node.isComposing = true; });
        input.addEventListener("compositionend", () => { node.isComposing = false; });
        return node;
      },
      change(node, { text, value, hint, error, placeholder, secret, disabled, lines }) {
        const { input } = node;
        setText(node.label, text);
        setText(node.hint, error ?? hint ?? "");
        node.hint.hidden = !(error ?? hint);
        node.hint.classList.toggle("vytra-field__hint--error", !!error);
        if (lines) input.rows = lines;
        else input.type = secret ? "password" : "text";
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
    checkbox: {
      make() {
        const input = make("input", "isimud-check__box");
        input.type = "checkbox";
        const label = make("label", "isimud-check__label");
        const node = labeled(make("div", "isimud-check", input, label), input, label);
        input.addEventListener("change", () => ask(node, "change", String(input.checked)));
        return node;
      },
      change(node, { text, checked, disabled }) {
        setText(node.label, text);
        node.input.disabled = !!disabled;
        if (!waiting.some((one) => one.node === node)) node.input.checked = !!checked;
      },
    },
    choice: {
      make() {
        const input = make("select", "vytra-input");
        const label = make("label", "vytra-field__label");
        const node = labeled(make("div", "vytra-field", label, input), input, label);
        input.addEventListener("change", () => ask(node, "change", String(input.selectedIndex)));
        return node;
      },
      change(node, { text, names, selected, disabled }) {
        setText(node.label, text);
        setNames(node.input, names, () => make("option", ""));
        node.input.disabled = !!disabled;
        if (!waiting.some((one) => one.node === node)) node.input.selectedIndex = selected;
      },
    },
    tabs: {
      make() {
        const list = make("div", "vytra-tabs");
        const inside = make("div", "vytra-tabpanel isimud-column");
        const node = make("div", "isimud-tabs", list, inside);
        inside.id = "panel" + ++ids;
        list.setAttribute("role", "tablist");
        inside.setAttribute("role", "tabpanel");
        moveWith(["ArrowLeft", "ArrowRight"], node, list);
        return Object.assign(node, { list, inside });
      },
      change(node, { names, selected }) {
        setNames(node.list, names, (i) => {
          const tab = make("button", "vytra-tab");
          tab.type = "button";
          tab.id = node.inside.id + "-tab" + i;
          tab.setAttribute("role", "tab");
          tab.setAttribute("aria-controls", node.inside.id);
          tab.addEventListener("click", () => ask(node, "change", String(i)));
          return tab;
        });
        [...node.list.children].forEach((tab, i) => {
          tab.setAttribute("aria-selected", String(i === selected));
          tab.tabIndex = i === selected ? 0 : -1;
        });
        node.inside.setAttribute("aria-labelledby", node.inside.id + "-tab" + selected);
      },
    },
    sidebar: {
      make() {
        const heading = make("p", "vytra-sidebar__label");
        const list = make("div", "isimud-sidebar__items");
        const side = make("nav", "vytra-surface vytra-sidebar", heading, list);
        const inside = make("main", "isimud-column isimud-main");
        const node = make("div", "isimud-sidebar", side, inside);
        return Object.assign(node, { heading, list, side, inside });
      },
      change(node, { text, names, selected }) {
        setText(node.heading, text);
        node.heading.hidden = !text;
        setNames(node.list, names, (i) => {
          const item = make("button", "vytra-sidebar__item");
          item.type = "button";
          item.addEventListener("click", () => ask(node, "change", String(i)));
          return item;
        });
        [...node.list.children].forEach((item, i) => {
          if (i === selected) item.setAttribute("aria-current", "page");
          else item.removeAttribute("aria-current");
        });
      },
    },
    items: {
      make() {
        const node = make("div", "vytra-surface vytra-list");
        node.setAttribute("role", "list");
        return node;
      },
      change() {},
    },
    item: {
      make() {
        const title = make("span", "vytra-list__title");
        const meta = make("span", "vytra-list__meta");
        const end = make("span", "vytra-list__end");
        const place = make("div", "isimud-item");
        place.setAttribute("role", "listitem");
        const texts = make("span", "vytra-list__text", title, meta);
        return Object.assign(place, { parts: { title, meta, end, texts } });
      },
      change(node, { text, meta, end, selected, click }) {
        const { parts } = node;
        const tag = click === undefined ? "div" : "button";
        if (node.line?.localName !== tag) {
          node.line?.remove();
          node.line = make(tag, "vytra-list__item", parts.texts, parts.end);
          if (tag === "button") {
            node.line.type = "button";
            node.line.addEventListener("click", () => ask(node, "click", ""));
          }
          node.append(node.line);
        }
        setText(parts.title, text);
        setText(parts.meta, meta ?? "");
        setText(parts.end, end ?? "");
        parts.meta.hidden = !meta;
        parts.end.hidden = !end;
        if (selected) node.line.setAttribute("aria-current", "true");
        else node.line.removeAttribute("aria-current");
      },
    },
    badge: {
      make: () => make("span", "vytra-badge"),
      change(node, { text, accent, danger }) {
        setText(node, text);
        node.classList.toggle("vytra-badge--accent", !!accent);
        node.classList.toggle("vytra-badge--danger", !!danger && !accent);
      },
    },
    progress: {
      make() {
        const label = make("span", "vytra-field__label");
        const part = make("span", "vytra-field__hint");
        const bar = make("div", "vytra-progress__bar");
        const track = make("div", "vytra-progress", bar);
        label.id = "label" + ++ids;
        track.setAttribute("role", "progressbar");
        track.setAttribute("aria-labelledby", label.id);
        const node = make("div", "isimud-progress", make("div", "isimud-progress__texts", label, part), track);
        return Object.assign(node, { label, percent: part, bar, track });
      },
      change(node, { text, done }) {
        setText(node.label, text);
        setText(node.percent, done + "%");
        node.bar.style.width = done + "%";
        node.track.setAttribute("aria-valuenow", done);
      },
    },
    loading: {
      make() {
        const label = make("span", "");
        const node = make("div", "isimud-loading", make("span", "vytra-spinner", ...["i", "i", "i"].map((tag) => make(tag, ""))), label);
        node.setAttribute("role", "status");
        return Object.assign(node, { label });
      },
      change: (node, { text }) => setText(node.label, text),
    },
    modal: {
      make() {
        const heading = make("h2", "vytra-modal__title");
        const inside = make("div", "isimud-column");
        const box = make("div", "vytra-surface vytra-modal", heading, inside);
        const node = make("dialog", "vytra-modal-backdrop vytra-modal--fixed", box);
        heading.id = "heading" + ++ids;
        node.setAttribute("aria-labelledby", heading.id);
        // The program decides whether it closes.
        node.addEventListener("cancel", (event) => event.preventDefault());
        node.addEventListener("keydown", (event) => {
          if (event.key !== "Escape") return;
          event.preventDefault();
          event.stopPropagation();
          ask(node, "close", "");
        });
        return Object.assign(node, { heading, inside });
      },
      change: (node, { text }) => setText(node.heading, text),
      // Once it is in the page, with what it has inside. A node that goes to another place closes.
      settle(node) {
        if (node.matches(":modal")) return;
        const before = document.activeElement;
        node.removeAttribute("open");
        node.showModal();
        node.cameFrom ??= before;
      },
      leave(node) {
        if (node.cameFrom?.isConnected) node.cameFrom.focus();
      },
    },
    toast: {
      // It is shown in a corner, and the node only holds its place in the tree.
      make() {
        const node = make("span", "");
        node.hidden = true;
        const title = make("p", "vytra-toast__title");
        const body = make("p", "vytra-toast__text");
        const close = make("button", "vytra-toast__close", "\u00d7");
        close.type = "button";
        close.setAttribute("aria-labelledby", title.id = "toast" + ++ids);
        const mark = make("span", "vytra-toast__mark");
        const shown = make("div", "vytra-toast", mark, make("div", "vytra-toast__body", title, body), close);
        const end = () => ask(node, "close", "");
        // Not while the person is reading it.
        const start = () => {
          clearTimeout(node.timer);
          if (!node.isimud.danger) node.timer = setTimeout(end, 5000);
        };
        const stop = () => clearTimeout(node.timer);
        close.addEventListener("click", end);
        for (const name of ["pointerenter", "focusin"]) shown.addEventListener(name, stop);
        for (const name of ["pointerleave", "focusout"]) shown.addEventListener(name, start);
        return Object.assign(node, { titleNode: title, body, shown, start });
      },
      change(node, { text, body, danger }) {
        setText(node.titleNode, text);
        setText(node.body, body ?? "");
        node.body.hidden = !body;
        node.shown.classList.toggle("vytra-toast--danger", !!danger);
        node.shown.setAttribute("role", danger ? "alert" : "status");
        if (!node.shown.isConnected) {
          toasts.append(node.shown);
          node.start();
        }
      },
      leave(node) {
        clearTimeout(node.timer);
        node.shown.remove();
      },
    },
    row: { make: () => make("div", "isimud-row"), change() {} },
    column: { make: () => make("div", "isimud-column"), change() {} },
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
    node.isimud = tree;
    kinds[tree.kind].change(node, tree);
    if (tree.tip) node.setAttribute("aria-description", tree.tip);
    else node.removeAttribute("aria-description");
    changeChildren(node.inside ?? node, tree.children ?? []);
    kinds[tree.kind].settle?.(node);
  };

  // Those inside first, as some show things in other places.
  const leave = (node) => {
    for (const child of (node.inside ?? node).children) if (child.isimud) leave(child);
    kinds[node.isimud.kind].leave?.(node);
  };

  // Gives each child the node that showed it before: first those with the same text, then any of
  // the same kind. What a person writes or chooses in is never the same as one with another label.
  const keyOf = ({ kind, lines, text }) => kind + (lines ? "s" : "") + "\n" + text;
  const isOwn = ["field", "checkbox", "choice", "toast", "modal"];
  const changeChildren = (parent, trees) => {
    const olds = [...parent.children].filter((node) => node.isimud);
    if (olds.length === 0 && trees.length === 0) return;
    const same = new Map();
    for (const node of olds) {
      const key = keyOf(node.isimud);
      if (!same.has(key)) same.set(key, []);
      same.get(key).push(node);
    }
    const free = new Set(olds);
    const nodes = trees.map((tree) => {
      const node = same.get(keyOf(tree))?.shift();
      free.delete(node);
      return node;
    });
    trees.forEach((tree, i) => {
      if (nodes[i] || isOwn.includes(tree.kind)) return;
      for (const node of free) {
        if (node.isimud.kind === tree.kind) {
          nodes[i] = node;
          free.delete(node);
          break;
        }
      }
    });
    const gone = [...free];
    for (const node of gone) node.remove();
    for (const node of gone) leave(node);
    let at = parent.heading ? parent.heading.nextSibling : parent.firstChild;
    trees.forEach((tree, i) => {
      const node = nodes[i] ?? kinds[tree.kind].make(tree);
      if (node === at) at = at.nextSibling;
      else parent.insertBefore(node, at);
      change(node, tree);
    });
  };

  const root = document.getElementById("root");

  // The page is the window of a program: what a browser does with it by itself is left out.
  const isText = (target) => target.closest?.("input, textarea") || String(getSelection()) !== "";
  addEventListener("contextmenu", (event) => { if (!isText(event.target)) event.preventDefault(); });
  for (const name of ["dragover", "drop"]) {
    addEventListener(name, (event) => { if (!event.target.closest?.("input, textarea")) event.preventDefault(); });
  }

  // The explanation of the element that the pointer or the focus is on. It stays in the window.
  const tip = document.body.appendChild(make("div", "vytra-tooltip isimud-tip"));
  const showTip = (target) => {
    let node = target;
    while (node && !node.isimud?.tip) node = node.parentElement;
    tip.dataset.open = String(!!node);
    if (!node) return;
    setText(tip, node.isimud.tip);
    // Over a modal too, which is over the rest of the page.
    const parent = node.closest("dialog") ?? document.body;
    if (tip.parentElement !== parent) parent.append(tip);
    const place = node.getBoundingClientRect();
    const { offsetWidth: width, offsetHeight: height } = tip;
    const left = place.left + (place.width - width) / 2;
    tip.style.left = Math.max(8, Math.min(left, innerWidth - width - 8)) + "px";
    tip.style.top = (place.top > height + 16 ? place.top - height - 8 : place.bottom + 8) + "px";
  };
  addEventListener("pointerover", (event) => showTip(event.target));
  document.addEventListener("pointerleave", () => showTip(null));
  addEventListener("focusin", (event) => { if (event.target.matches(":focus-visible")) showTip(event.target); });
  addEventListener("focusout", () => showTip(null));
  addEventListener("scroll", () => showTip(null), true);

  return {
    start: () => send("ready " + getComputedStyle(document.body).backgroundColor),
    show(tree, newVersion, isHeard) {
      const focused = document.activeElement;
      if (isBusy && sent && !isHeard) {
        const last = waiting.find((one) => one.node === sent.node && one.name === sent.name);
        if (sent.name !== "change" || !last) waiting.unshift(sent);
      }
      sent = undefined;
      version = newVersion;
      changeChildren(root, [tree]);
      // A node that goes to another place loses it.
      const modal = [...document.querySelectorAll("dialog:modal")].pop();
      if (focused !== document.activeElement && focused.isConnected && (!modal || modal.contains(focused))) focused.focus();
      if (tip.dataset.open === "true" && !document.querySelector(":hover, :focus-visible")?.isConnected) showTip(null);
      if (!tip.isConnected) document.body.append(tip);
      isBusy = false;
      send("shown");
      next();
    },
  };
})();
isimud.start();
