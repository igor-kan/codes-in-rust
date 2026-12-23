use crate::types::Perceptron;

pub fn predict(sample: &[f64], weights: &[f64], bias: f64) -> i32 {
    let mut sum = bias;
    for (weight, value) in weights.iter().zip(sample.iter()) {
        sum += weight * value;
    }
    if sum >= 0.0 { 1 } else { -1 }
}

pub fn train_perceptron(
    samples: &[(Vec<f64>, i32)],
    epochs: usize,
    lr: f64,
) -> Perceptron {
    let dimension = samples.iter().map(|(features, _)| features.len()).max().unwrap_or(0);
    let mut weights = vec![0.0f64; dimension];
    let mut bias = 0.0f64;
    let mut updates = 0usize;
    for _ in 0..epochs {
        let mut changed = false;
        for (features, label) in samples {
            let target = if *label >= 0 { 1 } else { -1 };
            let predicted = predict(features, &weights, bias);
            if predicted != target {
                for index in 0..dimension {
                    let value = features.get(index).copied().unwrap_or(0.0);
                    weights[index] += lr * (target as f64) * value;
                }
                bias += lr * (target as f64);
                updates += 1;
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    Perceptron {
        weights,
        bias,
        updates,
    }
}

pub fn evaluate(model: &Perceptron, samples: &[(Vec<f64>, i32)]) -> usize {
    let mut correct = 0usize;
    for (features, label) in samples {
        let target = if *label >= 0 { 1 } else { -1 };
        if predict(features, &model.weights, model.bias) == target {
            correct += 1;
        }
    }
    correct
}
