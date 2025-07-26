
pub fn initials(names: Vec<&str>) -> Vec<String> {
    names
        .iter()
        .map(|f| {
            f.split_whitespace()
                .filter_map(|c| c.chars().next())
                .map(|f| format!("{}.", f))
                .collect::<Vec<_>>()
                .join(" ")
        })
        .collect()
}

 