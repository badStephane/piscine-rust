#[derive(Copy, Clone)]
pub struct Collatz {
    pub v: u64,
}

impl Iterator for Collatz {
    type Item = u64;

    fn next(&mut self) -> Option<Self::Item> {
        if self.v == 0 {
            return None;
        }
        let current = self.v;
        if current == 1 {
            self.v = 0; // To stop the iteration on the next call
        } else if current % 2 == 0 {
            self.v /= 2;
        } else {
            self.v = 3 * current + 1;
        }
        Some(current)
    }
}

impl Collatz {
    pub fn new(n: u64) -> Self {
        Collatz { v: n }
    }
}

pub fn collatz(n: u64) -> usize {
    if n == 0 {
        return 0;
    }
    Collatz::new(n).count() - 1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_collatz() {
        assert_eq!(collatz(0), 0);
        assert_eq!(collatz(1), 0);
        assert_eq!(collatz(4), 2);
        assert_eq!(collatz(5), 5);
        assert_eq!(collatz(6), 8);
        assert_eq!(collatz(7), 16);
        assert_eq!(collatz(12), 9);
    }

    #[test]
    fn test_sequence() {
        let sequence: Vec<u64> = Collatz::new(6).collect();
        assert_eq!(sequence, vec![6, 3, 10, 5, 16, 8, 4, 2, 1]);
    }
}
