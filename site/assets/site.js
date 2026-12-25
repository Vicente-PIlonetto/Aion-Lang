// What this file says, in the language of the page. In English there is no list.

const words = JSON.parse(document.getElementById("words")?.textContent ?? "{}");
const t = (text) => words[text] ?? text;

// Theme

const root = document.documentElement;
const theme = document.getElementById("theme");
const themes = document.getElementById("themes");
const openThemes = (open) => {
  themes.hidden = !open;
  theme.setAttribute("aria-expanded", open);
};
const showTheme = () => {
  for (const item of themes.children) {
    const isCurrent = item.dataset.theme === root.dataset.vytraTheme;
    item.removeAttribute("aria-current");
    if (isCurrent) {
      item.setAttribute("aria-current", "true");
      theme.replaceChildren(item.querySelector("svg").cloneNode(true));
    }
  }
};
theme.addEventListener("click", () => openThemes(themes.hidden));
themes.addEventListener("click", (event) => {
  const item = event.target.closest("[data-theme]");
  if (!item) return;
  root.dataset.vytraTheme = item.dataset.theme;
  try {
    localStorage.setItem("theme", item.dataset.theme);
  } catch {
    // The choice lasts for this page only.
  }
  showTheme();
  openThemes(false);
  theme.focus();
});
document.addEventListener("click", (event) => {
  if (!event.target.closest(".theme")) openThemes(false);
});
document.querySelector(".theme").addEventListener("keydown", (event) => {
  if (event.key === "Escape" && !themes.hidden) {
    openThemes(false);
    theme.focus();
  }
});
document.querySelector(".theme").addEventListener("focusout", (event) => {
  if (event.relatedTarget && !event.relatedTarget.closest(".theme")) openThemes(false);
});
showTheme();

// Languages. The same place of the page is open in the other one.

const closeLanguages = () => document.querySelector(".languages").removeAttribute("open");
document.addEventListener("click", (event) => {
  const list = event.target.closest(".languages");
  if (!list) return closeLanguages();
  const link = event.target.closest("a");
  if (link) link.hash = location.hash;
});
document.querySelector(".top nav").addEventListener("keydown", (event) => {
  const list = event.target.closest(".languages[open]");
  if (event.key !== "Escape" || !list) return;
  closeLanguages();
  list.querySelector("summary").focus();
});
document.querySelector(".top nav").addEventListener("focusout", (event) => {
  if (event.target.closest(".languages") && event.relatedTarget && !event.relatedTarget.closest(".languages")) {
    closeLanguages();
  }
});

// The light version, which theme.js chooses before the page is drawn

const light = document.getElementById("light");
const setEffects = (effects) => {
  root.dataset.effects = effects;
  light.setAttribute("aria-pressed", effects === "light");
};
setEffects(root.dataset.effects);
light.addEventListener("click", () => {
  setEffects(root.dataset.effects === "light" ? "full" : "light");
  try {
    localStorage.setItem("effects", root.dataset.effects);
  } catch {
    // The choice lasts for this page only.
  }
});

// While someone scrolls for the first time, this measures how long a frame takes.
addEventListener("scroll", () => {
  const frames = [];
  let last;
  const step = (now) => {
    if (last) frames.push(now - last);
    last = now;
    if (frames.length < 40) return requestAnimationFrame(step);
    const middle = frames.sort((a, b) => a - b)[20];
    if (middle < 45 || root.dataset.effects === "light") return;
    try {
      if (localStorage.getItem("effects")) return;
      sessionStorage.setItem("effects", "light");
    } catch {
      // The next page measures again.
    }
    setEffects("light");
  };
  requestAnimationFrame(step);
}, { once: true, passive: true });

// The list of pages is closed on small screens, where it would push the text away.

const wide = matchMedia("(min-width: 60rem)");
function fit() {
  const pages = document.querySelector(".pages details");
  if (pages) pages.open = wide.matches;
}
wide.addEventListener("change", fit);

/** Shows the current page in its list, if it is out of sight. */
function showCurrent() {
  const pages = document.querySelector(".pages details");
  const item = pages?.querySelector("[aria-current]")?.getBoundingClientRect();
  if (!item) return;
  const list = pages.getBoundingClientRect();
  if (item.top < list.top || item.bottom > list.bottom) {
    pages.scrollTop += item.top - list.top - list.height / 2;
  }
}

// The reserved words of the examples, in English or in the language of the page. One choice
// is for all of them.

function showWords() {
  // A browser can still have the theme.js of an older visit.
  root.dataset.words ??= "english";
  for (const button of document.querySelectorAll(".words button")) {
    button.setAttribute("aria-pressed", button.dataset.words === root.dataset.words);
  }
}

