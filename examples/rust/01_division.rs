// Click-through rate
fn main() {
    // The types of the operands decide how division works.
    let clicks: i32 = 3;
    let impressions: i32 = 8;
    let whole = clicks / impressions;
    let rate = clicks as f64 / impressions as f64;
    println!("{} {} {}", whole, rate, 100.0 * rate);
}
