use core::fmt::Debug;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::ops::{Add, Mul};
use std::fmt;

pub trait Scalar: Sized + Add<Output = Self> + Mul<Output = Self> + Clone {
    fn zero() -> Self;
    fn one() -> Self;
}

impl Scalar for i64 {
    fn zero() -> Self {
        0
    }

    fn one() -> Self {
        1
    }
}

pub struct Vector<T: Scalar>(pub Vec<T>);

impl<T: Scalar + Debug + Clone + PartialEq> Clone for Vector<T> {
    fn clone(&self) -> Self {
        Vector(self.0.clone())
    }
}

impl<T: Scalar + Debug + Clone + PartialEq> Vector<T> {
    pub fn new() -> Self {
        Vector(Vec::new())
    }

    pub fn dot(&self, other: &Self) -> Option<T> {
        if self.0.len()!= other.0.len() {
            return None;
        }
        let mut result = T::zero();
        for i in 0..self.0.len() {
            result = result + self.0[i].clone() * other.0[i].clone();
        }
        Some(result)
    }
}

impl<T: Scalar + Debug + Clone + PartialEq> Add for Vector<T> {
    type Output = Vector<T>;

    fn add(self, other: Self) -> Self::Output {
        if self.0.len()!= other.0.len() {
            panic!("Vectors must be of the same length to add");
        }
        let mut result = Vec::new();
        for i in 0..self.0.len() {
            result.push(self.0[i].clone() + other.0[i].clone());
        }
        Vector(result)
    }
}

impl<T: Scalar + Debug + Clone + PartialEq> fmt::Debug for Vector<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[")?;
        for (i, elem) in self.0.iter().enumerate() {
            write!(f, "{:?}", elem)?;
            if i < self.0.len() - 1 {
                write!(f, ", ")?;
            }
        }
        write!(f, "]")
    }
}