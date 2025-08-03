pub fn pig_latin(text: &str) -> String {
    let mut s = String::new();
    if is_vawels(&text) {
        let mut arr = String::new();
        for (i, c) in text.char_indices() {
            if "aeiou".contains(c) {
                if i!=0 && c == 'u' && &text[i - 1..i] == "q" && arr.len() > 1 {
                    arr.push(c);
                    s = text[i + 1..].to_string() + &arr + "ay";
                    break;
                }
                s = text[i..].to_string() + &arr + "ay";
                break;
            } else {
                arr.push(c);
            }
        }
    } else {
        s = text
            .chars()
            .rev()
            .map(|w| w.to_string())
            .collect::<Vec<_>>()
            .join("")
            + "ay"
    }
    s
}

fn is_vawels(s: &str) -> bool {
    for i in "aeiou".chars() {
        if s.contains(i) {
            return true;
        }
    }
    false
}
