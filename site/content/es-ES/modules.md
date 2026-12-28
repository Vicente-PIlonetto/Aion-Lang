<!-- english: fb50296a5167 -->

# Módulos

Cada archivo es un módulo, que se encuentra por su ruta. `import shapes` lee `shapes.imud` en la misma carpeta que el archivo principal, e `import app.math` lee `app/math.imud`.

<!-- high -->

```isimud file=main.imud
```

```isimud file=shapes.imud
~ "square" => "cuadrado"
```

```output
cuadrado: 16
```

<!-- medium -->

```isimud file=main.imud
~ "The side is {garden.side} and the area {shapes.area(garden)}" => "El lado es {garden.side} y el área es {shapes.area(garden)}"
```

```isimud file=shapes.imud
```

```output
El lado es 4 y el área es 36
```

<!-- low -->

```isimud file=main.imud
~ "The side is {garden.side} and the area {shapes.area(garden)}" => "El lado es {garden.side} y el área es {shapes.area(garden)}"
```

```isimud file=shapes.imud
```

```output
El lado es 4 y el área es 36
```

<!-- high -->

Los otros archivos solo ven lo que es `public`. Aquí, `main.imud` puede leer `garden.name`, pero no `garden.width`, y tiene que llamar a `square` para crear una `Shape`.

<!-- medium low -->

Los otros archivos solo ven lo que es `public`. Aquí, `main.imud` puede leer `garden.side`, pero no `garden.border`, y tiene que llamar a `square` para crear una `Shape`.

<!-- all -->

Sin `public`, todo es privado: funciones, structs, enums y campos. También puedes escribir `private`, que no cambia nada y muestra que es a propósito.

Los archivos de un programa pueden ser de distintos [niveles](levels.md#use-them-together).

## Tres formas de importar

| Escrito | Usado como |
| --- | --- |
| `import app.math` | `math.square(2)` |
| `import app.math as m` | `m.square(2)` |
| `import app.math.{square, half}` | `square(2)` |

Las llaves funcionan con funciones, structs y enums. Los imports van antes que todo lo demás en un archivo, después del namespace.

Un import vale solo para el archivo que lo escribe. Los archivos se pueden importar unos a otros, e importar un archivo no ejecuta nada.

## Programas en una carpeta más profunda

Las rutas parten de la carpeta del archivo principal. Si ese archivo está dentro de un paquete, dilo con un `namespace`, y las rutas parten de la carpeta que está encima del paquete:

<!-- high -->

```isimud file=src/app/main.imud
```

```isimud file=src/app/math.imud
```

```output
```

<!-- medium -->

```isimud file=src/app/main.imud
```

```isimud file=src/app/math.imud
```

```output
```

<!-- low -->

```isimud file=src/app/main.imud
```

```isimud file=src/app/math.imud
```

```output
```

<!-- all -->

El namespace tiene que coincidir con la ruta del archivo. Las mayúsculas y minúsculas cuentan, incluso en sistemas que no las distinguen.
