use std::collections::HashMap;
fn main() {
    let words = ["red", "green", "blue", "black", "white", "gray", "pink"];
    let mut parts: Vec<String> = Vec::new();
    for i in 0..300000 {
        parts.push(format!("{}{}", words[i % 7], i % 1000));
    }
    let text = parts.join(" ");
    let mut counts: HashMap<String, i64> = HashMap::new();
    for word in text.split(' ') {
        *counts.entry(word.to_string()).or_insert(0) += 1;
    }
    println!("{} {} {}", text.len(), counts.len(), counts["red0"]);
}
