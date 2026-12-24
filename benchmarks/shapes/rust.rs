trait Shape {
    fn area(&self) -> i64;
}
struct Square {
    side: i64,
}
struct Rectangle {
    width: i64,
    height: i64,
}
impl Shape for Square {
    fn area(&self) -> i64 {
        self.side * self.side
    }
}
impl Shape for Rectangle {
    fn area(&self) -> i64 {
        self.width * self.height
    }
}
fn main() {
    let mut shapes: Vec<Box<dyn Shape>> = Vec::new();
    let mut seed: i64 = 42;
    for i in 0..1000 {
        seed = (seed * 1103515245 + 12345) % 2147483648;
        if seed / 65536 % 2 == 0 {
            shapes.push(Box::new(Square { side: i % 10 }));
        } else {
            shapes.push(Box::new(Rectangle { width: i % 10, height: 3 }));
        }
    }
    let mut total = 0;
    for _ in 0..20000 {
        for shape in &shapes {
            total += shape.area();
        }
    }
    println!("{}", total);
}
