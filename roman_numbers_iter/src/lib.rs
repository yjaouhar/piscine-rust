// use crate::RomanDigit::*;

#[derive(Copy, Clone, Debug, PartialEq, Eq)]

pub enum RomanDigit {
    Nulla,
    I,
    V,
    X,
    L,
    C,
    D,
    M,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RomanNumber(pub Vec<RomanDigit>);

impl From<u32> for RomanDigit {
    fn from(value: u32) -> Self {
        match value {
            0 => RomanDigit::Nulla,
            1 => RomanDigit::I,
            4 | 5 => RomanDigit::V,
            9 | 10 => RomanDigit::X,
            40 | 50 => RomanDigit::L,
            100 => RomanDigit::C,
            500 => RomanDigit::D,
            _ => RomanDigit::M,
        }
    }
}

impl From<u32> for RomanNumber {
    fn from(value: u32) -> Self {
        let arr: Vec<RomanDigit> = match value {
            0 => [RomanDigit::Nulla].to_vec(),

            1..5 => {
                let mut vec = [RomanDigit::from(1)].to_vec();
                if value != 4 {
                    for _ in 1..value {
                        vec.push(RomanDigit::from(1));
                    }
                } else {
                    vec = [RomanDigit::I, RomanDigit::V].to_vec();
                }
                vec
            }

            5..10 => {
                let mut vec = [RomanDigit::from(5)].to_vec();
                if value != 9 {
                    for _ in 5..value {
                        vec.push(RomanDigit::from(1));
                    }
                } else {
                    vec = [RomanDigit::I, RomanDigit::X].to_vec();
                }
                vec
            }

            10..50 => {
                let mut vec = Vec::new();
                if value < 40 {
                    for _ in 0..value / 10 {
                        vec.push(RomanDigit::from(10));
                    }
                    if value % 10 > 0 {
                        vec.extend(RomanNumber::from(value % 10).0);
                    }
                } else {
                    vec = [RomanDigit::X, RomanDigit::L].to_vec();
                    if (value % 10) > 0 {
                        vec.extend(RomanNumber::from(value % 10).0);
                    }
                }
                vec
            }

            50..100 => {
                let mut vec = Vec::new();
                if value >= 90 {
                    vec = vec![RomanDigit::X, RomanDigit::C];
                    if value % 10 > 0 {
                        vec.extend(RomanNumber::from(value % 10).0);
                    }
                } else {
                    vec.push(RomanDigit::L);
                    if value - 50 > 0 {
                        vec.extend(RomanNumber::from(value - 50).0);
                    }
                }
                vec
            }
            100..500 => {
                let mut vec = Vec::new();
                if value < 400 {
                    for _ in 0..value / 100 {
                        vec.push(RomanDigit::C);
                    }
                    if value % 100 > 0 {
                        vec.extend(RomanNumber::from(value % 100).0);
                    }
                } else {
                    vec = [RomanDigit::C, RomanDigit::D].to_vec();
                    if value % 100 > 0 {
                        vec.extend(RomanNumber::from(value % 100).0);
                    }
                }
                vec
            }

            500..900 => {
                let mut vec = Vec::new();
                if value < 900 {
                    vec.push(RomanDigit::D);
                    if value - 500 > 0 {
                        vec.extend(RomanNumber::from(value - 500).0);
                    }
                } else {
                    vec = [RomanDigit::C, RomanDigit::M].to_vec();
                    if value % 100 > 0 {
                        vec.extend(RomanNumber::from(value % 100).0);
                    }
                }
                vec
            }

            _ => {
                let mut vec = Vec::new();
                for _ in 0..value / 1000 {
                    vec.push(RomanDigit::M);
                }
                if value % 1000 > 0 {
                    vec.extend(RomanNumber::from(value % 1000).0);
                }
                vec
            }
        };

        Self(arr)
    }
}

impl Iterator for RomanNumber {
    type Item = Self;
    fn next(&mut self) -> Option<Self::Item> {
        let mut num = Vec::new();
        for i in self.0.iter() {
            num.push(romane_to_number(*i));
        }
        let mut sum = 0;
            let mut i = 0;
            if num.len() % 2 != 0 {
                i = 1;
                sum = num[0];
            }
            while i <= num.len() - 1 {
                if num[i] < num[i + 1] {
                    sum += num[i + 1] - num[i]
                } else {
                    sum += num[i + 1] + num[i]
                }
                i += 2;
            }
            
        Some(RomanNumber::from((sum+1) as u32))
    }
}

fn romane_to_number(x: RomanDigit) -> i32 {
    match x {
        RomanDigit::Nulla => 0,
        RomanDigit::I => 1,
        RomanDigit::V => 5,
        RomanDigit::X => 10,
        RomanDigit::L => 50,
        RomanDigit::C => 100,
        RomanDigit::D => 500,
        RomanDigit::M => 1000,
    }
}
