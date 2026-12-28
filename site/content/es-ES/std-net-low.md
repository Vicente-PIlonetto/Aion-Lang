<!-- english: 7be324065df1 -->

# std.net en el nivel bajo

Conecta programas con TCP, en el mismo equipo o por una red. Impórtala con `import std.net`. Tiene las mismas funciones en los niveles [alto](std-net-high.md) y [medio](std-net-medium.md).

| Función | Da | |
| --- | --- | --- |
| `net.connect(host, port)` | `Connection` | Conecta con un programa que espera conexiones. Puede seguir `seconds`, cuánto tiempo intentarlo, que es 30. El sistema puede tardar más en encontrar la dirección de un nombre |
| `net.connect_secure(host, port)` | `Connection` | Lo mismo con TLS, que [cifra](#encryption) lo que se envía |
| `net.listen(port)` | `Server` | Deja que otros se conecten. Puede seguir `host`, que es `127.0.0.1` |

| De una `Connection` | Da | |
| --- | --- | --- |
| `send(text)` |  | Envía un texto |
| `read_line()` | `string` | Espera una línea y la da sin su salto de línea |
| `read_all()` | `string` | Todo lo que llega hasta que termina el otro lado, hasta 64 MiB o el límite dado |
| `finish()` |  | Dice al otro lado que no llega nada más. No funciona con cifrado |
| `limit(seconds)` |  | Cuánto espera una llamada antes de fallar. 0 es sin fin, como al principio |
| `address()` | `string` | La dirección y el puerto del otro lado |
| `read(into)` | `i64` | Lee bytes en una [view](arrays.md#views), en el nivel bajo. 0 significa que el otro lado terminó |
| `write(bytes)` |  | Envía los bytes de una view, en el nivel bajo |
| `close()` |  | Termina la conexión |

| De un `Server` | Da | |
| --- | --- | --- |
| `accept()` | `Connection` | Espera la próxima conexión |
| `port()` | `i64` | Su puerto, que elige el sistema si era 0 |
| `address()` | `string` | Su dirección y su puerto |
| `close()` |  | Deja de esperar |

Todas menos `close` pueden fallar, lo que lanza un [error](errors.md): la función que las llama lleva `throws`, o lo trata con `try`. Un archivo que nombra el tipo `string` también necesita [`std.string`](std-string-low.md).

## Un servidor y un cliente

Aquí los dos están en un programa. El servidor se ejecuta en otro [hilo](threads.md), y cada lado cierra su extremo:

```isimud
~ "Hello, {name}!\n" => "¡Hola, {name}!\n"
```

```output
¡Hola, Ana!
```

## Varias a la vez

Un servidor que llama a `async` para cada conexión responde a todas a la vez. Las copias de una `Connection` son la misma conexión, así que un hilo puede leer mientras otro envía.

## Cifrado

`connect_secure` conecta con un servidor que espera TLS, como los de la web en el puerto 443, como en `net.connect_secure("example.com", 443)`. Así nadie en el camino puede leer ni cambiar lo que se envía.

El servidor tiene que mostrar un certificado que sea para este host, que siga siendo válido y que sea de una autoridad en la que confía el sistema. Si no, `connect_secure` falla, y nada desactiva esto. Para confiar en otra autoridad, como dentro de una empresa, da su certificado como texto después de los segundos: `net.connect_secure(host, port, 30.0, certificate)`.

El sistema se encarga del cifrado: Windows y macOS lo tienen, y Linux necesita OpenSSL, que casi todos tienen. Para páginas y archivos de la web, [`std.http`](std-http.md) hace todo esto.

## Seguridad

- Sin `connect_secure`, otros en el camino pueden leer y cambiar lo que se envía, así que no envíes contraseñas por una red.
- Un servidor solo acepta programas del mismo equipo, salvo que se le diga otra cosa: `net.listen(8000, "0.0.0.0")`.
- Pon un `limit` a las conexiones de otros, o una que no envía nada ocupa su hilo para siempre.
- Una línea tiene como mucho 1 MiB, para que nadie pueda llenar la memoria.

## Lo que todavía falta

Un servidor no puede cifrar, y no hay UDP. Cada conexión a la que se responde a la vez ocupa un hilo del sistema, lo que sirve para cientos y no para decenas de miles.
