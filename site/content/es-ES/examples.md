<!-- english: 3be24b14e3d6 -->

# Ejemplos

Programas completos, de la carpeta [`examples`](https://github.com/Vicente-PIlonetto/Isimud/tree/main/examples) del repositorio. Descárgalo, inicia uno con `isimud run examples/high/primes.imud` y cámbialo para ver qué pasa.

<!-- high -->

## Fibonacci

Una sucesión, unida en una línea de texto.

```isimud from=examples/high/fibonacci.imud
```

```output
```

## Valores de cualquier tipo

Una struct, un enum y funciones que reciben tipos entre corchetes.

```isimud from=examples/high/generics.imud
```

```output
```

## Figuras

Clases que se extienden unas a otras, detrás de una interfaz.

```isimud from=examples/high/shapes.imud
```

```output
```

## Contenedores

Clases que reciben tipos y extienden otra, y un límite para lo que pueden hacer esos tipos.

```isimud from=examples/high/containers.imud
```

```output
```

## JSON de cualquier struct

Una función escribe cualquier struct, pues recorre sus [campos](reflection.md). Su tabla de escapes se calcula [durante la compilación](constants.md).

```isimud from=examples/algorithms/json.imud
```

```output
```

## Adivina el número

Un juego que lee del teclado y aguanta respuestas que no son números.

```isimud from=examples/high/guess.imud
```

```input
```

```output
```

## Lista de tareas

Una lista de structs que cambian los comandos.

```isimud from=examples/high/tasks.imud
```

```input
```

```output
```

## Cuenta palabras

Un mapa de cada palabra a las veces que aparece.

```isimud from=examples/high/word_count.imud
```

```output
```

## Cuenta bancaria

Errores que dicen por qué se rechaza algo.

```isimud from=examples/high/bank.imud
```

```output
```

## Cuentas bancarias con clases

Una clase abstracta con un constructor, campos privados y una fábrica, y dos tipos de cuenta que la extienden.

```isimud from=examples/high/bank_accounts.imud
```

```output
```

## Existencias en una base de datos

Structs a partir de las filas de una consulta, y cambios que ocurren juntos o no ocurren.

```isimud from=examples/high/inventory.imud
```

```output
```

## Informe de existencias

Lo que entró en un almacén y salió de él en un periodo, en la terminal y como un archivo CSV. La variable `STOCK_DB` elige la base de datos: SQLite, [Firebird](std-db-high.md#firebird), [PostgreSQL](std-db-high.md#postgresql) o [MySQL](std-db-high.md#mysql).

```isimud from=examples/high/stock_report.imud
```

```output
```

## Módulos de Python

JSON leído a structs, y la media y la mediana de unas notas, con módulos que vienen con Python. Cómo funcionan está en [std.python](std-python-high.md).

```isimud from=examples/high/python.imud
```

```output
```

## Módulos de JavaScript

Dinero escrito como lo hace la gente de un país, las partes de una dirección, y datos que ocupan menos, con lo que viene con Node. Cómo funciona está en [std.javascript](std-javascript-high.md).

```isimud from=examples/high/javascript.imud
```

```output
Coffee $1,234.50
Rice $32.00
isimud.dev 3
5000 true true
```

## Una ventana

Una lista de cosas por hacer, en una ventana que sigue los datos del programa. Su prueba la usa sin ventana, y esto es lo que escribe `isimud test`. Cómo funciona está en [std.vytra](std-vytra-high.md).

```isimud from=examples/high/window.imud test
```

```output
```

## Los tamaños de una carpeta

Una ventana que muestra lo que ocupa más espacio en una carpeta. Un [hilo](threads.md) lee los tamaños, y la ventana muestra cada uno cuando llega, con una barra y un botón para parar.

```isimud from=examples/high/folder_sizes.imud test
```

```output
```

## El juego de la vida

Listas dentro de una lista, y funciones que trabajan con ellas.

```isimud from=examples/high/life.imud
```

```output
```

## Números primos

Una función a la que se llama en un bucle.

```isimud from=examples/high/primes.imud
```

```output
```

## Hilos

Varios hilos toman trabajo de un canal y comparten el mejor resultado hasta el momento.

```isimud from=examples/high/threads.imud
```

```output
```

## Notas

Lee números hasta una línea vacía y añade su media a un archivo.

```isimud from=examples/high/input.imud
```

```input
```

```output
```

## En resumen: hola

El programa más pequeño.

```isimud from=examples/hello.imud
```

```output
```

## En resumen: expresiones

Cálculos y lo que va primero en ellos.

```isimud from=examples/high/expressions.imud
```

```output
```

## En resumen: números

Tamaños de los números y cómo se convierten.

```isimud from=examples/high/numbers.imud
```

```output
```

## En resumen: textos

Valores dentro de textos.

```isimud from=examples/high/strings.imud
```

```output
```

## En resumen: funciones

Parámetros, resultados y funciones que se llaman a sí mismas.

```isimud from=examples/high/functions.imud
```

```output
```

## En resumen: listas

Listas, y cómo recorrerlas.

```isimud from=examples/high/lists.imud
```

```output
```

## En resumen: structs

Valores con partes que tienen nombre.

```isimud from=examples/high/structs.imud
```

```output
```

## En resumen: enums

Valores que son una de varias cosas.

```isimud from=examples/high/enums.imud
```

```output
```

## En resumen: errores

Errores que trata un programa.

```isimud from=examples/high/errors.imud
```

```output
```

La carpeta también tiene un programa en [varios archivos](https://github.com/Vicente-PIlonetto/Isimud/tree/main/examples/modules).

<!-- medium -->

## Ordena números

La ordenación por inserción, escrita entera.

```isimud from=examples/medium/sort.imud
```

```output
```

## Calculadora

Calcula expresiones, hace `*` antes que `+` y dice qué hay de malo en las incorrectas.

```isimud from=examples/medium/calculator.imud
```

```output
```

<!-- low -->

## Pila

Memoria que crece con `memory.resize`, y `defer` para devolverla.

```isimud from=examples/low/stack.imud
```

```output
```

## Lista enlazada

Structs que llevan unas a otras mediante punteros.

```isimud from=examples/low/linked_list.imud
```

```output
```

## Suma de comprobación

Recorre bytes con una view.

```isimud from=examples/low/checksum.imud
```

```output
```

La carpeta también tiene [kernels pequeños](https://github.com/Vicente-PIlonetto/Isimud/tree/main/examples/kernel) que funcionan [sin un sistema](kernels.md).
