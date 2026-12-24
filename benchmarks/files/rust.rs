use std::fs;
use std::io::{BufRead, BufReader};
fn main() -> std::io::Result<()> {
    let mut lines: Vec<String> = Vec::new();
    for i in 0..300000i64 {
        lines.push((i * 7 % 100003).to_string());
    }
    fs::write("numbers.txt", lines.join("\n"))?;
    let mut total: i64 = 0;
    for line in BufReader::new(fs::File::open("numbers.txt")?).lines() {
        total += line?.parse::<i64>().unwrap();
    }
    fs::remove_file("numbers.txt")?;
    println!("{}", total);
    Ok(())
}
