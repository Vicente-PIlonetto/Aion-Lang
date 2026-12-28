<!-- english: a49433870936 -->

# C y Rust

Un programa puede llamar a funciones de C, y de cualquier lenguaje que pueda hacer funciones para C, como Rust. C también puede llamar a funciones de Isimud. Solo los archivos de nivel bajo pueden hacerlo. Los otros niveles llaman a una función de nivel bajo que lo hace.

## Llama a C

Un bloque `extern "C"` declara funciones escritas en C. Estas son de la biblioteca de C, que todo programa ya tiene:

```isimud
```

```output
```

- Las llamadas necesitan [`unsafe`](pointers.md#unsafe). El compilador se fía de la declaración, y una incorrecta rompe el programa.
- Los textos de C terminan con un byte `0`, así que escribe `\0` al final de los bytes.
- `...` como último parámetro acepta cualquier cantidad de valores, como en `fn i32 printf(format: *u8, ...)`.

## Tus propios archivos C

`from` indica qué contiene las funciones. Un archivo C se compila junto con el programa:

```isimud file=main.imud
```

```c file=shapes.c
```

```output
```

`from` recibe uno o más nombres, separados por comas:

| Nombre | Qué es |
| --- | --- |
| `"shapes.c"` | Un archivo C, que se compila con el programa |
| `"libshapes.a"`, `"shapes.lib"`, `"shapes.o"` | Código ya compilado |
| `"libshapes.so"`, `"libshapes.dylib"` | Una biblioteca compartida |
| `"m"`, `"sqlite3"` | Una biblioteca instalada en el sistema |

Las rutas parten de la carpeta del archivo de Isimud. Un proyecto también puede enumerar sus archivos C [en `isimud.toml`](packages.md#c-of-a-project), y entonces `from` no hace falta.

## Tipos

| Isimud | C |
| --- | --- |
| `i8`, `i16`, `i32`, `i64` | `int8_t`, `int16_t`, `int32_t`, `int64_t` |
| `u8`, `u16`, `u32`, `u64` | `uint8_t`, `uint16_t`, `uint32_t`, `uint64_t` |
| `f32`, `f64` | `float`, `double` |
| `bool` | `bool` |
| `*T` | `T *` |
| `fn i32(i32)` | `int32_t (*)(int32_t)` |

Nada más puede ser un parámetro o un resultado. Pasa una struct o un array con un puntero. Una struct tiene la misma disposición en memoria que una de C con los mismos campos en el mismo orden. Para una view, pasa `view as *u8` y su tamaño.

Quien toma la memoria la devuelve. La memoria que C tomó con `malloc` se devuelve con su `free`, y no con [`std.memory`](std-memory-low.md).

## Declaraciones a partir de una cabecera

`isimud bind` lee una cabecera de C y escribe en Isimud sus funciones, structs, enums y constantes:

```bash
isimud bind shapes.h --from shapes.c -o shapes.imud
```

`--from` es lo que va después de [`from`](#your-own-c-files). Sin `-o`, el texto solo se muestra.

El programa `main.imud` importa el `shapes.imud` que hace a partir de este `shapes.h`:

```isimud file=main.imud
```

```isimud file=shapes.imud
```

```c file=shapes.h
```

```c file=shapes.c
```

```output
```

- La cabecera puede ser un archivo, o una que clang encuentra por su nombre. Las opciones para clang van al final, como en `isimud bind shapes.h -- -Iinclude -DSHAPES_3D`.
- Una cabecera tuya viene con las otras que incluye, pero sin las del sistema.
- Un `#define` con un número es una constante. Uno con un texto es una función que devuelve sus bytes, con el `0` al final: `NAME() as *u8`.
- Un nombre que Isimud usa recibe un `_`: un campo `type` pasa a ser `type_`.
- Lo que no se puede usar queda en una lista al final del archivo, con el motivo, como las funciones que reciben un struct sin un puntero. Las uniones, y los structs con campos de algunos bits, solo tienen punteros.

Los tamaños son los de tu sistema, y una cabecera puede ser distinta en otro. Ejecútalo de nuevo allí, o cuando cambie la cabecera. Un archivo que no hizo `isimud bind` nunca se sobrescribe.

## Funciones a las que llama C

`extern "C"` antes de `fn` crea una función que se llama como en C. `&name` es un puntero a ella, que C puede guardar y llamar:

```isimud
```

```output
```

Un programa también puede llamar mediante un puntero así, en un bloque `unsafe`. Puede ser `null`, y llamarlo entonces detiene el programa.

Estas funciones no pueden llevar `throws`, pues un error no puede atravesar C. Trátalo dentro y devuelve un número que diga qué pasó. Un pánico termina el programa como siempre.

## Una biblioteca para otros programas

Con `public`, C también encuentra la función por su nombre:

```isimud file=shapes.imud
```

```output
```

`isimud build shapes.imud --shared` crea una biblioteca compartida con estas funciones: `libshapes.so` en Linux, `libshapes.dylib` en macOS y `shapes.dll` en Windows. El archivo no necesita un `main` para eso. Decláralas en C con los tipos de la tabla, como en `double area(double, double);`.

## Llama a Rust

Rust puede generar una biblioteca con funciones para C. En `Cargo.toml`, pide una estática:

```toml
```

Marca cada función, para que conserve su nombre y se llame como en C:

```rust
```

Después de `cargo build --release`, indica el archivo generado:

```rust
```

En Windows, Rust llama al archivo `shapes.lib`, y Isimud lo encuentra por el mismo nombre. Un archivo suelto no ejecuta Cargo, así que genera la biblioteca de nuevo después de cambiarla. En un proyecto, [Isimud ejecuta Cargo](packages.md#rust-of-a-project) por ti.

## Úsalo desde otros niveles

Pon las declaraciones en un archivo de nivel bajo, con una función que haga la parte insegura. Cualquier archivo puede importarla:

```isimud file=main.imud
```

```isimud file=native.imud
```

```output
```
