<!-- english: 8e38183b82ed -->

# O primeiro programa

Crie um arquivo chamado `hello.imud`:

<!-- high -->

```isimud
println("Olá, Isimud!")
```

```output
Olá, Isimud!
```

<!-- medium -->

```isimud
levelDefine: medium

fn main() {
    println("Olá, Isimud!")
}
```

```output
Olá, Isimud!
```

<!-- low -->

```isimud
levelDefine: low

fn main() {
    println("Olá, Isimud!")
}
```

```output
Olá, Isimud!
```

<!-- all -->

Execute:

```bash
```

Para algo maior, `isimud new` cria uma pasta com tudo o que um [projeto](command-line.md#projects) precisa.

<!-- high -->

As instruções de um arquivo são executadas de cima para baixo. `println` escreve um valor e termina a linha. `print` faz o mesmo sem terminar a linha.

<!-- medium low -->

A primeira linha escolhe o [nível](levels.md) do arquivo. O programa começa em `main`, e todo o resto também fica dentro de funções. `println` escreve um valor e termina a linha. `print` faz o mesmo sem terminar a linha.

<!-- all -->

## Um programa com mais conteúdo

Este programa conta os números primos até 30:

<!-- high -->

```isimud
count = 0
for n in 2..=30:
    if is_prime(n):
        count += 1
println("{count} primos encontrados")

fn is_prime(n: int) -> bool:
    divisor = 2
    while divisor * divisor <= n:
        if n % divisor == 0:
            return false
        divisor += 1
    return n > 1
```

```output
10 primos encontrados
```

<!-- medium -->

```isimud
levelDefine: medium

fn main() {
    var count = 0
    for n in 2..=30 {
        if is_prime(n) {
            count += 1
        }
    }
    println("{count} primos encontrados")
}

fn bool is_prime(n: int) {
    var divisor = 2
    while divisor * divisor <= n {
        if n % divisor == 0 {
            return false
        }
        divisor += 1
    }
    return n > 1
}
```

```output
10 primos encontrados
```

<!-- low -->

```isimud
levelDefine: low

fn main() {
    var count: i32 = 0
    for n in 2..=30 {
        if is_prime(n) {
            count += 1
        }
    }
    println("{count} primos encontrados")
}

fn bool is_prime(n: i32) {
    var divisor: i32 = 2
    while divisor * divisor <= n {
        if n % divisor == 0 {
            return false
        }
        divisor += 1
    }
    return n > 1
}
```

```output
10 primos encontrados
```

<!-- all -->

Alguns detalhes para notar:

<!-- high -->

- Uma linha que termina com `:` começa um bloco, e as linhas do bloco têm mais recuo.
- `count = 0` cria uma variável. Não é preciso declarar.

<!-- medium low -->

- Um bloco fica entre `{` e `}`. O recuo serve só para quem lê.

<!-- medium -->

- `var` declara uma variável que pode mudar, e `let`, uma que não pode.

<!-- low -->

- `var` declara uma variável que pode mudar, e `let`, uma que não pode. As duas têm o tipo escrito.
- `i32` é um número inteiro de 32 bits. Neste nível, os números sempre dizem o seu tamanho.

<!-- medium -->

- Parâmetros têm o tipo depois do nome, como as variáveis, e funções têm antes: `fn bool is_prime(n: int)`.

<!-- low -->

- Parâmetros têm o tipo depois do nome, como as variáveis, e funções têm antes: `fn bool is_prime(n: i32)`.

<!-- all -->

- `2..=30` inclui o 30. Escrito `2..30`, pararia no 29.
- `"{count} primos encontrados"` coloca um valor dentro de um texto.
- `is_prime` pode ser usada antes da linha que a declara.

## Guarde o executável

`isimud run` compila e executa de uma vez. Para guardar o resultado, use `build`:

```bash
```

O arquivo em `build` é um executável nativo. Ele funciona sem o Isimud instalado.

Depois das primeiras páginas sobre a linguagem, tente as [atividades](practice-basics.md) ou leia alguns [programas inteiros](examples.md).