document.addEventListener("click", (event) => {
  const button = event.target.closest(".words button");
  if (!button) return;
  const top = button.getBoundingClientRect().top;
  root.dataset.words = button.dataset.words;
  try {
    localStorage.setItem("words", button.dataset.words);
  } catch {
    // The choice lasts for this visit only.
  }
  showWords();
  // The examples above can have other heights now, and this one should stay in its place.
  scrollBy({ top: button.getBoundingClientRect().top - top, behavior: "instant" });
});

/** The text of a block, in the version that is shown. */
const textOf = (block) =>
  (block.querySelector(root.dataset.words === "own" ? ".in-own" : ".in-english") ?? block).textContent;

/** Prepares the content of a page, which changes without the header. */
function start() {
  fit();
  showWords();

  // Copy buttons

  for (const block of document.querySelectorAll(".code")) {
    const button = document.createElement("button");
    button.type = "button";
    button.className = "copy vytra-btn";
    button.textContent = t("Copy");
    button.addEventListener("click", async () => {
      try {
        await navigator.clipboard.writeText(textOf(block.querySelector("pre")));
        button.textContent = t("Copied");
      } catch {
        button.textContent = t("Select the text to copy it");
      }
      setTimeout(() => { button.textContent = t("Copy"); }, 2000);
    });
    block.append(button);
  }

  // Activities: one for each section of a page that has a question or a solution. What is
  // done stays in this browser.

  const article = document.querySelector("article");
  const activities = new Map();
  for (const part of article?.querySelectorAll(".predict, .solution") ?? []) {
    let heading = part;
    while (heading && heading.tagName !== "H2") heading = heading.previousElementSibling;
    if (heading) activities.set(heading.id, { heading, part });
  }
  if (activities.size) {
    const key = `practice:${location.pathname.split("/").pop().replace(".html", "")}`;
    let done = new Set();
    try {
      done = new Set(JSON.parse(localStorage.getItem(key)) ?? []);
    } catch {
      // Without storage, this page starts over each time.
    }

    const progress = document.createElement("div");
    progress.className = "progress";
    progress.innerHTML = "<span></span><progress></progress>";
    article.querySelector("h1").after(progress);
    const show = () => {
      let count = 0;
      for (const [id, { heading, button }] of activities) {
        const isDone = done.has(id);
        count += isDone;
        heading.classList.toggle("done", isDone);
        if (button) {
          button.setAttribute("aria-pressed", isDone);
          button.textContent = isDone ? t("Done") : t("Mark as done");
        }
      }
      const bar = progress.lastChild;
      bar.max = activities.size;
      bar.value = count;
      bar.setAttribute("aria-label", t("Activities done"));
      progress.firstChild.textContent = t("{count} of {all} done").replace("{count}", count).replace("{all}", activities.size);
    };
    const mark = (id, isDone) => {
      if (isDone) done.add(id);
      else done.delete(id);
      try {
        localStorage.setItem(key, JSON.stringify([...done]));
      } catch {
        // It counts for this visit only.
      }
      show();
    };

    // Spaces at the end of a line cannot be seen, so they do not count.
    const clean = (text) => text.split("\n").map((line) => line.trimEnd()).join("\n").trim();
    for (const [id, activity] of activities) {
      const { part } = activity;
      if (part.classList.contains("predict")) {
        const answer = part.nextElementSibling;
        const status = part.querySelector("[role=status]");
        part.hidden = false;
        part.addEventListener("submit", (event) => {
          event.preventDefault();
          const typed = clean(part.querySelector("textarea").value);
          if (!typed) {
            status.textContent = t("Write what you think it prints.");
            return;
          }
          const isRight = typed === clean(textOf(answer.querySelector("pre")));
          status.textContent = isRight ? t("Right!") : t("Not quite. Follow the program line by line and try again.");
          if (isRight) {
            answer.open = true;
            mark(id, true);
          }
        });
      } else {
        const button = document.createElement("button");
        button.type = "button";
        button.className = "finish vytra-btn";
        button.addEventListener("click", () => mark(id, !done.has(id)));
        activity.button = button;
        part.after(button);
      }
    }
    show();
  }
}
start();
showCurrent();

// Search

const input = document.getElementById("search");
const results = document.getElementById("results");
let entries;
let selected = -1;

async function load() {
  entries ??= fetch("search.json").then((response) => {
    if (!response.ok) throw new Error(response.statusText);
    return response.json();
  });
  try {
    return await entries;
  } catch {
    entries = undefined;
    return null;
  }
}

