<!-- english: c89c58271e1f -->

# Módulos

Cada arquivo é um módulo, encontrado pelo caminho. `import shapes` lê `shapes.izu` na mesma pasta do arquivo principal, e `import app.math` lê `app/math.izu`.

<!-- high -->

```isimud file=main.izu
```

```isimud file=shapes.izu
~ "square" => "quadrado"
```

```output
quadrado: 16
```

<!-- medium -->

```isimud file=main.izu
~ "The side is {garden.side} and the area {shapes.area(garden)}" => "O lado é {garden.side} e a área é {shapes.area(garden)}"
```

```isimud file=shapes.izu
```

```output
O lado é 4 e a área é 36
```

<!-- low -->

```isimud file=main.izu
~ "The side is {garden.side} and the area {shapes.area(garden)}" => "O lado é {garden.side} e a área é {shapes.area(garden)}"
```

```isimud file=shapes.izu
```

```output
O lado é 4 e a área é 36
```

<!-- high -->

Outros arquivos só veem o que é `public`. Aqui, `main.izu` pode ler `garden.name`, mas não `garden.width`, e precisa chamar `square` para criar uma `Shape`.

<!-- medium low -->

Outros arquivos só veem o que é `public`. Aqui, `main.izu` pode ler `garden.side`, mas não `garden.border`, e precisa chamar `square` para criar uma `Shape`.

<!-- all -->

Sem `public`, tudo é privado: funções, structs, enums e campos. Você também pode escrever `private`, que não muda nada e mostra que foi de propósito.

Os arquivos de um programa podem ser de [níveis](levels.md#use-them-together) diferentes.

## Três jeitos de importar

| Escrito | Usado como |
| --- | --- |
| `import app.math` | `math.square(2)` |
| `import app.math as m` | `m.square(2)` |
| `import app.math.{square, half}` | `square(2)` |

As chaves funcionam para funções, structs e enums. Os imports vêm antes de tudo em um arquivo, depois do namespace.

Um import vale só para o arquivo que o escreve. Arquivos podem importar uns aos outros, e importar um arquivo não executa nada.

## Programas em uma pasta mais funda

Os caminhos partem da pasta do arquivo principal. Se esse arquivo estiver dentro de um pacote, diga isso com um `namespace`, e os caminhos partem da pasta acima do pacote:

<!-- high -->

```isimud file=src/app/main.izu
```

```isimud file=src/app/math.izu
```

```output
```

<!-- medium -->

```isimud file=src/app/main.izu
```

```isimud file=src/app/math.izu
```

```output
```

<!-- low -->

```isimud file=src/app/main.izu
```

```isimud file=src/app/math.izu
```

```output
```

<!-- all -->

O namespace precisa corresponder ao caminho do arquivo. Letras maiúsculas e minúsculas contam, mesmo em sistemas que as ignoram.
