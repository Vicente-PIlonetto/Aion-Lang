fn sift(items: &mut [i64], start: usize, end: usize) {
    let mut root = start;
    while 2 * root + 1 < end {
        let mut child = 2 * root + 1;
        if child + 1 < end && items[child] < items[child + 1] {
            child += 1;
        }
        if items[root] >= items[child] {
            break;
        }
        items.swap(root, child);
        root = child;
    }
}
fn main() {
    let count = 500000;
    let mut seed: i64 = 42;
    let mut items = Vec::new();
    for _ in 0..count {
        seed = (seed * 1103515245 + 12345) % 2147483648;
        items.push(seed);
    }
    for start in (0..count / 2).rev() {
        sift(&mut items, start, count);
    }
    for end in (1..count).rev() {
        items.swap(0, end);
        sift(&mut items, 0, end);
    }
    println!("{} {} {}", items[0], items[250000], items[499999]);
}
