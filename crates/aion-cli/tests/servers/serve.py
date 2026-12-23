"""Servers for the tests of `std.net` and `std.http`, with certificates made on the spot.

Usage: serve.py FOLDER. Writes the certificate of the authority to FOLDER/authority.pem, and then
a line with the name and port of each server. Ends with its input.
"""

import datetime
import os
import pathlib
import shutil
import socket
import ssl
import subprocess
import sys
import threading
import time

folder = pathlib.Path(sys.argv[1])
folder.mkdir(parents=True, exist_ok=True)

CONFIG = """[req]
distinguished_name = name
prompt = no
[name]
CN = {name}
[authority]
basicConstraints = critical, CA:TRUE
keyUsage = critical, keyCertSign, cRLSign
subjectKeyIdentifier = hash
[server]
basicConstraints = CA:FALSE
keyUsage = critical, digitalSignature, keyEncipherment
extendedKeyUsage = serverAuth
subjectKeyIdentifier = hash
authorityKeyIdentifier = keyid
subjectAltName = {names}
[ca]
default_ca = this
[this]
database = {name}.index
new_certs_dir = .
serial = {name}.serial
default_md = sha256
policy = any
unique_subject = no
[any]
commonName = supplied
"""


def openssl(*args):
    done = subprocess.run(["openssl", *args], cwd=folder, capture_output=True, text=True)
    if done.returncode != 0:
        sys.exit(f"openssl {' '.join(args)}\n{done.stderr}")


def certificate(name, names, signer, start=-1, end=90):
    """Makes `name.key` and `name.pem`, valid between two days from now."""
    (folder / f"{name}.cnf").write_text(CONFIG.format(name=name, names=names))
    (folder / f"{name}.index").write_text("")
    (folder / f"{name}.serial").write_text(f"{int.from_bytes(os.urandom(6), 'big') | 1 << 47:012X}\n")
    openssl("req", "-new", "-newkey", "rsa:2048", "-nodes", "-config", f"{name}.cnf",
            "-keyout", f"{name}.key", "-out", f"{name}.csr")
    now = datetime.datetime.now(datetime.timezone.utc)
    days = [(now + datetime.timedelta(days=day)).strftime("%Y%m%d%H%M%SZ") for day in (start, end)]
    who = ["-selfsign", "-keyfile", f"{name}.key"]
    if signer != name:
        who = ["-cert", f"{signer}.pem", "-keyfile", f"{signer}.key"]
    openssl("ca", "-batch", "-notext", "-config", f"{name}.cnf", *who, "-in", f"{name}.csr",
            "-out", f"{name}.pem", "-startdate", days[0], "-enddate", days[1],
            "-extensions", "authority" if signer == name else "server")


HERE = "DNS:localhost, IP:127.0.0.1"
certificate("authority", HERE, "authority")
certificate("unknown", HERE, "unknown")
certificate("good", HERE, "authority")
certificate("expired", HERE, "authority", -30, -2)
certificate("other", "DNS:example.com", "authority")
certificate("stranger", HERE, "unknown")


def read_request(client):
    """The first line, the headers and the body of a request."""
    data = b""
    while b"\r\n\r\n" not in data:
        more = client.recv(4096)
        if not more:
            return None
        data += more
    head, body = data.split(b"\r\n\r\n", 1)
    first, *lines = head.decode().split("\r\n")
    headers = dict(line.lower().split(": ", 1) for line in lines)
    while len(body) < int(headers.get("content-length", 0)):
        body += client.recv(4096)
    return first, lines, body


def answer(status, body=b"", *headers):
    lines = [f"HTTP/1.1 {status}", f"Content-Length: {len(body)}", *headers]
    return "\r\n".join(lines).encode() + b"\r\n\r\n" + body


