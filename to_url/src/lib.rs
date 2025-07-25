pub fn to_url(s: &str) -> String {
    String::from(s).replace(" ", "%20")
}