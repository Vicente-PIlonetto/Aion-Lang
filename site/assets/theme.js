// Runs before the page is drawn, so that it does not flash in the other theme.
try {
  const saved = localStorage.getItem("theme");
  if (["dark", "light", "oled"].includes(saved)) document.documentElement.dataset.vytraTheme = saved;
} catch {
  // Without storage the system's theme applies.
}

// The examples have two versions in the pages that are not in English: with the reserved words
// in English, and in the language of the page.
{
  let words;
  try {
    words = localStorage.getItem("words");
  } catch {
    // Without storage, each page starts with those in English.
  }
  document.documentElement.dataset.words = words === "own" ? "own" : "english";
}

// The light version has no blur, glow or movement, for computers that would struggle with
// them. A browser tells roughly how much memory there is in all, but not how much is free,
// so `site.js` also measures how fast the page moves.
{
  let effects;
  try {
    effects = localStorage.getItem("effects") ?? sessionStorage.getItem("effects");
  } catch {
    // Without storage, this is found out again on each page.
  }
  if (!["full", "light"].includes(effects)) {
    const isWeak = navigator.deviceMemory <= 4 || navigator.hardwareConcurrency <= 2;
    effects = isWeak || navigator.connection?.saveData ? "light" : "full";
  }
  document.documentElement.dataset.effects = effects;
}
