<!-- english: 74d2862e84c9 -->

# Extiende una clase

Una clase puede partir de otra. Recibe los campos y métodos de esa clase, añade los suyos y puede reemplazar métodos:

<!-- high -->

```isimud
~ "{self.name} says {self.sound()}" => "{self.name} dice {self.sound()}"
~ "woof" => "guau"
~ "meow" => "miau"
~ "It" => "Eso"
```

```output
Rex dice guau
Tom dice miau
Eso dice ...
```

<!-- medium -->

```isimud
~ "{self.name} says {self.sound()}" => "{self.name} dice {self.sound()}"
~ "woof" => "guau"
~ "meow" => "miau"
~ "It" => "Eso"
```

```output
Rex dice guau
Tom dice miau
Eso dice ...
```

<!-- low -->

```isimud
~ "{self.sides()} sides" => "{self.sides()} lados"
```

```output
3 lados
4 lados
0 lados
```

<!-- all -->

El método que se ejecuta es el del objeto, sea cual sea el tipo de la variable. Una clase extiende como mucho una.

## Usa lo que ya había con super

Un método que reemplaza a otro todavía puede llamarlo. Un `init` llama al de la clase que extiende, que da valor a los campos que vienen de ella:

<!-- high -->

```isimud
~ ", from " => ", de "
~ "the art school" => "escuela de arte"
```

```output
Bia, de escuela de arte
```

<!-- medium -->

```isimud
~ ", from " => ", de "
~ "the art school" => "escuela de arte"
```

```output
Bia, de escuela de arte
```

<!-- low -->

```isimud
```

```output
```

<!-- all -->

## Deja un método a las demás

Una clase `abstract` no puede crear objetos por sí sola. Sus métodos `abstract` no tienen cuerpo, y toda clase que la extiende tiene que escribirlos:

<!-- high -->

```isimud
~ "{len(self.amounts)} sales" => "{len(self.amounts)} ventas"
~ "{sum(self.amounts)} in total" => "{sum(self.amounts)} en total"
~ "Monday" => "Lunes"
```

```output
== Lunes
2 ventas
55 en total
```

<!-- medium -->

```isimud
~ "{len(self.amounts)} sales" => "{len(self.amounts)} ventas"
~ "Monday" => "Lunes"
```

```output
== Lunes
2 ventas
```

<!-- low -->

```isimud
```

```output
```

<!-- all -->

Una clase que olvida uno es un error:

<!-- high -->

```isimud error
```

```output
```

<!-- medium -->

```isimud error
```

```output
```

<!-- low -->

```isimud error
```

```output
```

<!-- all -->

Los miembros `protected`, como el de arriba, son para la clase y las que la extienden. Para pedir métodos sin dar ningún campo, usa una [interfaz](interfaces.md).
