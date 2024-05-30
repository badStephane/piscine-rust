pub fn reverse_it(v: i32) -> String {
    let nbr_string = v.abs().to_string();
    if v < 0 {
        return "-".to_string() + &nbr_string.chars().rev().collect::<String>() + &nbr_string;
    }
    nbr_string.chars().rev().collect::<String>() + &nbr_string
}