<!-- english: 41b70a93bd43 -->

# std.http no nível baixo

Pede páginas e arquivos a servidores da web, por `http` e `https`. Importe-a com `import std.http`. Ela tem as mesmas funções nos níveis [alto](std-http-high.md) e [médio](std-http-medium.md).

| Função | Dá | |
| --- | --- | --- |
| `http.get(url)` | `Response` | O que há em um endereço |
| `http.post(url, body)` | `Response` | Envia um texto a um endereço |
| `http.download(url, path)` | `Response` | Escreve em um arquivo o que há em um endereço |
| `http.request(method, url)` | `Request` | Começa um pedido que você pode mudar antes do envio |
| `http.encode(text)` | `string` | O texto como parte de um endereço, como `a%20b` para `a b` |

| De um `Response` | Dá | |
| --- | --- | --- |
| `status` | `i64` | 200 se está tudo bem, 404 se não há nada no endereço |
| `body` | `string` | O texto que veio |
| `ok()` | `bool` | Se o status vai de 200 a 299 |
| `header(name)` | `string` | O valor de um cabeçalho, ou um texto vazio. Letras maiúsculas e minúsculas são iguais |

| De um `Request` | Dá | |
| --- | --- | --- |
| `header(name, value)` | `Request` | O mesmo com mais um cabeçalho |
| `body(text)` | `Request` | O mesmo com um texto para enviar |
| `limit(seconds)` | `Request` | O mesmo com outro tempo de espera pelo servidor, que é de 30 segundos a cada vez |
| `trust(certificates)` | `Request` | O mesmo com outras [autoridades](std-net.md#encryption) em que confiar, como texto |
| `send()` | `Response` | Envia-o e espera a resposta |
| `download(path)` | `Response` | O mesmo, e escreve o corpo em um arquivo |

`get`, `post`, `send` e `download` podem falhar, o que lança um [erro](errors.md): a função que as chama tem `throws`, ou o trata com `try`. Um arquivo que cita o tipo `string` também precisa de [`std.string`](std-string-low.md).

## Busque uma página

Este programa tem um pequeno servidor próprio, para rodar sem a internet. Com `http.get("https://example.com")`, ele pediria a um de verdade:

```isimud
~ "You asked: {first}" => "Você pediu: {first}"
```

```output
200 true
Você pediu: GET /news HTTP/1.1
```

Um status como 404 não é um erro, pois a página dele também pode importar. Olhe `ok()` ou `status` antes de usar o corpo.

## Mude o pedido

Cada função de um pedido dá um novo, então elas podem vir uma depois da outra:

```isimud
~ "You asked: {first}" => "Você pediu: {first}"
```

```output
Você pediu: DELETE /songs/ol%C3%A1%20mundo HTTP/1.1
```

Um endereço só tem caracteres ASCII e nenhum espaço. `http.encode` escreve os outros com `%`.

## Arquivos

`get` guarda o corpo na memória como texto, até 64 MiB. `download` o escreve em um arquivo, que pode ter qualquer tamanho e não precisa ser texto:

```isimud
~ "You asked: {first}" => "Você pediu: {first}"
```

```output
Você pediu: GET /song HTTP/1.1
```

Falha se o status não disser que está tudo bem. O arquivo tem outro nome, com `.part` no fim, até chegar inteiro.

## Segurança

- Com `https`, o servidor precisa provar quem é com um [certificado](std-net.md#encryption). Nada desliga isso. Com `http`, outros no caminho podem ler e mudar tudo.
- Uma resposta pode levar a outro endereço, e `http` segue até 10 deles. Nunca vai de `https` para `http`, e não passa a outro servidor os cabeçalhos `Authorization` e `Cookie`.
- Um cabeçalho com uma quebra de linha é um erro, então um texto de um usuário não consegue adicionar outros.

## O que ainda falta

Cada pedido abre uma conexão própria. Não há HTTP/2, corpo comprimido nem proxy, e o módulo só faz pedidos: para um servidor, leia as linhas de uma [conexão](std-net.md) como acima.
