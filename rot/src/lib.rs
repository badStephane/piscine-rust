pub fn rotate(input: &str, key: i8) -> String {
    let key = key.rem_euclid(26) as u8;
    input.chars()
        .map(|ch| {
            if ch.is_ascii_lowercase() {
                ((ch as u8 - b'a' + key).rem_euclid(b'z' - b'a' + 1) + b'a') as char
            } else if ch.is_ascii_uppercase() {
                ((ch as u8 - b'A' + key).rem_euclid(b'Z' - b'A' + 1) + b'A') as char
            } else {
                ch
            }
        })
        .collect()
}