/** Text without accents or capitals, as people search. */
const fold = (text) => text.normalize("NFD").replace(/\p{M}/gu, "").toLowerCase();

function find(all, query) {
  const wanted = fold(query).split(/\s+/).filter(Boolean);
  const score = (entry) => {
    const title = fold(entry.title);
    const text = fold(entry.text);
    let total = 0;
    for (const word of wanted) {
      if (title.startsWith(word)) total += 20;
      else if (title.includes(word)) total += 10;
      else if (text.includes(word)) total += 1;
      else return 0;
    }
    // The language comes before the decisions about it.
    return /^\d/.test(entry.url) ? total / 4 : total;
  };
  // Lessons exist once for each level, so only the ones of this level are of use here.
  const level = document.body.dataset.level || "high";
  return all
    .filter((entry) => !entry.level || entry.level === level)
    .map((entry) => ({ entry, score: score(entry) }))
    .filter((found) => found.score > 0)
    .sort((a, b) => b.score - a.score)
    .slice(0, 8)
    .map((found) => found.entry);
}

function close() {
  results.hidden = true;
  selected = -1;
  input.setAttribute("aria-expanded", "false");
  input.removeAttribute("aria-activedescendant");
}

function message(text) {
  const item = document.createElement("li");
  item.className = "none";
  item.textContent = text;
  return item;
}

async function search() {
  const query = input.value.trim();
  if (!query) return close();
  const all = await load();
  if (input.value.trim() !== query) return;
  const found = all ? find(all, query) : [];
  selected = -1;
  input.removeAttribute("aria-activedescendant");
  results.replaceChildren(...found.map((entry, index) => {
    const item = document.createElement("li");
    item.id = `result-${index}`;
    item.role = "option";
    const link = document.createElement("a");
    link.href = entry.url;
    link.className = "vytra-list__item";
    link.tabIndex = -1;
    link.textContent = entry.title;
    if (entry.page !== entry.title) {
      const page = document.createElement("span");
      page.textContent = entry.page;
      link.append(page);
    }
    item.append(link);
    return item;
  }));
  if (!all) results.append(message(t("The search could not be loaded. Check your connection.")));
  else if (!found.length) results.append(message(t("Nothing matches \"{query}\". Try a single word.").replace("{query}", () => query)));
  results.hidden = false;
  input.setAttribute("aria-expanded", "true");
}

input.addEventListener("input", search);
input.addEventListener("focus", search);
input.addEventListener("keydown", (event) => {
  const options = [...results.querySelectorAll("[role=option]")];
  if (event.key === "Escape") return close();
  if (event.key === "Enter" && options.length) {
    options[Math.max(selected, 0)].querySelector("a").click();
    close();
  }
  if (!options.length || !["ArrowDown", "ArrowUp"].includes(event.key)) return;
  event.preventDefault();
  selected = (selected + (event.key === "ArrowDown" ? 1 : -1) + options.length) % options.length;
  options.forEach((option, index) => option.setAttribute("aria-selected", index === selected));
  input.setAttribute("aria-activedescendant", options[selected].id);
});
document.addEventListener("click", (event) => {
  if (!event.target.closest(".search")) close();
});
document.addEventListener("keydown", (event) => {
  if (event.key === "/" && !event.target.closest("input, textarea")) {
    event.preventDefault();
    input.focus();
  }
});

// Links between pages change only what is below the header, so that it can move. Where this
// does not work, such as in files opened without a server, they are ordinary links.

const header = document.querySelector(".top");
const calm = matchMedia("(prefers-reduced-motion: reduce)");
const canMove = () => root.dataset.effects !== "light" && !calm.matches;
const motion = { duration: 240, easing: "cubic-bezier(.2, .7, .3, 1)" };
const folder = new URL(".", location.href).pathname;
const nameOf = (url) => url.pathname.slice(folder.length) || "index.html";
let shown = nameOf(location);
let visit;

/** Which tab, level and item of the list is the current one, and where. */
function marks() {
  return [".top nav", ".levels"].map((list) => {
    const links = [...document.querySelectorAll(`${list} > a`)];
    const index = links.findIndex((link) => link.hasAttribute("aria-current"));
    return { index, link: links[index], box: links[index]?.getBoundingClientRect() };
  });
}

