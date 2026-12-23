// Matrix multiplication and batches
fn main() {
    // Every row has two features in the same order.
    let clips = [[3, 1], [1, 4], [2, 2]];
    let weights = [2, 1];
    let bias = -1;
    let mut scores = Vec::new();
    for [a, h] in clips {
        scores.push(a * weights[0] + h * weights[1] + bias);
    }
    println!("{} {} {}", scores[0], scores[1], scores[2]);
}
