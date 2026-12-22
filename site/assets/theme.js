// Runs before the page is drawn, so that it does not flash in the other theme.
try {
  const saved = localStorage.getItem("theme");
  if (saved) document.documentElement.dataset.theme = saved;
} catch {
  // Without storage the system's theme applies.
}
