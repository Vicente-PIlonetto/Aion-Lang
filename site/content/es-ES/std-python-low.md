<!-- english: 532d09ae1240 -->

# std.python en el nivel bajo

Los módulos de Python se pueden usar desde Isimud. Basta con `import python.` antes del nombre del módulo, para los que vienen con Python y los que instalaste. Funciona igual en los niveles [alto](std-python-high.md) y [medio](std-python-medium.md).

Cualquier uso de Python puede fallar, así que la función que lo rodea tiene `throws`, o maneja el error con `try`. Un archivo que compara textos también necesita [`std.string`](std-string-low.md).

```isimud
```

```output
7.5
```

El primer uso inicia el Python de tu computadora, que tiene que ser el 3.8 o más nuevo. El programa lo busca en este orden:

1. El programa que está en la variable `ISIMUD_PYTHON`.
2. El `.venv` del proyecto en el que se ejecuta el programa.
3. El entorno virtual en uso, si `VIRTUAL_ENV` tiene uno.
4. `python3`, después `python`.

Un paquete como numpy se instala con [`isimud add python.numpy`](packages.md#packages-of-python-and-javascript) en un proyecto, o con `pip install numpy`, y entonces `import python.numpy as np` lo encuentra. Quien ejecuta el programa también necesita Python y el paquete. Los archivos como `prices.py` en la carpeta donde se ejecuta el programa también son módulos: `import python.prices`.

## Formas de importar

| Import | Después |
| --- | --- |
| `import python.math` | `math.sqrt(2)` |
| `import python.numpy as np` | `np.zeros(3)` |
| `import python.os.path` | `path.basename(name)` |
| `import python.decimal.{Decimal}` | `Decimal("1.10")` |

Si un módulo de Python y uno de Isimud tienen el mismo nombre, como `math`, dale otro nombre a uno de ellos con `as`. Una carpeta de tu proyecto llamada `python` va antes que todo esto.

## Valores de Python

Lo que Python da se queda en Python, y aquí su tipo es `python.Object`. Atributos, métodos, índices, operadores, comparaciones y `for` hacen lo que hacen allí. Los argumentos pueden tener nombres, escritos `nombre: valor`:

```isimud
```

```output
the 2
cat 2
{"cat": 2, "the": 2}
```

`len` también funciona. Otras, como `sum` y `sorted`, están en `import python.builtins`. Una comparación da otro valor de Python, que `if` y `while` entienden como Python: una lista vacía es falsa. `x == null` dice si es `None`.

## De Python a Isimud

Donde se conoce el tipo, un valor de Python se convierte en uno de Isimud: una variable con tipo, un argumento, un campo, o lo que devuelve una función.

```isimud
```

```output
[3, 1, 2] 4
```

| Tipo | A partir de |
| --- | --- |
| `i64` y los otros números enteros | Un `int` que quepa |
| `f64` | Un `float` o un `int` |
| `decimal` | Un `Decimal` o un `int` |
| `bool` | Un `bool` |
| `string`, `char` | Un `str`. Un `char` acepta uno con un solo carácter |
| `list[T]` | Lo que recorre `for`, menos un `str` |
| `map[string, T]` | Un `dict` |
| Una tupla | Una lista o tupla con la misma cantidad de valores |

Cualquier otro valor es un error, que `try` maneja: el texto `"12"` no se convierte solo en un número. `string(x)`, `i64(x)` y `f64(x)` lo convierten como lo haría Python.

## De Isimud a Python

Números, textos, `bool`, `null`, `decimal`, listas, mapas y tuplas pueden ser argumentos, con valores de Python entre ellos. Una lista o un mapa escritos en la llamada pueden mezclar tipos, como en `json.dumps([1, "two", null])`. Los structs, las clases y las funciones no pueden, y el compilador lo dice.

## Errores

Una excepción de Python es un [error](errors.md) con su nombre y su mensaje:

```isimud
~ "Not JSON" => "No es JSON"
```

```output
No es JSON
```

## Funciones de std.python

`import std.python` le da un nombre al tipo `python.Object` en el archivo, y estas funciones:

| Función | Da | |
| --- | --- | --- |
| `python.run(code)` |  | Ejecuta líneas de Python. Los nombres que definen se quedan |
| `python.evaluate(code)` | `python.Object` | El valor de una expresión, que ve esos nombres |
| `python.load(name)` | `python.Object` | Un módulo cuyo nombre solo se sabe cuando el programa se ejecuta |
| `python.version()` | `python.Object` | La versión en uso, como `3.14.2` |
| `python.traceback()` | `python.Object` | De dónde vino el último error, como lo escribe Python |

Nunca pongas texto de otras personas en `run`, `evaluate` o `load`: lo ejecutan con todos los derechos del programa. Pásalo como argumento de una función.

## Límites

- Python se ejecuta en un proceso propio, así que cada llamada tarda unas 10 millonésimas de segundo. Deja que una llamada haga el trabajo en una lista entera, en vez de una llamada por elemento.
- Los errores en los nombres de Python se encuentran cuando el programa se ejecuta, no cuando se compila.
- Los hilos comparten un solo Python, que responde a uno a la vez.
- Lo que da Python no se puede llamar donde se hace: ponlo en una variable antes de `f(3)`.
- Entre varios índices, ninguno puede ser una parte: escribe `m[i, j]`, y `m[builtins.slice(0, 2), 1]` con `import python.builtins`.
- Los programas sin sistema operativo no pueden usar Python.
