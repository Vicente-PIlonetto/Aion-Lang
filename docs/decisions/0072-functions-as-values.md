# ADR 0072: Functions as values

Status: accepted

## Decision

`fn(p): p.age` is a function without a name, at the high level with an expression and at the others with a block, as
in `fn(p) { return p.age }`. The name of a function is a value too. `fn int(string)` is the type of one.

- **It has copies** of the variables it uses, made where it is written, and cannot change them. What a function gives
  never depends on what happens to a variable later, and no variable has to outlive its function. Objects are shared
  as always, so a button can change what its window shows.
- **Its place tells the types** of its parameters, also in calls of functions that take types: in
  `map(items, fn(x): x * 2)`, the list tells what `x` is.
- **`items.sort(by: f)` and `sorted(items, by: f)`** call `f` once for each element. Elements with the same key stay in
  their order. The key needs an order, as numbers, strings and tuples of them have.
- **Each is a function like any other**, whose first parameters are the variables it uses. Its value is a struct of the
  copies, kept as in an `any`. For each type there is one function that finds out which one it was given and calls it,
  as for [interfaces](0035-interfaces.md). So what the compiler finds out about calls holds here too: which can fail,
  what threads share and what is only borrowed.

## Alternatives

- **`p => p.age` or `lambda p: p.age`.** The first is shorter, but adds a symbol; the second adds a word to reserve and
  translate. `fn` already says what it is.
- **Sharing the variables.** Python and JavaScript do it, and functions made in a loop then all see its last value.
- **A pointer to the code in each value.** A call would take the same time however many functions there are, but the
  compiler could not see what it leads to.

## Consequences

- In low-level files `fn i32(i32)` still is a pointer to a function of C. A function without a name can be given to
  functions of other levels there, but not kept in a variable.
- A call compares the value with each function of its type in the program, so it takes longer with many of them.
- If one function of a type can fail, every call through that type can.
- Functions cannot be compared, printed, or used while compiling.
