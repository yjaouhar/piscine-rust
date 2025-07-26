pub fn delete_and_backspace(s: &mut String) {
    let mut i = 0;
    let mut c = 0;
    while i < s.len() {
        if let Some(x) = s.chars().nth(i) {
            if x == '-' {
                s.remove(i);
                if i != 0 {
                    s.remove(i - 1);
                    
                }else{
                    continue;
                }
                i = i - 2;
            } else if x == '+' {
                c = c + 1;
                s.remove(i);
                i = i - 1;
            } else if c != 0 {
                s.remove(i);
                i = i - 1;
                c = c - 1;
            }
        }
        i = i + 1;
    }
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
