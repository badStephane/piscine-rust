pub fn scytale_cipher(message: String, i: u32) -> String {
    let len = message.len();
    let rows = (len as f32 / i as f32).ceil() as usize;
    let padded_len = rows * i as usize;

    let mut padded_message = message.clone();
    padded_message.push_str(&" ".repeat(padded_len - len));

    let mut ciphered_message = String::with_capacity(padded_len);

    for col in 0..i as usize {
        for row in 0..rows {
            ciphered_message.push(padded_message.chars().nth(row * i as usize + col).unwrap());
        }
    }

    ciphered_message.trim().to_string()
}