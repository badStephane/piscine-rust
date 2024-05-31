pub fn prev_prime(nbr: u64) -> u64 {
    fn is_prime(n: u64) -> bool {
        if n < 2 {
            return false;
        }
        for i in 2..=((n as f64).sqrt() as u64) {
            if n % i == 0 {
                return false;
            }
        }
        true
    }

    for num in (2..=nbr).rev() {
        if is_prime(num) {
            return num;
        }
    }

    0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_prev_prime() {
        assert_eq!(prev_prime(34), 31);
        assert_eq!(prev_prime(31), 31);
        assert_eq!(prev_prime(2), 2);
        assert_eq!(prev_prime(1), 0);
        assert_eq!(prev_prime(0), 0);
    }
}

fn main() {
    println!("The previous prime number before 34 is: {}", prev_prime(34));
    println!("The previous prime number before 31 is: {}", prev_prime(31));
    println!("The previous prime number before 2 is: {}", prev_prime(2));
    println!("The previous prime number before 1 is: {}", prev_prime(1));
}
