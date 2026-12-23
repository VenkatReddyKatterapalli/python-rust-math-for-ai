// Mini project · Evaluating click predictions
fn main() {
    fn evaluate(rows: &[(f64, i32)], cutoff: f64) -> (f64, f64) {
        let (mut hits, mut chosen, mut actual) = (0, 0, 0);
        for &(z, label) in rows {
            actual += label;
            // A score exactly at the threshold qualifies.
            if 1.0 / (1.0 + (-z).exp()) >= cutoff {
                chosen += 1;
                hits += label;
            }
        }
        assert!(chosen > 0 && actual > 0);
        (hits as f64 / chosen as f64, hits as f64 / actual as f64)
    }
    let rows = [(-2.0, 0), (-1.0, 0), (0.0, 1), (0.5, 0), (1.0, 1), (2.0, 1)];
    let a = evaluate(&rows, 0.5);
    let b = evaluate(&rows, 0.7);
    println!("{} {} {} {}", a.0, a.1, b.0, b.1);
}
