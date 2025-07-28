pub fn mean(list: &[i32]) -> f64 {
    let mut c = 0;
    for i in list {
        c =i+c;
    }
  
    (c as f64)/(list.len() as f64) 
}

pub fn median(list: &[i32]) -> i32 {
  
  println!("{:?}" ,&arr.sort());
    33
}

// pub fn mode(list: &[i32]) -> i32 {
// }