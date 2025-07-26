pub fn delete_and_backspace(s: &mut String) {
    let mut backspace = String::new();
    let mut delete = String::new();
    for c in s.chars() {
        if c == '-' {
            backspace.pop();
        } else {
            backspace.push(c);
        }
    }
    for c in backspace.chars().rev() {
        if c == '+' {
            delete.pop();
        } else {
            delete.push(c);
        }
    }
    *s = delete.chars().rev().collect();
 
}

pub fn do_operations(v: &mut [String]) {
    for i in v {
        if i.contains("+") {
            let m: Vec<_> = i.split("+").collect();
            let res = m[0].parse::<u32>().unwrap() + m[1].parse::<u32>().unwrap();
            *i = res.to_string();
        } else if i.contains("-") {
            let m: Vec<_> = i.split("-").collect();
            let res = m[0].parse::<u32>().unwrap() - m[1].parse::<u32>().unwrap();
            *i = res.to_string();
        }
    }
}
