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





#[test]
fn test_predefined() {
    assert_eq!(spell(0), String::from("zero"));
    assert_eq!(spell(1), String::from("one"));
    assert_eq!(spell(14), String::from("fourteen"));
    assert_eq!(spell(20), String::from("twenty"));
    assert_eq!(spell(22), String::from("twenty-two"));
    assert_eq!(spell(101), String::from("one hundred one"));
    assert_eq!(spell(120), String::from("one hundred twenty"));
    assert_eq!(spell(123), String::from("one hundred twenty-three"));
    assert_eq!(spell(1000), String::from("one thousand"));
    assert_eq!(spell(1055), String::from("one thousand fifty-five"));
    assert_eq!(
        spell(1234),
        String::from("one thousand two hundred thirty-four")
    );
    assert_eq!(
        spell(10123),
        String::from("ten thousand one hundred twenty-three")
    );
    assert_eq!(
        spell(910112),
        String::from("nine hundred ten thousand one hundred twelve")
    );
    assert_eq!(
        spell(651123),
        String::from("six hundred fifty-one thousand one hundred twenty-three")
    );

    assert_eq!(spell(810000), String::from("eight hundred ten thousand"));
    assert_eq!(spell(1000000), String::from("one million"));
}
