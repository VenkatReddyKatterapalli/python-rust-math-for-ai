// Counting with conditions
fn main() {
    // A mutable counter can change on each pass.
    let seconds = [4, 15, 21, 8, 17];
    let mut count = 0;
    for time in seconds {
        if time >= 15 {
            count += 1;
        }
    }
    println!("{} {}", count, count as f64 / seconds.len() as f64);
}
