pub use lalgebra_scalar::Scalar;
use std::ops::{Add, Sub};

#[derive(Debug, Clone, PartialEq)]
pub struct Matrix<T>(pub Vec<Vec<T>>);

impl<T: Add<Output = T> + Copy> Add for Matrix<T> {
    type Output = Option<Matrix<T>>;
    fn add(self, ot: Self) -> Self::Output {
        if self.0.len() != ot.0.len() {
            return None;
        };
        let mut new = Matrix(vec![]);
        for (i, v) in self.0.iter().enumerate() {
            if self.0[i].len() != ot.0[i].len() {
                return None;
            };
            let mut arr = Vec::new();
            for (j, _) in v.iter().enumerate() {
                arr.push(self.0[i][j] + ot.0[i][j]);
            }
            new.0.push(arr);
        }

        Some(new)
    }
}

impl<T: Sub<Output = T> + Copy> Sub for Matrix<T> {
    type Output = Option<Matrix<T>>;
    fn sub(self, ot: Self) -> Self::Output {
        if self.0.len() != ot.0.len() {
            return None;
        };
        let mut new = Matrix(vec![]);
        for (i, v) in self.0.iter().enumerate() {
              if self.0[i].len() != ot.0[i].len() {
                return None;
            };
            let mut arr = Vec::new();
            for (j, _) in v.iter().enumerate() {
                arr.push(self.0[i][j] - ot.0[i][j]);
            }
            new.0.push(arr);
        }

        Some(new)
    }
}
