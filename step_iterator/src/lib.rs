use std::ops::Add;

#[derive(Debug)]
pub struct StepIterator<T> {
    pub start: T,
    pub end: T,
    pub step: T,
}

impl<T> StepIterator<T> {
    pub fn new(beg: T, end: T, step: T) -> Self {
        Self {
            start: beg,
            end: end,
            step: step,
        }
    }
}

impl<T: std::ops::Add<T, Output = T> + Copy + std::cmp::PartialOrd> std::iter::Iterator for StepIterator<T> {
    type Item = T;
    fn next(&mut self) -> Option<Self::Item> {
        if self.start <= self.end {
            let s = self.start ;
            self.start = self.start+self.step ;
            return Some(s);
        };
        None
    }
}
