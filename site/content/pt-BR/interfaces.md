<!-- english: 58ee9eef8c3b -->

# Interfaces

Uma interface lista métodos. Uma struct, um enum ou uma classe que a cita precisa ter todos eles, e então serve onde a interface for pedida:

<!-- high -->

```isimud
```

```output
```

<!-- medium -->

```isimud
```

```output
```

<!-- low -->

```isimud
```

```output
```

<!-- all -->

## O compilador confere

Deixar um método de fora é um erro:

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

## Várias de uma vez

Um tipo pode ter várias interfaces, separadas por vírgulas. Em uma classe, elas vêm depois da classe que ela estende, se houver uma: `class Dog(Animal, Named)`.

<!-- high -->

```isimud
~ "Name: {item.name()}" => "Nome: {item.name()}"
~ "Price: {item.price()}" => "Preço: {item.price()}"
~ "Dune" => "Duna"
```

```output
Nome: Duna
Preço: 1290
```

<!-- medium -->

```isimud
~ "Size: {item.size()}" => "Tamanho: {item.size()}"
~ "Price: {item.price()}" => "Preço: {item.price()}"
```

```output
Tamanho: 16
Preço: 20
```

<!-- low -->

```isimud
```

```output
```

<!-- all -->

Uma interface também pode [receber tipos](generics.md#ask-for-something), como em `interface Comparable[T]`.
