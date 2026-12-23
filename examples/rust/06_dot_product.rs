// Vectors and dot products
fn main() {
    fn dot(weights: &[i32], clip: &[i32]) -> i32 {
        // Reject unequal lengths before pairing elements.
        assert_eq!(weights.len(), clip.len());
        weights.iter().zip(clip).map(|(&w, &x)| w * x).sum()
    }
    let weights = [2, 1];
    println!("{} {}", dot(&weights, &[3, 1]), dot(&weights, &[1, 4]));
}
