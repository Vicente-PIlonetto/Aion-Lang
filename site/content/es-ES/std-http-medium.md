<!-- english: 1d7567423f44 -->

# std.http en el nivel medio

Pide páginas y archivos a servidores de la web, por `http` y `https`. Impórtala con `import std.http`. Tiene las mismas funciones en los niveles [alto](std-http-high.md) y [bajo](std-http-low.md).

| Función | Da | |
| --- | --- | --- |
| `http.get(url)` | `Response` | Lo que hay en una dirección |
| `http.post(url, body)` | `Response` | Envía un texto a una dirección |
| `http.download(url, path)` | `Response` | Escribe en un archivo lo que hay en una dirección |
| `http.request(method, url)` | `Request` | Empieza una petición que se puede cambiar antes de enviarla |
| `http.encode(text)` | `string` | El texto como parte de una dirección, como `a%20b` para `a b` |

| De un `Response` | Da | |
| --- | --- | --- |
| `status` | `int` | 200 si todo está bien, 404 si no hay nada en la dirección |
| `body` | `string` | El texto que llegó |
| `ok()` | `bool` | Si el estado va de 200 a 299 |
| `header(name)` | `string` | El valor de una cabecera, o un texto vacío. Las mayúsculas y minúsculas son iguales |

| De un `Request` | Da | |
| --- | --- | --- |
| `header(name, value)` | `Request` | Lo mismo con una cabecera más |
| `body(text)` | `Request` | Lo mismo con un texto que enviar |
| `limit(seconds)` | `Request` | Lo mismo con otro tiempo de espera al servidor, que es de 30 segundos cada vez |
| `trust(certificates)` | `Request` | Lo mismo con otras [autoridades](std-net.md#encryption) en las que confiar, como texto |
| `send()` | `Response` | La envía y espera la respuesta |
| `download(path)` | `Response` | Lo mismo, y escribe el cuerpo en un archivo |

`get`, `post`, `send` y `download` pueden fallar, lo que lanza un [error](errors.md): la función que las llama lleva `throws`, o lo trata con `try`. Un archivo que nombra el tipo `string` también necesita [`std.string`](std-string-medium.md).

## Pide una página

Este programa tiene un pequeño servidor propio, para funcionar sin internet. Con `http.get("https://example.com")` se la pediría a uno de verdad:

```isimud
~ "You asked: {first}" => "Pediste: {first}"
```

```output
200 true
Pediste: GET /news HTTP/1.1
```

Un estado como 404 no es un error, pues su página también puede importar. Mira `ok()` o `status` antes de usar el cuerpo.

## Cambia la petición

Cada función de una petición da una nueva, así que pueden ir una detrás de otra:

```isimud
~ "You asked: {first}" => "Pediste: {first}"
```

```output
Pediste: DELETE /songs/ol%C3%A1%20mundo HTTP/1.1
```

Una dirección solo tiene caracteres ASCII y ningún espacio. `http.encode` escribe los demás con `%`.

## Archivos

`get` guarda el cuerpo en la memoria como texto, hasta 64 MiB. `download` lo escribe en un archivo, que puede tener cualquier tamaño y no tiene que ser texto:

```isimud
~ "You asked: {first}" => "Pediste: {first}"
```

```output
Pediste: GET /song HTTP/1.1
```

Falla si el estado no dice que todo está bien. El archivo tiene otro nombre, con `.part` al final, hasta que ha llegado entero.

## Seguridad

- Con `https`, el servidor tiene que demostrar quién es con un [certificado](std-net.md#encryption). Nada desactiva esto. Con `http`, otros en el camino pueden leerlo y cambiarlo todo.
- Una respuesta puede llevar a otra dirección, y `http` sigue hasta 10 de ellas. Nunca pasa de `https` a `http`, y no da a otro servidor las cabeceras `Authorization` y `Cookie`.
- Una cabecera que contiene un salto de línea es un error, así que un texto de un usuario no puede añadir otras.

## Lo que todavía falta

Cada petición abre su propia conexión. No hay HTTP/2, ni cuerpos comprimidos, ni proxy, y el módulo solo hace peticiones: para un servidor, lee las líneas de una [conexión](std-net.md) como arriba.
