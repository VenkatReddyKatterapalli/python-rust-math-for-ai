// Training with gradient descent
fn main() {
    let rows = [(1.0, 2.0), (2.0, 4.0), (3.0, 6.0)];
    let mut w = 0.0;
    let rate = 0.075;
    let mut history = Vec::new();
    for _ in 0..3 {
        // Compute the slope using every training example.
        let total: f64 = rows.iter().map(|&(x, y)| x*(w*x - y)).sum();
        w -= rate * 2.0 * total / rows.len() as f64;
        history.push(w);
    }
    println!("{} {} {}", history[0], history[1], history[2]);
}
