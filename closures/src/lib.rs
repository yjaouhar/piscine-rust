pub fn first_fifty_even_square() -> Vec<i32> {

(1..=100).filter(|c| c%2==0).map(|f|f*f ).collect()

}
