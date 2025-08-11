pub fn spell(n: u64) -> String {
    let one = [
        "zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten",
        "eleven", "twelve", "thirteen", "fourteen", "fifteen", "sixteen",
        "seventeen", "eighteen", "nineteen",
    ];


    let tens = [
        "", "", "twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety",
    ];

    match n {
        0..=19 => one[n as usize].to_string(),

        20..100 => {
            let t = tens[(n / 10) as usize];
            let r = n % 10;
            if r == 0 {
                t.to_string()
            } else {
                format!("{t}-{}", spell(r))
            }
        }

        100..1000 => {
            let h = n / 100;
            let r = n % 100;
            if r == 0 {
                format!("{} hundred", spell(h))
            } else {
                format!("{} hundred {}", spell(h), spell(r))
            }
        }

        1000..1_000_000 => {
            let th = n / 1000;
            let r = n % 1000;
            if r == 0 {
                format!("{} thousand", spell(th))
            } else {
                format!("{} thousand {}", spell(th), spell(r))
            }
        }

        _ => {
            let m = n / 1_000_000;
            let r = n % 1_000_000;
            if r == 0 {
                format!("{} million", spell(m))
            } else {
                format!("{} million {}", spell(m), spell(r))
            }
        }

       

    }
}



