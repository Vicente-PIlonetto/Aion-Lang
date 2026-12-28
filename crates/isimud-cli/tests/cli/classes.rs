//! Classes, objects and when they are freed.

use super::*;

#[test]
fn objects_of_classes_are_shared() {
    let high = "levelDefine: high
class Counter:
    n: int
    names: list[string]
    fn add(self, by = 1):
        self.n += by
        return self.n
    fn note(self, name: string):
        self.names.append(name)
        self.names[0] = 'first ' + self.names[0]
    fn label(self): return 'n'
    fn joined(self):
        text = 'x'
        self.names[0] = self.names[0] + self.change()
        return self.names[0] + text
    fn change(self):
        self.names[0] = 'new'
        return ' end'

a = Counter(n: 1, names: [])
b = a
b.add()
b.n = b.n * 10
println(a.n)
println(a.add(5))
a.note('x')
println(b)
println(a == b)
println(a == Counter(n: 25, names: ['first x']))
println(b.joined())
all = [a, b, Counter(n: 0, names: [])]
for c in all: c.n += 1
println(all[0].n + all[2].n)
println(all.contains(b))
copy = all
copy[0].n = 7
println(all[1].n)
d = {'a': a}
d['a'].n = 8
println(a.n)
fn change(c: Counter): c.n = 100
change(a)
println(b.n)
x: any = a
println(x == b)
match x:
    Counter as c: c.n = 3
    else: pass
println(a.n)

struct Pair:
    left: Counter
    right: Counter
p = Pair(left: a, right: a)
q = p
q.left.n = 55
println(p.right.n)

enum Maybe[T]:
    Some(value: T)
    None
class Node:
    value: int
    next: Maybe[Node]
fn total(node: Node) -> int:
    match node.next:
        Some(next): return node.value + total(next)
        None: return node.value
first = Node(value: 1, next: Maybe.None)
first = Node(value: 2, next: Maybe.Some(first))
println(total(first))
class Stack[T]:
    items: list[T]
    fn push(self, item: T): self.items.append(item)
    fn pop(self) -> T: return self.items.pop()
s = Stack(items: ['a'])
s.push('b')
s.push('c')
println(s.pop() + s.pop())
";
    assert_eq!(
        output_without_leaks("classes_shared", high),
        "20\n25\nCounter(n: 25, names: [\"first x\"])\ntrue\nfalse\nfirst x endx\n28\ntrue\n\
         7\n8\n100\ntrue\n3\n55\n3\ncb\n"
    );
}

