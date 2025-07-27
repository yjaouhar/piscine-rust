pub fn arrange_phrase(phrase: &str) -> String {
    let mut s: Vec<&str> = phrase.split(" ").collect();

    for c in phrase.split(" ") {
        let n = c.chars().filter(|f| f.is_numeric()).collect::<Vec<_>>();
        if let Some(n) = n[0].to_digit(10) {
            s[n as usize - 1] = c;
        }
    }
    let res: Vec<String> = s
        .iter()
        .map(|w| w.chars().filter(|c| !c.is_numeric()).collect())
        .collect();

    res.join(" ")
}