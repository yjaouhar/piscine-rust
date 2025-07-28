use std::collections::HashMap;

pub fn is_permutation(s1: &str, s2: &str) -> bool {
    let mut map: HashMap<String, isize> = HashMap::new();
    for i in s1.chars() {
        if *map.get(&(i.to_string())).unwrap_or(&-1) == -1 {
            map.insert(i.to_string().to_string(), 1);
        } else {
            if let Some(v) = map.get_mut(&(i.to_string())) {
                *v = *v + 1
            }
        }
    }
    for i in s2.chars() {
        if *map.get(&(i.to_string())).unwrap_or(&-1) == -1 {
            return false;
        } else {
            if let Some(v) = map.get_mut(&(i.to_string())) {
                *v = *v - 1
            }
        }
    }
    for (_, v) in map {
        if v != 0 {
            return false;
        }

    }

    true
}
