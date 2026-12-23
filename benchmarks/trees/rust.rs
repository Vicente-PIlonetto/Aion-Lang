use std::rc::Rc;
struct Node {
    left: Option<Rc<Node>>,
    right: Option<Rc<Node>>,
}
fn build(depth: i64) -> Rc<Node> {
    if depth == 0 {
        return Rc::new(Node { left: None, right: None });
    }
    Rc::new(Node { left: Some(build(depth - 1)), right: Some(build(depth - 1)) })
}
fn count(node: &Option<Rc<Node>>) -> i64 {
    match node {
        None => 0,
        Some(node) => 1 + count(&node.left) + count(&node.right),
    }
}
fn main() {
    let total: i64 = (0..20).map(|_| count(&Some(build(15)))).sum();
    println!("{total}");
}
