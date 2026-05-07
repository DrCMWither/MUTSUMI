pub fn normalized_histogram(values: &[f64], bins: &[f64]) -> Vec<f64> {
    if bins.len() < 2 {
        return Vec::new();
    }

    let mut counts = vec![0.0; bins.len() - 1];

    for &value in values {
        for i in 0..bins.len() - 1 {
            if value >= bins[i] && value < bins[i + 1] {
                counts[i] += 1.0;
                break;
            }

            if i == bins.len() - 2 && value >= bins[i + 1] {
                counts[i] += 1.0;
            }
        }
    }

    let sum: f64 = counts.iter().sum();

    if sum <= 0.0 {
        return counts;
    }

    counts.into_iter().map(|x| x / sum).collect()
}