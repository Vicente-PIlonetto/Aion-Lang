# std.net at the low level

Connects programs with TCP, on the same computer or over a network. Import it with `import std.net`. It has the same functions at the [high](std-net-high.md) and [medium](std-net-medium.md) levels.

| Function | Gives | |
| --- | --- | --- |
| `net.connect(host, port)` | `Connection` | Connects to a program that listens. `seconds`, how long to try, can follow and is 30. The system may take longer to find the address of a name |
| `net.listen(port)` | `Server` | Lets others connect. `host` can follow and is `127.0.0.1` |

| Of a `Connection` | Gives | |
| --- | --- | --- |
| `send(text)` |  | Sends a text |
| `read_line()` | `string` | Waits for a line, and gives it without its line break |
| `read_all()` | `string` | All that comes until the other side ends, up to 64 MiB or the limit given |
| `finish()` |  | Tells the other side that nothing more comes |
| `limit(seconds)` |  | How long a call waits before it fails. 0 is without end, as at the start |
| `address()` | `string` | The address and port of the other side |
| `read(into)` | `i64` | Reads bytes into a [view](arrays.md#views), at the low level. 0 means that the other side ended |
| `write(bytes)` |  | Sends the bytes of a view, at the low level |
| `close()` |  | Ends the connection |

| Of a `Server` | Gives | |
| --- | --- | --- |
| `accept()` | `Connection` | Waits for the next connection |
| `port()` | `i64` | Its port, which the system chooses if it was 0 |
| `address()` | `string` | Its address and port |
| `close()` |  | Stops waiting |

All but `close` can fail, which throws an [error](errors.md): the function that calls them has `throws`, or handles it with `try`. A file that names the type `string` also needs [`std.string`](std-string-low.md).

## A server and a client

Here both are in one program. The server runs in another [thread](threads.md), and each side closes its end:

```aion
levelDefine: low

import std.net
import std.string

fn void serve(server: net.Server) throws {
    let client: net.Connection = server.accept();
    let name: string = client.read_line();
    client.send("Hello, {name}!\n");
    client.close();
}

fn main() throws {
    let server: net.Server = net.listen(0);
    let serving: Task[void] = async serve(server);
    let connection: net.Connection = net.connect("localhost", server.port());
    connection.send("Ana\n");
    println(connection.read_line());
    connection.close();
    await serving;
    server.close();
}
```

```output
Hello, Ana!
```

## Several at once

A server that calls `async` for each connection answers all of them at the same time. Copies of a `Connection` are the same connection, so one thread can read while another sends.

## Safety

- Nothing is encrypted. Others on the way can read and change what is sent, so do not send passwords over a network with it.
- A server only accepts programs of the same computer, unless it is told otherwise: `net.listen(8000, "0.0.0.0")`.
- Set a `limit` on connections from others, or one that sends nothing keeps its thread forever.
- A line has at most 1 MiB, so that nobody can fill the memory.

## Not there yet

There is no encryption, and so no `https`, and no UDP. Each connection that is answered at the same time takes a thread of the system, which serves hundreds and not tens of thousands.
