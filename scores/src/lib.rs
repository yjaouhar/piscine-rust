pub fn score(s: &str) -> i32 {
    let mut c = 0;
    for i in s.to_uppercase().chars() {
        c += if ['A', 'E', 'I', 'O', 'U', 'L', 'N', 'R', 'S', 'T'].contains(&i) {
            1
        } else if ['D', 'G'].contains(&i) {
            2
        } else if ['B', 'C', 'M', 'P'].contains(&i) {
            3
        } else if ['F', 'H', 'V', 'W', 'Y'].contains(&i) {
            4
        } else if i == 'K' {
            5
        } else if ['J', 'X'].contains(&i) {
            8
        } else if ['Q', 'Z'].contains(&i) {
            10
        }else{
            0
        }
    }
c
}
