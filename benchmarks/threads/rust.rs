fn count_primes(start: i64, end: i64) -> i64 {
    let mut count = 0;
    for n in start..end {
        let mut is_prime = n > 1;
        let mut divisor = 2;
        while divisor * divisor <= n {
            if n % divisor == 0 {
                is_prime = false;
                break;
            }
            divisor += 1;
        }
        if is_prime {
            count += 1;
        }
    }
    count
}
fn main() {
    let workers: Vec<_> =
        (0..80).map(|i| std::thread::spawn(move || count_primes(i * 5000, (i + 1) * 5000))).collect();
    let total: i64 = workers.into_iter().map(|worker| worker.join().unwrap()).sum();
    println!("{total}");
}
