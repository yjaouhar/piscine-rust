pub fn factorial(num: u64) -> u64 {
    let mut m: u64 = 1;
   for i in 2..num+1 {
        m = m * i;
    }
    m
}
