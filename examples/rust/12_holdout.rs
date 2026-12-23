// Testing on unseen clips
fn main() {
    fn mae(predicted: &[f64], observed: &[f64]) -> f64 {
        assert_eq!(predicted.len(), observed.len());
        let sum: f64 = predicted.iter().zip(observed).map(|(&p, &y)| (p-y).abs()).sum();
        sum / observed.len() as f64
    }
    // The baseline uses only the training mean.
    let observed = [7.0, 9.0];
    let p = [4.0, 5.0].map(|x| 1.946*x);
    println!("{} {} {} {}", p[0], p[1], mae(&p, &observed), mae(&[4.0, 4.0], &observed));
}
