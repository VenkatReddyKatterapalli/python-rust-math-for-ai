// Linear regression and squared error
fn main() {
    fn mse(w: f64, data: &[(f64, f64)]) -> f64 {
        // One squared prediction error per row.
        let total: f64 = data.iter().map(|&(x, y)| (w*x - y).powi(2)).sum();
        total / data.len() as f64
    }
    let rows = [(1.0, 2.0), (2.0, 4.0), (3.0, 6.0)];
    println!("{} {} {}", mse(1.0, &rows), mse(2.0, &rows), mse(3.0, &rows));
}
