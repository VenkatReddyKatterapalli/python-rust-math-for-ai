// Variation in watch time
fn main() {
    fn spread(times: &[f64]) -> f64 {
        let n = times.len() as f64;
        let avg = times.iter().sum::<f64>() / n;
        // The square root restores the original unit, seconds.
        let total: f64 = times.iter().map(|&t| (t - avg).powi(2)).sum();
        (total / n).sqrt()
    }
    println!("{} {}", spread(&[9.0, 11.0]), spread(&[2.0, 18.0]));
}
