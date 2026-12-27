# std.vytra at the low level

Programs with windows, drawn with [Vytra UI](https://github.com/Vicente-PIlonetto/VytraUI). Import it with `import std.vytra`. It has the same functions at the [high](std-vytra-high.md) and [medium](std-vytra-medium.md) levels.

It opens windows on Linux for now. Windows and macOS come next.

![A window with a field, a button and a list of tasks, in dark colors](images/window.jpg "The window of the [example](examples.md) with a list of tasks.")

| Function | Gives | |
| --- | --- | --- |
| `vytra.run(title, app, width, height, theme)` |  | Opens a window that shows `app`, and returns once the person closes it. It has 800 by 600 points if you do not say another size |
| `vytra.title(text)` | An element | The title of the window or of a part of it |
| `vytra.text(text, muted)` | An element | A text. A muted one is less strong |
| `vytra.button(label, click, primary, ghost, enabled)` | An element | Calls `click` when it is pressed |
| `vytra.field(label, value, change, hint, error, placeholder, secret, enabled)` | An element | A line to write in. Calls `change` with the new text each time that it changes |
| `field.on_enter(call)` | An element | The same field, which also calls a function when the person presses Enter |
| `vytra.row(children)` | An element | Elements side by side. Those that do not fit go to the next line |
| `vytra.column(children)` | An element | Elements one below the other |
| `vytra.card(title, children)` | An element | A surface with a title, which can be empty |
| `vytra.Screen(app)` | `vytra.Screen` | What `app` shows, without a window, for tests |

All after the first two of a button, and after the first three of a field, can be left out.

## A first window

A class made from `vytra.View` keeps the data of the program, and its `view` tells what the window shows with that data now. After each thing that the person does, `view` is called again, and the window changes only what is different. So there is nothing to update by hand: change the data, and the window follows.

The window opens with `aion run`. `aion test` runs the test, which needs no window:

```aion test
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
main.aion
  ok      test_add

1 passed
```

## Fields

A field shows the `value` that you give it. Keep in `change` what the person wrote, or the field goes back to what it had. You can change the text there, such as to leave out spaces. An `error` takes the place of the `hint`, and makes the field red.

```aion test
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
main.aion
  ok      test_login

1 passed
```

## Themes

`theme` is `"auto"`, which follows the system, `"dark"`, `"light"` or `"oled"`, with a black background.

## Tests

`vytra.Screen` does what a person would: `click(label)` presses a button, `write_in(label, text)` writes in a field, `enter(label)` presses Enter there, and `texts()` gives all texts from the first to the last. A button that is not there or is disabled is an [error](errors.md).

## What to know

- Linux needs WebKitGTK 6.0: `webkitgtk-6.0` on Arch, `libwebkitgtk-6.0-4` on Debian and Ubuntu, `webkitgtk6.0` on Fedora. If it is missing, `run` fails with an error that says so.
- The browser that is part of the system draws the window, so a program is small, but a simple window takes about 200 MB of memory.
- The window does not answer while a function of yours runs. Keep them short.
- The page of the window gets nothing from the network, and shows texts as they are, also those with `<` and `>`.
- Only the first [thread](threads.md) of a program can open a window, one at a time.
- An error that nothing handles in `click`, `change` or `view` closes the window and comes out of `run`.
