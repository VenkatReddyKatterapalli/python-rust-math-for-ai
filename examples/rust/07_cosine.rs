// Cosine similarity and retrieval
fn main() {
    fn dot(a: &[f64], b: &[f64]) -> f64 {
        assert_eq!(a.len(), b.len());
        a.iter().zip(b).map(|(&x, &y)| x * y).sum()
    }
    fn cosine(a: &[f64], b: &[f64]) -> f64 {
        // A zero vector has no direction.
        let scale = (dot(a, a) * dot(b, b)).sqrt();
        assert!(scale > 0.0);
        dot(a, b) / scale
    }
    let (q, a, b) = ([1.0, 1.0], [6.0, 0.0], [2.0, 2.0]);
    println!("{} {} {} {}", dot(&q, &a), dot(&q, &b), cosine(&q, &a), cosine(&q, &b));
}
