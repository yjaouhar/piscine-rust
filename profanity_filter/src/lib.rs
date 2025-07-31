pub fn check_ms(message: &str) -> Result<&str, &str> {
    let iligal_word = ["","stupid"];
    if message.split(" ").any(|w| iligal_word.contains(&w)) {
        Err("ERROR: illegal")
    } else {
        Ok(message)
    }
}