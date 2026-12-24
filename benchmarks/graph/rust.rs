fn main() {
    let count: i64 = 100000;
    let mut seed: i64 = 42;
    let mut edges: Vec<Vec<i64>> = Vec::new();
    for _ in 0..count {
        let mut ends = Vec::new();
        for _ in 0..5 {
            seed = (seed * 1103515245 + 12345) % 2147483648;
            ends.push(seed % count);
        }
        edges.push(ends);
    }
    let mut total = 0;
    for start in 0..10 {
        let mut distances = vec![-1i64; count as usize];
        distances[start as usize] = 0;
        let mut queue = vec![start];
        let mut next = 0;
        while next < queue.len() {
            let node = queue[next] as usize;
            next += 1;
            for &end in &edges[node] {
                if distances[end as usize] < 0 {
                    distances[end as usize] = distances[node] + 1;
                    queue.push(end);
                }
            }
        }
        total += distances.iter().sum::<i64>();
    }
    println!("{}", total);
}
