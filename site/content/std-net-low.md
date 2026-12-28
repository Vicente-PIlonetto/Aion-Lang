# std.net at the low level

Connects programs with TCP, on the same computer or over a network. Import it with `import std.net`. It has the same functions at the [high](std-net-high.md) and [medium](std-net-medium.md) levels.

| Function | Gives | |
| --- | --- | --- |
| `net.connect(host, port)` | `Connection` | Connects to a program that listens. `seconds`, how long to try, can follow and is 30. The system may take longer to find the address of a name |
| `net.connect_secure(host, port)` | `Connection` | The same with TLS, which [encrypts](#encryption) what is sent |
| `net.listen(port)` | `Server` | Lets others connect. `host` can follow and is `127.0.0.1` |

| Of a `Connection` | Gives | |
| --- | --- | --- |
| `send(text)` |  | Sends a text |
| `read_line()` | `string` | Waits for a line, and gives it without its line break |
| `read_all()` | `string` | All that comes until the other side ends, up to 64 MiB or the limit given |
| `finish()` |  | Tells the other side that nothing more comes. Not with encryption |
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

```isimud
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

## Encryption

`connect_secure` connects to a server that expects TLS, such as those of the web at port 443, as in `net.connect_secure("example.com", 443)`. Then nobody on the way can read or change what is sent.

The server has to show a certificate that is for this host, still valid, and from an authority that the system trusts. If not, `connect_secure` fails, and nothing turns this off. To trust another authority, as inside a company, give its certificate as text after the seconds: `net.connect_secure(host, port, 30.0, certificate)`.

The system does the encryption: Windows and macOS have it, and Linux needs OpenSSL, which nearly every one has. For pages and files of the web, [`std.http`](std-http.md) does all of this.

## Safety

- Without `connect_secure`, others on the way can read and change what is sent, so do not send passwords over a network.
- A server only accepts programs of the same computer, unless it is told otherwise: `net.listen(8000, "0.0.0.0")`.
- Set a `limit` on connections from others, or one that sends nothing keeps its thread forever.
- A line has at most 1 MiB, so that nobody can fill the memory.

## Not there yet

A server cannot encrypt, and there is no UDP. Each connection that is answered at the same time takes a thread of the system, which serves hundreds and not tens of thousands.
