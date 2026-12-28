# std.http at the low level

Asks servers of the web for pages and files, over `http` and `https`. Import it with `import std.http`. It has the same functions at the [high](std-http-high.md) and [medium](std-http-medium.md) levels.

| Function | Gives | |
| --- | --- | --- |
| `http.get(url)` | `Response` | What is at an address |
| `http.post(url, body)` | `Response` | Sends a text to an address |
| `http.download(url, path)` | `Response` | Writes what is at an address to a file |
| `http.request(method, url)` | `Request` | Starts a request to change before it is sent |
| `http.encode(text)` | `string` | The text as part of an address, as `a%20b` for `a b` |

| Of a `Response` | Gives | |
| --- | --- | --- |
| `status` | `i64` | 200 if all is well, 404 if there is nothing at the address |
| `body` | `string` | The text that came |
| `ok()` | `bool` | Whether the status is from 200 to 299 |
| `header(name)` | `string` | The value of a header, or an empty text. Upper and lower case are the same |

| Of a `Request` | Gives | |
| --- | --- | --- |
| `header(name, value)` | `Request` | The same with one more header |
| `body(text)` | `Request` | The same with a text to send |
| `limit(seconds)` | `Request` | The same with another time to wait for the server, which is 30 seconds each time |
| `trust(certificates)` | `Request` | The same with other [authorities](std-net.md#encryption) to trust, as text |
| `send()` | `Response` | Sends it and waits for the answer |
| `download(path)` | `Response` | The same, and writes the body to a file |

`get`, `post`, `send` and `download` can fail, which throws an [error](errors.md): the function that calls them has `throws`, or handles it with `try`. A file that names the type `string` also needs [`std.string`](std-string-low.md).

## Get a page

This program has a small server of its own, so that it runs without the internet. With `http.get("https://example.com")` it would ask a real one:

```isimud
levelDefine: low

import std.http
import std.net
import std.string

fn void serve(server: net.Server, answers: i64) throws {
    for i in 0..answers {
        let client: net.Connection = server.accept();
        let first: string = client.read_line();
        while client.read_line() != "" {}
        let text: string = "You asked: {first}";
        client.send("HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\n\r\n{text}");
        client.close();
    }
}

fn main() throws {
    let server: net.Server = net.listen(0);
    let serving: Task[void] = async serve(server, 1);
    let address: string = "http://localhost:{server.port()}";
    let answer: http.Response = http.get(address + "/news");
    println("{answer.status} {answer.ok()}");
    println(answer.body);
    await serving;
}
```

```output
200 true
You asked: GET /news HTTP/1.1
```

A status such as 404 is not an error, as its page can matter too. Look at `ok()` or `status` before you use the body.

## Change the request

Each function of a request gives a new one, so they can follow each other:

```isimud
levelDefine: low

import std.http
import std.net
import std.string

fn void serve(server: net.Server, answers: i64) throws {
    for i in 0..answers {
        let client: net.Connection = server.accept();
        let first: string = client.read_line();
        while client.read_line() != "" {}
        let text: string = "You asked: {first}";
        client.send("HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\n\r\n{text}");
        client.close();
    }
}

fn main() throws {
    let server: net.Server = net.listen(0);
    let serving: Task[void] = async serve(server, 1);
    let address: string = "http://localhost:{server.port()}";
    let request: http.Request = http.request("DELETE", address + "/songs/" + http.encode("olá mundo"));
    let answer: http.Response = request.header("Authorization", "Bearer abc").limit(5.0).send();
    println(answer.body);
    await serving;
}
```

```output
You asked: DELETE /songs/ol%C3%A1%20mundo HTTP/1.1
```

An address has only ASCII characters and no spaces. `http.encode` writes the others with `%`.

## Files

`get` keeps the body in memory as text, up to 64 MiB. `download` writes it to a file, which can have any size and does not have to be text:

```isimud
levelDefine: low

import std.http
import std.io
import std.net
import std.string

fn void serve(server: net.Server, answers: i64) throws {
    for i in 0..answers {
        let client: net.Connection = server.accept();
        let first: string = client.read_line();
        while client.read_line() != "" {}
        let text: string = "You asked: {first}";
        client.send("HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\n\r\n{text}");
        client.close();
    }
}

fn main() throws {
    let server: net.Server = net.listen(0);
    let serving: Task[void] = async serve(server, 1);
    let address: string = "http://localhost:{server.port()}";
    http.download(address + "/song", "song.txt");
    println(io.read_file("song.txt"));
    await serving;
}
```

```output
You asked: GET /song HTTP/1.1
```

It fails if the status does not tell that all is well. The file has another name, with `.part` at the end, until all of it is there.

## Safety

- With `https`, the server has to prove who it is with a [certificate](std-net.md#encryption). Nothing turns this off. With `http`, others on the way can read and change everything.
- An answer can lead to another address, and `http` follows up to 10 of them. It never goes from `https` to `http`, and does not give another server the headers `Authorization` and `Cookie`.
- A header with a line break in it is an error, so a text from a user cannot add others.

## Not there yet

Each request opens a connection of its own. There is no HTTP/2, no compressed body and no proxy, and the module only asks: for a server, read the lines of a [connection](std-net.md) as above.
