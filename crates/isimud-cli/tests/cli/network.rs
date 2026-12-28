//! `std.http`, and the encrypted connections of `std.net`. The other side is `servers/serve.py`.

use crate::*;
use std::collections::HashMap;
use std::io::{BufRead, BufReader};
use std::path::PathBuf;
use std::process::{Child, Stdio};
use std::sync::OnceLock;

struct Servers {
    ports: HashMap<String, String>,
    authority: PathBuf,
    /// Its input ends with this process, and so the servers do.
    _process: Child,
}

fn servers() -> &'static Servers {
    static SERVERS: OnceLock<Servers> = OnceLock::new();
    SERVERS.get_or_init(|| {
        let name = format!("servers-{}", std::process::id());
        let folder = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(name);
        let script = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/servers/serve.py");
        let start = |python: &str| {
            Command::new(python)
                .arg(script)
                .arg(&folder)
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .spawn()
        };
        let mut process = start("python3")
            .or_else(|_| start("python"))
            .expect("these tests need Python 3 and the program `openssl`");
        let mut ports = HashMap::new();
        for line in BufReader::new(process.stdout.take().unwrap()).lines() {
            let line = line.unwrap();
            let Some((name, port)) = line.split_once(' ') else {
                // The last line, `ready`.
                break;
            };
            ports.insert(name.to_string(), port.to_string());
        }
        assert_eq!(ports.len(), 9, "the servers did not start");
        Servers {
            ports,
            authority: folder.join("authority.pem"),
            _process: process,
        }
    })
}

/// Runs a program in which `<name>` is the port of a server, and `<authority>` the path of the
/// certificate that signed theirs.
fn run_with_servers(test: &str, text: &str) -> Output {
    let servers = servers();
    let mut text = text.replace(
        "<authority>",
        &servers.authority.display().to_string().replace('\\', "/"),
    );
    for (name, port) in &servers.ports {
        text = text.replace(&format!("<{name}>"), port);
    }
    with_files(test, &[("t.imud", &text)], &["run", "t.imud"])
}

#[track_caller]
fn assert_prints(test: &str, text: &str, expected: &str) {
    let out = run_with_servers(test, text);
    assert_eq!(stdout(&out), expected, "{}", stderr(&out));
    assert_eq!(stderr(&out), "");
}

