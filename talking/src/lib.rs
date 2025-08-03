pub fn talking(text: &str) -> &str {
    let mut s = "Interesting";
    if is_sur(&text.replace(" ", "")) {
        s = "Sure.";
    } else if text.trim() == "" {
        s = "Just say something!";
    } else if is_calm(&text.replace(" ", "")) {
        s = "There is no need to yell, calm down!";
    } else if is_quiet(&text.replace(" ", "")) {
        s = "Quiet, I am thinking!";
    }
    s
}

fn is_calm(s: &str) -> bool {
    return s
        .chars()
        .all(|w| w.is_uppercase() || w.is_numeric() || w == ',' || w == '!');
}
fn is_sur(s: &str) -> bool {
    return s.chars().any(|w| w.is_uppercase() || w.is_numeric())
        && s.chars().any(|w| w.is_lowercase() || w.is_numeric())
        && s.chars().nth(s.len() - 1).unwrap() == '?';
}
fn is_quiet(s: &str) -> bool {
    return s
        .chars()
        .all(|w| w.is_uppercase() || w.is_numeric() || w == '\'' || w == '?')
        && s.chars().nth(s.len() - 1).unwrap() == '?';
}
