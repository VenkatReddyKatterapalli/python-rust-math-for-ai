// Conditional probability
fn main() {
    // The numerator stays fixed for the last two questions.
    let (impressions, returning, clicks, both) = (10.0, 4.0, 5.0, 3.0);
    assert!(both > 0.0 && both <= returning && both <= clicks);
    println!("{} {} {}", clicks / impressions, both / returning, both / clicks);
}