#[test]
fn encrypted_connections_work_at_each_level() {
    let high = "levelDefine: high
import std.io
import std.net
trusted = io.read_file('<authority>')
for port in [<echo>, <older>]:
    for host in ['localhost', '127.0.0.1']:
        connection = net.connect_secure(host, port, 30, trusted)
        connection.send('olá\\nsecond\\n')
        println(connection.read_line(), connection.read_line())
        long = 'x' * 100000
        connection.send(long + '\\n')
        println(connection.read_line() == long.upper())
        connection.close()
";
    assert_prints("secure_high", high, &"OLá SECOND\ntrue\n".repeat(4));
    let medium = "levelDefine: medium
import std.io
import std.net
import std.string
fn main() throws {
    let trusted = io.read_file(\"<authority>\")
    let connection = net.connect_secure(\"localhost\", <echo>, 10.0, trusted)
    connection.send(\"hi\\n\")
    println(connection.read_line())
}
";
    assert_prints("secure_medium", medium, "HI\n");
    let low = "levelDefine: low
import std.io
import std.net
import std.string
fn main() throws {
    let trusted: string = io.read_file(\"<authority>\")
    let connection: net.Connection = net.connect_secure(\"localhost\", <echo>, 10.0, trusted)
    var bytes: [u8; 16] = [0; 16]
    unsafe {
        connection.write(b\"abc\\n\")
        println(connection.read(bytes[..]))
    }
    println(\"{bytes[0]} {bytes[3]}\")
}
";
    assert_prints("secure_low", low, "4\n65 10\n");
}

/// Two threads use both directions of the same connection.
#[test]
fn encrypted_connections_send_and_receive_with_threads() {
    let text = "levelDefine: high
import std.io
import std.net
fn send(connection):
    for i in range(3000): connection.send('line ' + str(i) + ' ' + 'y' * 100 + '\\n')
connection = net.connect_secure('localhost', <echo>, 30, io.read_file('<authority>'))
sending = async send(connection)
right = 0
for i in range(3000):
    if connection.read_line() == 'LINE ' + str(i) + ' ' + 'Y' * 100: right += 1
await sending
connection.close()
println(right)
";
    assert_prints("secure_threads", text, "3000\n");
}

/// Encryption is worth nothing if the other side can be anyone.
#[test]
fn encrypted_connections_check_who_answers() {
    let text = "levelDefine: high
import std.io
import std.net
trusted = io.read_file('<authority>')
fn attempt(port, authorities, host='localhost'):
    try:
        connection = net.connect_secure(host, port, 3, authorities)
        connection.send('secret\\n')
        println('connected', connection.read_line())
    except error: println(str(error).split('\": ')[1])
attempt(<expired>, trusted)
attempt(<other>, trusted)
attempt(<other>, trusted, '127.0.0.1')
attempt(<stranger>, trusted)
attempt(<echo>, '')
attempt(<echo>, 'nothing')
attempt(<http>, trusted)
";
    let out = run_with_servers("secure_checks", text);
    let printed = stdout(&out);
    let lines: Vec<_> = printed.lines().collect();
    let untrusted = "its certificate is not from an authority that is trusted here";
    let other = "its certificate is for another name";
    let expected = [
        "its certificate has expired or is not valid yet",
        other,
        other,
        untrusted,
        untrusted,
        "there is no certificate in `authorities`",
    ];
    assert_eq!(lines[..6], expected, "{}", stderr(&out));
    // Each system says in its own way that the other side does not encrypt.
    assert_eq!(lines.len(), 7, "{printed}");
    assert!(!lines[6].starts_with("connected"), "{printed}");
}

#[test]
fn encrypted_connections_end_clearly() {
    // Windows looks for `localhost` at two addresses, which takes long.
    let text = "levelDefine: high
import std.io
import std.net
import std.time
trusted = io.read_file('<authority>')
fn attempt(what):
    if what == 0:
        cut = net.connect_secure('127.0.0.1', <cut>, 30, trusted)
        cut.read_all()
    elif what == 1:
        connection = net.connect_secure('127.0.0.1', <echo>, 30, trusted)
        connection.limit(0.05)
        connection.read_line()
    elif what == 2:
        connection = net.connect_secure('127.0.0.1', <echo>, 30, trusted)
        connection.finish()
    else: net.connect_secure('127.0.0.1', <silent>, 0.2, trusted)
start = time.monotonic()
for what in range(4):
    try: attempt(what)
    except error: println(str(error).split('\": ')[-1])
println(time.monotonic() - start < 4)
";
    assert_prints(
        "secure_ends",
        text,
        "the other side ended without saying so, and something may be missing\n\
         nothing arrived in the time that the connection waits\n\
         an encrypted connection ends in both directions at once, with `close`\n\
         nothing arrived in the time that the connection waits\ntrue\n",
    );
}

#[test]
fn http_gets_and_sends_at_each_level() {
    let high = "levelDefine: high
import std.http
import std.io
answer = http.get('http://localhost:<http>/echo?a=1#part')
println(answer.status, answer.ok(), answer.header('CONTENT-type'), answer.header('x-two'))
println('[' + answer.header('none') + ']')
println(answer.body)
trusted = io.read_file('<authority>')
request = http.request('POST', 'https://localhost:<https>/echo').trust(trusted).body('olá')
request = request.header('X-Name', 'Ana').header('accept', 'text/html')
println(request.send().body)
println(http.post('http://localhost:<http>/echo', '').body)
answer = http.request('DELETE', 'http://localhost:<http>/none').send()
println(answer.status, len(answer.body))
answer = http.request('HEAD', 'http://localhost:<http>/large').send()
println(answer.status, answer.header('content-length'), len(answer.body))
answer = http.get('http://localhost:<http>/nowhere')
println(answer.status, answer.ok(), answer.body)
println(http.encode('a b&c=olá/~x'))
";
    let expected = "200 true text/plain a, b\n[]\n\
        GET /echo?a=1 HTTP/1.1\nAccept: */*\nConnection: close\nUser-Agent: isimud\n\n\n\
        POST /echo HTTP/1.1\nConnection: close\nContent-Length: 4\nUser-Agent: isimud\n\
        X-Name: Ana\naccept: text/html\n\nolá\n\
        POST /echo HTTP/1.1\nAccept: */*\nConnection: close\nContent-Length: 0\n\
        User-Agent: isimud\n\n\n204 0\n200 1048576 0\n\
        404 false nothing here\na%20b%26c%3Dol%C3%A1%2F~x\n";
    assert_prints("http_high", high, expected);
    let medium = "levelDefine: medium
import std.http
import std.string
fn main() throws {
    let answer = http.get(\"http://localhost:<http>/chunks\")
    println(\"{answer.status} {answer.body}\")
}
";
    assert_prints("http_medium", medium, "200 olá, você\n");
    let low = "levelDefine: low
import std.http
import std.string
fn main() throws {
    let answer: http.Response = http.get(\"http://127.0.0.1:<http>/early\")
    println(\"{answer.status} {answer.body}\")
}
";
    assert_prints("http_low", low, "200 after\n");
}

#[test]
fn http_reads_bodies_of_every_kind() {
    let text = "levelDefine: high
import std.http
import std.io
trusted = io.read_file('<authority>')
fn get(url): return http.request('GET', url).trust(trusted).send().body
for start in ['http://localhost:<http>', 'https://localhost:<https>']:
    println(get(start + '/chunks'))
    println(get(start + '/until-the-end'))
    println(get(start + '/large') == '0123456789abcde\\n' * 65536)
    http.request('GET', start + '/bytes').trust(trusted).download('bytes')
    println(io.file_size('bytes'))
fn attempt(path):
    try: println(http.get('http://localhost:<http>' + path).body)
    except error: println(error)
for path in ['/short', '/bad-chunk', '/bytes', '/nonsense']: attempt(path)
try: http.download('http://localhost:<http>/nowhere', 'missing')
except error: println(error)
println(io.exists('missing'))
";
    let each = "olá, você\nno length\ntrue\n76800\n";
    let expected = format!(
        "{each}{each}the answer ended before all of it came\n\
         the answer has a part without a length\nthe bytes are not UTF-8 text\n\
         the other side does not speak HTTP\nthe answer has the status 404\nfalse\n"
    );
    assert_prints("http_bodies", text, &expected);
}

#[test]
fn http_follows_redirects_with_care() {
    let text = "levelDefine: high
import std.http
import std.io
trusted = io.read_file('<authority>')
base = 'http://localhost:<http>'
fn ask(method, path, body):
    request = http.request(method, base + path).body(body)
    println(request.header('Authorization', 'secret').header('X-Other', '1').send().body)
ask('POST', '/moved', 'text')
ask('POST', '/kept', 'text')
ask('GET', '/elsewhere', '')
fn attempt(url):
    try: println(http.request('GET', url).trust(trusted).send().body)
    except error: println(error)
attempt(base + '/round')
attempt('https://localhost:<https>/unsafe')
";
    let common = "Accept: */*\n";
    let expected = format!(
        "GET /echo?from=moved HTTP/1.1\n{common}Authorization: secret\nConnection: close\n\
         User-Agent: isimud\nX-Other: 1\n\n\n\
         POST /echo HTTP/1.1\n{common}Authorization: secret\nConnection: close\n\
         Content-Length: 4\nUser-Agent: isimud\nX-Other: 1\n\ntext\n\
         GET /echo HTTP/1.1\n{common}Connection: close\nUser-Agent: isimud\nX-Other: 1\n\n\n\
         the address led to others more than 10 times\n\
         the address leads from `https` to one that is not encrypted\n"
    );
    assert_prints("http_redirects", text, &expected);
}

#[test]
fn http_rejects_what_it_cannot_send() {
    let text = "levelDefine: high
import std.http
fn attempt(url, name='', value='', method='GET'):
    request = http.request(method, url)
    if name != '': request = request.header(name, value)
    try:
        request.send()
        println('sent')
    except error: println(error)
attempt('localhost/x')
attempt('ftp://localhost/x')
attempt('http://')
attempt('http://a:b@localhost/')
attempt('http://localhost:x/')
attempt('http://localhost:70000/')
attempt('http://localhost/a b')
attempt('http://localhost/a\\r\\nX: y')
attempt('http://localhost/olá')
attempt('http://localhost:<http>/', 'A', 'b\\r\\nC: d')
attempt('http://localhost:<http>/', 'A b', 'c')
attempt('http://localhost:<http>/', 'content-length', '5')
attempt('http://localhost:<http>/', '', '', 'GET /x')
";
    let address = "an address starts with `http://` or `https://`";
    let character = "an address has no spaces and only ASCII characters: write others with \
                     `http.encode`";
    let expected = format!(
        "{address}\n{address}\nthe address has no name of a computer\n\
         an address with a password in it is not supported\n\
         the port in the address is not a number\n\
         a port is a number from 1 to 65535, not 70000\n{character}\n{character}\n{character}\n\
         the header `A` has a line break in it\n`A b` is not the name of a header\n\
         `http` writes the header `content-length` itself\n`GET /x` is not a method\n"
    );
    assert_prints("http_rejects", text, &expected);
}

#[test]
fn bytes_become_text() {
    let text = "levelDefine: low
import std.string
fn main() throws {
    let word: string = string.from_bytes(b\"caf\\u{e9}\")
    println(word)
    println(string.length(word))
    var bad: [u8; 2] = [97, 255]
    try { unsafe { println(string.from_bytes(bad[..])) } } catch error { println(error) }
    unsafe { println(string.from_bytes(bad[..0]) == \"\") }
}
";
    assert_prints(
        "from_bytes",
        text,
        "café\n4\nthe bytes are not UTF-8 text\ntrue\n",
    );
}
