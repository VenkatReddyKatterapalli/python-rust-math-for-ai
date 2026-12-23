// From a score to a probability
fn main() {
    fn sigmoid(score: f64) -> f64 {
        // Apply the exponential to the negated score.
        1.0 / (1.0 + (-score).exp())
    }
    let p = [-2.0, 0.0, 2.0].map(sigmoid);
    println!("{} {} {}", p[0], p[1], p[2]);
}
