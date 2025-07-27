pub fn capitalize_first(input: &str) -> String {
    if input.len() <= 0 {
        return "".to_string();
    }
    let mut arr: Vec<String> = input.chars().map(|c| c.to_string()).collect();
    arr[0] = arr[0].to_uppercase();
    arr.join("")
}

pub fn title_case(input: &str) -> String {
        if input.len() <= 0 {
        return "".to_string();
    }
    let arr = input.split(" ").collect::<Vec<_>>();
    let mut sl: Vec<String> = Vec::new();
    for i in arr.iter() {
        let mut st = String::new();
        for c in i.split("\t\t").collect::<Vec<_>>() {
            let mut s: Vec<String> = c.chars().map(|w| w.to_string()).collect();
            s[0] = s[0].to_uppercase();
            st.push_str(&s.join(""));

            st.push_str("\t\t");
        }
        sl.push(st.trim().to_string());
    }
    sl.join(" ")
}

pub fn change_case(input: &str) -> String {
        if input.len() <= 0 {
        return "".to_string();
    }
    let arr = input.split(" ").collect::<Vec<_>>();
    let mut sl: Vec<String> = Vec::new();
    for i in arr.iter() {
        let s: Vec<String> = i
            .chars()
            .map(|c| {
                if c.is_lowercase() {
                    c.to_uppercase().to_string()
                } else {
                    c.to_lowercase().to_string()
                }
            })
            .collect();
        sl.push(s.join(""));
    }
    sl.join(" ")
}
