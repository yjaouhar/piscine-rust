pub fn first_subword( mut s: String) -> String {
    let mut strr = String::new();
    for (i,c) in s.char_indices() {
        if i!=0 && (c == '_' || c.is_uppercase()) {
            return strr;
        } else {
            strr.push(c);
        }
    }
    strr
}

