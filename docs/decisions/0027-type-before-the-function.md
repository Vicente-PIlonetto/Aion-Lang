# ADR 0027: The type of a function before its name, and `private`

Status: accepted, 2026-12-22. Changes ADR 0013.

## Decision

Medium and low files write the type of a result before the name of the function, as C does:

```rust
public fn int area(width: int, height: int) {
    return width * height
}

fn greet() {
    println("Hello!")
}
```

- Without a type, or with `void`, the function gives nothing.
- `throws` stays after the parameters.
- The old form, `fn area(...) -> int`, is an error that shows the new one.
- High-level files keep `-> int` after the parameters, as in Python, where it can also be
  left out.

At all three levels `private` can be written before a function, struct, enum or field. It
means the same as writing nothing. `public` and `private` cannot be together.

## Why

- The owner wants the two lower levels to look like C, and chose this form.
- `fn` stays, so a function is still easy to find and to tell from a variable.
- Parameters stay as `width: int`, the same as variables.
- One form for each level leaves one thing to learn.

## Consequences

- Every medium and low program written before has to change. There has been no release yet.
- `private` is no longer a reserved word but a keyword.
- `protected` waits for inheritance, in version 0.6.
