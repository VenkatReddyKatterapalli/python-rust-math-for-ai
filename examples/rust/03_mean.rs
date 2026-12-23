// Functions and the mean
fn main() {
    fn mean(times: &[f64]) -> f64 {
        // Read the borrowed values without taking the array.
        assert!(!times.is_empty());
        times.iter().sum::<f64>() / times.len() as f64
    }
    let times = [4.0, 6.0, 8.0, 30.0];
    println!("{} {}", mean(&times[..3]), mean(&times));
}
