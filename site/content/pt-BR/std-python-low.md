<!-- english: 5bc04531f08a -->

# std.python no nível baixo

Módulos do Python podem ser usados na Isimud. Basta `import python.` antes do nome do módulo, para os que vêm com o Python e os que você instalou. Funciona do mesmo jeito nos níveis [alto](std-python-high.md) e [médio](std-python-medium.md).

Qualquer uso do Python pode falhar, então a função em volta dele tem `throws`, ou trata o erro com `try`. Um arquivo que compara textos também precisa de [`std.string`](std-string-low.md).

```isimud
```

```output
7.5
```

O primeiro uso inicia o Python do seu computador, que precisa ser o 3.8 ou mais novo. O programa o procura nesta ordem:

1. O programa que está na variável `ISIMUD_PYTHON`.
2. O `.venv` do projeto em que o programa roda.
3. O ambiente virtual em uso, se `VIRTUAL_ENV` tiver um.
4. `python3`, depois `python`.

Um pacote como o numpy é instalado com [`isimud add python.numpy`](packages.md#packages-of-python-and-javascript) em um projeto, ou com `pip install numpy`, e então `import python.numpy as np` o encontra. Quem roda o programa também precisa do Python e do pacote. Arquivos como `prices.py` na pasta em que o programa roda também são módulos: `import python.prices`.

## Formas de importar

| Import | Depois |
| --- | --- |
| `import python.math` | `math.sqrt(2)` |
| `import python.numpy as np` | `np.zeros(3)` |
| `import python.os.path` | `path.basename(name)` |
| `import python.decimal.{Decimal}` | `Decimal("1.10")` |

Se um módulo do Python e um da Isimud têm o mesmo nome, como `math`, dê outro nome a um deles com `as`. Uma pasta do seu projeto chamada `python` vem antes de tudo isso.

## Valores do Python

O que o Python dá fica no Python, e aqui o tipo dele é `python.Object`. Atributos, métodos, índices, operadores, comparações e `for` fazem o que fazem lá. Argumentos podem ter nomes, escritos `nome: valor`:

```isimud
```

```output
the 2
cat 2
{"cat": 2, "the": 2}
```

`len` também funciona. Outras, como `sum` e `sorted`, estão em `import python.builtins`. Uma comparação dá outro valor do Python, que `if` e `while` entendem como o Python: uma lista vazia é falsa. `x == null` diz se ele é `None`.

## Do Python para a Isimud

Onde o tipo é conhecido, um valor do Python vira um da Isimud: uma variável com tipo, um argumento, um campo, ou o que uma função devolve.

```isimud
```

```output
[3, 1, 2] 4
```

| Tipo | A partir de |
| --- | --- |
| `i64` e os outros números inteiros | Um `int` que caiba |
| `f64` | Um `float` ou um `int` |
| `decimal` | Um `Decimal` ou um `int` |
| `bool` | Um `bool` |
| `string`, `char` | Um `str`. Um `char` aceita um com um só caractere |
| `list[T]` | O que `for` percorre, menos um `str` |
| `map[string, T]` | Um `dict` |
| Uma tupla | Uma lista ou tupla com a mesma quantidade de valores |

Qualquer outro valor é um erro, que `try` trata: o texto `"12"` não vira um número sozinho. `string(x)`, `i64(x)` e `f64(x)` o transformam como o Python faria.

## Da Isimud para o Python

Números, textos, `bool`, `null`, `decimal`, listas, mapas e tuplas podem ser argumentos, com valores do Python no meio deles. Uma lista ou um mapa escritos na chamada podem misturar tipos, como em `json.dumps([1, "two", null])`. Structs, classes e funções não podem, e o compilador avisa.

## Erros

Uma exceção do Python é um [erro](errors.md) com o nome e a mensagem dela:

```isimud
~ "Not JSON" => "Não é JSON"
```

```output
Não é JSON
```

## Funções de std.python

`import std.python` dá um nome ao tipo `python.Object` no arquivo, e estas funções:

| Função | Dá | |
| --- | --- | --- |
| `python.run(code)` |  | Roda linhas de Python. Os nomes que elas definem ficam |
| `python.evaluate(code)` | `python.Object` | O valor de uma expressão, que enxerga esses nomes |
| `python.load(name)` | `python.Object` | Um módulo cujo nome só se sabe quando o programa roda |
| `python.version()` | `python.Object` | A versão em uso, como `3.14.2` |
| `python.traceback()` | `python.Object` | De onde veio o último erro, como o Python escreve |

Nunca coloque texto de outras pessoas em `run`, `evaluate` ou `load`: eles o executam com todos os direitos do programa. Passe-o como argumento de uma função.

## Limites

- O Python roda em um processo próprio, então cada chamada leva cerca de 10 milionésimos de segundo. Deixe uma chamada fazer o trabalho em uma lista inteira, em vez de uma chamada por elemento.
- Erros nos nomes do Python são encontrados quando o programa roda, não quando é compilado.
- As threads dividem um só Python, que responde a uma de cada vez.
- O que o Python dá não pode ser chamado onde é feito: coloque-o em uma variável antes de `f(3)`.
- Entre vários índices, nenhum pode ser uma parte: escreva `m[i, j]`, e `m[builtins.slice(0, 2), 1]` com `import python.builtins`.
- Programas sem sistema operacional não podem usar o Python.
