#[derive(Copy, Clone)]
pub struct Collatz {
    v: u64,
}

impl Collatz {
    pub fn new(n: u64) -> Self {
        Collatz { v: n }
    }
}

impl Iterator for Collatz {
    type Item = u64;

    fn next(&mut self) -> Option<Self::Item> {
        if self.v == 1 {
            None
        } else if self.v % 2 == 0 {
            self.v = self.v / 2;
            Some(self.v * 2)
        } else {
            self.v = self.v * 3 + 1;
            Some(self.v / 3)    
        }
    }
}

pub fn collatz(n: u64) -> usize {
    Collatz::new(n).count()
}