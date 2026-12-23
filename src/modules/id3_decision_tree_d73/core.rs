use crate::types::{DecisionTree, Sample};

fn majority_label(samples: &[Sample]) -> u8 {
    let mut counts = [0usize; 256];
    for sample in samples {
        counts[sample.label as usize] += 1;
    }
    let mut best_label = 0u8;
    let mut best_count = 0usize;
    for (label, &count) in counts.iter().enumerate() {
        if count > best_count {
            best_count = count;
            best_label = label as u8;
        }
    }
    best_label
}

fn entropy(samples: &[Sample]) -> f64 {
    if samples.is_empty() {
        return 0.0;
    }
    let mut counts = [0usize; 256];
    for sample in samples {
        counts[sample.label as usize] += 1;
    }
    let total = samples.len() as f64;
    let mut result = 0.0f64;
    for &count in counts.iter() {
        if count > 0 {
            let probability = count as f64 / total;
            result -= probability * probability.log2();
        }
    }
    result
}

fn entropy_refs(samples: &[&Sample]) -> f64 {
    if samples.is_empty() {
        return 0.0;
    }
    let mut counts = [0usize; 256];
    for sample in samples {
        counts[sample.label as usize] += 1;
    }
    let total = samples.len() as f64;
    let mut result = 0.0f64;
    for &count in counts.iter() {
        if count > 0 {
            let probability = count as f64 / total;
            result -= probability * probability.log2();
        }
    }
    result
}

fn build_tree(
    samples: &[Sample],
    feature_count: usize,
    depth: usize,
    max_depth: usize,
) -> DecisionTree {
    let label = majority_label(samples);
    let count = samples.len();
    let pure = samples.iter().all(|s| s.label == samples[0].label);
    if pure || depth >= max_depth || feature_count == 0 {
        return DecisionTree::Leaf { label, count };
    }
    let base_entropy = entropy(samples);
    let mut best_feature: Option<usize> = None;
    let mut best_gain = 0.0f64;
    for feature in 0..feature_count {
        let mut present = [false; 256];
        let mut any_value = false;
        for sample in samples {
            if let Some(&value) = sample.features.get(feature) {
                present[value as usize] = true;
                any_value = true;
            }
        }
        if !any_value {
            continue;
        }
        let mut remainder = 0.0f64;
        let mut groups = 0usize;
        for value_index in 0..256 {
            if !present[value_index] {
                continue;
            }
            let value = value_index as u8;
            let subset: Vec<&Sample> = samples
                .iter()
                .filter(|s| s.features.get(feature) == Some(&value))
                .collect();
            if !subset.is_empty() {
                groups += 1;
                let weight = subset.len() as f64 / samples.len() as f64;
                remainder += weight * entropy_refs(&subset);
            }
        }
        if groups <= 1 {
            continue;
        }
        let gain = base_entropy - remainder;
        if gain > best_gain + 1e-12 {
            best_gain = gain;
            best_feature = Some(feature);
        }
    }
    match best_feature {
        None => DecisionTree::Leaf { label, count },
        Some(feature) => {
            let mut present = [false; 256];
            for sample in samples {
                if let Some(&value) = sample.features.get(feature) {
                    present[value as usize] = true;
                }
            }
            let mut children = Vec::new();
            for value_index in 0..256 {
                if !present[value_index] {
                    continue;
                }
                let value = value_index as u8;
                let subset: Vec<Sample> = samples
                    .iter()
                    .filter(|s| s.features.get(feature) == Some(&value))
                    .cloned()
                    .collect();
                if !subset.is_empty() {
                    children.push((
                        value,
                        build_tree(&subset, feature_count, depth + 1, max_depth),
                    ));
                }
            }
            DecisionTree::Node {
                feature,
                default_label: label,
                children,
            }
        }
    }
}

pub fn train_id3(
    samples: &[Sample],
    feature_count: usize,
    max_depth: usize,
) -> Option<DecisionTree> {
    if samples.is_empty() {
        return None;
    }
    Some(build_tree(samples, feature_count, 0, max_depth))
}

pub fn predict(tree: &DecisionTree, features: &[u8]) -> u8 {
    match tree {
        DecisionTree::Leaf { label, .. } => *label,
        DecisionTree::Node {
            feature,
            default_label,
            children,
        } => {
            if let Some(&value) = features.get(*feature) {
                for (child_value, child) in children {
                    if *child_value == value {
                        return predict(child, features);
                    }
                }
            }
            *default_label
        }
    }
}

pub fn leaf_count(tree: &DecisionTree) -> usize {
    match tree {
        DecisionTree::Leaf { .. } => 1,
        DecisionTree::Node { children, .. } => {
            children.iter().map(|(_, child)| leaf_count(child)).sum()
        }
    }
}

pub fn tree_depth(tree: &DecisionTree) -> usize {
    match tree {
        DecisionTree::Leaf { .. } => 0,
        DecisionTree::Node { children, .. } => {
            1 + children
                .iter()
                .map(|(_, child)| tree_depth(child))
                .max()
                .unwrap_or(0)
        }
    }
}
