pub fn rot21(input: &str) -> String {
    let shift = 21;

    fn rotate_char(c: char, shift: u8) -> char {
        match c {
            'a'..='z' => (((c as u8 - b'a' + shift) % 26) + b'a') as char,
            'A'..='Z' => (((c as u8 - b'A' + shift) % 26) + b'A') as char,
            _ => c,
        }
    }

    input.chars().map(|c| rotate_char(c, shift)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rot21() {
        assert_eq!(rot21("a"), "v");
        assert_eq!(rot21("m"), "h");
        assert_eq!(rot21("MISS"), "HDNN");
        assert_eq!(rot21("Testing numbers 1 2 3"), "Oznodib iphwzmn 1 2 3");
        assert_eq!(rot21("rot21 works!"), "mjo21 rjmfn!");
    }
}

fn main() {
    println!("The letter \"a\" becomes: {}", rot21("a"));
    println!("The letter \"m\" becomes: {}", rot21("m"));
    println!("The word \"MISS\" becomes: {}", rot21("MISS"));
    println!("Your cypher will be: {}", rot21("Testing numbers 1 2 3"));
    println!("Your cypher will be: {}", rot21("rot21 works!"));
}
