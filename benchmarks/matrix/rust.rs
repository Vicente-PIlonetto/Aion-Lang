fn matrix(size: usize, seed: usize) -> Vec<Vec<f64>> {
    (0..size).map(|i| (0..size).map(|j| ((i * seed + j) % 100) as f64).collect()).collect()
}
fn multiply(a: &[Vec<f64>], b: &[Vec<f64>], size: usize) -> Vec<Vec<f64>> {
    let mut result = Vec::new();
    for i in 0..size {
        let mut row = Vec::new();
        for j in 0..size {
            let mut sum = 0.0;
            for k in 0..size {
                sum += a[i][k] * b[k][j];
            }
            row.push(sum);
        }
        result.push(row);
    }
    result
}
fn main() {
    let size = 200;
    let product = multiply(&matrix(size, 3), &matrix(size, 7), size);
    let total: f64 = product.iter().flatten().sum();
    println!("{}", total as i64);
}
