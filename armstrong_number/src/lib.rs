pub fn is_armstrong_number(nb: u32) -> Option<u32> {
    let digits: Vec<u32> = nb.to_string().chars().map(|d| d.to_digit(10).unwrap()).collect();
    let num_digits = digits.len() as u32;
    let sum_of_powers: u32 = digits.iter().map(|&d| d.pow(num_digits)).sum();

    if sum_of_powers == nb {
        Some(nb)
    } else {
        None
    }
}

