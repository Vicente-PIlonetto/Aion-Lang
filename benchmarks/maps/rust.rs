use std::collections::HashMap;
fn main() {
    let mut counts: HashMap<i64, i64> = HashMap::new();
    let mut seed: i64 = 42;
    for _ in 0..1000000 {
        seed = (seed * 1103515245 + 12345) % 2147483648;
        *counts.entry(seed % 200000).or_insert(0) += 1;
    }
    println!("{} {}", counts.len(), counts.values().max().unwrap());
}
