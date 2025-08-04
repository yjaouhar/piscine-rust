pub fn get_diamond(c: char) -> Vec<String> {
    let mut vec: Vec<String> = Vec::new();
    let mut alpha: Vec<String> = Vec::new();
    let mut it = 0;
    let mut s = (c as u8) - 65;
    let mut m: usize = 0;
    for i in 65..=(c as u8) {
        let mut str = String::new();
        str.push_str(&" ".repeat(s.into()));
        for j in 0..=it {
            str.push(i as char);
            if j!=it{
                str.push_str(&" ".repeat(m.into()));
            }
            m += 1;
        }
         str.push_str(&" ".repeat(s.into()));
        alpha.push(str);
        if s > 0 {
            s -= 1;
        }
        it = 1
    }
    for (i,c )in alpha.clone().into_iter().rev().enumerate(){
        if i==0{
            continue
        }

        alpha.push(c.clone());
    }


    alpha
}


