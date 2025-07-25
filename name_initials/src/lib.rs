pub fn initials(names: Vec<&str>) -> Vec<String> {
    let mut arr: Vec<String> = Vec::new();
    
    for i in names {
        let mut str: Vec<String> = Vec::new();
        for c in i.split_ascii_whitespace() {
         str.push(String::from(c.chars().nth(0).unwrap())+".");
        }
        arr.push(str.join(" "));
    }
    arr
}
