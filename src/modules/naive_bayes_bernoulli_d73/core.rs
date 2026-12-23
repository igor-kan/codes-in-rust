use crate::types::BernoulliNbModel;

pub fn train_bernoulli_nb(
    samples: &[(Vec<bool>, i32)],
    feature_count: usize,
) -> Option<BernoulliNbModel> {
    if samples.is_empty() || feature_count == 0 {
        return None;
    }
    let mut classes: Vec<i32> = Vec::new();
    for (_, label) in samples {
        if !classes.contains(label) {
            classes.push(*label);
        }
    }
    classes.sort_unstable();
    let mut class_counts = vec![0usize; classes.len()];
    let mut feature_counts = vec![vec![0usize; feature_count]; classes.len()];
    for (features, label) in samples {
        let class_index = classes.iter().position(|c| c == label).unwrap();
        class_counts[class_index] += 1;
        for feature in 0..feature_count {
            if features.get(feature).copied().unwrap_or(false) {
                feature_counts[class_index][feature] += 1;
            }
        }
    }
    Some(BernoulliNbModel {
        classes,
        class_counts,
        feature_counts,
        feature_count,
    })
}

pub fn predict_bernoulli_nb(model: &BernoulliNbModel, features: &[bool]) -> i32 {
    if model.classes.is_empty() {
        return 0;
    }
    let total_documents = model.class_counts.iter().sum::<usize>() as f64;
    let mut best_class = model.classes[0];
    let mut best_score = f64::NEG_INFINITY;
    for class_index in 0..model.classes.len() {
        let class_count = model.class_counts[class_index] as f64;
        let mut score = (class_count / total_documents).ln();
        for feature in 0..model.feature_count {
            let present = features.get(feature).copied().unwrap_or(false);
            let observed = model.feature_counts[class_index][feature] as f64;
            let probability_present = (observed + 1.0) / (class_count + 2.0);
            let likelihood = if present {
                probability_present
            } else {
                1.0 - probability_present
            };
            score += likelihood.ln();
        }
        if score > best_score {
            best_score = score;
            best_class = model.classes[class_index];
        }
    }
    best_class
}

pub fn training_accuracy(model: &BernoulliNbModel, samples: &[(Vec<bool>, i32)]) -> usize {
    samples
        .iter()
        .filter(|(features, label)| predict_bernoulli_nb(model, features) == *label)
        .count()
}
