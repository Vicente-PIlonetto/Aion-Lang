# Extend a class

A class can start from another one. It gets the fields and methods of that class, adds its own, and can replace methods:

<!-- high -->

```isimud
class Animal:
    name: string
    fn sound(self): return "..."
    fn speak(self): println("{self.name} says {self.sound()}")

class Dog(Animal):
    fn sound(self): return "woof"

class Cat(Animal):
    lives: int = 9
    fn sound(self): return "meow"

animals: list[Animal] = [Dog(name: "Rex"), Cat(name: "Tom"), Animal(name: "It")]
for animal in animals: animal.speak()
```

```output
Rex says woof
Tom says meow
It says ...
```

<!-- medium -->

```isimud
levelDefine: medium
import std.string

class Animal {
    name: string
    fn string sound(self) { return "..." }
    fn void speak(self) { println("{self.name} says {self.sound()}") }
}

class Dog(Animal) {
    fn string sound(self) { return "woof" }
}

class Cat(Animal) {
    lives: int = 9
    fn string sound(self) { return "meow" }
}

fn main() {
    let animals: list[Animal] = [Dog(name: "Rex"), Cat(name: "Tom"), Animal(name: "It")]
    for animal in animals { animal.speak() }
}
```

```output
Rex says woof
Tom says meow
It says ...
```

<!-- low -->

```isimud
levelDefine: low

class Shape {
    fn i32 sides(self) { return 0 }
    fn void show(self) { println("{self.sides()} sides") }
}

class Triangle(Shape) {
    fn i32 sides(self) { return 3 }
}

class Square(Shape) {
    size: i32 = 1
    fn i32 sides(self) { return 4 }
}

fn main() {
    let shapes: list[Shape] = [Triangle(), Square(), Shape()]
    for shape in shapes { shape.show() }
}
```

```output
3 sides
4 sides
0 sides
```

<!-- all -->

The method that runs is that of the object, whatever the type of the variable. A class extends at most one other.

## Use what was there with super

A method that replaces another one can still call it. An `init` calls that of the class it extends, which gives the fields from there their values:

<!-- high -->

```isimud
class Person:
    name: string
    fn init(self, name: string): self.name = name
    fn describe(self): return self.name

class Student(Person):
    school: string
    fn init(self, name: string, school: string):
        super.init(name)
        self.school = school
    fn describe(self): return super.describe() + ", from " + self.school

println(Student("Bia", "the art school").describe())
```

```output
Bia, from the art school
```

<!-- medium -->

```isimud
levelDefine: medium
import std.string

class Person {
    name: string
    fn init(self, name: string) { self.name = name }
    fn string describe(self) { return self.name }
}

class Student(Person) {
    school: string
    fn init(self, name: string, school: string) {
        super.init(name)
        self.school = school
    }
    fn string describe(self) { return super.describe() + ", from " + self.school }
}

fn main() {
    println(Student("Bia", "the art school").describe())
}
```

```output
Bia, from the art school
```

<!-- low -->

```isimud
levelDefine: low

class Device {
    address: u64
    fn init(self, address: u64) { self.address = address }
    fn u64 end(self) { return self.address + 1 }
}

class Screen(Device) {
    size: u64
    fn init(self, address: u64, size: u64) {
        super.init(address)
        self.size = size
    }
    fn u64 end(self) { return super.end() + self.size }
}

fn main() {
    println(Screen(1000, 24).end())
}
```

```output
1025
```

<!-- all -->

## Leave a method to others

An `abstract` class cannot make objects itself. Its `abstract` methods have no body, and every class that extends it has to write them:

<!-- high -->

```isimud
abstract class Report:
    title: string
    protected abstract fn lines(self) -> list[string]

    fn show(self):
        println("== {self.title}")
        for line in self.lines(): println(line)

class Sales(Report):
    amounts: list[int]
    protected fn lines(self) -> list[string]:
        return ["{len(self.amounts)} sales", "{sum(self.amounts)} in total"]

Sales(title: "Monday", amounts: [20, 35]).show()
```

```output
== Monday
2 sales
55 in total
```

<!-- medium -->

```isimud
levelDefine: medium
import std.string

abstract class Report {
    title: string
    protected abstract fn string body(self)

    fn void show(self) {
        println("== {self.title}")
        println(self.body())
    }
}

class Sales(Report) {
    amounts: list[int]
    protected fn string body(self) { return "{len(self.amounts)} sales" }
}

fn main() {
    Sales(title: "Monday", amounts: [20, 35]).show()
}
```

```output
== Monday
2 sales
```

<!-- low -->

```isimud
levelDefine: low

abstract class Sensor {
    protected scale: i32 = 10
    abstract fn i32 read(self)

    fn i32 value(self) { return self.read() * self.scale }
}

class Fixed(Sensor) {
    fn i32 read(self) { return 4 }
}

fn main() {
    println(Fixed().value())
}
```

```output
40
```

<!-- all -->

A class that leaves one out is an error:

<!-- high -->

```isimud error
abstract class Shape:
    abstract fn area(self) -> float

class Square(Shape):
    side: float

println(Square(side: 2).area())
```

```output
error: `Square` has no method `area`, which `Shape` leaves to it
 --> main.imud:4:7
  |
4 | class Square(Shape):
  |       ^^^^^^
  = help: write it, or declare an `abstract class Square`
```

<!-- medium -->

```isimud error
levelDefine: medium

abstract class Shape { abstract fn float area(self) }

class Square(Shape) { side: float }

fn main() {}
```

```output
error: `Square` has no method `area`, which `Shape` leaves to it
 --> main.imud:5:7
  |
5 | class Square(Shape) { side: float }
  |       ^^^^^^
  = help: write it, or declare an `abstract class Square`
```

<!-- low -->

```isimud error
levelDefine: low

abstract class Shape { abstract fn f64 area(self) }

class Square(Shape) { side: f64 }

fn main() {}
```

```output
error: `Square` has no method `area`, which `Shape` leaves to it
 --> main.imud:5:7
  |
5 | class Square(Shape) { side: f64 }
  |       ^^^^^^
  = help: write it, or declare an `abstract class Square`
```

<!-- all -->

`protected` members, such as the one above, are for the class and those that extend it. To ask for methods without giving any fields, use an [interface](interfaces.md).
