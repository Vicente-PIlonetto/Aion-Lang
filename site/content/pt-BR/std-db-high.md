<!-- english: cb2f56bbdd1e -->

# std.db no nível alto

Lê e muda bancos de dados. Importe-a com `import std.db`. Ela tem as mesmas funções nos níveis [médio](std-db-medium.md) e [baixo](std-db-low.md). Ela abre o [SQLite](https://sqlite.org), que guarda um banco de dados em um arquivo, e servidores do [Firebird](https://firebirdsql.org) 3 a 5, do [PostgreSQL](https://www.postgresql.org) e do [MySQL](https://www.mysql.com).

| Função | Dá | |
| --- | --- | --- |
| [`db.open(address)`](#open-a-database) | `db.Connection` | Abre o banco de dados em um endereço como `sqlite:shop.db` |
| [`db.open_from(variable)`](#open-a-database) | `db.Connection` | O mesmo com o endereço em uma variável do sistema |
| `bank.run(sql, values)` | `int` | Executa um comando e diz quantas linhas ele mudou |
| [`bank.query[User](sql, values)`](#rows-as-structs) | `db.Results` | As linhas de uma consulta, cada uma como uma struct |
| [`bank.rows(sql, values)`](#rows-by-column) | `db.Rows` | As linhas de uma consulta, para ler pelos nomes das colunas |
| [`bank.begin()`](#all-or-nothing) |  | Começa uma transação. `commit` mantém as mudanças dela, e `rollback` as desfaz |
| `bank.close()` |  | Encerra a conexão. Isso também acontece sozinho quando nada mais a usa |
| `db.none()` | `any` | Representa `NULL` entre os valores |

Todas, menos `close` e `none`, podem [falhar](errors.md), com o motivo que o banco de dados dá.

```isimud
~ "Pen" => "Caneta"
~ "Lamp" => "Luminária"
```

```output
1 Caneta: 2.5
```

## Abra um banco de dados

Um endereço começa com o tipo do banco de dados:

- `sqlite:shop.db` é um arquivo, que é criado se não existir.
- `sqlite::memory:` é um banco de dados que só esta conexão tem, e que acaba com ela.
- `firebird://ana:secret@host/shop` é um banco de dados de um servidor [Firebird](#firebird).
- `postgres://ana:secret@host/shop` é um banco de dados de um servidor [PostgreSQL](#postgresql).
- `mysql://ana:secret@host/shop` é um banco de dados de um servidor [MySQL](#mysql).

`db.open(address, read_only: true)` o abre só para leitura. O próprio banco de dados então recusa toda mudança, diga o que disser um comando, e o SQLite não cria um arquivo que não existe.

`db.open_from("SHOP_DB")` pega o endereço de uma variável do sistema, para que ele não precise ficar no código. Também aceita `read_only`.

O SQLite é uma biblioteca do sistema. O Windows e o macOS o têm, e a maioria dos sistemas Linux também. Se ele faltar, abrir um banco de dados falha e diz o que instalar. Se outro programa estiver escrevendo no mesmo arquivo, um comando espera até 5 segundos por ele.

## Valores em um comando

Cada `?` representa um valor, passado em uma lista na mesma ordem. Os valores nunca viram parte do texto do comando, então o que alguém digitou não consegue mudar o que ele faz. Não os coloque você mesmo no texto.

| Valor | No SQLite |
| --- | --- |
| Números inteiros e `bool` | `INTEGER`, com 1 para `true` |
| `float` | `REAL` |
| [`decimal`](numbers.md#exact-decimals) | `INTEGER` ou `REAL`, com até 15 dígitos. Mais que isso é um erro, pois o SQLite não tem frações exatas |
| `string` | `TEXT` |
| `list[u8]` | `BLOB` |
| `db.none()` | `NULL` |

Uma chamada executa um comando.

## Linhas como structs

`bank.query[User](sql, values)` cria uma struct a partir de cada linha. Cada campo recebe a coluna com o nome dele, com letras maiúsculas ou minúsculas, e pode ser um número, um `bool` ou uma `string`. Outras colunas ficam de fora. Uma coluna que falta, um `NULL` ou um valor de outro tipo é um erro.

As linhas são lidas uma de cada vez, então uma tabela não precisa caber na memória. `all()` dá todas em uma lista, e `first()` dá a primeira ou falha se não houver nenhuma.

```isimud
```

```output
```

## Linhas por coluna

`bank.rows(sql, values)` não precisa de uma struct. Peça a cada linha uma coluna pelo nome:

| Método | Dá | |
| --- | --- | --- |
| `row.int(name)` | `int` | Um número inteiro |
| `row.float(name)` | `float` | Qualquer número |
| `row.decimal(name)` | `decimal` | Um número, ou um texto que contém um |
| `row.bool(name)` | `bool` | 0 ou 1 |
| `row.string(name)` | `string` | Texto, ou um número como é mostrado |
| `row.bytes(name)` | `list[u8]` | Os bytes de um `BLOB` ou de um texto |
| `row.is_null(name)` | `bool` | Se não há valor |

Ler um `NULL` falha. Todas, menos `bytes` e `is_null`, aceitam um segundo valor para dar no lugar dele:

```isimud
~ "Pen" => "Caneta"
~ "Lamp" => "Luminária"
```

```output
Caneta 12 false
Luminária 0 true
12
```

Uma linha pode ser lida até a próxima ser lida. Guarde em variáveis o que você precisa dela. `columns()` das linhas dá os nomes de todas as colunas.

## Tudo ou nada

Entre `begin` e `commit`, as mudanças andam juntas. `rollback` as desfaz, assim como fechar a conexão sem um `commit` ou um programa que termina:

```isimud
```

```output
```

Muitos inserts também ficam bem mais rápidos em uma transação.

## Firebird

Um endereço tem o usuário, a senha, o servidor e o banco de dados, que é um nome que o servidor conhece ou um caminho nele:

- `firebird://ana:secret@host/shop` tem o nome `shop`, do `databases.conf` do servidor.
- `firebird://ana:secret@host:3051//data/shop.fdb` tem outra porta e o caminho `/data/shop.fdb`, por isso há duas `/`.
- `firebird://ana:secret@host/C:/data/shop.fdb` tem um caminho no Windows.

Caracteres com um significado em um endereço são escritos com `%`, como `%40` para `@` e `%2F` para `/` em uma senha. Um erro nunca mostra a senha. Ela fica mais segura em uma variável do sistema, para `open_from`.

O programa precisa da biblioteca cliente do Firebird: `libfbclient2` no Debian e no Ubuntu, `libfbclient` no Arch Linux, e `fbclient.dll` no Windows, que vem com o Firebird. Se ela estiver em outro lugar, coloque o caminho na variável `ISIMUD_FIREBIRD_LIBRARY`. O banco de dados já precisa existir. Uma biblioteca cliente da versão 3 funciona com servidores mais novos, mas não com os tipos que vieram na versão 4: `INT128`, `DECFLOAT`, `NUMERIC` com mais de 18 dígitos e fusos horários.

| No Firebird | Leia com |
| --- | --- |
| `SMALLINT`, `INTEGER`, `BIGINT` | `int`, `float` ou `decimal` |
| `NUMERIC`, `DECIMAL`, `INT128`, `DECFLOAT` | `decimal`, com todos os dígitos |
| `FLOAT`, `DOUBLE PRECISION` | `float` |
| `BOOLEAN` | `bool` |
| `CHAR`, `VARCHAR`, `BLOB SUB_TYPE TEXT` | `string`. Os espaços que completam um `CHAR` ficam de fora |
| `DATE`, `TIME`, `TIMESTAMP` | `string`, como em `2027-01-31 10:20:30.0000` |
| Os que têm fuso horário | `string`, como o servidor os escreve |
| `BLOB`, e texto com o conjunto de caracteres `OCTETS` | `bytes` |

Os valores vão do mesmo jeito, então uma data é passada como `"2027-01-31"`. Arrays não funcionam.

- Fora de `begin`, cada comando é uma transação própria, que termina com a última linha ou quando as linhas são liberadas. Dentro, `commit` e `rollback` também encerram as linhas que estão sendo lidas.
- As transações veem o que outras confirmaram. Um comando espera até 5 segundos por outra transação e depois falha.
- Versões mais antigas do Firebird podem funcionar, mas não são testadas.

O [relatório de um estoque](examples.md#report-of-a-stock) é um só programa para todos esses bancos de dados.

## PostgreSQL

Um endereço tem o usuário, a senha, o servidor e o nome do banco de dados. `postgresql://` é o mesmo:

- `postgres://ana:secret@host/shop` usa a porta habitual, e `host:5433`, outra.
- `postgres://ana:secret@host/shop?sslmode=verify-full` também confere se a conexão é criptografada e se o servidor é o certo. Sem `sslmode`, ela é criptografada se o servidor puder, mas nada é conferido. Nenhuma outra opção pode estar em um endereço.

Como no Firebird, caracteres com um significado são escritos com `%`, e um erro nunca mostra a senha. O que é omitido, como a senha, pode vir das [variáveis do PostgreSQL](https://www.postgresql.org/docs/current/libpq-envars.html).

O programa precisa da `libpq`, a biblioteca cliente: `libpq5` no Debian e no Ubuntu, `postgresql-libs` no Arch Linux, `brew install libpq` no macOS, e `libpq.dll` no Windows, que vem com o PostgreSQL. Se ela estiver em outro lugar, coloque o caminho na variável `ISIMUD_POSTGRES_LIBRARY`.

| No PostgreSQL | Leia com |
| --- | --- |
| `smallint`, `integer`, `bigint` | `int`, `float` ou `decimal` |
| `numeric` | `decimal`, com todos os dígitos, até 38 |
| `real`, `double precision` | `float` |
| `boolean` | `bool` |
| `bytea` | `bytes` |
| Qualquer outro, como `text`, `date`, `timestamptz`, `uuid`, `jsonb` e arrays | `string`, como o PostgreSQL o escreve. Os espaços que completam um `char` ficam de fora |

- O servidor decide o tipo de cada `?` pelo que está em volta. Se ele não conseguir, escreva-o, como em `cast(? as int)`.
- Os operadores do PostgreSQL que têm um `?` são escritos com dois, então `data ?? 'name'` pergunta se `data` tem `name`.
- Depois de um erro em uma transação, o PostgreSQL recusa tudo até o `rollback`, e um `commit` é um erro. Para continuar, use `savepoint`.
- As linhas vêm uma a uma. Se o programa executar outro comando antes de ler todas, as outras vão para a memória. Linhas que ninguém lê ainda vêm do servidor, então use `limit` quando só precisar de algumas.
- Um comando espera até 5 segundos pelo que outra transação bloqueou e depois falha.

Isso foi testado com as versões 14 e 18.

## MySQL

Um endereço tem o usuário, a senha, o servidor e o nome do banco de dados:

- `mysql://ana:secret@host/shop` usa a porta habitual, e `host:3307`, outra. A conexão é sempre pela rede, inclusive com `localhost`.
- `mysql://ana:secret@host/shop?ssl-mode=verify_identity&ssl-ca=/etc/shop/ca.pem` também confere se a conexão é criptografada e se o servidor é o certo, cujo certificado o arquivo garante. `ssl-mode` também pode ser `verify_ca`, `required`, `preferred` ou `disabled`. Sem ele, a conexão é criptografada se o servidor puder, mas nada é conferido. Nenhuma outra opção pode estar em um endereço.

Como nos outros servidores, caracteres com um significado são escritos com `%`, e um erro nunca mostra a senha.

O programa precisa da biblioteca cliente do MySQL 8 ou mais novo, ou da do MariaDB, que funciona como ela: `libmysqlclient21` ou `libmysqlclient24` no Ubuntu, `libmariadb3` no Debian, `mariadb-libs` no Arch Linux, `brew install mysql-client` no macOS, e `libmysql.dll` no Windows, que vem com o MySQL. Se ela estiver em outro lugar, coloque o caminho na variável `ISIMUD_MYSQL_LIBRARY`.

| No MySQL | Leia com |
| --- | --- |
| `TINYINT` a `BIGINT`, `YEAR`, `BIT` | `int`, `float` ou `decimal`. De `BIGINT UNSIGNED`, só `decimal` tem todos os números |
| `BOOLEAN`, que é um `TINYINT` | `bool` ou `int` |
| `DECIMAL` | `decimal`, com todos os dígitos, até 38 |
| `FLOAT`, `DOUBLE` | `float` |
| `BINARY`, `VARBINARY`, `BLOB` | `bytes` |
| `DATE`, `TIME`, `DATETIME`, `TIMESTAMP` | `string`, como em `2027-01-31 10:20:30` |
| `CHAR`, `VARCHAR`, `TEXT`, `JSON`, `ENUM`, `SET` | `string` |

- O MySQL não tem `returning`. Depois de um `insert`, `select last_insert_id() as id` dá o número que `auto_increment` criou.
- **O MySQL encerra uma transação sozinho** em `create`, `alter`, `drop`, `truncate` e outros que mudam mais que linhas. Entre `begin` e `commit`, eles são um erro, para que `rollback` sempre desfaça tudo. Um procedimento que faz isso não é percebido.
- Se duas transações esperam uma pela outra, o servidor desfaz uma delas inteira. O comando dela falha, assim como tudo depois dele até o `rollback`.
- Um valor que não cabe na coluna é um erro, mesmo que o servidor esteja configurado para cortá-lo.
- `call` executa um procedimento até o fim de uma vez. As primeiras linhas dele são para o programa, e as das outras consultas ficam de fora.
- Uma conexão que só pode ler só aceita comandos que começam com `select`, `with`, `show` e parecidos, e o servidor recusa mesmo assim os que mudam algo.
- As linhas vêm uma a uma, como no PostgreSQL. Um comando espera até 5 segundos pelo que outra transação bloqueou e depois falha.

Isso foi testado com as versões 8.4 e 9. Servidores do MariaDB não são testados.

## Bom saber

- Uma conexão pertence à [thread](threads.md) que a abriu. Abra uma em cada thread que precisa do banco de dados.
- O SQLite só confere chaves estrangeiras depois de `bank.run("pragma foreign_keys = on")`.
- Um erro pode ter uma parte do comando. Os valores não estão nele, a não ser que o banco de dados os coloque ali.
