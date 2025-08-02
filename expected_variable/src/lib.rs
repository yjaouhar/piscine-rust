use convert_case::{Case, Casing};
use edit_distance::edit_distance;

pub fn expected_variable(compared: &str, expected: &str) -> Option<String> {
     let compared_camel = compared.to_case(Case::Camel).to_lowercase();
    let compared_snake = compared.to_case(Case::Snake).to_lowercase();
    let compared_lower = compared.to_lowercase();


    if compared_lower != compared_camel && compared_lower != compared_snake {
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

