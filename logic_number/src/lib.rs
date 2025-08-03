pub fn number_logic(num: u32) -> bool {
    let mut c = 0;
    let l = num.to_string().len();
    let mut nb = num;
    while nb > 0 {
        // println!("==========> {:?}", nb);
        c += (nb % 10).pow(l.try_into().unwrap());
        nb = nb/10;
    }
    c == num.try_into().unwrap()
}



#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_zero() {
        assert!(number_logic(0))
    }

    #[test]
    fn test_single_digit_numbers() {
        assert!(number_logic(5));
        assert!(number_logic(9))
    }

    #[test]
    fn test_two_digit_numbers() {
        assert!(!number_logic(10))
    }

    #[test]
    fn test_three_or_more_digit_number() {
        assert!(number_logic(153));
        assert!(!number_logic(100));
        assert!(number_logic(9474));
        assert!(!number_logic(9475));
        assert!(number_logic(9_926_315));
        assert!(!number_logic(9_926_316))
    }
}