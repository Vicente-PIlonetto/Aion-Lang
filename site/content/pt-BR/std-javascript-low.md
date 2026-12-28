<!-- english: 50b1af4d3440 -->

# std.javascript no nível baixo

Módulos do JavaScript e do TypeScript podem ser usados na Isimud. Basta `import javascript.` antes do nome do módulo, para os que vêm com o Node, os pacotes do npm que você instalou e os seus próprios arquivos. Funciona do mesmo jeito nos níveis [alto](std-javascript-high.md) e [médio](std-javascript-medium.md).

Qualquer uso do JavaScript pode falhar, então a função em volta tem `throws`, ou trata o erro com `try`. Um arquivo que compara textos também precisa de [`std.string`](std-string-low.md).

```isimud
```

```output
.png
```

O primeiro uso inicia o Node do seu computador, que precisa ser o 20 ou mais novo: o programa que está na variável `ISIMUD_NODE`, ou então `node`. Quem roda o programa também precisa do Node.

## Formas de importar

| Import | Depois |
| --- | --- |
| `import javascript.path` | `path.join("a", "b")` |
| `import javascript.fs.promises` | `promises.readFile(name)`, do módulo `fs/promises` |
| `import javascript.lodash as _` | `_.chunk(items, 2)` |
| `import javascript.date_fns` | O pacote `date-fns`, já que um nome aqui não pode ter `-` |
| `import javascript.url.{URL}` | `URL("https://isimud.dev")` |
| `import javascript.Math` | `Math.sqrt(2)`, como tudo que o JavaScript tem sem import |
| `import javascript.prices` | O que o arquivo `prices.js` ou `prices.ts` exporta |

