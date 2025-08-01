#[derive(Debug, PartialEq)]
pub struct CipherError {
    // expected public fields
    expected: String,
}

pub fn cipher(original: &str, ciphered: &str) -> Result<(), CipherError> {
    let mut s = String::new();
    for ref mut i in original.chars() {
        if i.is_ascii_lowercase() {
            let c = 25 - (*i as u8 - b'a');
            s.push((b'a' + c) as char);
        } else if i.is_ascii_uppercase() {
            let c = 25 - (*i as u8 - b'A');
            s.push((b'A' + c) as char);
        } else {
            s.push(*i);
        }
    }
if s!=ciphered{
    return  Err(CipherError{expected:original.to_string()});

}
    Ok(())
}
