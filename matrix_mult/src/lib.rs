use std::{
    ops::{Add, Mul},
    process::Output,
};

#[derive(Debug, Clone, PartialEq)]
pub struct Matrix<T>(pub Vec<Vec<T>>);

impl<T> Matrix<T> {
    pub fn number_of_cols(&self) -> usize {
        self.0[0].len()
    }

    pub fn number_of_rows(&self) -> usize {
        self.0.len()
    }

    pub fn row(&self, n: usize) -> Vec<T>
    where
        T: Clone,
    {
        self.0[n].clone()
    }

    pub fn col(&self, n: usize) -> Vec<T>
    where
        T: Clone,
    {
        let mut new = Vec::new();
        for i in self.0.iter() {
            new.push(i[n].clone());
        }
        new
    }
}

impl<T: Mul<Output = T> + Add<Output = T> + Default + Copy> Mul for Matrix<T> {
    type Output = Option<Matrix<T>>;

    fn mul(self, ot: Self) -> Self::Output {
        let rows_a = self.number_of_rows();
        let cols_a = self.number_of_cols();
        let rows_b = ot.number_of_rows();
        let cols_b = ot.number_of_cols();
        if cols_a != rows_b {
            return None;
        }

        let mut result = vec![vec![T::default(); cols_b]; rows_a];

        for i in 0..rows_a {
            for j in 0..cols_b {
                let mut sum = T::default();
                for k in 0..cols_a {
                    sum = sum + (self.0[i][k] * ot.0[k][j]);
                }
                result[i][j] = sum;
            }
        }

        Some(Matrix(result))
    }
}
