use std::ops::{Add, Mul};
use std::fmt::Debug;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Vector<T: Scalar>(pub Vec<T>);

pub trait Scalar: Add<Output = Self> + Mul<Output = Self> + Copy {}
impl<T> Scalar for T where T: Add<Output = T> + Mul<Output = T> + Copy {}

impl<T: Scalar + Debug + PartialEq + Eq> Add for Vector<T> {
    type Output = Option<Self>;

    fn add(self, rhs: Self) -> Self::Output {
        if self.0.len() != rhs.0.len() {
            return None;
        }
        let mut new = Vec::with_capacity(self.0.len());
        for i in 0..self.0.len() {
            new.push(self.0[i] + rhs.0[i]);
        }
        Some(Self(new))
    }
}

impl<T: Scalar> Vector<T> {
    pub fn new() -> Self {
        Self(Vec::new())
    }

    pub fn dot(&self, other: &Self) -> Option<T> {
        if self.0.len() != other.0.len() {
            return None;
        }
        if self.0.is_empty() {
            return None;
        }

        let mut sum = self.0[0] * other.0[0];
        for i in 1..self.0.len() {
            sum = sum + (self.0[i] * other.0[i]);
        }
        Some(sum)
    }
}
