use std::ops::{Add, Sub};
use std::iter::Iterator;

pub struct StepIterator<T> {
    current: T,
    end: T,
    step: T,
}

impl<T> StepIterator<T>
where
    T: Copy + PartialEq + PartialOrd + Add<Output = T> + Sub<Output = T>,
{
    pub fn new(beg: T, end: T, step: T) -> Self {
        Self {
            current: beg,
            end,
            step,
        }
    }
}

impl<T> Iterator for StepIterator<T>
where
    T: Copy + PartialEq + PartialOrd + Add<Output = T> + Sub<Output = T>,
{
    type Item = T;

    fn next(&mut self) -> Option<Self::Item> {
        if self.current <= self.end {
            let next_value = self.current;
            self.current = self.current + self.step;
            Some(next_value)
        } else {
            None
        }
    }
}