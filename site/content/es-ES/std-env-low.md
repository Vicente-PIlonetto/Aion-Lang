<!-- english: a417db4bf31c -->

# std.env en el nivel bajo

Dice con qué se inició un programa y qué le cuenta el sistema. Impórtala con `import std.env`.

| Función | Da |
| --- | --- |
| [`env.args()`](std-env-low.md#args) | `list[string]` |
| [`env.get(name, otherwise)`](std-env-low.md#get) | `string` |
| [`env.has(name)`](std-env-low.md#get) | `bool` |
| [`env.set(name, value)`](std-env-low.md#set) |  |
| [`env.remove(name)`](std-env-low.md#set) |  |

Las funciones son las mismas en los niveles [alto](std-env-high.md) y [medio](std-env-medium.md).

## args

`list[string] env.args()` devuelve lo que se escribió después del nombre del programa, sin el propio nombre. Sus elementos son textos, así que un archivo que nombra su tipo también importa [`std.string`](std-string-low.md).

```isimud
~ "nobody" => "nadie"
~ "Hello, {name}!" => "¡Hola, {name}!"
```

```arguments
```

```output
¡Hola, Ana!
¡Hola, João Silva!
```

Un programa hecho con `isimud build` los recibe de la misma forma, como en `build/main Ana "João Silva"`.

- La lista está vacía si no hay ninguno. Comprueba su tamaño antes de tomar un elemento.
- Para obtener un número de uno, conviértelo: `env.args()[0].parse::<i32>()`. Eso puede fallar, como toda conversión de un texto.
- Un argumento que no es texto UTF-8, algo que permiten algunos sistemas, es un pánico.

## get

`env.get(name)` devuelve lo que contiene una variable del sistema, como `PATH`. Si no existe, devuelve el segundo argumento, o un texto vacío sin él. `env.has(name)` dice si existe.

```isimud
~ "blue" => "azul"
```

```output
azul
false
```

Una variable con un texto vacío existe: `has` da `true`, y `get`, el texto vacío.

## set

`env.set(name, value)` cambia una variable, y `env.remove(name)` la quita:

```isimud
~ "green" => "verde"
~ "blue" => "azul"
```

```output
verde
azul
```

- Esto vale para el propio programa y para los que [inicia](std-process-low.md) después. La terminal conserva las suyas.
- Un nombre vacío o que contiene un `=` es un [error](errors.md).
- En un programa con [hilos](threads.md), cambia las variables antes de que empiece el primer hilo. Las bibliotecas de C pueden leerlas en cualquier momento.
