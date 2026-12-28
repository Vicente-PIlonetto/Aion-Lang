# ADR 0055: Encrypted connections and `https`

Status: accepted

## Context

`std.net` sends everything as it is, and most servers of the web only answer over TLS. A mistake in cryptography
stays invisible until somebody uses it, so Isimud does not write its own.

## Decision

- `net.connect_secure` gives a `Connection` like any other, encrypted by what the system has:

  | System | With |
  | --- | --- |
  | Linux | OpenSSL 4, 3 or 1.1, loaded when a program first asks for it |
  | Windows | Schannel |
  | macOS | Secure Transport |

- Each one only turns bytes into others. The runtime sends and receives them itself, so limits, threads and closing work
  as they do without encryption.
- The certificate is always checked: who signed it, its dates, and whether it is for the host that was asked for. No
  option turns this off. A program that needs another authority, as in a company or a test, names it with its
  certificate, and then only that one counts.
- At least TLS 1.2.
- If the other side ends without the message of TLS that says so, reading fails, as something may be missing.
- `finish` is an error. Before TLS 1.3 the other side ends too, and Secure Transport cannot read after it.
- `std.http` is written in Isimud with the other modules. A request is a value, and each function gives a changed copy.
  An answer such as 404 is no error, as the program often wants to read it.
- Redirects are followed up to ten times, but never from `https` to `http`. Another server does not get
  `Authorization` or `Cookie`.

## Consequences

- Programs that do not encrypt depend on nothing new. On Linux, one that does fails with a message that names OpenSSL
  if there is none.
- Apple has marked Secure Transport as old. It knows TLS 1.2 and not 1.3. The newer interface does not work with the
  sockets of a program.
- Certificates that were revoked are not noticed.
- There are no encrypted servers yet, as they need a key and a certificate of their own.
- Each request opens a connection. HTTP/2, compressed bodies and proxies are left for later.
- The tests need Python 3 and the program `openssl`, which make certificates that are good, expired, for another name
  and from an unknown authority.
