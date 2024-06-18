use std::ops::{Add, Sub};
use std::fmt::Debug;

pub trait Scalar: Default + Clone + Debug {
    type Item;

    fn zero() -> Self::Item;
    fn one() -> Self::Item;
}

impl Scalar for i32 {
    type Item = i32;

    fn zero() -> Self::Item {
        0
    }

    fn one() -> Self::Item {
        1
    }
}

impl Scalar for u32 {
    type Item = u32;

    fn zero() -> Self::Item {
        0
    }

    fn one() -> Self::Item {
        1
    }
}

impl Scalar for f64 {
    type Item = f64;

    fn zero() -> Self::Item {
        0.0
    }

    fn one() -> Self::Item {
        1.0
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Matrix<T>(pub Vec<Vec<T>>);

impl<T: Scalar<Item = T>> Matrix<T> {
    pub fn new() -> Matrix<T> {
        Matrix(vec![vec![T::one()]])
    }

    pub fn zero(row: usize, col: usize) -> Matrix<T> {
        Matrix(vec![vec![T::zero(); col]; row])
    }

    pub fn identity(n: usize) -> Matrix<T> {
        let mut m = vec![vec![T::zero(); n]; n];
        for i in 0..n {
            m[i][i] = T::one();
        }
        Matrix(m)
    }
}

impl<T: Scalar<Item = T> + Add<Output = T>> Add for Matrix<T> {
    type Output = Option<Matrix<T>>;

    fn add(self, other: Matrix<T>) -> Self::Output {
        if self.0.len() != other.0.len() || self.0[0].len() != other.0[0].len() {
            return None;
        }

        let mut result = vec![vec![T::zero(); self.0[0].len()]; self.0.len()];

        for i in 0..self.0.len() {
            for j in 0..self.0[i].len() {
                result[i][j] = self.0[i][j].clone() + other.0[i][j].clone();
            }
        }

        Some(Matrix(result))
    }
}

impl<T: Scalar<Item = T> + Sub<Output = T>> Sub for Matrix<T> {
    type Output = Option<Matrix<T>>;

    fn sub(self, other: Matrix<T>) -> Self::Output {
        if self.0.len() != other.0.len() || self.0[0].len() != other.0[0].len() {
            return None;
        }

        let mut result = vec![vec![T::zero(); self.0[0].len()]; self.0.len()];

        for i in 0..self.0.len() {
            for j in 0..self.0[i].len() {
                result[i][j] = self.0[i][j].clone() - other.0[i][j].clone();
            }
        }

        Some(Matrix(result))
    }
}