<!-- english: 3be24b14e3d6 -->

# Ejemplos

Programas completos, de la carpeta [`examples`](https://github.com/Vicente-PIlonetto/Aion-Lang/tree/main/examples) del repositorio. Descárgalo, inicia uno con `aion run examples/high/primes.aion` y cámbialo para ver qué pasa.

<!-- high -->

## Fibonacci

Una sucesión, unida en una línea de texto.

```aion from=examples/high/fibonacci.aion
```

```output
```

## Valores de cualquier tipo

Una struct, un enum y funciones que reciben tipos entre corchetes.

```aion from=examples/high/generics.aion
```

```output
```

## Figuras

Clases que se extienden unas a otras, detrás de una interfaz.

```aion from=examples/high/shapes.aion
```

```output
```

## Contenedores

Clases que reciben tipos y extienden otra, y un límite para lo que pueden hacer esos tipos.

```aion from=examples/high/containers.aion
```

```output
```

## JSON de cualquier struct

Una función escribe cualquier struct, pues recorre sus [campos](reflection.md). Su tabla de escapes se calcula [durante la compilación](constants.md).

```aion from=examples/algorithms/json.aion
```

```output
```

## Adivina el número

Un juego que lee del teclado y aguanta respuestas que no son números.

```aion from=examples/high/guess.aion
```

```input
```

```output
```

## Lista de tareas

Una lista de structs que cambian los comandos.

```aion from=examples/high/tasks.aion
```

```input
```

```output
```

## Cuenta palabras

Un mapa de cada palabra a las veces que aparece.

```aion from=examples/high/word_count.aion
```

```output
```

## Cuenta bancaria

Errores que dicen por qué se rechaza algo.

```aion from=examples/high/bank.aion
```

```output
```

## Cuentas bancarias con clases

Una clase abstracta con un constructor, campos privados y una fábrica, y dos tipos de cuenta que la extienden.

```aion from=examples/high/bank_accounts.aion
```

```output
```

## Existencias en una base de datos

Structs a partir de las filas de una consulta, y cambios que ocurren juntos o no ocurren.

```aion from=examples/high/inventory.aion
```

```output
```

## Informe de existencias

Lo que entró en un almacén y salió de él en un periodo, en la terminal y como un archivo CSV. La variable `STOCK_DB` elige la base de datos: SQLite, [Firebird](std-db-high.md#firebird), [PostgreSQL](std-db-high.md#postgresql) o [MySQL](std-db-high.md#mysql).

```aion from=examples/high/stock_report.aion
```

```output
```

## Módulos de Python

JSON leído a structs, y la media y la mediana de unas notas, con módulos que vienen con Python. Cómo funcionan está en [std.python](std-python-high.md).

```aion from=examples/high/python.aion
```

```output
```

## Módulos de JavaScript

Dinero escrito como lo hace la gente de un país, las partes de una dirección, y datos que ocupan menos, con lo que viene con Node. Cómo funciona está en [std.javascript](std-javascript-high.md).

```aion from=examples/high/javascript.aion
```

```output
Coffee $1,234.50
Rice $32.00
aion.dev 3
5000 true true
```

## Una ventana

Una lista de cosas por hacer, en una ventana que sigue los datos del programa. Su prueba la usa sin ventana, y esto es lo que escribe `aion test`. Cómo funciona está en [std.vytra](std-vytra-high.md).

```aion from=examples/high/window.aion test
```

```output
```

## Los tamaños de una carpeta

Una ventana que muestra lo que ocupa más espacio en una carpeta. Un [hilo](threads.md) lee los tamaños, y la ventana muestra cada uno cuando llega, con una barra y un botón para parar.

```aion from=examples/high/folder_sizes.aion test
```

```output
```

## El juego de la vida

Listas dentro de una lista, y funciones que trabajan con ellas.

```aion from=examples/high/life.aion
```

```output
```

## Números primos

Una función a la que se llama en un bucle.

```aion from=examples/high/primes.aion
```

```output
```

## Hilos

Varios hilos toman trabajo de un canal y comparten el mejor resultado hasta el momento.

```aion from=examples/high/threads.aion
```

```output
```

## Notas

Lee números hasta una línea vacía y añade su media a un archivo.

```aion from=examples/high/input.aion
```

```input
```

```output
```

## En resumen: hola

El programa más pequeño.

```aion from=examples/hello.aion
```

```output
```

## En resumen: expresiones

Cálculos y lo que va primero en ellos.

```aion from=examples/high/expressions.aion
```

```output
```

## En resumen: números

Tamaños de los números y cómo se convierten.

```aion from=examples/high/numbers.aion
```

```output
```

## En resumen: textos

Valores dentro de textos.

```aion from=examples/high/strings.aion
```

```output
```

## En resumen: funciones

Parámetros, resultados y funciones que se llaman a sí mismas.

```aion from=examples/high/functions.aion
```

```output
```

## En resumen: listas

Listas, y cómo recorrerlas.

```aion from=examples/high/lists.aion
```

```output
```

## En resumen: structs

Valores con partes que tienen nombre.

```aion from=examples/high/structs.aion
```

```output
```

## En resumen: enums

Valores que son una de varias cosas.

```aion from=examples/high/enums.aion
```

```output
```

## En resumen: errores

Errores que trata un programa.

```aion from=examples/high/errors.aion
```

```output
```

La carpeta también tiene un programa en [varios archivos](https://github.com/Vicente-PIlonetto/Aion-Lang/tree/main/examples/modules).

<!-- medium -->

## Ordena números

La ordenación por inserción, escrita entera.

```aion from=examples/medium/sort.aion
```

```output
```

## Calculadora

Calcula expresiones, hace `*` antes que `+` y dice qué hay de malo en las incorrectas.

```aion from=examples/medium/calculator.aion
```

```output
```

<!-- low -->

## Pila

Memoria que crece con `memory.resize`, y `defer` para devolverla.

```aion from=examples/low/stack.aion
```

```output
```

## Lista enlazada

Structs que llevan unas a otras mediante punteros.

```aion from=examples/low/linked_list.aion
```

```output
```

## Suma de comprobación

Recorre bytes con una view.

```aion from=examples/low/checksum.aion
```

```output
```

La carpeta también tiene [kernels pequeños](https://github.com/Vicente-PIlonetto/Aion-Lang/tree/main/examples/kernel) que funcionan [sin un sistema](kernels.md).
