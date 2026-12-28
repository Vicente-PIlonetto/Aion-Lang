<!-- english: 7be324065df1 -->

# std.net no nível baixo

Conecta programas com TCP, no mesmo computador ou por uma rede. Importe-a com `import std.net`. Ela tem as mesmas funções nos níveis [alto](std-net-high.md) e [médio](std-net-medium.md).

| Função | Dá | |
| --- | --- | --- |
| `net.connect(host, port)` | `Connection` | Conecta a um programa que espera conexões. `seconds`, por quanto tempo tentar, pode vir depois e é 30. O sistema pode demorar mais para encontrar o endereço de um nome |
| `net.connect_secure(host, port)` | `Connection` | O mesmo com TLS, que [criptografa](#encryption) o que é enviado |
| `net.listen(port)` | `Server` | Deixa outros se conectarem. `host` pode vir depois e é `127.0.0.1` |

| De uma `Connection` | Dá | |
| --- | --- | --- |
| `send(text)` |  | Envia um texto |
| `read_line()` | `string` | Espera uma linha e a dá sem a quebra de linha |
| `read_all()` | `string` | Tudo o que vem até o outro lado terminar, até 64 MiB ou o limite passado |
| `finish()` |  | Diz ao outro lado que não vem mais nada. Não funciona com criptografia |
| `limit(seconds)` |  | Quanto uma chamada espera antes de falhar. 0 é sem fim, como no início |
| `address()` | `string` | O endereço e a porta do outro lado |
| `read(into)` | `i64` | Lê bytes para uma [view](arrays.md#views), no nível baixo. 0 significa que o outro lado terminou |
| `write(bytes)` |  | Envia os bytes de uma view, no nível baixo |
| `close()` |  | Encerra a conexão |

| De um `Server` | Dá | |
| --- | --- | --- |
| `accept()` | `Connection` | Espera a próxima conexão |
| `port()` | `i64` | A porta dele, que o sistema escolhe se era 0 |
| `address()` | `string` | O endereço e a porta dele |
| `close()` |  | Para de esperar |

Todas, menos `close`, podem falhar, o que lança um [erro](errors.md): a função que as chama tem `throws`, ou o trata com `try`. Um arquivo que cita o tipo `string` também precisa de [`std.string`](std-string-low.md).

## Um servidor e um cliente

Aqui os dois ficam em um programa. O servidor roda em outra [thread](threads.md), e cada lado fecha a sua ponta:

```isimud
~ "Hello, {name}!\n" => "Olá, {name}!\n"
```

```output
Olá, Ana!
```

## Várias de uma vez

Um servidor que chama `async` para cada conexão responde a todas ao mesmo tempo. Cópias de uma `Connection` são a mesma conexão, então uma thread pode ler enquanto outra envia.

## Criptografia

`connect_secure` conecta a um servidor que espera TLS, como os da web na porta 443, como em `net.connect_secure("example.com", 443)`. Assim, ninguém no caminho consegue ler ou mudar o que é enviado.

O servidor precisa mostrar um certificado que seja deste host, ainda válido e de uma autoridade em que o sistema confia. Se não, `connect_secure` falha, e nada desliga isso. Para confiar em outra autoridade, como dentro de uma empresa, passe o certificado dela como texto depois dos segundos: `net.connect_secure(host, port, 30.0, certificate)`.

O sistema faz a criptografia: o Windows e o macOS a têm, e o Linux precisa do OpenSSL, que quase todos têm. Para páginas e arquivos da web, [`std.http`](std-http.md) faz tudo isso.

## Segurança

- Sem `connect_secure`, outros no caminho podem ler e mudar o que é enviado, então não envie senhas por uma rede.
- Um servidor só aceita programas do mesmo computador, a não ser que você diga outra coisa: `net.listen(8000, "0.0.0.0")`.
- Defina um `limit` em conexões de outros, ou uma que não envia nada ocupa a thread dela para sempre.
- Uma linha tem no máximo 1 MiB, para que ninguém consiga encher a memória.

## O que ainda falta

Um servidor não pode criptografar, e não há UDP. Cada conexão respondida ao mesmo tempo ocupa uma thread do sistema, o que atende centenas, e não dezenas de milhares.