/** Moves the marks from where they were, and lets the text come in from that side. */
function animate(before) {
  if (!canMove()) return;
  let side = 0;
  marks().forEach(({ index, link, box }, list) => {
    const old = before[list];
    if (!link || !old.link || index === old.index) return;
    side ||= Math.sign(index - old.index);
    link.animate([
      { transform: `translateX(${old.box.left - box.left}px) scaleX(${old.box.width / box.width})` },
      { transform: "none" },
    ], { ...motion, pseudoElement: "::before" });
    link.animate([{ color: "var(--vytra-muted)" }, {}], motion);
  });
  const from = side ? `translateX(${side * 24}px)` : "translateY(10px)";
  for (const part of document.querySelectorAll("#main, .contents")) {
    part.animate([{ opacity: 0, transform: from }, { opacity: 1, transform: "none" }], motion);
  }
}

/** The shape of a page, for when the next one takes a while. */
function showBones() {
  const bones = document.createElement("div");
  bones.className = "bones";
  for (const kind of ["title", "", "", "short", "block", "", "short", "block"]) {
    const bone = document.createElement("div");
    bone.className = `vytra-skeleton ${kind}`;
    bones.append(bone);
  }
  const main = document.getElementById("main");
  main.setAttribute("aria-busy", "true");
  main.replaceChildren(bones);
  document.querySelector(".contents")?.replaceChildren();
  scrollTo(0, 0);
}

/** Remembers how far this page was scrolled, for the way back. */
function keepPlace() {
  if (!visit) history.replaceState({ y: scrollY }, "");
}

async function go(url, { y, isBack = false } = {}) {
  keepPlace();
  visit?.abort();
  const mine = visit = new AbortController();
  const slow = setTimeout(showBones, 150);
  let next;
  try {
    const response = await fetch(url, { signal: mine.signal });
    if (!response.ok) throw new Error(response.statusText);
    next = new DOMParser().parseFromString(await response.text(), "text/html");
    if (!next.getElementById("main")) throw new Error("not a page of this site");
  } catch {
    clearTimeout(slow);
    if (mine.signal.aborted) return;
    if (isBack) location.reload();
    else location.assign(url);
    return;
  }
  clearTimeout(slow);
  if (mine.signal.aborted) return;
  visit = undefined;

  const before = marks();
  const scrolled = document.querySelector(".pages details")?.scrollTop ?? 0;
  if (!isBack) history.pushState({ y: 0 }, "", url);
  shown = nameOf(location);
  document.title = next.title;
  document.querySelector("meta[name=description]").content =
    next.querySelector("meta[name=description]").content;
  document.body.className = next.body.className;
  document.body.dataset.level = next.body.dataset.level;
  const tabs = next.querySelectorAll(".top nav > a");
  header.querySelectorAll("nav > a").forEach((tab, index) => tab.replaceWith(tabs[index]));
  header.querySelector(".languages").replaceWith(next.querySelector(".languages"));
  header.nextElementSibling.replaceWith(next.querySelector(".top").nextElementSibling);
  start();

  const list = document.querySelector(".pages details");
  if (list) list.scrollTop = scrolled;
  showCurrent();
  const target = location.hash && document.getElementById(decodeURIComponent(location.hash.slice(1)));
  if (y !== undefined || !target) scrollTo(0, y ?? 0);
  else target.scrollIntoView();
  animate(before);
  // Whoever uses a keyboard or a screen reader goes on from the new text.
  const main = document.getElementById("main");
  main.tabIndex = -1;
  main.focus({ preventScroll: true });
}

if (location.protocol.startsWith("http")) {
  history.scrollRestoration = "manual";
  if (history.state?.y) scrollTo(0, history.state.y);
  keepPlace();

  let wait;
  addEventListener("scroll", () => {
    clearTimeout(wait);
    wait = setTimeout(keepPlace, 200);
  }, { passive: true });

  document.addEventListener("click", (event) => {
    const link = event.target.closest?.("a[href]");
    const isPlain = !event.button && !event.metaKey && !event.ctrlKey && !event.shiftKey && !event.altKey;
    if (!link || !isPlain || event.defaultPrevented || link.target) return;
    const url = new URL(link.href);
    const isHere = url.origin === location.origin && url.pathname.startsWith(folder);
    if (!isHere || !/^[^/]+\.html$/.test(nameOf(url))) return;
    if (nameOf(url) === shown && url.hash && !visit) return;
    event.preventDefault();
    input.value = "";
    close();
    if (nameOf(url) === shown && !visit) scrollTo(0, 0);
    else go(url.href);
  });

  addEventListener("popstate", (event) => {
    if (nameOf(location) !== shown || visit) go(location.href, { y: event.state?.y, isBack: true });
    else if (event.state) scrollTo(0, event.state.y);
  });
}
