# ADR 0083: Windows with Vytra UI, drawn by the browser of the system

Status: accepted

## Context

The [roadmap](../roadmap.md) asks for programs with windows, with the components of
[Vytra UI](https://github.com/Vicente-PIlonetto/VytraUI). These are written in CSS, with blurred surfaces, themes and
fields that work with the keyboard and with screen readers.

## Decision

- **The browser that the system has built in draws the window**: WebKitGTK on Linux, WKWebView on macOS and
  WebView2 on Windows. The CSS of Vytra UI is used as it is. The library is loaded when the first window opens, so
  other programs neither need it nor get larger.
- **A program tells what the window shows.** `view` gives a tree of elements, and is called again after each action. The
  whole tree goes to the page, whose script changes only what is different and keeps the focus and the cursor. Nothing in
  a program depends on a page, so something else could draw the same tree.
- **One action at a time.** The page sends the next one after it shows what the last one changed, since the numbers of
  actions are those of one tree. The text of a field that changes again meanwhile is sent once.
- **`vytra.Screen` is a view without a window**, for tests. It uses the same tree and the same actions.
- **Texts are never read as HTML**, and the page has a policy that lets it load nothing.
- **The page is in `library/runtime/vytra`**, and the compiler adds it to the runtime.
- **Corners are straight and surfaces are solid.** Transparency is for those who ask, with `glass: true`. The CSS of Vytra
  UI stays as it is, and that of the page changes its tokens.
- **Any thread can call `vytra.refresh`**, which shows the view again. So a long task goes to a thread, and says how far it
  is through a `Shared`. Everything of the window itself stays in the first thread.
- **Nothing of Microsoft or Apple is included.** WebView2 is found through the registry, and its interfaces and those of
  macOS are called with declarations of our own.
- **An assignment can be all that a function without a name does**, as in `fn(text): self.name = text`, since each field
  needs one.

## Alternatives

- **Qt.** It has no blur, needs C++ and adds tens of megabytes to a program, and the components would be written again.
- **SDL**, with components of our own. It takes far less memory, but texts of all languages, input methods and screen
  readers would be ours to write. It stays the way for games.
- **GTK, AppKit and WinUI.** Each looks different, and none like Vytra UI.
- **A browser in the program**, as Electron has. It adds more than 100 MB to each one.

## Consequences

- A window with a text and a button takes 211 to 238 MB of memory on Linux, where one of GTK alone takes 54 to 104. It is
  shown after 0.2 to 0.3 seconds, and 0.7 the first time. An action takes less than a millisecond to go there and back.
- The window does not answer while a function of the program runs, so what takes long needs a thread.
- Only the first thread can open a window, as macOS asks for, and one at a time.
- `scripts/test/vytra.sh`, `vytra.ps1` and `vytra-macos.sh` press keys in a real window on each system, also in CI.
