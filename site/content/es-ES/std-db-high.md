<!-- english: cb2f56bbdd1e -->

# std.db en el nivel alto

Lee y cambia bases de datos. Impórtala con `import std.db`. Tiene las mismas funciones en los niveles [medio](std-db-medium.md) y [bajo](std-db-low.md). Abre [SQLite](https://sqlite.org), que guarda una base de datos en un archivo, y servidores de [Firebird](https://firebirdsql.org) 3 a 5, [PostgreSQL](https://www.postgresql.org) y [MySQL](https://www.mysql.com).

| Función | Da | |
| --- | --- | --- |
| [`db.open(address)`](#open-a-database) | `db.Connection` | Abre la base de datos en una dirección como `sqlite:shop.db` |
| [`db.open_from(variable)`](#open-a-database) | `db.Connection` | Lo mismo con la dirección en una variable del sistema |
| `bank.run(sql, values)` | `int` | Ejecuta una sentencia y dice cuántas filas cambió |
| [`bank.query[User](sql, values)`](#rows-as-structs) | `db.Results` | Las filas de una consulta, cada una como una struct |
| [`bank.rows(sql, values)`](#rows-by-column) | `db.Rows` | Las filas de una consulta, para leerlas por los nombres de sus columnas |
| [`bank.begin()`](#all-or-nothing) |  | Empieza una transacción. `commit` conserva sus cambios, y `rollback` los deshace |
| `bank.close()` |  | Termina la conexión. También ocurre solo cuando nada la usa ya |
| `db.none()` | `any` | Representa `NULL` entre los valores |

Todas menos `close` y `none` pueden [fallar](errors.md), con el motivo que da la base de datos.

```isimud
~ "Pen" => "Bolígrafo"
~ "Lamp" => "Lámpara"
```

```output
1 Bolígrafo: 2.5
```

## Abre una base de datos

Una dirección empieza con el tipo de base de datos:

- `sqlite:shop.db` es un archivo, que se crea si no existe.
- `sqlite::memory:` es una base de datos que solo tiene esta conexión, y que termina con ella.
- `firebird://ana:secret@host/shop` es una base de datos de un servidor [Firebird](#firebird).
- `postgres://ana:secret@host/shop` es una base de datos de un servidor [PostgreSQL](#postgresql).
- `mysql://ana:secret@host/shop` es una base de datos de un servidor [MySQL](#mysql).

`db.open(address, read_only: true)` la abre solo para leer. La propia base de datos rechaza entonces todo cambio, diga lo que diga una sentencia, y SQLite no crea un archivo que no existe.

`db.open_from("SHOP_DB")` toma la dirección de una variable del sistema, para que no tenga que estar en el código. También acepta `read_only`.

SQLite es una biblioteca del sistema. Windows y macOS la tienen, y también la mayoría de los sistemas Linux. Si falta, abrir una base de datos falla y dice qué instalar. Si otro programa está escribiendo en el mismo archivo, una sentencia espera hasta 5 segundos.

## Valores en una sentencia

Cada `?` representa un valor, que se da en una lista en el mismo orden. Los valores nunca pasan a ser parte del texto de la sentencia, así que lo que escribió alguien no puede cambiar lo que hace. No los pongas tú en el texto.

| Valor | En SQLite |
| --- | --- |
| Números enteros y `bool` | `INTEGER`, con 1 para `true` |
| `float` | `REAL` |
| [`decimal`](numbers.md#exact-decimals) | `INTEGER` o `REAL`, con hasta 15 dígitos. Más es un error, pues SQLite no tiene fracciones exactas |
| `string` | `TEXT` |
| `list[u8]` | `BLOB` |
| `db.none()` | `NULL` |

Una llamada ejecuta una sentencia.

## Filas como structs

`bank.query[User](sql, values)` crea una struct a partir de cada fila. Cada campo recibe la columna con su nombre, en mayúsculas o minúsculas, y puede ser un número, un `bool` o una `string`. Las demás columnas quedan fuera. Una columna que falta, un `NULL` o un valor de otro tipo es un error.

Las filas se leen de una en una, así que una tabla no tiene que caber en la memoria. `all()` las da todas en una lista, y `first()` da la primera o falla si no hay ninguna.

```isimud
```

```output
```

## Filas por columna

`bank.rows(sql, values)` no necesita una struct. Pide a cada fila una columna por su nombre:

| Método | Da | |
| --- | --- | --- |
| `row.int(name)` | `int` | Un número entero |
| `row.float(name)` | `float` | Cualquier número |
| `row.decimal(name)` | `decimal` | Un número, o un texto que contiene uno |
| `row.bool(name)` | `bool` | 0 o 1 |
| `row.string(name)` | `string` | Texto, o un número como se muestra |
| `row.bytes(name)` | `list[u8]` | Los bytes de un `BLOB` o de un texto |
| `row.is_null(name)` | `bool` | Si no hay valor |

Leer un `NULL` falla. Todas menos `bytes` e `is_null` aceptan un segundo valor para darlo en su lugar:

```isimud
~ "Pen" => "Bolígrafo"
~ "Lamp" => "Lámpara"
```

```output
Bolígrafo 12 false
Lámpara 0 true
12
```

Una fila se puede leer hasta que se lee la siguiente. Guarda en variables lo que necesites de ella. `columns()` de las filas da los nombres de todas las columnas.

## Todo o nada

Entre `begin` y `commit`, los cambios van juntos. `rollback` los deshace, y también cerrar la conexión sin un `commit` o un programa que termina:

```isimud
```

```output
```

Muchos inserts también son mucho más rápidos en una transacción.

## Firebird

Una dirección tiene el usuario, la contraseña, el servidor y la base de datos, que es un nombre que conoce el servidor o una ruta en él:

- `firebird://ana:secret@host/shop` tiene el nombre `shop`, del `databases.conf` del servidor.
- `firebird://ana:secret@host:3051//data/shop.fdb` tiene otro puerto y la ruta `/data/shop.fdb`, por eso hay dos `/`.
- `firebird://ana:secret@host/C:/data/shop.fdb` tiene una ruta de Windows.

Los caracteres con un significado en una dirección se escriben con `%`, como `%40` para `@` y `%2F` para `/` en una contraseña. Un error nunca muestra la contraseña. Está más segura en una variable del sistema, para `open_from`.

El programa necesita la biblioteca cliente de Firebird: `libfbclient2` en Debian y Ubuntu, `libfbclient` en Arch Linux, y `fbclient.dll` en Windows, que viene con Firebird. Si está en otro lugar, pon su ruta en la variable `ISIMUD_FIREBIRD_LIBRARY`. La base de datos ya tiene que existir. Una biblioteca cliente de la versión 3 funciona con servidores más recientes, pero no con los tipos que llegaron en la versión 4: `INT128`, `DECFLOAT`, `NUMERIC` con más de 18 dígitos y zonas horarias.

| En Firebird | Se lee con |
| --- | --- |
| `SMALLINT`, `INTEGER`, `BIGINT` | `int`, `float` o `decimal` |
| `NUMERIC`, `DECIMAL`, `INT128`, `DECFLOAT` | `decimal`, con todos los dígitos |
| `FLOAT`, `DOUBLE PRECISION` | `float` |
| `BOOLEAN` | `bool` |
| `CHAR`, `VARCHAR`, `BLOB SUB_TYPE TEXT` | `string`. Los espacios que rellenan un `CHAR` quedan fuera |
| `DATE`, `TIME`, `TIMESTAMP` | `string`, como en `2027-01-31 10:20:30.0000` |
| Los que tienen zona horaria | `string`, como los escribe el servidor |
| `BLOB`, y texto con el juego de caracteres `OCTETS` | `bytes` |

Los valores van de la misma forma, así que una fecha se da como `"2027-01-31"`. Los arrays no funcionan.

- Fuera de `begin`, cada sentencia es una transacción propia, que termina con su última fila o cuando se sueltan las filas. Dentro, `commit` y `rollback` también terminan las filas que se están leyendo.
- Las transacciones ven lo que otras han confirmado. Una sentencia espera hasta 5 segundos a otra transacción, y después falla.
- Puede que funcionen versiones más antiguas de Firebird, pero no se prueban.

El [informe de existencias](examples.md#report-of-a-stock) es un solo programa para todas estas bases de datos.

## PostgreSQL

Una dirección tiene el usuario, la contraseña, el servidor y el nombre de la base de datos. `postgresql://` es lo mismo:

- `postgres://ana:secret@host/shop` usa el puerto habitual, y `host:5433`, otro.
- `postgres://ana:secret@host/shop?sslmode=verify-full` también comprueba que la conexión está cifrada y que el servidor es el correcto. Sin `sslmode`, se cifra si el servidor puede, pero no se comprueba nada. Ninguna otra opción puede estar en una dirección.

Como con Firebird, los caracteres con un significado se escriben con `%`, y un error nunca muestra la contraseña. Lo que se omite, como la contraseña, puede venir de las [variables de PostgreSQL](https://www.postgresql.org/docs/current/libpq-envars.html).

El programa necesita `libpq`, la biblioteca cliente: `libpq5` en Debian y Ubuntu, `postgresql-libs` en Arch Linux, `brew install libpq` en macOS, y `libpq.dll` en Windows, que viene con PostgreSQL. Si está en otro lugar, pon su ruta en la variable `ISIMUD_POSTGRES_LIBRARY`.

| En PostgreSQL | Se lee con |
| --- | --- |
| `smallint`, `integer`, `bigint` | `int`, `float` o `decimal` |
| `numeric` | `decimal`, con todos los dígitos, hasta 38 |
| `real`, `double precision` | `float` |
| `boolean` | `bool` |
| `bytea` | `bytes` |
| Cualquier otro, como `text`, `date`, `timestamptz`, `uuid`, `jsonb` y arrays | `string`, como lo escribe PostgreSQL. Los espacios que rellenan un `char` quedan fuera |

- El servidor decide el tipo de cada `?` por lo que lo rodea. Si no puede, escríbelo, como en `cast(? as int)`.
- Los operadores de PostgreSQL que tienen un `?` se escriben con dos, así que `data ?? 'name'` pregunta si `data` tiene `name`.
- Después de un error en una transacción, PostgreSQL lo rechaza todo hasta el `rollback`, y un `commit` es un error. Para seguir, usa `savepoint`.
- Las filas llegan de una en una. Si el programa ejecuta otra sentencia antes de haberlas leído todas, las demás van a la memoria. Las filas que nadie lee también llegan del servidor, así que usa `limit` cuando solo necesites unas pocas.
- Una sentencia espera hasta 5 segundos lo que bloqueó otra transacción, y después falla.

Esto se probó con las versiones 14 y 18.

## MySQL

Una dirección tiene el usuario, la contraseña, el servidor y el nombre de la base de datos:

- `mysql://ana:secret@host/shop` usa el puerto habitual, y `host:3307`, otro. La conexión siempre va por la red, también con `localhost`.
- `mysql://ana:secret@host/shop?ssl-mode=verify_identity&ssl-ca=/etc/shop/ca.pem` también comprueba que la conexión está cifrada y que el servidor es el correcto, de cuyo certificado responde el archivo. `ssl-mode` también puede ser `verify_ca`, `required`, `preferred` o `disabled`. Sin él, la conexión se cifra si el servidor puede, pero no se comprueba nada. Ninguna otra opción puede estar en una dirección.

Como con los otros servidores, los caracteres con un significado se escriben con `%`, y un error nunca muestra la contraseña.

El programa necesita la biblioteca cliente de MySQL 8 o más reciente, o la de MariaDB, que funciona como ella: `libmysqlclient21` o `libmysqlclient24` en Ubuntu, `libmariadb3` en Debian, `mariadb-libs` en Arch Linux, `brew install mysql-client` en macOS, y `libmysql.dll` en Windows, que viene con MySQL. Si está en otro lugar, pon su ruta en la variable `ISIMUD_MYSQL_LIBRARY`.

| En MySQL | Se lee con |
| --- | --- |
| `TINYINT` a `BIGINT`, `YEAR`, `BIT` | `int`, `float` o `decimal`. De `BIGINT UNSIGNED`, solo `decimal` tiene todos los números |
| `BOOLEAN`, que es un `TINYINT` | `bool` o `int` |
| `DECIMAL` | `decimal`, con todos los dígitos, hasta 38 |
| `FLOAT`, `DOUBLE` | `float` |
| `BINARY`, `VARBINARY`, `BLOB` | `bytes` |
| `DATE`, `TIME`, `DATETIME`, `TIMESTAMP` | `string`, como en `2027-01-31 10:20:30` |
| `CHAR`, `VARCHAR`, `TEXT`, `JSON`, `ENUM`, `SET` | `string` |

- MySQL no tiene `returning`. Después de un `insert`, `select last_insert_id() as id` da el número que creó `auto_increment`.
- **MySQL termina una transacción por su cuenta** con `create`, `alter`, `drop`, `truncate` y otras que cambian más que filas. Entre `begin` y `commit` son un error, para que `rollback` siempre lo deshaga todo. Un procedimiento que lo hace no se detecta.
- Si dos transacciones se esperan la una a la otra, el servidor deshace una de ellas entera. Su sentencia falla, y también todo lo que va después hasta el `rollback`.
- Un valor que no cabe en su columna es un error, aunque el servidor esté configurado para cortarlo.
- `call` ejecuta un procedimiento hasta el final de una vez. Sus primeras filas son para el programa, y las de sus otras consultas quedan fuera.
- Una conexión que solo puede leer solo acepta sentencias que empiezan con `select`, `with`, `show` y similares, y el servidor rechaza igualmente las que cambian algo.
- Las filas llegan de una en una, como con PostgreSQL. Una sentencia espera hasta 5 segundos lo que bloqueó otra transacción, y después falla.

Esto se probó con las versiones 8.4 y 9. Los servidores de MariaDB no se prueban.

## Conviene saber

- Una conexión pertenece al [hilo](threads.md) que la abrió. Abre una en cada hilo que necesite la base de datos.
- SQLite solo comprueba las claves foráneas después de `bank.run("pragma foreign_keys = on")`.
- Un error puede contener una parte de la sentencia. Los valores no están en él, salvo que la base de datos los ponga ahí.