Um nome é procurado entre os arquivos da pasta em que o programa roda, depois nos módulos do Node e nos pacotes de `node_modules`, e por último no que existe sem import. Um pacote é instalado ali com [`isimud add javascript.lodash`](packages.md#packages-of-python-and-javascript) em um projeto, ou com `npm install lodash`. Para um nome que não dá para escrever, como `@scope/name`, existe [`javascript.load`](#functions-of-std-javascript). Uma pasta do seu projeto chamada `javascript` vem antes de tudo isso.

Se algo não está entre o que um módulo exporta, é procurado no que ele exporta por padrão. Chamar o módulo chama isso.

## TypeScript

Arquivos que terminam em `.ts` também são módulos, com o Node 22.18 ou mais novo. O Node os roda sem verificar os tipos, o que é trabalho do `tsc`.

```isimud file=main.imud
```

```ts file=shop.ts
```

```output
Ana 10.0
```

## Valores do JavaScript

O que o JavaScript dá fica lá, e aqui o tipo dele é `javascript.Object`. Atributos, métodos, índices, operadores e `for` fazem o que fazem lá:

```isimud
```

```output
2
1
{
  "item": "pen",
  "sizes": [
    2,
    1
  ],
  "total": 10
}
```

- Classes são chamadas sem `new`, como em `Map()` ou `Date(2027, 0, 1)`.
- Argumentos com nomes viram um objeto no fim, que é como as funções do JavaScript recebem opções: `f(1, size: 2)` chama `f(1, { size: 2 })`.
- `==` é o `===` do JavaScript. `x == null` também é verdadeiro para `undefined`.
- Abaixo de zero, o índice de uma lista conta a partir do fim. Em um `Map`, o índice é uma chave.
- `in` procura um valor em uma lista, um texto ou um `Set`, e uma chave em um `Map` ou um objeto.
- `if` e `while` entendem os valores como o JavaScript, então uma lista vazia é verdadeira.
- `len` também funciona. Outras, como `sum` e `sorted`, estão em [`std.javascript`](#functions-of-std-javascript).

## Promessas

`await` espera por uma promessa e dá o resultado dela, em qualquer função:

```isimud
~ "Waiting" => "Esperando"
~ "Done" => "Pronto"
```

```output
Esperando
Pronto
```

O JavaScript só avança enquanto o programa espera algo dele. Um servidor escrito em JavaScript responde durante um `await`, e não enquanto o programa faz outra coisa. Quando o programa termina, o que o JavaScript ainda tem a fazer é feito antes.

## Do JavaScript para a Isimud

Onde o tipo é conhecido, um valor do JavaScript vira um da Isimud: uma variável com tipo, um argumento, um campo, ou o que uma função devolve.

```isimud
```

```output
[3, 1, 2] 4
```

| Tipo | A partir de |
| --- | --- |
| `i64` e os outros números inteiros | Um `number` sem fração, ou um `bigint`, que caiba |
| `f64` | Um `number` |
| `bool` | Um `boolean` |
| `string`, `char` | Uma `string`. Um `char` recebe uma com um só caractere |
| `list[T]` | Um array, um `Set` ou qualquer outra coisa que `for` percorre, menos um texto |
| `map[string, T]` | Um objeto ou um `Map` |
| Uma tupla | Um array com a mesma quantidade de valores |

Qualquer outro valor é um erro, que `try` trata: o texto `"12"` não vira um número sozinho. `i64(x)` e `f64(x)` o transformam, e `string(x)` escreve qualquer valor.

## Da Isimud para o JavaScript

Números, textos, `bool`, `null`, listas, mapas e tuplas podem ser argumentos, com valores do JavaScript no meio deles. Um mapa cujas chaves são textos vira um objeto, e qualquer outro um `Map`. Um número inteiro que um `number` não guarda com exatidão, acima de 9007199254740991, vira um `bigint`.

Structs, classes, funções e `decimal` não podem, e o compilador avisa. Para uma função que o JavaScript chama, escreva-a em um arquivo de JavaScript, ou com `javascript.evaluate("(x) => x * 2")`.

## Erros

Uma exceção do JavaScript é um [erro](errors.md) com o nome e a mensagem dela:

```isimud
~ "Not JSON" => "Não é JSON"
```

```output
Não é JSON
```

## Funções de std.javascript

`import std.javascript` dá um nome ao tipo `javascript.Object` no arquivo, e estas funções:

| Função | Dá | |
| --- | --- | --- |
| `javascript.run(code)` |  | Roda linhas de JavaScript. Os nomes que elas definem ficam |
| `javascript.evaluate(code)` | `javascript.Object` | O valor de uma expressão, que enxerga esses nomes |
| `javascript.load(name)` | `javascript.Object` | Um módulo pelo nome dele no JavaScript, como `node:path` ou `@scope/name` |
| `javascript.version()` | `javascript.Object` | A versão do Node em uso, como `24.11.0` |
| `javascript.traceback()` | `javascript.Object` | De onde veio o último erro, como o JavaScript escreve |

Estas fazem o que o nível alto escreve de outro jeito:

| Função | Dá |
| --- | --- |
| `sum(x)`, `max(x)`, `min(x)`, `sorted(x)`, `reversed(x)`, `to_list(x)` | A soma de uma lista, os extremos dela, ou uma lista nova |
| `enumerate(x)`, `zip(x, y)` | Pares, para um `for` |
| `abs(x)`, `round(x, digits)`, `floor_divide(x, y)`, `power(x, y)` | Números |
| `chr(x)`, `ord(x)` | Um caractere pelo número dele, e o contrário |
| `has(x, item)` | Se algo está em uma lista, um texto, um `Set`, um `Map` ou um objeto |
| `part(x, start, end, step)` | Um valor a cada `step`. As pontas podem ser `null` |

Nunca coloque texto de outras pessoas em `run`, `evaluate` ou `load`: eles o executam com todos os direitos do programa. Passe-o como argumento de uma função.

## Limites

- O Node roda em um processo próprio, então cada chamada leva cerca de 10 milionésimos de segundo. Deixe uma chamada fazer o trabalho em uma lista inteira, em vez de uma chamada por elemento.
- Erros nos nomes do JavaScript são encontrados quando o programa roda, não quando é compilado. Os tipos do TypeScript não são conhecidos aqui.
- As threads dividem um só JavaScript, que responde a uma de cada vez, também durante um `await`.
- O que o JavaScript dá não pode ser chamado onde é feito: coloque-o em uma variável antes de `f(3)`.
- Programas sem sistema operacional não podem usar o JavaScript.
