use lalgebra_scalar::Scalar;

#[derive(Debug,Clone, PartialEq)]
pub struct Matrix<T>(pub Vec<Vec<T>>);

impl<T: Scalar<Item = T>> Matrix<T> {
    pub fn new() -> Matrix<T> {
        Matrix(vec![vec![]])
    }

    pub fn zero(row: usize, col: usize) -> Matrix<T> {
        Matrix(vec![vec![<T as Scalar>::zero(); col]; row])
    }

    pub fn identity(n: usize) -> Matrix<T> {
        let mut new = Matrix(Vec::new());
        for i in 0..n {
            let mut arr = vec![<T as Scalar>::zero(); n];
            arr[i] = <T as Scalar>::one();
            new.0.push(arr);
        }
        new
    }
}
