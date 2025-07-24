pub fn rev_str(input: &str) -> String {
    let mut str = String::new();
    for i in input.chars().rev() {
        str.push(i);
    }
    str
}
