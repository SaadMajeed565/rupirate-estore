use std::collections::BTreeMap;

/// One generated variant combination: a display name plus the options JSON
/// stored on the variant, e.g. `{"color":"red","size":"l"}`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VariantCombination {
    pub name: String,
    pub options: String,
}

/// Cartesian product of configurable attribute options. Each attribute is
/// `(code, [(label, value), ...])`; attributes with no options are skipped.
pub fn combinations(attributes: &[(String, Vec<(String, String)>)]) -> Vec<VariantCombination> {
    let mut combos: Vec<(Vec<String>, BTreeMap<String, String>)> = vec![(Vec::new(), BTreeMap::new())];
    for (code, options) in attributes.iter().filter(|(_, options)| !options.is_empty()) {
        let mut next = Vec::new();
        for (labels, values) in &combos {
            for (label, value) in options {
                let mut labels = labels.clone();
                labels.push(label.clone());
                let mut values = values.clone();
                values.insert(code.clone(), value.clone());
                next.push((labels, values));
            }
        }
        combos = next;
    }
    if combos.len() == 1 && combos[0].1.is_empty() {
        return Vec::new();
    }
    combos
        .into_iter()
        .map(|(labels, values)| VariantCombination {
            name: labels.join(" / "),
            options: serde_json::to_string(&values).unwrap_or_else(|_| "{}".to_string()),
        })
        .collect()
}

/// Canonical key for a variant options JSON string, so existing variants can
/// be matched against generated combinations regardless of key order.
pub fn options_key(options: Option<&str>) -> Option<String> {
    let parsed: serde_json::Value = serde_json::from_str(options?).ok()?;
    let object = parsed.as_object()?;
    let sorted: BTreeMap<&String, &serde_json::Value> = object.iter().collect();
    serde_json::to_string(&sorted).ok()
}
