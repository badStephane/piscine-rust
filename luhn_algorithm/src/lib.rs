pub fn is_luhn_formula(code: &str) -> bool {
    if code.is_empty() || code.chars().filter(|c| c.is_digit(10)).count() <= 1 {
        return false;
    }

    let filtered_code: String = code.chars().filter(|&c| !c.is_whitespace()).collect();

    if !filtered_code.chars().all(|c| c.is_digit(10)) {
        return false;
    }

    let sum = filtered_code
        .chars()
        .rev()
        .enumerate()
        .map(|(i, c)| {
            let mut n = c.to_digit(10).unwrap();
            if i % 2 == 1 {
                n *= 2;
                if n > 9 {
                    n -= 9;
                }
            }
            n
        })
        .sum::<u32>();

    sum % 10 == 0
}
