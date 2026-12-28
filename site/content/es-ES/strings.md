<!-- english: b622f36edca1 -->

# Textos

<!-- high -->

Un texto está en UTF-8, entre comillas dobles. Pon cualquier expresión entre `{` y `}` para escribir su valor dentro.

<!-- medium low -->

Un texto está en UTF-8, entre comillas dobles. Pon cualquier expresión entre `{` y `}` para escribir su valor dentro. Para mostrar un texto, un archivo no necesita nada más. Para cualquier otro uso, como una variable que contiene uno, necesita `import std.string`.

<!-- high -->

```isimud
~ "Hello, {name}! Next year is {year + 1}." => "¡Hola, {name}! El año que viene es {year + 1}."
```

```output
¡Hola, Ana! El año que viene es 2027.
```

<!-- medium -->

```isimud
~ "Hello, {name}! Next year is {year + 1}." => "¡Hola, {name}! El año que viene es {year + 1}."
```

```output
¡Hola, Ana! El año que viene es 2027.
```

<!-- low -->

```isimud
~ "Hello, {name}! Next year is {year + 1}." => "¡Hola, {name}! El año que viene es {year + 1}."
```

```output
¡Hola, Ana! El año que viene es 2027.
```

<!-- medium low -->

Sin el import, el compilador dice qué falta:

<!-- medium -->

```isimud error
```

```output
```

<!-- low -->

```isimud error
```

```output
```

<!-- all -->

## Une y compara

`+` une dos textos, `+=` añade al final de uno, y `==` y `!=` los comparan:

<!-- high -->

```isimud
```

```output
```

<!-- medium -->

```isimud
```

```output
```

<!-- low -->

```isimud
```

```output
```

<!-- all -->

Solo se pueden unir textos con textos. Convierte otros valores en texto con `string(...)`, o ponlos entre llaves:

<!-- high -->

```isimud
```

```output
```

<!-- medium -->

```isimud
```

```output
```

<!-- low -->

```isimud
```

```output
```

<!-- all -->

## Caracteres especiales

| Escrito | Significa |
| --- | --- |
| `\n`, `\r`, `\t` | Salto de línea, retorno de carro, tabulación |
| `\"`, `\\` | Una comilla, una barra invertida |
| `\{`, `\}` | Una llave que no empieza ni termina un valor |
| `\0` | El carácter con código cero |
| `\u{1F980}` | Cualquier carácter Unicode, por su código |

<!-- high -->

```isimud
~ "A brace: \{ and a crab: \u{1F980}" => "Una llave: \{ y un cangrejo: \u{1F980}"
```

```output
Una llave: { y un cangrejo: 🦀
```

<!-- medium -->

```isimud
~ "A brace: \{ and a crab: \u{1F980}" => "Una llave: \{ y un cangrejo: \u{1F980}"
```

```output
Una llave: { y un cangrejo: 🦀
```

<!-- low -->

```isimud
~ "A brace: \{ and a crab: \u{1F980}" => "Una llave: \{ y un cangrejo: \u{1F980}"
```

```output
Una llave: { y un cangrejo: 🦀
```

<!-- all -->

<!-- medium low -->

## Un solo carácter

Un `char` es un carácter Unicode, entre comillas simples. Ocupa 4 bytes y ninguna memoria propia, así que es más ligero que un texto con un carácter. `text.chars()` da los de un texto, mientras que `for c in text` da una string por cada uno:

<!-- medium -->

```isimud
```

```output
```

`int(c)` es el número del carácter en Unicode, y `char(n)` es el carácter con ese número, que detiene el programa si no hay ninguno. Por eso `int('5')` es 53, mientras que `int("5")` es 5.

<!-- low -->

```isimud
```

```output
```

`c as u32` es el número del carácter en Unicode, y `n as char` es el carácter con ese número, que detiene el programa si no hay ninguno.

<!-- medium low -->

Los valores `char` se pueden comparar, ser las claves de un [mapa](maps.md) y los casos de un `match`. Los escapes de arriba también valen en ellos, como en `'\n'`, y una llave `{` no necesita ninguno.

<!-- all -->

## Memoria

No tienes que liberar los textos. Las variables que contienen el mismo texto lo comparten, y se libera cuando la última lo suelta. No hay recolector de basura.

Un texto nunca cambia en su sitio, por lo que tu programa puede ver. Después de `b = a`, añadir algo a `b` deja `a` como estaba.

## Busca, corta y cambia

<!-- high -->

[`std.string`](std-string.md) tiene funciones para eso:

<!-- medium low -->

[`std.string`](std-string.md) también tiene funciones para eso:

<!-- high -->

```isimud
```

```output
```

<!-- medium -->

```isimud
```

```output
```

<!-- low -->

```isimud
```

```output
```
