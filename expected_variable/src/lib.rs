// use convert_case::{Case, Casing};
use edit_distance::edit_distance;

pub fn expected_variable(compared: &str, expected: &str) -> Option<String> {
    // let compared_camel = compared.to_case(Case::Camel).to_lowercase();
    // let compared_snake = compared.to_case(Case::Snake).to_lowercase();
    // let compared_lower = compared.to_lowercase();

    if !is_camel_case(compared) && !is_snake_case(&compared.to_lowercase()) {
        return None;
    }
    let compared_lower = compared.to_lowercase();

    let expected_lower = expected.to_lowercase();

    let dist = edit_distance(&compared_lower, &expected_lower);
    let len = expected_lower.len();

    if len == 0 {
        return None;
    }

    let similarity = if dist > len {
        0.0
    } else {
        1.0 - (dist as f64 / len as f64)
    };

    if similarity >= 0.5 {
        Some(format!("{}%", (similarity * 100.0).round() as usize))
    } else {
        None
    }
}

fn is_camel_case(s: &str) -> bool {
    if s.contains('_') || s.is_empty() {
        return false;
    }
    let mut chars = s.chars();
    if let Some(first) = chars.next() {
        if !first.is_ascii_alphabetic() {
            return false;
        }
    } else {
        return false;
    }

    for c in chars {
        if !c.is_ascii_alphanumeric() {
            return false;
        }
    }
    true
}

fn is_snake_case(s: &str) -> bool {
    if s.is_empty() {
        return false;
    }
    for c in s.chars() {
        if !(c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_') {
            return false;
        }
    }
    true
}
