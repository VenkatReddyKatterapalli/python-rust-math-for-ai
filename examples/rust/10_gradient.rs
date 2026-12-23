// Derivatives and gradient checks
fn main() {
    fn loss(w: f64) -> f64 {
        (14.0 / 3.0) * (w - 2.0).powi(2)
    }
    let (w, h) = (1.0, 1e-4);
    // Measure the slope across a small interval.
    let gradient = (28.0 / 3.0) * (w - 2.0);
    let estimate = (loss(w + h) - loss(w - h)) / (2.0 * h);
    println!("{} {}", gradient, estimate);
}
