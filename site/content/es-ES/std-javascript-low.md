<!-- english: 50b1af4d3440 -->

# std.javascript en el nivel bajo

Los módulos de JavaScript y TypeScript se pueden usar en Isimud. Basta con `import javascript.` antes del nombre del módulo, para los que vienen con Node, los paquetes de npm que instalaste y tus propios archivos. Funciona igual en los niveles [alto](std-javascript-high.md) y [medio](std-javascript-medium.md).

Cualquier uso de JavaScript puede fallar, así que la función que lo rodea tiene `throws`, o trata el error con `try`. Un archivo que compara textos también necesita [`std.string`](std-string-low.md).

```isimud
```

```output
.png
```

El primer uso inicia el Node de tu ordenador, que tiene que ser el 20 o más nuevo: el programa que está en la variable `ISIMUD_NODE`, o si no `node`. Quien ejecuta el programa también necesita Node.

## Formas de importar

| Import | Después |
| --- | --- |
| `import javascript.path` | `path.join("a", "b")` |
| `import javascript.fs.promises` | `promises.readFile(name)`, del módulo `fs/promises` |
| `import javascript.lodash as _` | `_.chunk(items, 2)` |
| `import javascript.date_fns` | El paquete `date-fns`, ya que un nombre aquí no puede tener `-` |
| `import javascript.url.{URL}` | `URL("https://isimud.dev")` |
| `import javascript.Math` | `Math.sqrt(2)`, como todo lo que JavaScript tiene sin import |
| `import javascript.prices` | Lo que exporta el archivo `prices.js` o `prices.ts` |

