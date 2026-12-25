<!-- english: fa6c92d743ee -->

# Textos

<!-- high -->

Un texto está en UTF-8, entre comillas dobles. Pon cualquier expresión entre `{` y `}` para escribir su valor dentro.

<!-- medium low -->

Un texto está en UTF-8, entre comillas dobles. Pon cualquier expresión entre `{` y `}` para escribir su valor dentro. Para mostrar un texto, un archivo no necesita nada más. Para cualquier otro uso, como una variable que contiene uno, necesita `import std.string`.

<!-- high -->

```aion
~ "Hello, {name}! Next year is {year + 1}." => "¡Hola, {name}! El año que viene es {year + 1}."
```

```output
¡Hola, Ana! El año que viene es 2027.
```

<!-- medium -->

```aion
~ "Hello, {name}! Next year is {year + 1}." => "¡Hola, {name}! El año que viene es {year + 1}."
```

```output
¡Hola, Ana! El año que viene es 2027.
```

<!-- low -->

```aion
~ "Hello, {name}! Next year is {year + 1}." => "¡Hola, {name}! El año que viene es {year + 1}."
```

```output
¡Hola, Ana! El año que viene es 2027.
```

<!-- medium low -->

Sin el import, el compilador dice qué falta:

<!-- medium -->

```aion error
```

```output
```

<!-- low -->

```aion error
```

```output
```

<!-- all -->

## Une y compara

`+` une dos textos, `+=` añade al final de uno, y `==` y `!=` los comparan:

<!-- high -->

```aion
```

```output
```

<!-- medium -->

```aion
```

```output
```

<!-- low -->

```aion
```

```output
```

<!-- all -->

Solo se pueden unir textos con textos. Convierte otros valores en texto con `string(...)`, o ponlos entre llaves:

<!-- high -->

```aion
```

```output
```

<!-- medium -->

```aion
```

```output
```

<!-- low -->

```aion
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

```aion
~ "A brace: \{ and a crab: \u{1F980}" => "Una llave: \{ y un cangrejo: \u{1F980}"
```

```output
Una llave: { y un cangrejo: 🦀
```

<!-- medium -->

```aion
~ "A brace: \{ and a crab: \u{1F980}" => "Una llave: \{ y un cangrejo: \u{1F980}"
```

```output
Una llave: { y un cangrejo: 🦀
```

<!-- low -->

```aion
~ "A brace: \{ and a crab: \u{1F980}" => "Una llave: \{ y un cangrejo: \u{1F980}"
```

```output
Una llave: { y un cangrejo: 🦀
```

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

```aion
```

```output
```

<!-- medium -->

```aion
```

```output
```

<!-- low -->

```aion
```

```output
```
