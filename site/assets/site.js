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

// The list of pages is closed on small screens, where it would push the text away.

const pages = document.querySelector(".pages details");
if (pages) {
  const wide = matchMedia("(min-width: 60rem)");
  const fit = () => { pages.open = wide.matches; };
  wide.addEventListener("change", fit);
  fit();
}

// Copy buttons

for (const block of document.querySelectorAll(".code")) {
  const button = document.createElement("button");
  button.type = "button";
  button.className = "copy vytra-btn";
  button.textContent = "Copy";
  button.addEventListener("click", async () => {
    try {
      await navigator.clipboard.writeText(block.querySelector("pre").textContent);
      button.textContent = "Copied";
    } catch {
      button.textContent = "Select the text to copy it";
    }
    setTimeout(() => { button.textContent = "Copy"; }, 2000);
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
        button.textContent = isDone ? "Done" : "Mark as done";
      }
    }
    const bar = progress.lastChild;
    bar.max = activities.size;
    bar.value = count;
    bar.setAttribute("aria-label", "Activities done");
    progress.firstChild.textContent = `${count} of ${activities.size} done`;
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
          status.textContent = "Write what you think it prints.";
          return;
        }
        const isRight = typed === clean(answer.querySelector("pre").textContent);
        status.textContent = isRight ? "Right!" : "Not quite. Follow the program line by line and try again.";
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

function find(all, query) {
  const words = query.toLowerCase().split(/\s+/).filter(Boolean);
  const score = (entry) => {
    const title = entry.title.toLowerCase();
    const text = entry.text.toLowerCase();
    let total = 0;
    for (const word of words) {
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
  if (!all) results.append(message("The search could not be loaded. Check your connection."));
  else if (!found.length) results.append(message(`Nothing matches "${query}". Try a single word.`));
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
