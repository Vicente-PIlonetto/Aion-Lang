<!-- english: e382d2e700a1 -->

# std.time no nível médio

O relógio, esperas e datas. Importe-a com `import std.time`. Ela tem as mesmas funções nos níveis [alto](std-time-high.md) e [baixo](std-time-low.md).

| Função | Dá | |
| --- | --- | --- |
| `time.now()` | `float` | Segundos desde o início de 1970, em UTC |
| `time.monotonic()` | `float` | Segundos de um relógio que nunca volta, para medir quanto algo demora |
| `time.sleep(seconds)` |  | Espera pelo menos esse tempo |
| `time.today()` | `DateTime` | A data e a hora atuais no lugar do computador |
| `time.local(seconds)` | `DateTime` | A data de um momento no lugar do computador |
| `time.utc(seconds)` | `DateTime` | A data de um momento em UTC |
| `time.date(year, month, day)` | `DateTime` | Uma data. `hour`, `minute`, `second` e `offset` podem vir depois |
| `time.parse(text)` | `DateTime` | A data em um texto como `2026-12-25 14:30:00` |

| De um `DateTime` | Dá | |
| --- | --- | --- |
| `year, month, day, hour, minute, second` | `int` | As partes dele |
| `offset` | `int` | Quantos segundos está à frente do UTC |
| `timestamp()` | `float` | O momento, no formato de `time.now()` |
| `weekday()` | `int` | De 1, segunda-feira, a 7, domingo |
| `day_of_year()` | `int` | De 1 a 366 |
| `text()` | `string` | Como em `2026-12-25 14:30:00` |
| `format(pattern)` | `string` | A data em outro formato |

`date`, `parse` e `format` podem falhar, o que lança um [erro](errors.md): a função que as chama tem `throws`, ou o trata com `try`.

## Datas

Um `DateTime` é uma struct, então pode ser copiado e comparado com `==`. Para movê-lo, mude o timestamp: um dia tem 86400 segundos.

```isimud
~ "%d/%m/%Y at %H:%M" => "%d/%m/%Y às %H:%M"
~ "weekday {party.weekday()}" => "dia da semana {party.weekday()}"
```

```output
2026-12-25 20:30:00
25/12/2026 às 20:30
dia da semana 5
26
```

## Formatos

`format` troca `%Y` pelo ano, `%m` pelo mês, `%d` pelo dia, `%H` pela hora, `%M` pelo minuto, `%S` pelo segundo e `%%` por um `%`. Qualquer outra letra depois de um `%` é um erro.

`parse` lê `2026-12-25`, `2026-12-25 14:30:00` e `2026-12-25T14:30:00`, os dois últimos também com `Z` ou uma diferença como `-03:00` no fim. Sem uma diferença, a data está em UTC. Uma data que não existe, como 30 de fevereiro, é um erro.

## Quanto algo demora

Use `monotonic`, e não `now`, pois o sistema pode corrigir o relógio enquanto o programa roda:

```isimud
```

```output
```

## Limites

- Um `DateTime` tem segundos inteiros. A fração de um momento é deixada de fora.
- Os momentos não contam segundos intercalares, como em outras linguagens.
- Os únicos fusos horários são o UTC e o do computador.
