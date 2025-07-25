use to_url::*;

fn main() {
    let s = "Hello, world hee dd";

    println!("'{}' parsed as an URL becomes '{}'", s, to_url(s));
}