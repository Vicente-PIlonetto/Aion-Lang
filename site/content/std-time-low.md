# std.time at the low level

The clock, waiting, and dates. Import it with `import std.time`. It has the same functions at the [high](std-time-high.md) and [medium](std-time-medium.md) levels.

| Function | Gives | |
| --- | --- | --- |
| `time.now()` | `f64` | Seconds since the start of 1970, in UTC |
| `time.monotonic()` | `f64` | Seconds of a clock that never goes back, to measure how long something takes |
| `time.sleep(seconds)` |  | Waits at least so long |
| `time.today()` | `DateTime` | The current date and time where the computer is |
| `time.local(seconds)` | `DateTime` | The date of a moment where the computer is |
| `time.utc(seconds)` | `DateTime` | The date of a moment in UTC |
| `time.date(year, month, day)` | `DateTime` | A date. `hour`, `minute`, `second` and `offset` can follow |
| `time.parse(text)` | `DateTime` | The date in a text such as `2026-12-25 14:30:00` |

| Of a `DateTime` | Gives | |
| --- | --- | --- |
| `year, month, day, hour, minute, second` | `i64` | Its parts |
| `offset` | `i64` | How many seconds it is ahead of UTC |
| `timestamp()` | `f64` | The moment, as `time.now()` gives it |
| `weekday()` | `i64` | From 1, Monday, to 7, Sunday |
| `day_of_year()` | `i64` | From 1 to 366 |
| `text()` | `string` | As in `2026-12-25 14:30:00` |
| `format(pattern)` | `string` | The date in another form |

`date`, `parse` and `format` can fail, which throws an [error](errors.md): the function that calls them has `throws`, or handles it with `try`.

## Dates

A `DateTime` is a struct, so it can be copied and compared with `==`. To move it, change its timestamp: a day has 86400 seconds.

```isimud
levelDefine: low

import std.time

fn main() throws {
    let party: time.DateTime = time.date(2026, 12, 25, 20, 30);
    println(party.text());
    println(party.format("%d/%m/%Y at %H:%M"));
    println("weekday {party.weekday()}");
    let next_day: time.DateTime = time.utc(party.timestamp() + 86400.0);
    println(next_day.day);
}
```

```output
2026-12-25 20:30:00
25/12/2026 at 20:30
weekday 5
26
```

## Formats

`format` replaces `%Y` with the year, `%m` with the month, `%d` with the day, `%H` with the hour, `%M` with the minute, `%S` with the second and `%%` with a `%`. Any other letter after a `%` is an error.

`parse` reads `2026-12-25`, `2026-12-25 14:30:00` and `2026-12-25T14:30:00`, the last two also with `Z` or an offset such as `-03:00` at the end. Without an offset, the date is in UTC. A date that does not exist, such as February 30, is an error.

## How long something takes

Use `monotonic` and not `now`, as the system can correct its clock while the program runs:

```isimud
levelDefine: low

import std.time

fn main() {
    let start: f64 = time.monotonic();
    time.sleep(0.02);
    let passed: f64 = time.monotonic() - start;
    println(passed >= 0.02);
}
```

```output
true
```

## Limits

- A `DateTime` has whole seconds. The fraction of a moment is left out.
- Moments do not count leap seconds, as in other languages.
- The only time zones are UTC and that of the computer.
