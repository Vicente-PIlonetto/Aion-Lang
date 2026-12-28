<!-- english: 8e38183b82ed -->

# Un primer programa

Crea un archivo llamado `hello.imud`:

<!-- high -->

```isimud
~ "Hello, Isimud!" => "¡Hola, Isimud!"
```

```output
¡Hola, Isimud!
```

<!-- medium -->

```isimud
~ "Hello, Isimud!" => "¡Hola, Isimud!"
```

```output
¡Hola, Isimud!
```

<!-- low -->

```isimud
~ "Hello, Isimud!" => "¡Hola, Isimud!"
```

```output
¡Hola, Isimud!
```

<!-- all -->

Ejecútalo:

```bash
```

Para algo más grande, `isimud new` crea una carpeta con todo lo que necesita un [proyecto](command-line.md#projects).

<!-- high -->

Las instrucciones de un archivo se ejecutan de arriba abajo. `println` escribe un valor y termina la línea. `print` hace lo mismo sin terminarla.

<!-- medium low -->

La primera línea elige el [nivel](levels.md) del archivo. El programa empieza en `main`, y todo lo demás también va dentro de funciones. `println` escribe un valor y termina la línea. `print` hace lo mismo sin terminarla.

<!-- all -->

## Algo con más contenido

Este programa cuenta los números primos hasta 30:

<!-- high -->

```isimud
~ "Found {count} primes" => "{count} números primos"
```

```output
10 números primos
```

<!-- medium -->

```isimud
~ "Found {count} primes" => "{count} números primos"
```

```output
10 números primos
```

<!-- low -->

```isimud
~ "Found {count} primes" => "{count} números primos"
```

```output
10 números primos
```

<!-- all -->

Algunas cosas en las que fijarse:

<!-- high -->

- Una línea que termina con `:` empieza un bloque, y las líneas del bloque tienen más sangría.
- `count = 0` crea una variable. No hace falta declararla.

<!-- medium low -->

- Un bloque va entre `{` y `}`. La sangría es solo para quien lo lee.

<!-- medium -->

- `var` declara una variable que puede cambiar, y `let`, una que no.

<!-- low -->

- `var` declara una variable que puede cambiar, y `let`, una que no. Las dos llevan su tipo escrito.
- `i32` es un número entero de 32 bits. Los números de este nivel siempre dicen su tamaño.

<!-- medium -->

- Los parámetros llevan el tipo después del nombre, como las variables, y las funciones, antes: `fn bool is_prime(n: int)`.

<!-- low -->

- Los parámetros llevan el tipo después del nombre, como las variables, y las funciones, antes: `fn bool is_prime(n: i32)`.

<!-- all -->

- `2..=30` incluye el 30. Escrito `2..30`, se detendría en el 29.
- `"{count} números primos"` pone un valor dentro de un texto.
- `is_prime` se puede usar antes de la línea que la declara.

## Guarda el ejecutable

`isimud run` compila y ejecuta de una vez. Para conservar el resultado, compílalo:

```bash
```

El archivo en `build` es un ejecutable nativo. Funciona sin tener Isimud instalado.

Después de las primeras páginas sobre el lenguaje, prueba las [actividades](practice-basics.md) o lee algunos [programas completos](examples.md).
