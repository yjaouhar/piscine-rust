pub fn is_empty(v: &str) -> bool {
    v.len() <= 0
}

pub fn is_ascii(v: &str) -> bool {
    v.chars().all(|f| f.is_ascii())
}

pub fn contains(v: &str, pat: &str) -> bool {
    v.contains(pat)
}

pub fn split_at(v: &str, index: usize) -> (&str, &str) {
    v.split_at(index)
}

pub fn find(v: &str, pat: char) -> usize {
    for (i, c) in v.char_indices() {
        if c == pat {
            return i;
        }
    }
    0
}
