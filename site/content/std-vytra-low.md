# std.vytra at the low level

Programs with windows, drawn with [Vytra UI](https://github.com/Vicente-PIlonetto/VytraUI). Import it with `import std.vytra`. It has the same functions at the [high](std-vytra-high.md) and [medium](std-vytra-medium.md) levels.

It opens windows on Linux, Windows and macOS.

![A window with a field, a button and a list of tasks, in dark colors](images/window.jpg "The window of the [example](examples.md) with a list of tasks.")

| Function | Gives | |
| --- | --- | --- |
| `vytra.run(title, app, width, height, theme, icon, glass)` |  | Opens a window that shows `app`, and returns once the person closes it. It has 800 by 600 points if you do not say another size |
| `vytra.title(text)` | An element | The title of the window or of a part of it |
| `vytra.text(text, muted)` | An element | A text. A muted one is less strong |
| `vytra.button(label, click, primary, ghost, enabled)` | An element | Calls `click` when it is pressed |
| `vytra.field(label, value, change, hint, error, placeholder, secret, enabled, lines)` | An element | A line to write in, or several with `lines`. Calls `change` with the new text each time that it changes |
| `field.on_enter(call)` | An element | The same field, which also calls a function when the person presses Enter |
| `vytra.row(children)` | An element | Elements side by side. Those that do not fit go to the next line |
| `vytra.column(children)` | An element | Elements one below the other |
| `vytra.card(title, children)` | An element | A surface with a title, which can be empty |
| `vytra.checkbox(label, checked, change, enabled)` | An element | Something that is on or off. Calls `change` with a `bool` |
| `vytra.choice(label, names, selected, change, enabled)` | An element | One of several names. Calls `change` with the place of the chosen one, from 0 |
| `vytra.tabs(names, selected, change, children)` | An element | Names that change what is shown below them. The children are those of the selected one |
| `vytra.sidebar(names, selected, change, children, title)` | An element | The parts of a program, beside what the selected one shows |
| `vytra.items(children)` | An element | A list of things, each made with `vytra.item` |
| `vytra.item(title, text, end, selected)` | An element | One of them: its title, a line below it, and a short text at the end |
| `vytra.badge(text, accent, danger)` | An element | A short text with a border, such as a state |
| `vytra.progress(label, done)` | An element | How much is done, from `0.0` to `1.0` |
| `vytra.loading(label)` | An element | Something that takes a time that nobody knows |
| `vytra.modal(title, children, close)` | An element | A question that comes before the rest of the window. Calls `close` when the person presses Escape |
| `vytra.toast(title, close, text, danger)` | An element | News in a corner. Calls `close` after some seconds, or when the person closes it. One with `danger` stays until then |
| `element.on_click(call)` | An element | The same element, which calls a function when it is pressed. For an `item` |
| `element.tip(text)` | An element | The same element, with a text that shows while the pointer is over it |
| `vytra.choose_file(kinds)` | `string` | Asks for a file, and gives its path, or an empty text if the person gives up. `["png", "jpg"]` shows only those |
| `vytra.choose_new_file(name)` | `string` | Asks where to write a file, which may exist already |
| `vytra.choose_folder()` | `string` | Asks for a folder |
| `vytra.refresh()` |  | Shows the view again, from any thread |
| `vytra.Screen(app)` | `vytra.Screen` | What `app` shows, without a window, for tests |

What only changes the look, such as `hint`, `enabled` or `danger`, can be left out. A modal and a toast are shown while `view` gives them, so `close` is where the program notes that they are gone.

## A first window

A class made from `vytra.View` keeps the data of the program, and its `view` tells what the window shows with that data now. After each thing that the person does, `view` is called again, and the window changes only what is different. So there is nothing to update by hand: change the data, and the window follows.

The window opens with `isimud run`. `isimud test` runs the test, which needs no window:

```isimud test
levelDefine: low

import std.string
import std.vytra

class Counter(vytra.View) {
    count: i64 = 0

    fn vytra.Element view(self) {
        return vytra.card("Counter", [
            vytra.text("Clicked {self.count} times"),
            vytra.button("Add", click: fn() { self.count += 1; }, primary: true),
        ]);
    }
}

fn test_add() throws {
    let screen: vytra.Screen = vytra.Screen(Counter());
    screen.click("Add");
    assert(screen.texts().contains("Clicked 1 times"));
}

fn main() throws {
    vytra.run("My program", Counter());
}
```

```output
main.imud
  ok      test_add

1 passed
```

## Fields

A field shows the `value` that you give it. Keep in `change` what the person wrote, or the field goes back to what it had. You can change the text there, such as to leave out spaces. An `error` takes the place of the `hint`, and makes the field red.

```isimud test
levelDefine: low

import std.string
import std.vytra

class Login(vytra.View) {
    name: string = ""
    password: string = ""
    message: string = ""

    fn enter(self) { self.message = "Welcome, {self.name}!"; }

    fn vytra.Element view(self) {
        var problem: string = "";
        if self.name != "" && len(self.name) < 3 { problem = "Too short"; }
        return vytra.column([
            vytra.field("Name", self.name, fn(text) { self.name = text; }, error: problem),
            vytra.field("Password", self.password, fn(text) { self.password = text; }, secret: true).on_enter(fn() { self.enter(); }),
            vytra.button("Enter", click: fn() { self.enter(); }, enabled: self.password != ""),
            vytra.text(self.message, muted: true),
        ]);
    }
}

fn test_login() throws {
    let screen: vytra.Screen = vytra.Screen(Login());
    screen.write_in("Name", "Alan");
    screen.write_in("Password", "secret");
    screen.enter("Password");
    assert(screen.texts().contains("Welcome, Alan!"));
}

fn main() throws {
    vytra.run("Login", Login(), width: 420, height: 360, theme: "light");
}
```

```output
main.imud
  ok      test_login

1 passed
```

## Long tasks

The window does not answer while a function of yours runs. Give what takes long to a [thread](threads.md), which notes how far it is in a `Shared` and calls `vytra.refresh`. The window goes on working meanwhile:

```isimud test
levelDefine: low

import std.time
import std.vytra
import std.string

fn copy(done: Shared[i64]) {
    for part in 0 as i64..4 {
        time.sleep(0.1);
        lock count in done { count += 1; }
        vytra.refresh();
    }
}

class Copy(vytra.View) {
    done: Shared[i64]

    fn init(self) { self.done = Shared(0); }

    fn start(self) { async copy(self.done); }

    fn vytra.Element view(self) {
        let done: i64 = self.done.get();
        var parts: list[vytra.Element] = [
            vytra.progress("Copying", done as f64 / 4.0),
            vytra.button("Start", click: fn() { self.start(); }, primary: true),
        ];
        if done == 4 { parts.append(vytra.text("All is copied")); }
        return vytra.column(parts);
    }
}

fn test_copy() throws {
    let app: Copy = Copy();
    let screen: vytra.Screen = vytra.Screen(app);
    assert(!screen.texts().contains("All is copied"));
    await async copy(app.done);
    assert(vytra.Screen(app).texts().contains("All is copied"));
}

fn main() throws {
    vytra.run("Copy", Copy(), width: 420, height: 240);
}
```

```output
main.imud
  ok      test_copy

1 passed
```

## Themes

`theme` is `"auto"`, which follows the system, `"dark"`, `"light"` or `"oled"`, with a black background.

Corners are straight and surfaces are solid. With `glass: true`, what is behind a surface shows through it. The `icon` is the path of a PNG picture.

## Tests

`vytra.Screen` does what a person would: `click(label)` presses a button, `write_in(label, text)` writes in a field, `enter(label)` presses Enter there, `check(label, is_on)` changes a checkbox, `choose(name)` picks a tab, a part or a choice, `close(title)` closes a modal or a toast, `choose_next(path)` says what the next question for a file gives, and `texts()` gives all texts from the first to the last. A button that is not there or is disabled is an [error](errors.md).

## What to know

- Linux needs WebKitGTK 6.0: `webkitgtk-6.0` on Arch, `libwebkitgtk-6.0-4` on Debian and Ubuntu, `webkitgtk6.0` on Fedora. Windows needs WebView2, which Windows 11 has. macOS needs nothing more. If it is missing, `run` fails with an error that says so.
- The browser that is part of the system draws the window, so a program is small, but a simple window takes about 200 MB of memory.
- The page of the window gets nothing from the network, and shows texts as they are, also those with `<` and `>`.
- Only the first [thread](threads.md) of a program can open a window, one at a time.
- An error that nothing handles in `click`, `change` or `view` closes the window and comes out of `run`.