def reply(port, first, lines, body):
    method, path, _ = first.split(" ")
    if path.startswith("/echo"):
        shown = sorted(line for line in lines if not line.startswith("Host"))
        text = "\n".join([first, *shown, "", ""]).encode() + body
        return answer("200 OK", text, "Content-Type: text/plain", "X-Two: a", "X-Two: b")
    if path == "/chunks":
        word = "olá, você".encode()
        chunks = [word[:3], word[3:]]
        chunks = [f"{len(chunk):x};note=1\r\n".encode() + chunk + b"\r\n" for chunk in chunks]
        head = b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n"
        return head + b"".join(chunks) + b"0\r\nLast: yes\r\n\r\n"
    if path == "/until-the-end":
        return b"HTTP/1.0 200 OK\r\n\r\nno length"
    if path == "/early":
        return b"HTTP/1.1 103 Early Hints\r\nLink: x\r\n\r\n" + answer("200 OK", b"after")
    if path == "/short":
        return b"HTTP/1.1 200 OK\r\nContent-Length: 50\r\n\r\ncut"
    if path == "/bad-chunk":
        return b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n-5\r\nabc\r\n"
    if path == "/bytes":
        return answer("200 OK", bytes(range(256)) * 300)
    if path == "/large":
        return answer("200 OK", b"0123456789abcde\n" * 65536)
    if path == "/moved":
        return answer("302 Found", b"", "Location: echo?from=moved")
    if path == "/kept":
        return answer("307 Temporary Redirect", b"", "Location: /echo")
    if path == "/round":
        return answer("302 Found", b"", "Location: /round")
    if path == "/elsewhere":
        return answer("302 Found", b"", f"Location: http://127.0.0.1:{port}/echo")
    if path == "/unsafe":
        return answer("302 Found", b"", f"Location: http://localhost:{port}/echo")
    if path == "/none":
        return b"HTTP/1.1 204 No Content\r\n\r\n"
    if path == "/nonsense":
        return b"hello\r\n\r\n"
    return answer("404 Not Found", b"nothing here")


def serve_http(client, port):
    request = read_request(client)
    if request is None:
        return
    data = reply(port, *request)
    if request[0].startswith("HEAD"):
        data = data.split(b"\r\n\r\n")[0] + b"\r\n\r\n"
    client.sendall(data)


def serve_echo(client, port):
    """Sends back each line, in capitals."""
    with client.makefile("rwb") as lines:
        for line in lines:
            lines.write(line.upper())
            lines.flush()


def serve_cut(client, port):
    """Ends without a word, as somebody on the way could."""
    client.sendall(b"part of it")
    socket.close(client.detach())


def serve_silence(client, port):
    time.sleep(5)


def start(name, serve, cert=None, version=None):
    listening = socket.create_server(("127.0.0.1", 0), backlog=50)
    port = listening.getsockname()[1]
    context = None
    if cert:
        context = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
        context.load_cert_chain(folder / f"{cert}.pem", folder / f"{cert}.key")
        if version:
            context.minimum_version = context.maximum_version = version

    def one(client):
        try:
            if context:
                client = context.wrap_socket(client, server_side=True)
            serve(client, port)
            if context and client.fileno() >= 0:
                client = client.unwrap()
        except OSError:
            pass
        finally:
            client.close()

    def loop():
        while True:
            client, _ = listening.accept()
            client.setsockopt(socket.IPPROTO_TCP, socket.TCP_NODELAY, 1)
            threading.Thread(target=one, args=(client,), daemon=True).start()

    threading.Thread(target=loop, daemon=True).start()
    print(name, port, flush=True)


start("http", serve_http)
start("https", serve_http, "good")
start("echo", serve_echo, "good")
start("older", serve_echo, "good", ssl.TLSVersion.TLSv1_2)
start("expired", serve_echo, "expired")
start("other", serve_echo, "other")
start("stranger", serve_echo, "stranger")
start("cut", serve_cut, "good")
start("silent", serve_silence)
print("ready", flush=True)
sys.stdin.read()
shutil.rmtree(folder, ignore_errors=True)
