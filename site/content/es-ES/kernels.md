<!-- english: 910d0f5f6e81 -->

# Sin un sistema

Un kernel, o un programa para una máquina pequeña, funciona sin un sistema operativo debajo. Los archivos de nivel bajo se pueden compilar para eso, en procesadores x86 y ARM de 64 bits.

## Compila

```sh
```

Esto escribe `build/kernel.elf`. Necesita `ld.lld`, que viene con LLVM. En macOS, instala LLVM o `lld`, pues las herramientas de Apple no lo tienen.

`aion check kernel.aion --target x86_64-none` informa de lo que usa un programa y ahí no existe:

| Existe | No existe |
| --- | --- |
| Enteros de hasta 64 bits, `bool`, punteros | `f32`, `f64`, `i128`, `u128` |
| Structs, enums, arrays, views, `b"text"` | Textos, listas, mapas |
| Funciones, `match`, bucles, `defer` | Errores, con `throw` y `try` |
| `copy`, `size_of` y el acceso volátil de [`std.memory`](std-memory-low.md) | Memoria que tomar, `std.io`, `print` |

Los desbordamientos, los índices, `null` y la división de enteros por cero se comprueban como siempre.

## Cómo empieza

No hay `main`. Cada máquina inicia un programa a su manera, así que un proyecto trae un archivo en ensamblador para eso y un script del enlazador que dice dónde va cada parte en la memoria. Nombra los dos en [`from`](c-and-rust.md#your-own-c-files):

```rust
```

La carpeta [`examples/kernel`](https://github.com/Vicente-PIlonetto/Aion-Lang/tree/main/examples/kernel) tiene un kernel pequeño para cada procesador, con estos archivos. Escriben en el puerto serie y apagan la máquina. Para iniciar uno en QEMU:

```sh
```

Para poner una función en una sección que nombra el script del enlazador, escríbela antes de `fn`, como en `extern "C" section ".text.boot" fn first()`.

## Pánicos

Un pánico llama a esta función, si el programa la tiene, y después detiene el procesador:

```rust
```

## Dispositivos

Muchos dispositivos tienen registros en direcciones fijas. [`memory.read_volatile` y `memory.write_volatile`](std-memory-low.md#volatile) los usan exactamente como está escrito. `asm` ejecuta instrucciones del procesador:

```rust
```

- Cada valor con nombre va al registro de ese nombre.
- `out` indica el registro del resultado, cuyo tipo va en `::<...>`.
- `changes: "rcx r11"` indica otros registros que cambian las instrucciones. Nombra ahí también un registro que recibe un valor y que las instrucciones cambian.
- `\n` separa instrucciones. En x86, `asm` usa la sintaxis de Intel, y los archivos en ensamblador, la de AT&T.

`asm` también funciona en programas con un sistema. El compilador no comprueba las instrucciones, así que de una incorrecta se informa sin su línea.

## Estado compartido

Las interrupciones y el resto de un kernel comparten [variables fuera de las funciones](pointers.md#variables-outside-functions). Lee una que cambia una interrupción con `memory.read_volatile(&ticks)`, o el compilador puede leerla una sola vez.

La recursión sin fin no se detecta sin un sistema. Deja una página en la que no se pueda escribir debajo de la pila, para encontrarla.
