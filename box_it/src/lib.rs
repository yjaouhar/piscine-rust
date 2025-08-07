pub fn parse_into_boxed(s: String) -> Vec<Box<u32>> {
    let mut newbox = Vec::new();
    for i in s.split_whitespace() {
        if i.chars().nth(i.len() - 1).unwrap_or(' ') == 'k' {
            newbox.push(Box::new(
                (i[0..i.len() - 1].parse::<f64>().unwrap() * (1000 as f64)) as u32,
            ));
        }else{
             newbox.push(Box::new(i.parse::<u32>().unwrap()));
        }
    }

    newbox
}

pub fn into_unboxed(a: Vec<Box<u32>>) -> Vec<u32> {
    let mut new = Vec::new();
    for i in a {
        new.push(*i);
    }
new
}
