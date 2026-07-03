fn calculate_euclidean_distance(vector_a: &[f32], vector_b: &[f32]) -> Option<f32> {
    if vector_a.len() != vector_b.len() {
        return None; // Dimension mismatch safety guard
    }

    let squared_sum: f32 = vector_a
        .iter()
        .zip(vector_b.iter())
        .map(|(x, y)| (x - y).powi(2))
        .sum();

    Some(squared_sum.sqrt())
}

fn main() {
    // Simulating two 3-dimensional text embeddings
    let embedding_a = vec![0.15, 0.88, -0.43];
    let embedding_b = vec![0.10, 0.82, -0.39];

    match calculate_euclidean_distance(&embedding_a, &embedding_b) {
        Some(distance) => println!("The Euclidean distance between embeddings is: {:.4}", distance),
        None => println!("Error: Vector dimensions do not match."),
    }
}