#[derive(Debug)]
pub struct Numbers<'a> {
    numbers: &'a [u32],
}

impl<'a> Numbers<'a> {
    pub fn new(numbers: &'a [u32]) -> Self {
        Self { numbers: numbers }
    }

    pub fn list(&self) -> &[u32] {
        self.numbers
    }

    pub fn latest(&self) -> Option<u32> {
        if self.numbers.len()==0{
            return  None;
        }
        Some(self.numbers[self.numbers.len() - 1])
    }

    pub fn highest(&self) -> Option<u32> {
        self.numbers.iter().max().copied()
    }

    pub fn highest_three(&self) -> Vec<u32> {
       let mut arr = self.numbers.to_vec();
        arr.sort();
        arr.reverse();
        arr.iter().take(3).cloned().collect::<Vec<_>>()
    }
}