Un nombre se busca entre los archivos de la carpeta donde se ejecuta el programa, después en los módulos de Node y los paquetes de `node_modules`, y por último en lo que existe sin import. Un paquete se instala ahí con [`isimud add javascript.lodash`](packages.md#packages-of-python-and-javascript) en un proyecto, o con `npm install lodash`. Para un nombre que no se puede escribir, como `@scope/name`, existe [`javascript.load`](#functions-of-std-javascript). Una carpeta de tu proyecto llamada `javascript` va antes que todo esto.

Si algo no está entre lo que exporta un módulo, se busca en lo que exporta por defecto. Llamar al módulo llama a eso.

## TypeScript

Los archivos que terminan en `.ts` también son módulos, con Node 22.18 o más nuevo. Node los ejecuta sin comprobar sus tipos, que es trabajo de `tsc`.

```isimud file=main.imud
```

```ts file=shop.ts
```

```output
Ana 10.0
```

## Valores de JavaScript

Lo que da JavaScript se queda allí, y aquí su tipo es `javascript.Object`. Atributos, métodos, índices, operadores y `for` hacen lo que hacen allí:

```isimud
```

```output
2
1
{
  "item": "pen",
  "sizes": [
    2,
    1
  ],
  "total": 10
}
```

- Las clases se llaman sin `new`, como en `Map()` o `Date(2027, 0, 1)`.
- Los argumentos con nombre se convierten en un objeto al final, que es como las funciones de JavaScript reciben opciones: `f(1, size: 2)` llama a `f(1, { size: 2 })`.
- `==` es el `===` de JavaScript. `x == null` también es verdadero para `undefined`.
- Por debajo de cero, el índice de una lista cuenta desde el final. En un `Map`, el índice es una clave.
- `in` busca un valor en una lista, un texto o un `Set`, y una clave en un `Map` o un objeto.
- `if` y `while` entienden los valores como JavaScript, así que una lista vacía es verdadera.
- `len` también funciona. Otras, como `sum` y `sorted`, están en [`std.javascript`](#functions-of-std-javascript).

## Promesas

`await` espera una promesa y da su resultado, en cualquier función:

```isimud
~ "Waiting" => "Esperando"
~ "Done" => "Listo"
```

```output
Esperando
Listo
```

JavaScript solo avanza mientras el programa espera algo de él. Un servidor escrito en JavaScript responde durante un `await`, y no mientras el programa hace otra cosa. Cuando el programa termina, antes se hace lo que a JavaScript le quede por hacer.

## De JavaScript a Isimud

Donde se conoce el tipo, un valor de JavaScript se convierte en uno de Isimud: una variable con tipo, un argumento, un campo, o lo que devuelve una función.

```isimud
```

```output
[3, 1, 2] 4
```

| Tipo | A partir de |
| --- | --- |
| `i64` y los otros números enteros | Un `number` sin fracción, o un `bigint`, que quepa |
| `f64` | Un `number` |
| `bool` | Un `boolean` |
| `string`, `char` | Una `string`. Un `char` recibe una con un solo carácter |
| `list[T]` | Un array, un `Set` o cualquier otra cosa que `for` recorre, menos un texto |
| `map[string, T]` | Un objeto o un `Map` |
| Una tupla | Un array con la misma cantidad de valores |

Cualquier otro valor es un error, que `try` trata: el texto `"12"` no se convierte en número por sí solo. `i64(x)` y `f64(x)` lo convierten, y `string(x)` escribe cualquier valor.

## De Isimud a JavaScript

Números, textos, `bool`, `null`, listas, mapas y tuplas pueden ser argumentos, con valores de JavaScript entre ellos. Un mapa cuyas claves son textos se convierte en un objeto, y cualquier otro en un `Map`. Un número entero que un `number` no guarda con exactitud, por encima de 9007199254740991, se convierte en un `bigint`.

Structs, clases, funciones y `decimal` no pueden, y el compilador lo dice. Para una función que llama JavaScript, escríbela en un archivo de JavaScript, o con `javascript.evaluate("(x) => x * 2")`.

## Errores

Una excepción de JavaScript es un [error](errors.md) con su nombre y su mensaje:

```isimud
~ "Not JSON" => "No es JSON"
```

```output
No es JSON
```

## Funciones de std.javascript

`import std.javascript` da un nombre al tipo `javascript.Object` en el archivo, y estas funciones:

| Función | Da | |
| --- | --- | --- |
| `javascript.run(code)` |  | Ejecuta líneas de JavaScript. Los nombres que definen se quedan |
| `javascript.evaluate(code)` | `javascript.Object` | El valor de una expresión, que ve esos nombres |
| `javascript.load(name)` | `javascript.Object` | Un módulo por su nombre en JavaScript, como `node:path` o `@scope/name` |
| `javascript.version()` | `javascript.Object` | La versión de Node en uso, como `24.11.0` |
| `javascript.traceback()` | `javascript.Object` | De dónde vino el último error, como lo escribe JavaScript |

Estas hacen lo que el nivel alto escribe de otra forma:

| Función | Da |
| --- | --- |
| `sum(x)`, `max(x)`, `min(x)`, `sorted(x)`, `reversed(x)`, `to_list(x)` | La suma de una lista, sus extremos, o una lista nueva |
| `enumerate(x)`, `zip(x, y)` | Pares, para un `for` |
| `abs(x)`, `round(x, digits)`, `floor_divide(x, y)`, `power(x, y)` | Números |
| `chr(x)`, `ord(x)` | Un carácter por su número, y al revés |
| `has(x, item)` | Si algo está en una lista, un texto, un `Set`, un `Map` o un objeto |
| `part(x, start, end, step)` | Un valor cada `step`. Los extremos pueden ser `null` |

Nunca pongas texto de otras personas en `run`, `evaluate` o `load`: lo ejecutan con todos los derechos del programa. Pásalo como argumento de una función.

## Límites

- Node se ejecuta en un proceso propio, así que cada llamada tarda unas 10 millonésimas de segundo. Deja que una llamada haga el trabajo en una lista entera, en lugar de una llamada por elemento.
- Los errores en los nombres de JavaScript se encuentran cuando el programa se ejecuta, no cuando se compila. Los tipos de TypeScript no se conocen aquí.
- Los hilos comparten un solo JavaScript, que responde a uno cada vez, también durante un `await`.
- Lo que da JavaScript no se puede llamar donde se hace: ponlo en una variable antes de `f(3)`.
- Los programas sin sistema operativo no pueden usar JavaScript.
