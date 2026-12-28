# Interfaces

An interface lists methods. A struct, enum or class that names it has to have them all, and then fits wherever the interface is asked for:

<!-- high -->

```isimud
interface Shape:
    fn area(self) -> float

struct Circle(Shape):
    radius: float
    fn area(self) -> float: return 3.14 * self.radius ** 2

struct Square(Shape):
    side: float
    fn area(self) -> float: return self.side ** 2

fn show(shape: Shape):
    println("{round(shape.area(), 2)}")

shapes: list[Shape] = [Circle(radius: 1), Square(side: 3)]
for shape in shapes: show(shape)
```

```output
3.14
9.0
```

<!-- medium -->

```isimud
levelDefine: medium

interface Shape {
    fn float area(self)
}

struct Circle(Shape) {
    radius: float
    fn float area(self) { return 3.0 * self.radius * self.radius }
}

struct Square(Shape) {
    side: float
    fn float area(self) { return self.side * self.side }
}

fn void show(shape: Shape) { println(shape.area()) }

fn main() {
    let shapes: list[Shape] = [Circle(radius: 1), Square(side: 3)]
    for shape in shapes { show(shape) }
}
```

```output
3.0
9.0
```

<!-- low -->

```isimud
levelDefine: low

interface Shape {
    fn f64 area(self)
}

struct Circle(Shape) {
    radius: f64
    fn f64 area(self) { return 3.0 * self.radius * self.radius }
}

struct Square(Shape) {
    side: f64
    fn f64 area(self) { return self.side * self.side }
}

fn void show(shape: Shape) { println(shape.area()) }

fn main() {
    let shapes: list[Shape] = [Circle(radius: 1), Square(side: 3)]
    for shape in shapes { show(shape) }
}
```

```output
3.0
9.0
```

<!-- all -->

## The compiler checks them

Leaving a method out is an error:

<!-- high -->

```isimud error
interface Named:
    fn name(self) -> string

struct Dog(Named):
    age: int

println(Dog(age: 3).age)
```

```output
error: `Dog` has no method `name`, which `Named` needs
 --> main.imud:4:12
  |
4 | struct Dog(Named):
  |            ^^^^^
```

<!-- medium -->

```isimud error
levelDefine: medium

interface Sized { fn int size(self) }

struct Box(Sized) { width: int }

fn main() {}
```

```output
error: `Box` has no method `size`, which `Sized` needs
 --> main.imud:5:12
  |
5 | struct Box(Sized) { width: int }
  |            ^^^^^
```

<!-- low -->

```isimud error
levelDefine: low

interface Sized { fn i32 size(self) }

struct Box(Sized) { width: i32 }

fn main() {}
```

```output
error: `Box` has no method `size`, which `Sized` needs
 --> main.imud:5:12
  |
5 | struct Box(Sized) { width: i32 }
  |            ^^^^^
```

<!-- all -->

## Several at once

A type can have several interfaces, with commas between them. For a class, they come after the class it extends, if there is one: `class Dog(Animal, Named)`.

<!-- high -->

```isimud
interface Named:
    fn name(self) -> string

interface Priced:
    fn price(self) -> int

struct Book(Named, Priced):
    title: string
    cents: int
    fn name(self) -> string: return self.title
    fn price(self) -> int: return self.cents

fn label(item: Named): println("Name: {item.name()}")
fn charge(item: Priced): println("Price: {item.price()}")

book = Book(title: "Dune", cents: 1290)
label(book)
charge(book)
```

```output
Name: Dune
Price: 1290
```

<!-- medium -->

```isimud
levelDefine: medium

interface Sized { fn int size(self) }
interface Priced { fn int price(self) }

struct Box(Sized, Priced) {
    width: int
    fn int size(self) { return self.width * self.width }
    fn int price(self) { return self.width * 5 }
}

fn void measure(item: Sized) { println("Size: {item.size()}") }
fn void charge(item: Priced) { println("Price: {item.price()}") }

fn main() {
    let box = Box(width: 4)
    measure(box)
    charge(box)
}
```

```output
Size: 16
Price: 20
```

<!-- low -->

```isimud
levelDefine: low

interface Reader { fn i32 read(self) }
interface Writer { fn void write(self, value: i32) }

class Cell(Reader, Writer) {
    value: i32 = 0
    fn i32 read(self) { return self.value }
    fn void write(self, value: i32) { self.value = value }
}

fn void copy(from: Reader, to: Writer) { to.write(from.read()) }

fn main() {
    let a: Cell = Cell(value: 7)
    let b: Cell = Cell()
    copy(a, b)
    println(b.value)
}
```

```output
7
```

<!-- all -->

An interface can also [take types](generics.md#ask-for-something), as in `interface Comparable[T]`.