#[test]
fn classes_extend_others() {
    let high = "levelDefine: high
interface Named:
    fn name(self) -> string

class Animal(Named):
    age: int
    fn name(self) -> string: return 'animal'
    fn sound(self) -> string: return '...'
    fn talk(self): return '{self.name()} says {self.sound()} at {self.age}'

class Dog(Animal):
    fn name(self): return 'dog'
    fn sound(self): return 'woof'

class Puppy(Dog):
    toy: string
    fn sound(self): return super.sound() + ' ' + self.toy
    fn talk(self): return 'puppy: ' + super.talk()

fn hear(a: Animal): return a.talk()
fn kind(a: Animal):
    match a:
        Puppy as p: return 'puppy with {p.toy}'
        Dog: return 'dog'
        else: return 'animal'

all: list[Animal] = [Animal(age: 1), Dog(age: 2), Puppy(age: 3, toy: 'ball')]
for a in all: println('{hear(a)}, {kind(a)}')
println(all)
all[2].age += 1
names: list[Named] = [all[1], Puppy(age: 4, toy: 'rope'), all[2]]
for n in names: println(n.name())
dog: Dog = Puppy(age: 9, toy: 'x')
animal: Animal = dog
println(animal == dog)
x: any = dog
match x:
    Dog as d: println(d.talk())
    else: println('?')
";
    assert_eq!(
        output_without_leaks("classes_extend", high),
        "animal says ... at 1, animal\ndog says woof at 2, dog\n\
         puppy: dog says woof ball at 3, puppy with ball\n\
         [Animal(age: 1), Dog(age: 2), Puppy(age: 3, toy: \"ball\")]\n\
         dog\ndog\ndog\ntrue\npuppy: dog says woof x at 9\n"
    );
    let medium = "levelDefine: medium
import shapes
class Square(shapes.Shape) {
    side: float
    fn float area(self) { return self.side * self.side }
    fn void grow(self) throws { self.side += 1.0; if self.side > 3.0 { throw \"big\" } }
}
fn main() {
    let s = Square(name: 5, side: 2.0)
    let shape: shapes.Shape = s
    try { shape.grow(); println(shape.area()); shape.grow() } catch e { println(e) }
    println(shapes.twice(s))
    println(s.name)
}
";
    let shapes = "levelDefine: medium
public class Shape {
    public name: int
    public fn float area(self) { return 0.0 }
    public fn void grow(self) throws { }
}
public fn float twice(s: Shape) { s.name = 6; return s.area() * 2.0 }
";
    let files = [("t.imud", medium), ("shapes.imud", shapes)];
    let out = with_files("classes_medium", &files, &["run", "t.imud"]);
    assert_eq!(stderr(&out), "");
    assert_eq!(stdout(&out), "9.0\nbig\n32.0\n6\n");
    let low = "levelDefine: low
class Device {
    base: u32
    data: [u8; 4]
    fn u32 read(self, at: u32) { return self.base + at }
    fn void set(self, v: u8) { self.data[1] = v }
}
class Fast(Device) { fn u32 read(self, at: u32) { return super.read(at) * 2 } }
fn main() {
    let d: Device = Fast(base: 4, data: [0; 4])
    d.set(9)
    d.base += 1
    println(d.read(1)); println(d.data[1]); println(d.data)
}
";
    assert_eq!(
        output_without_leaks("classes_low", low),
        "12\n9\n[0, 9, 0, 0]\n"
    );
}

#[test]
fn mistakes_with_classes_are_explained() {
    let start = "levelDefine: high
class A:
    x: int
    fn f(self) -> int: return self.x
    fn g(self, n): return n
    fn h(self): return super.f()
class B(A):
    y: int
struct S:
    x: int
b = B(x: 1, y: 2)
"
    .replace("    fn h(self): return super.f()\n", "");
    let cases = [
        ("B(y: 1)", "field `x` of `B` has no value"),
        ("a: B = A(x: 1)", "expected `B`, found `A`"),
        ("class C(A):\n    x: int", "`A` already has a field `x`"),
        ("class C(A):\n    f: int", "`A` already has a method `f`"),
        (
            "class C(A):\n    fn x(self): return 1",
            "`A` already has a field `x`",
        ),
        (
            "class C(A):\n    fn f(self) -> string: return 'a'",
            "`f` is `string` here, but `int` in `A`",
        ),
        (
            "class C(A):\n    fn f(self): return 'a'",
            "`f` gives `string`, but `int` in `A`",
        ),
        (
            "class C(A):\n    fn f(self, n: int) -> int: return 1",
            "`f` takes 1, but 0 parameters",
        ),
        (
            "class C(A):\n    fn g(self, n): return n",
            "`g` of `A` cannot be replaced",
        ),
        (
            "class C(A, B):\n    z: int",
            "a class can extend only one other",
        ),
        ("class C(C):\n    z: int", "class `C` extends itself"),
        (
            "class C(D):\n    z: int\nclass D(C):\n    w: int",
            "extends itself",
        ),
        (
            "struct T(A):\n    z: int",
            "a struct cannot extend the class `A`",
        ),
        ("class C(S):\n    z: int", "`S` is not an interface"),
        ("class C[T](A):\n    x: T", "`A` already has a field `x`"),
        ("b.z = 1", "class `B` has no field `z`"),
        ("b.x = 'a'", "expected `int`, found `string`"),
        (
            "class C:\n    z: int\n    fn f(self): return super.f()",
            "`super` is only for methods of a class that extends another",
        ),
        ("println(b < b)", "cannot be applied"),
        ("println(b == S(x: 1))", "cannot be applied to `B` and `S`"),
        ("match b:\n    A: pass\n    else: pass", "is always"),
        (
            "match b:\n    S: pass\n    else: pass",
            "a `B` is never `S`",
        ),
    ];
    for (index, (text, message)) in cases.iter().enumerate() {
        let text = format!("{start}{text}\npass\n");
        let test = format!("classes_{index}");
        let shown = errors_with_files(&test, &[("t.imud", &text)], "t.imud");
        assert!(shown.contains(message), "{text}\n{shown}");
        assert_eq!(shown.matches("error:").count(), 1, "{text}\n{shown}");
    }
}

#[test]
fn methods_can_change_an_object_while_it_is_read() {
    let text = r#"levelDefine: high
class Bag:
    items: list[string]
    name: string
    fn grow(self) -> int:
        self.items = ['new' + self.name, 'other' + self.name]
        self.name = self.name + '!'
        return 1
    fn all(self):
        println(self.items[self.grow()])
        self.items[self.grow()] = self.name + '?'
        self.name += str(self.grow())
        println(self.name)
        self.name, self.items = self.items[0], [self.name]
        println('{self.name} {self.items}')
        for x in self.items: self.items.append(x + 'z')
        println(self.items)
        println(self.items.contains(self.items[self.grow()]))
        println(len(self.items[0:self.grow()]))
        self.items.insert(self.grow(), str(self.grow()))
        println(self.items)
        self.items.remove('1')
        x = self.items.pop() + str(self.grow()) + self.items.pop()
        println(x)
b = Bag(items: ['a', 'b'], name: 'n')
b.all()
enum Maybe[T]:
    Some(value: T)
    None
class Node:
    n: int
    text: string
    next: Maybe[Node]
head = Node(n: 0, text: 'x{1}', next: Maybe.None)
for i in range(200000): head = Node(n: i, text: 'x{i}', next: Maybe.Some(head))
count = 0
node = head
while true:
    count += 1
    match node.next:
        Some(next): node = next
        None: break
println(count)
head.next = Maybe.None
class Tree[T]:
    value: T
    kids: list[Tree[T]]
    fn add(self, value: T) -> Tree[T]:
        kid = Tree(value: value, kids: [])
        self.kids.append(kid)
        return kid
    fn count(self) -> int:
        n = 1
        for kid in self.kids: n += kid.count()
        return n
t = Tree(value: 'r', kids: [])
c = t.add('a').add('b').add('c')
c.value = 'changed'
t.kids[0].kids[0].value += '!'
println(t)
println(t.count())
"#;
    let expected = r#"b
n!!1
newn!! ["n!!1"]
["n!!1", "n!!1z"]
true
1
["newnewn!!!!!", "1", "othernewn!!!!!"]
othernewn!!!!!1othernewn!!!!!!
200001
Tree(value: "r", kids: [Tree(value: "a", kids: [Tree(value: "b!", kids: [Tree(value: "changed", kids: [])])])])
4
"#;
    assert_eq!(output_without_leaks("classes_order", text), expected);
}

#[test]
fn replaced_methods_are_found_at_every_depth() {
    let text = r#"levelDefine: high
class Base:
    n: int
    fn step(self, by: int) -> int:
        if by == 9: raise 'nine'
        return self.n + by
    fn run(self): return self.step(1) + self.step(2)
class Mid(Base):
    fn step(self, by): return super.step(by) * 10
class Leaf(Mid):
    tag: string
    fn step(self, by): 
        if by == 5: raise self.tag
        return super.step(by) + 1
class Other(Base): pass
class Empty: pass
class Loud(Empty):
    fn hi(self): return 'hi'
things: list[Base] = [Base(n: 1), Mid(n: 1), Leaf(n: 1, tag: 't'), Other(n: 2)]
for t in things: println(t.run())
for t in things:
    try: println(t.step(5))
    except e: println(e)
    try: println(t.step(9))
    except e: println(e)
println(Empty())
println([Loud()])
println(Loud().hi())
println(Loud() == Loud())
l = [1, 2]
println({'k': things[2]}['k'].run())
a: any = [things[2]]
println(a)
interface Runs:
    fn run(self) -> int
class R(Base, Runs):
    z: int
r: Runs = R(n: 1, z: 2)
println(r.run())
println(r)
r2 = r
println(r == r2)
println(r == R(n: 1, z: 2))
"#;
    let expected = r#"5
50
52
7
6
nine
60
nine
t
nine
7
nine
Empty
[Loud]
hi
false
52
[Leaf(n: 1, tag: "t")]
5
R(n: 1, z: 2)
true
false
"#;
    assert_eq!(output_without_leaks("classes_depth", text), expected);
}

#[test]
fn an_object_in_itself_cannot_be_written() {
    let text = r#"levelDefine: high
class Node:
    n: int
    others: list[Node]
a = Node(n: 1, others: [])
a.others.append(a)
println(a.others[0].others[0].n)
println(a == a.others[0])
println(a)
"#;
    let message = "stack overflow while writing a value";
    assert_program_panics("classes_cycle", text, "1\ntrue\n", message);
}

#[test]
fn objects_run_their_drop_once_nothing_leads_to_them() {
    let high = r#"levelDefine: high
class Noisy:
    name: string
    fn drop(self): println('drop ' + self.name)
    fn hi(self): return self.name
class Loud(Noisy):
    level: int
    fn drop(self): println('loud {self.level}')
class Quiet(Loud): pass
fn scope():
    a = Noisy(name: 'a')
    b = a
    println('in scope')
    return b.name + '!'
println(scope())
x = Noisy(name: 'x')
x = Noisy(name: 'y')
println('changed')
Noisy(name: 'temporary')
println(Noisy(name: 'read').hi())
all: list[Noisy] = [Loud(name: 'l', level: 1), Quiet(name: 'q', level: 2)]
all.pop()
println('popped')
all.clear()
println('cleared')
fn fail():
    n = Noisy(name: 'failing')
    raise 'broken'
try: fail()
except e: println(e)
class Careful:
    log: list[string]
    fn drop(self):
        try: raise 'inner'
        except e: println('caught ' + e)
        self.log.append('end')
        println(self.log)
fn outer():
    c = Careful(log: ['start'])
    raise 'outer'
try: outer()
except e: println(e)
class Owner:
    kids: map[string, Kid]
    log: list[string]
class Kid:
    name: string
    owner: list[Owner]
    fn drop(self):
        for o in self.owner:
            o.log.append(self.name)
            if o.kids.contains('c') and self.name == 'a': o.kids.remove('c')
            println('{self.name} sees {len(o.kids)}')
o = Owner(kids: {}, log: [])
o.kids['a'] = Kid(name: 'a', owner: [o])
o.kids['b'] = Kid(name: 'b', owner: [])
o.kids['c'] = Kid(name: 'c', owner: [o])
o.kids['d'] = Kid(name: 'd', owner: [])
o.kids.remove('a')
println(o.log)
println(o.kids['b'].name + o.kids['d'].name)
o.kids.clear()
class Box[T]:
    value: T
    fn drop(self): println('box of {self.value}')
fn boxes():
    p = Box(value: 3)
    q = Box(value: Noisy(name: 'inside'))
boxes()
class Chain:
    n: int
    next: list[Chain]
    fn drop(self):
        if self.n % 100000 == 0: println(self.n)
        self.next = []
chain = Chain(n: 0, next: [])
for i in range(1, 200001): chain = Chain(n: i, next: [chain])
chain = Chain(n: 7, next: [])
many: list[Chain] = []
for i in range(1, 200001): many.append(Chain(n: i, next: [Chain(n: 1, next: [])]))
many = []
class Self:
    home: list[Self]
    name: string
    fn leave(self, from: Home):
        from.guest = []
        self.name += '?'
        println('still ' + self.name)
    fn drop(self): println('left ' + self.name)
class Home:
    guest: list[Self]
h = Home(guest: [Self(home: [], name: 'guest')])
h.guest[0].leave(h)
fn pick(n: Noisy) -> int: return 0
words = ['p', 'q']
println(words[pick(Noisy(name: 'index'))])
a: any = Noisy(name: 'any')
a = 1
println('end')
"#;
    let expected = r#"in scope
drop a
a!
drop x
changed
drop temporary
drop read
read
loud 2
drop q
popped
loud 1
drop l
cleared
drop failing
broken
caught inner
["start", "end"]
outer
c sees 2
a sees 2
["a", "c"]
bd
box of Noisy(name: "inside")
drop inside
box of 3
200000
100000
0
200000
100000
still guest?
left guest?
drop index
p
drop any
end
drop y
"#;
    assert_eq!(output_without_leaks("drop_high", high), expected);
    let medium = r#"levelDefine: medium
import std.string
class Base { n: int; fn void drop(self) { println(self.n) } }
class File(Base) {
    public name: string
    fn void drop(self) { println(self.name) }
}
fn int use() { let f = File(n: 3, name: "f"); if f.n == 3 { return f.n * 2 }; return 0 }
fn main() { println(use()); if true { let g = File(n: 4, name: "g") }; println("after") }
"#;
    assert_eq!(
        output_without_leaks("drop_medium", medium),
        "f\n3\n6\ng\n4\nafter\n"
    );
    let low = r#"levelDefine: low
import std.memory
class Buffer {
    at: *u8
    fn void drop(self) { unsafe { memory.free(self.at) }; println("freed") }
}
fn main() {
    unsafe {
        let b: Buffer = Buffer(at: memory.alloc::<u8>(16))
        println("made")
    }
    println("end")
}
"#;
    assert_eq!(output_without_leaks("drop_low", low), "made\nfreed\nend\n");
}

#[test]
fn a_drop_cannot_keep_its_object_or_fail() {
    let kept = r#"levelDefine: high
saved: list[int] = []
class Holder:
    kept: list[Bad]
class Bad:
    where: Holder
    fn drop(self): self.where.kept.append(self)
h = Holder(kept: [])
Bad(where: h)
println('no')
"#;
    let message = "an object was kept by its own `drop`";
    assert_program_panics("drop_kept", kept, "", message);
    let failing = r#"levelDefine: high
class Bad:
    n: int
    fn drop(self):
        raise 'from drop'
Bad(n: 1)
println('no')
"#;
    let out = with_files("drop_fails", &[("t.imud", failing)], &["run", "t.imud"]);
    assert_eq!(stdout(&out), "");
    assert_eq!(stderr(&out), "unhandled error: from drop at t.imud:5:9\n");
}

#[test]
fn mistakes_with_drop_are_explained() {
    let high = [
        (
            "struct S:\n    x: int\n    fn drop(self): pass",
            "only a class can have a `drop`",
        ),
        (
            "class A:\n    x: int\n    fn drop(self, n: int): pass",
            "`drop` takes only `self`",
        ),
        (
            "class A:\n    x: int\n    fn drop(self) -> int: return 1",
            "`drop` cannot give a result",
        ),
        (
            "class A:\n    x: int\n    fn drop(self): return 1",
            "`drop` cannot give a result",
        ),
        (
            "class A[T]:\n    x: T\n    fn drop(self): return self.x\nA(x: 1)\nA(x: 'a')",
            "`drop` cannot give a result",
        ),
        (
            "class A:\n    x: int\n    fn drop(self): pass\nA(x: 1).drop()",
            "`drop` cannot be called",
        ),
        (
            "class A:\n    x: int\n    fn drop(self): pass\nclass B(A):\n    fn drop(self): super.drop()",
            "`drop` cannot be called",
        ),
        (
            "interface I:\n    fn drop(self)",
            "an interface cannot have a `drop`",
        ),
        (
            "class A:\n    x: int\n    fn drop(self): self.y = 1",
            "has no field `y`",
        ),
    ];
    let medium = [
        (
            "class A { x: int; fn void drop(self) throws { } }",
            "`drop` cannot fail",
        ),
        (
            "enum E { A; fn void drop(self) { } }",
            "only a class can have a `drop`",
        ),
    ];
    let high = high.map(|(text, message)| (format!("levelDefine: high\n{text}\npass\n"), message));
    let medium = medium.map(|(text, message)| {
        (
            format!("levelDefine: medium\n{text}\nfn main() {{ }}\n"),
            message,
        )
    });
    for (index, (text, message)) in high.iter().chain(&medium).enumerate() {
        let test = format!("drop_{index}");
        let shown = errors_with_files(&test, &[("t.imud", text)], "t.imud");
        assert!(shown.contains(message), "{text}\n{shown}");
        assert_eq!(shown.matches("error:").count(), 1, "{text}\n{shown}");
    }
}

#[test]
fn objects_can_be_left_out_with_null() {
    assert_eq!(
        output_without_leaks(
            "null_h",
            r#"levelDefine: high

class Node:
    value: int
    next: Node?

class Stack:
    top: Node?
    size: int

    fn push(self, value: int):
        self.top = Node(value: value, next: self.top)
        self.size += 1

    fn pop(self):
        first = self.top
        if first == null:
            raise "the stack is empty"
        self.top = first.next
        self.size -= 1
        return first.value

class Tree:
    root: Branch?

    fn insert(self, key: int):
        self.root = grow(self.root, key)

class Branch:
    key: int
    left: Branch?
    right: Branch?

fn grow(branch: Branch?, key: int) -> Branch:
    if branch == null:
        return Branch(key: key)
    if key < branch.key:
        branch.left = grow(branch.left, key)
    elif key > branch.key:
        branch.right = grow(branch.right, key)
    return branch

fn height(branch: Branch?) -> int:
    if not branch: return 0
    return 1 + max(height(branch.left), height(branch.right))

fn walk(branch: Branch?, found: list[int]):
    if branch:
        found = walk(branch.left, found)
        found.append(branch.key)
        found = walk(branch.right, found)
    return found

fn find(branch: Branch?, key: int):
    while branch != null:
        if key == branch.key: return branch
        branch = branch.left if key < branch.key else branch.right
    return null

stack = Stack(size: 0)
for i in range(4): stack.push(i * i)
println(stack.pop(), stack.pop(), stack.size)
println(stack.top)
tree = Tree()
for key in [50, 30, 70, 20, 40, 60, 80, 30]: tree.insert(key)
println(walk(tree.root, []), height(tree.root))
println(find(tree.root, 60), find(tree.root, 65))
println(find(tree.root, 65) == null, find(tree.root, 40) != null, tree.root == find(tree.root, 50))
nodes: list[Node?] = [null] * 3
nodes[1] = Node(value: 7)
println(nodes, nodes == [null, nodes[1], null])
last: Node? = null
println(last, "{last}")
try:
    println(stack.pop(), stack.pop(), stack.pop())
except e:
    println(e)
"#
        ),
        r#"9 4 2
Node(value: 1, next: Node(value: 0, next: null))
[20, 30, 40, 50, 60, 70, 80] 3
Branch(key: 60, left: null, right: null) null
true true true
[null, Node(value: 7, next: null), null] true
null null
the stack is empty
"#
    );
    assert_eq!(
        output_without_leaks(
            "null_m",
            r#"levelDefine: medium
import std.string

class Animal {
    name: string
    fn string speak(self) { return "..."; }
}
class Dog(Animal) {
    friend: Animal?
    fn string speak(self) { return "woof"; }
}
fn Animal? pick(n: int) {
    if n == 0 { return null; }
    if n == 1 { return Animal(name: "cat"); }
    return Dog(name: "rex")
}
fn main() {
    for i in 0..3 {
        let found = pick(i)
        if found == null { println("none") } else { println("{found.name} {found.speak()}") }
    }
    let dog = Dog(name: "bo", friend: pick(1))
    println(dog)
    let same: Animal? = dog
    println(same == dog)
    println(dog == dog.friend)
    let whole: Animal = same
    println(whole.speak())
    var map: map[string, Animal?] = {"a": null, "b": dog}
    println(map["b"].speak())
}
"#
        ),
        r#"none
cat ...
rex woof
Dog(name: "bo", friend: Animal(name: "cat"))
true
false
woof
woof
"#
    );
    assert_eq!(
        output_without_leaks(
            "null_found",
            r#"levelDefine: high
class N:
    v: int
    next: N?
x = null
if x == null: x = N(v: 3)
while x:
    print(x.v, "")
    x = x.next
println(x)
fn last(n: N):
    here = n
    while here.next: here = here.next
    return here
fn g(n: N):
    if n.v > 1: return n.next
    return n
fn h(x):
    if x == 1: return N(v: x)
    return null
println(last(N(v: 1, next: N(v: 2))), g(N(v: 2)), g(N(v: 1)), h(1), h(2))
"#
        ),
        r#"3 null
N(v: 2, next: null) null N(v: 1, next: null) N(v: 1, next: null) null
"#
    );
    let class = "levelDefine: high\nclass N:\n    v: int\n    next: N?\n";
    for (index, (text, message)) in [
        ("x: int? = null", "`int` cannot be `null`"),
        ("x: N = null", "a `N` cannot be `null`"),
        (
            "fn f(n: N): return n.v\nf(null)",
            "write its type as `N?` to allow that",
        ),
        ("x = null", "nothing tells the type of this `null`"),
        (
            "fn f(): return null\nprintln(f())",
            "nothing tells the type of this `null`",
        ),
        (
            "fn f(n: N): return n.v\nx: N? = null\nprintln(f(x))",
            "panic: the object is `null` at t.imud:8:11",
        ),
        (
            "x: N? = null\nx.v = 3",
            "panic: the object is `null` at t.imud:7:1",
        ),
        (
            "x: N? = null\nprintln(x.next.v)",
            "panic: the object is `null` at t.imud:7:",
        ),
        ("x: N? = null\ny: any = x", "panic: the object is `null`"),
        (
            "x: N = N(v: 1)\ny: N? = null\nx = y",
            "panic: the object is `null` at t.imud:8:5",
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let text = format!("{class}# Its use\n{text}\n");
        let out = with_files(
            &format!("null_{index}"),
            &[("t.imud", &text)],
            &["run", "t.imud"],
        );
        assert!(stderr(&out).contains(message), "{text}\n{}", stderr(&out));
    }
}

#[test]
fn classes_have_constructors_access_and_abstract_methods() {
    assert_eq!(
        output_without_leaks(
            "objects_high",
            r#"levelDefine: high

class Account:
    const LIMIT = 1000
    const NAMES: list[string] = ["a", "b"]
    private balance: float = 0
    protected log: list[string] = []
    owner: string

    fn init(self, owner, first: float = 5):
        self.owner = owner
        self.deposit(first)

    fn deposit(self, amount: float):
        if amount > Account.LIMIT: raise "too much for {self.owner}"
        self.balance += amount
        self.log.append("+{amount}")

    fn total(self): return self.balance

    fn open(owner):
        return Account(owner)

    private fn secret(self): return 42
    fn ask(self): return self.secret()

class Savings(Account):
    rate: float
    history: list[int] = []

    fn init(self, owner: string, rate: float):
        self.rate = rate
        super.init(owner, 100)

    fn grow(self):
        self.deposit(self.total() * self.rate)
        self.log.append("grown")
        return self.log

class Plain(Account):
    note: string = "none"

abstract class Shape:
    name: string = "shape"
    abstract fn area(self) -> float
    protected abstract fn sides(self) -> int
    fn show(self): return "{self.name}: {self.area()} with {self.sides()} sides"
    fn unit(): return Square(1)

class Square(Shape):
    side: float
    fn init(self, side: float):
        self.side = side
        self.name = "square"
    fn area(self): return self.side ** 2
    protected fn sides(self): return 4

class Circle(Shape):
    radius: float
    fn area(self): return 3 * self.radius * self.radius
    protected fn sides(self): return 0

class Box[T]:
    items: list[T] = []
    last: T
    fn init(self, first: T):
        self.last = first
        self.items.append(first)
    fn add(self, item: T):
        self.items.append(item)
        self.last = item
    fn of(a: T, b: T) -> Box[T]:
        box = Box(a)
        box.add(b)
        return box

enum Level:
    Low
    High
    const COUNT = 2
    fn parse(text: string) -> Level:
        return Level.High if text == "high" else Level.Low

struct Point:
    x: int
    y: int = 0
    fn origin() -> Point: return Point(x: 0)

a = Account("ana")
b = Account.open("bia")
b.deposit(20.5)
println(a.total(), b.total(), a.ask())
s = Savings("caio", 0.5)
println(s.grow(), s.total(), s.owner)
println(Plain("dora").note, Plain("eva", 1).total())
println(Account.LIMIT, Savings.LIMIT, Account.NAMES, Savings.open("x").owner)
shapes: list[Shape] = [Square(3), Circle(radius: 2), Shape.unit()]
for shape in shapes: println(shape.show())
box = Box("a")
box.add("b")
println(box.items, box.last, Box(3).last, Box.of(1, 2).items, Box[float](1).last)
println(Level.parse("high"), Level.COUNT, Point.origin(), Point(x: 1, y: 2))
try:
    a.deposit(5000)
except e:
    println(e)
println(a)
"#
        ),
        r#"5.0 25.5 42
["+100.0", "+50.0", "grown"] 150.0 caio
none 1.0
1000 1000 ["a", "b"] x
square: 9.0 with 4 sides
shape: 12.0 with 0 sides
square: 1.0 with 4 sides
["a", "b"] b 3 [1, 2] 1.0
High 2 Point(x: 0, y: 0) Point(x: 1, y: 2)
too much for ana
Account(balance: 5.0, log: ["+5.0"], owner: "ana")
"#
    );
    assert_eq!(
        output_without_leaks(
            "objects_fail",
            r#"levelDefine: medium
import std.string

class Base {
    name: string
    fn init(self, name: string, fails: bool) throws {
        self.name = name
        println("open {name}")
        if fails { throw "base failed" }
    }
    fn drop(self) { println("close {self.name}") }
}
class Part {
    id: int
    fn drop(self) { println("part {self.id} gone") }
}
class Child(Base) {
    part: Part
    size: int
    fn init(self, fails_first: bool, fails_last: bool) throws {
        self.part = Part(id: 7)
        super.init("child", fails_first)
        if fails_last { throw "child failed" }
        self.size = 3
    }
    fn drop(self) { println("child of size {self.size} ends") }
}
struct Vector {
    const ZERO: int = 0
    x: int = 1
    y: int = 2
    fn Vector unit() { return Vector() }
    fn int sum(self) { return self.x + self.y + Vector.ZERO }
}
fn void attempt(a: bool, b: bool) {
    try {
        let child = Child(a, b)
        println("made {child.size}")
    } catch error { println("caught {error}") }
}
fn main() {
    attempt(false, false)
    attempt(false, true)
    attempt(true, false)
    println(Vector.unit().sum() + Vector(x: 10).sum())
    var one: Part? = Part(id: 1)
    one = null
    println("end")
}
"#
        ),
        r#"open child
made 3
child of size 3 ends
close child
part 7 gone
open child
close child
part 7 gone
caught child failed
open child
part 7 gone
caught base failed
15
part 1 gone
end
"#
    );
    assert_eq!(
        output_without_leaks(
            "objects_low",
            r#"levelDefine: low
class C {
    x: i32
    protected y: i32 = 1
    const M: i32 = 4
    fn init(self, x: i32) { self.x = x + C.M; }
    fn void hi(self) { println(self.x + self.y); }
    fn C make() { return C(2); }
}
fn main() {
    let c: C = C.make();
    c.hi();
}
"#
        ),
        "7\n"
    );
    let out = isimud(&repo_root(), &["run", "examples/high/bank_accounts.imud"]);
    assert!(
        stdout(&out).ends_with("Ana has only 149.0\n"),
        "{}",
        stderr(&out)
    );
}

#[test]
fn mistakes_with_the_members_of_classes_are_explained() {
    for (index, (text, message)) in [
        (
            "class C:\n    x: int\n    fn init(self): pass\nC()\n",
            "`init` can end without a value for `x` of `C`",
        ),
        (
            "class C:\n    x: int\n    fn init(self, a: int):\n        if a > 1: self.x = 1\nC(1)\n",
            "`init` can end without a value for `x` of `C`",
        ),
        (
            "class C:\n    x: int\n    fn init(self):\n        println(self.x)\n        self.x = 1\nC()\n",
            "`x` of `C` may not have a value yet",
        ),
        (
            "class C:\n    x: int\n    fn init(self):\n        self.go()\n        self.x = 1\n    fn go(self): pass\nC()\n",
            "`x` of `C` may not have a value yet",
        ),
        (
            "class C:\n    x: int\n    fn init(self): self.x = 1\nclass D(C):\n    fn init(self): self.x = 2\nD()\n",
            "this has to call `super.init(...)`, as `C` has an `init`",
        ),
        (
            "class C:\n    x: int\n    fn init(self): self.x = 1\nclass D(C):\n    fn init(self):\n        println(self)\n        super.init()\nD()\n",
            "`self` is used before `super.init(...)` made its part",
        ),
        (
            "class C:\n    x: int\n    fn init(self): self.x = 1\nclass D(C):\n    y: int\nD()\n",
            "`D` needs an `init`, as that of `C` gives `y` no value",
        ),
        (
            "class C:\n    x: int\n    fn init(self): self.x = 1\nC().init()\n",
            "`init` cannot be called on an object",
        ),
        (
            "class C:\n    x: int\n    fn init(self, x: int): self.x = x\nC(y: 1)\n",
            "`C` has no parameter `y`",
        ),
        (
            "class C:\n    x: int\n    fn init(self, x: int): self.x = x\nC()\nC(1, 2)\n",
            "`C` takes 1 argument, but 2 were given",
        ),
        (
            "class C:\n    x: int\n    fn init(self):\n        self.x = 1\n        return 5\nC()\n",
            "function `init` does not return a value",
        ),
        (
            "struct C:\n    x: int\n    fn init(self): pass\nprintln(C(x: 1))\n",
            "only a class can have an `init`",
        ),
        (
            "class C:\n    x: int = 0\nclass D(C):\n    fn init(self): super.init()\nD()\n",
            "`C` has no `init` to call",
        ),
        (
            "class C:\n    x: int = 0\n    fn init(self): pass\nclass D(C):\n    fn f(self): super.init()\nD().f()\n",
            "only an `init` can call `super.init(...)`",
        ),
        (
            "abstract class A:\n    abstract fn f(self) -> int\nA()\n",
            "`A` is abstract, so it has no objects of its own",
        ),
        (
            "abstract class A:\n    abstract fn f(self) -> int\nclass B(A):\n    x: int = 0\nB()\n",
            "`B` has no method `f`, which `A` leaves to it",
        ),
        (
            "abstract class A:\n    abstract fn f(self): pass\n",
            "an `abstract` method has no body",
        ),
        (
            "class A:\n    abstract fn f(self)\n",
            "only an `abstract class` can have `abstract` methods",
        ),
        (
            "abstract class A:\n    abstract fn f(self) -> int\nclass B(A):\n    fn f(self): return super.f()\nB().f()\n",
            "`f` of `A` is abstract, so it has nothing to run",
        ),
        (
            "abstract struct A:\n    x: int\n",
            "only a class, or a method of one, can be `abstract`",
        ),
        (
            "abstract class A:\n    abstract fn f(self, x)\n",
            "the parameters of an `abstract` method need a type",
        ),
        (
            "class C:\n    private x: int = 1\nprintln(C().x)\n",
            "field `x` of `C` is private",
        ),
        (
            "class C:\n    x: int = 1\n    private fn f(self): pass\nC().f()\n",
            "method `f` of `C` is private",
        ),
        (
            "class C:\n    private x: int = 1\nclass D(C):\n    fn f(self): return self.x\nD().f()\n",
            "field `x` of `D` is private",
        ),
        (
            "class C:\n    protected x: int = 1\nprintln(C().x)\n",
            "field `x` of `C` is protected",
        ),
        (
            "struct C:\n    protected x: int\n",
            "only what is in a class can be `protected`",
        ),
        (
            "class C:\n    private fn f(self): pass\nclass D(C):\n    fn f(self): pass\nD()\n",
            "`f` of `C` is private, so it cannot be replaced",
        ),
        (
            "class C:\n    fn f(self): pass\nclass D(C):\n    private fn f(self): pass\nD()\n",
            "`f` is private here, but not in `C`",
        ),
        (
            "class C:\n    x: int\n    private fn init(self): self.x = 1\nC()\n",
            "as its `init` is private",
        ),
        (
            "class C:\n    fn make(): return 1\n    const M = 3\n    fn g(self): return self.make() + self.M\nC().g()\n",
            "call it as `C.make(...)`",
        ),
        (
            "class C:\n    fn g(self): pass\nC.g()\nC.nope()\nC.g\n",
            "class `C` has no function or constant `nope`",
        ),
        (
            "fn f(): return 1\nclass C:\n    const M = f()\n    const M = 2\n    x: int = f()\n    y: int = \"a\"\nC()\n",
            "`f` is not a `const fn`, so it cannot run while compiling",
        ),
        (
            "fn f():\n    const M = 1\nf()\n",
            "a constant goes outside functions, or in a type",
        ),
        (
            "class Box[T]:\n    items: list[T] = []\n    fn empty() -> Box[T]: return Box[T]()\nprintln(Box[int].empty(), Box[string].empty().items)\nBox.empty()\n",
            "write it, as in `Box[int].empty`",
        ),
        (
            "class C:\n    x: int\n    fn init(self):\n        self.x = 1\n        self.go()\n    fn go(self): pass\nclass D(C):\n    y: int\n    fn init(self):\n        super.init()\n        self.y = 2\nD()\n",
            "the `init` of `C` uses the whole object, but `y` has no value yet",
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let text = format!("levelDefine: high\n{text}");
        let out = with_files(&format!("members_{index}"), &[("t.imud", &text)], &["run", "t.imud"]);
        assert!(stderr(&out).contains(message), "{text}\n{}", stderr(&out));
    }
    let library = "levelDefine: high
public class C:
    x: int = 1
    public y: int = 2
    public const K = 9
public class D:
    x: int
    fn init(self, x: int): self.x = x
    public fn make(): return D(1)
";
    let main = "levelDefine: high
import lib
println(lib.C().y, lib.C.K, lib.D.make())
";
    let files = [("t.imud", main), ("lib.imud", library)];
    let out = with_files("members_public", &files, &["run", "t.imud"]);
    assert_eq!(stdout(&out), "2 9 D(x: 1)\n", "{}", stderr(&out));
    for (index, (text, message)) in [
        ("println(lib.C(x: 3))", "field `x` of `lib.C` is not public"),
        ("println(lib.C().x)", "field `x` of `lib.C` is not public"),
        (
            "println(lib.D(1))",
            "`lib.D` cannot be created here, as its `init` is not public",
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let text = format!("levelDefine: high\nimport lib\n{text}\n");
        let files = [("t.imud", text.as_str()), ("lib.imud", library)];
        let out = with_files(&format!("members_lib_{index}"), &files, &["run", "t.imud"]);
        assert!(stderr(&out).contains(message), "{text}\n{}", stderr(&out));
    }
}

#[test]
fn a_failed_init_drops_what_was_made_and_sorted_tuples_end_with_nan() {
    let high = r#"levelDefine: high
class Root:
    a: string = "root"
    fn drop(self): println("root {self.a}")
class Base(Root):
    name: string = "ready"
    fn drop(self): println("base {self.name}")
class Child(Base):
    n: int
    fn init(self, n):
        self.name = "set"
        if n > 1: raise "stop"
        self.n = n
    fn drop(self): println("child {self.n}")
class Last(Child):
    fn init(self): super.init(2)
    fn drop(self): println("last")
class Open:
    name: string
    fn drop(self): println("open {self.name}")
class Closed(Open):
    fn init(self): raise "none"
try: Child(2)
except e: println(e)
try: Last()
except e: println(e)
try: Closed()
except e: println(e)
Child(1)
n = 0.0 / 0.0
pairs = [(n, 3), (1.0, 2), (n, 1), (0.5, 9)]
pairs.sort()
println(pairs)
deep = [((n, 'b'), 1), ((n, 'a'), 2), ((2.0, 'c'), 3)]
deep.sort()
println(deep)
println((n, 1) < (1.0, 2), (n, 1) == (n, 1), (1.0, n) < (2.0, n))
"#;
    assert_eq!(
        output_without_leaks("made_by_defaults", high),
        r#"stop
stop
none
child 1
base set
root root
[(0.5, 9), (1.0, 2), (nan, 1), (nan, 3)]
[((2.0, "c"), 3), ((nan, "a"), 2), ((nan, "b"), 1)]
false false true
base set
root root
base set
root root
"#
    );
}

#[test]
fn objects_that_lead_back_to_themselves_are_freed() {
    let program = r#"levelDefine: high
class Node:
    name: string
    next: Node?
    others: list[Node] = []
    by_name: map[string, Node] = {}
    extra: any = 0
    fn drop(self): println("drop {self.name}")

fn ring(names: list[string]):
    nodes = [Node(name: name) for name in names]
    for i in range(len(nodes)):
        nodes[i].next = nodes[(i + 1) % len(nodes)]

fn itself():
    a = Node(name: "list")
    a.others.append(a)
    b = Node(name: "map")
    b.by_name["me"] = b
    c = Node(name: "any")
    c.extra = c
    d = Node(name: "inside")
    d.extra = [d]

class Parent:
    children: list[Child] = []
class Child:
    parent: Parent?
    leaf: Leaf
class Leaf:
    text: string
    fn drop(self): println("leaf {self.text}")

fn family():
    p = Parent()
    for i in range(3): p.children.append(Child(parent: p, leaf: Leaf(text: "{i}")))

ring(["a", "b", "c"])
itself()
family()
kept = Node(name: "kept")
kept.next = kept
shared = [Node(name: "shared")]
shared[0].others = shared
println("end")
"#;
    assert_eq!(
        output_without_leaks("ways_back", program),
        r#"end
drop a
drop b
drop c
drop list
drop map
drop any
drop inside
drop kept
drop shared
leaf 0
leaf 1
leaf 2
"#
    );
    let program = r#"levelDefine: high
# Many cycles: the collector has to run on the way.
class Counter:
    dropped: int = 0
    most: int = 0
    made: int = 0
class Node:
    counter: Counter
    next: Node?
    data: list[int] = []
    fn drop(self): self.counter.dropped += 1
counter = Counter()
live = Node(counter: counter)
at = live
for i in range(2000):
    n = Node(counter: counter)
    at.next = n
    at = n
at.next = live
for i in range(100000):
    a = Node(counter: counter)
    b = Node(counter: counter, next: a)
    a.next = b
    a.data = [i, i + 1]
    counter.made += 2
    counter.most = max(counter.most, counter.made - counter.dropped)
println(counter.made, counter.most < 60000, counter.dropped > 100000)
count = 1
at = live.next
while at != live:
    count += 1
    at = at.next
println(count)
"#;
    assert_eq!(
        output_without_leaks("many_cycles", program),
        r#"200000 true true
2001
"#
    );
    let program = r#"levelDefine: high
# What a `drop` does while its cycle is taken apart.
class Log:
    lines: list[string] = []
class Node:
    name: string
    log: Log
    peer: Node?
    fn drop(self):
        other = self.peer
        if other != null:
            self.log.lines.append("{self.name} saw {other.name}")
            other.peer = null
        if len(self.name) < 3:
            extra = Node(name: self.name + "+", log: self.log)
            extra.peer = extra
fn make(log: Log):
    a = Node(name: "a", log: log)
    b = Node(name: "b", log: log, peer: a)
    a.peer = b
class Base:
    me: Base?
    fn drop(self): println("base")
class Sub(Base):
    text: string = "sub"
    fn init(self, fails: bool):
        self.me = self
        if fails: raise "no"
    fn drop(self): println(self.text)
log = Log()
make(log)
Sub(false)
try: Sub(true)
except e: println(e)
println(log.lines)
"#;
    assert_eq!(
        output_without_leaks("drops_in_cycles", program),
        r#"no
[]
sub
base
base
"#
    );
    let program = r#"levelDefine: medium
import std.string
interface Item { fn string name(self) }
class Holder(Item) {
    items: list[Item] = []
    failed: any = 0
    fn string name(self) { return "holder" }
    fn void drop(self) { println("dropped {len(self.items)}") }
}
class Tree[T] {
    value: T
    parent: Tree[T]?
    children: list[Tree[T]] = []
    fn Tree[T] add(self, value: T) {
        let child = Tree(value: value, parent: self)
        self.children.append(child)
        return child
    }
}
enum Link { None; To(holder: Holder, name: string) }
class Chain { link: Link; fn void drop(self) { println("chain") } }
class Odd(Holder) { chain: Chain? }
fn void deep(tree: Tree[string], depth: int) {
    if depth == 0 { return }
    for i in 0..3 { deep(tree.add("n{depth}{i}"), depth - 1) }
}
fn main() {
    let holder = Holder()
    holder.items.append(holder)
    let odd = Odd()
    odd.chain = Chain(link: Link.To(odd, "x"))
    let tree = Tree[string](value: "root")
    deep(tree, 7)
    var long = Tree(value: 0)
    for i in 0..30000 { long = long.add(i) }
    println("{len(tree.children)} {long.value}")
    for i in 0..3 {
        let round = Holder()
        round.failed = round
        println("round {i}")
    }
    println("end")
}
"#;
    assert_eq!(
        output_without_leaks("cycles_through_types", program),
        r#"3 29999
round 0
round 1
round 2
end
dropped 1
dropped 0
chain
dropped 0
dropped 0
dropped 0
"#
    );
    let program = r#"levelDefine: high
# The parts of a cycle that something else still uses stay.
class Node:
    name: string
    next: Node?
    items: list[Node] = []
    fn drop(self): println("drop {self.name}")
class Big:
    node: Node?
    fn drop(self): println("big")
fn part():
    a = Node(name: "a")
    b = Node(name: "b", next: a)
    a.next = b
    a.items = [a, b]
    return a.items
fn fill():
    for i in range(12000):
        n = Quiet()
        n.me = n
class Quiet:
    me: Quiet?
items = part()
fill()
println(len(items), items[0].name, items[1].next.name)
items = []
fill()
println("after")
"#;
    assert_eq!(
        output_without_leaks("cycles_in_use", program),
        r#"2 a a
drop a
drop b
after
"#
    );
    // A `drop` that makes a new cycle each time.
    let program = r#"levelDefine: high
class Count:
    made: int = 0
class Node:
    count: Count
    me: Node?
    fn drop(self):
        if self.count.made < 40:
            self.count.made += 1
            next = Node(count: self.count)
            next.me = next
        else: println("last")
fn make():
    node = Node(count: Count())
    node.me = node
make()
"#;
    assert_eq!(output_without_leaks("cycles_from_drops", program), "last\n");
    let kept = r#"levelDefine: high
class Log:
    nodes: list[Node] = []
class Node:
    log: Log
    next: Node?
    fn drop(self): self.log.nodes.append(self)
fn make(log: Log):
    a = Node(log: log)
    b = Node(log: log, next: a)
    a.next = b
log = Log()
for i in range(6000): make(log)
println("end")
"#;
    let out = with_files("kept_from_a_cycle", &[("t.imud", kept)], &["run", "t.imud"]);
    assert_eq!(
        stderr(&out),
        "panic: an object was kept by its own `drop`\n"
    );
    assert_eq!(out.status.code(), Some(101));
}
