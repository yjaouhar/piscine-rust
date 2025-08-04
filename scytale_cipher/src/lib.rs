pub fn scytale_cipher(message: &str, i: usize) -> String {
    if i > message.len() || message.is_empty() {
        return message.to_string();
    }

    let siz = (message.len() as f64 / i as f64).ceil();
    let mut s = vec![vec![' '; i]; siz as usize];
    let mut str = String::new();
    let mut e = 0;
    for j in s.iter_mut() {
        for (_,c) in j.iter_mut().enumerate(){
            *c=message.chars().nth(e).unwrap_or(' ');
            e+=1
        } 
    }
  for j in 0..i{
        for c in s.iter(){
            str.push(c[j]);
        } 
    }
    str.trim().to_string()
}