pub fn nbr_function(c: i32) -> (i32, f64, f64) {
    let f: f64 = c as f64;
    (c, f.exp(), (f).abs().ln())
}

pub fn str_function(a: String) -> (String, String) {
    let s = a
        .split(" ")
        .map(|f| f.parse::<f64>().unwrap().exp().to_string())
        .collect::<Vec<_>>()
        .join(" ");
    (a, s)
}

pub fn vec_function(b: Vec<i32>) -> (Vec<i32>, Vec<f64>) {
    let arr: Vec<f64> = b.iter().map(|f| (*f as f64).abs().ln()).collect();

    (b, arr)
}
