use std::collections::HashMap;

pub fn slices_to_map<'a, T: std::cmp::Eq + std::hash::Hash, U>(
    key: &'a [T],
    value: &'a [U],
) -> HashMap<&'a T, &'a U> {
    let mut map = HashMap::new();
    if key.len() == value.len() {
        for i in 0..key.len() {
            map.insert(&key[i], &value[i]);
        }
    } else {
        for i in 0..(key.len().min(value.len())) {
            map.insert(&key[i], &value[i]);
        }
    }

    map
}
