<!-- english: e382d2e700a1 -->

# std.time en el nivel medio

El reloj, las esperas y las fechas. Impórtala con `import std.time`. Tiene las mismas funciones en los niveles [alto](std-time-high.md) y [bajo](std-time-low.md).

| Función | Da | |
| --- | --- | --- |
| `time.now()` | `float` | Segundos desde el inicio de 1970, en UTC |
| `time.monotonic()` | `float` | Segundos de un reloj que nunca va hacia atrás, para medir cuánto tarda algo |
| `time.sleep(seconds)` |  | Espera al menos ese tiempo |
| `time.today()` | `DateTime` | La fecha y la hora actuales donde está el equipo |
| `time.local(seconds)` | `DateTime` | La fecha de un momento donde está el equipo |
| `time.utc(seconds)` | `DateTime` | La fecha de un momento en UTC |
| `time.date(year, month, day)` | `DateTime` | Una fecha. Pueden seguir `hour`, `minute`, `second` y `offset` |
| `time.parse(text)` | `DateTime` | La fecha de un texto como `2026-12-25 14:30:00` |

| De un `DateTime` | Da | |
| --- | --- | --- |
| `year, month, day, hour, minute, second` | `int` | Sus partes |
| `offset` | `int` | Cuántos segundos va por delante de UTC |
| `timestamp()` | `float` | El momento, como lo da `time.now()` |
| `weekday()` | `int` | De 1, lunes, a 7, domingo |
| `day_of_year()` | `int` | De 1 a 366 |
| `text()` | `string` | Como en `2026-12-25 14:30:00` |
| `format(pattern)` | `string` | La fecha con otro formato |

`date`, `parse` y `format` pueden fallar, lo que lanza un [error](errors.md): la función que las llama lleva `throws`, o lo trata con `try`.

## Fechas

Un `DateTime` es una struct, así que se puede copiar y comparar con `==`. Para moverlo, cambia su timestamp: un día tiene 86400 segundos.

```isimud
~ "%d/%m/%Y at %H:%M" => "%d/%m/%Y a las %H:%M"
~ "weekday {party.weekday()}" => "día de la semana {party.weekday()}"
```

```output
2026-12-25 20:30:00
25/12/2026 a las 20:30
día de la semana 5
26
```

## Formatos

`format` cambia `%Y` por el año, `%m` por el mes, `%d` por el día, `%H` por la hora, `%M` por el minuto, `%S` por el segundo y `%%` por un `%`. Cualquier otra letra después de un `%` es un error.

`parse` lee `2026-12-25`, `2026-12-25 14:30:00` y `2026-12-25T14:30:00`, los dos últimos también con `Z` o una diferencia como `-03:00` al final. Sin una diferencia, la fecha está en UTC. Una fecha que no existe, como el 30 de febrero, es un error.

## Cuánto tarda algo

Usa `monotonic` y no `now`, pues el sistema puede corregir su reloj mientras el programa se ejecuta:

```isimud
```

```output
```

## Límites

- Un `DateTime` tiene segundos enteros. La fracción de un momento se deja fuera.
- Los momentos no cuentan los segundos intercalares, como en otros lenguajes.
- Las únicas zonas horarias son UTC y la del equipo.
