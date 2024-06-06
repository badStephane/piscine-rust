pub fn num_to_ordinal(x: u32) -> String {
    let ordinal = match x {
        11..=19 => "th",
        _ => match x % 10 {
            0 => "th",
            1 => "st",
            2 => "nd",
            3 => "rd",
            4..=9 => "th",
            _ => unreachable!(),
        }
    };
    x.to_string() + ordinal
}