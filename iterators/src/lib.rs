#[derive(Copy, Clone)]
pub struct Collatz {
    pub v: u64,
}

impl Iterator for Collatz {
    type Item = Self;
    fn next(&mut self) -> Option<Self::Item> {
        if self.v > 1 {
            let c =*self ;
            if self.v % 2 == 0 {
                self.v = self.v / 2;
                Some(c)
            } else {
                self.v = self.v * 3 + 1;
                Some(c)
            }
        } else {
            None
        }
    }
}

impl Collatz {
    pub fn new(n: u64) -> Self {
        Self { v: n }
    }
}

pub fn collatz(n: u64) -> usize {
    Collatz::new(n).count()
}
