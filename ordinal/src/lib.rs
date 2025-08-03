pub fn num_to_ordinal(x: u32) -> String {
    if x == 11 || x == 12 || x == 13 {
        return format!("{}th", x);
    }
    match if x < 100 { x % 10 } else { x % 100 } {
        1 => format!("{}st", x),
        2 => format!("{}nd", x),
        3 => format!("{}rd", x),
        _ => format!("{}th", x),
    }
}
