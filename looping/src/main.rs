use std::io;
fn main() {
    let mut counter: i32 = 1;

    loop {
      println!("I am the beginning of the end, and the end of time and space. I am essential to creation, and I surround every place. What am I?");
        let mut s = String::new();
        io::stdin().read_line(&mut s).expect("Failed to read");
        if s.trim() == "The letter e" {
            break;
        }
        counter += 1;
    }
    println!("Number of trials: {counter}");

}
