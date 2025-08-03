pub fn rotate(input: &str, key: i8) -> String {
    let mut s = String::new();
    for i in input.chars() {
        if i.is_alphabetic(){
            if i.is_uppercase() {
                s.push(((i as u8 - b'A' + (key % 26 + 26) as u8 % 26) % 26 + b'A') as char)
            } else {
                s.push(((i as u8 - b'a' + (key % 26 + 26) as u8 % 26) % 26 + b'a') as char)
            }
        }else{
             s.push(i)
        }
     
    }
    s
}
