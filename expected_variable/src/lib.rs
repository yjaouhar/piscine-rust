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


// use expected_variable::*;

#[test]
fn regular_cases() {
    assert_eq!(
        Some("88%".to_owned()),
        expected_variable("soClose", "so_close")
    );
    assert_eq!(
        Some("73%".to_owned()),
        expected_variable("lets_try", "lets_try_it")
    );
    assert_eq!(
        Some("64%".to_owned()),
        expected_variable("GoodJob", "VeryGoodJob")
    );
    assert_eq!(
        Some("67%".to_owned()),
        expected_variable("BenedictCumberbatch", "BeneficialCucumbersnatch")
    );
}

#[test]
fn none_cases() {
    assert_eq!(
        None,
        expected_variable("It is simply not a variable case", "gonnaFail")
    );

    assert_eq!(
        None,
        expected_variable("do-not-use-dashes", "do-not-use-dashes")
    );

    assert_eq!(
        None,
        expected_variable("Not a variable case", "needs to fail")
    );

    assert_eq!(
        None,
        expected_variable("This should be None", "needs to fail")
    );

    assert_eq!(
        None,
        expected_variable("Do not use spaces", "Do not use spaces")
    );
}

#[test]
fn incorrect_cases() {
    assert_eq!(None, expected_variable("it_is_done", "almost_there"));

    assert_eq!(None, expected_variable("frankenstein", "Dracula"));
}

#[test]
fn equal_cases() {
    assert_eq!(
        Some("100%".to_owned()),
        expected_variable("great_variable", "great_variable")
    );
    assert_eq!(
        Some("100%".to_owned()),
        expected_variable("SpOtON", "SpotOn")
    );
    assert_eq!(
        Some("100%".to_owned()),
        expected_variable("Another_great_variable", "Another_great_variAble")
    );
}