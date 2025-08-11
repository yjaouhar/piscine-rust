#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Vector<T>(pub Vec<T>);

use std::{
    fmt::Debug,
    ops::{Add, Mul},
};

impl<T: Add<Output = T> + Debug + Copy + Clone + Eq + PartialEq> Add for Vector<T> {
    type Output = Self;
    fn add(self, rhs: Self) -> Self::Output {
        assert_eq!(
            self.0.len(),
            rhs.0.len(),
            "Vectors must have the same length"
        );

        let mut new = Vec::new();
        for (i, _) in self.0.iter().enumerate() {
            new.push(self.0[i] + rhs.0[i]);
        }
        Self(new)
    }
}

impl<T: Add<Output = T> + Mul<Output = T> + Copy> Vector<T> {
    pub fn new() -> Self {
        Self(Vec::new())
    }

    pub fn dot(&self, other: &Self) -> Option<T> {
        if self.0.len() != other.0.len() || self.0.is_empty() {
            return None;
        }
        let mut mjmo3 = self.0[0] * other.0[0];

        for i in 1..self.0.len() {
            mjmo3 = mjmo3 + (self.0[i] * other.0[i]);
        }
        Some(mjmo3)
    }
}
