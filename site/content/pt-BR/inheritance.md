<!-- english: 74d2862e84c9 -->

# Estenda uma classe

Uma classe pode partir de outra. Ela recebe os campos e métodos daquela classe, adiciona os próprios e pode substituir métodos:

<!-- high -->

```isimud
~ "{self.name} says {self.sound()}" => "{self.name} faz {self.sound()}"
~ "woof" => "au"
~ "meow" => "miau"
~ "It" => "Isso"
```

```output
Rex faz au
Tom faz miau
Isso faz ...
```

<!-- medium -->

```isimud
~ "{self.name} says {self.sound()}" => "{self.name} faz {self.sound()}"
~ "woof" => "au"
~ "meow" => "miau"
~ "It" => "Isso"
```

```output
Rex faz au
Tom faz miau
Isso faz ...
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

O método que roda é o do objeto, seja qual for o tipo da variável. Uma classe estende no máximo uma outra.

## Use o que já existia com super

Um método que substitui outro ainda pode chamá-lo. Um `init` chama o da classe que ele estende, que dá valor aos campos vindos de lá:

<!-- high -->

```isimud
~ ", from " => ", de "
~ "the art school" => "escola de artes"
```

```output
Bia, de escola de artes
```

<!-- medium -->

```isimud
~ ", from " => ", de "
~ "the art school" => "escola de artes"
```

```output
Bia, de escola de artes
```

<!-- low -->

```isimud
```

```output
```

<!-- all -->

## Deixe um método para as outras

Uma classe `abstract` não pode criar objetos por si só. Seus métodos `abstract` não têm corpo, e toda classe que a estende precisa escrevê-los:

<!-- high -->

```isimud
~ "{len(self.amounts)} sales" => "{len(self.amounts)} vendas"
~ "{sum(self.amounts)} in total" => "{sum(self.amounts)} no total"
~ "Monday" => "Segunda"
```

```output
== Segunda
2 vendas
55 no total
```

<!-- medium -->

```isimud
~ "{len(self.amounts)} sales" => "{len(self.amounts)} vendas"
~ "Monday" => "Segunda"
```

```output
== Segunda
2 vendas
```

<!-- low -->

```isimud
```

```output
```

<!-- all -->

Uma classe que esquece um deles é um erro:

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

Membros `protected`, como o acima, são para a classe e as que a estendem. Para pedir métodos sem dar nenhum campo, use uma [interface](interfaces.md).
