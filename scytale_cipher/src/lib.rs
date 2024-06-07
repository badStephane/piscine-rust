fn scytale_cipher(message: String, i: u32) -> String {
    let chars: Vec<char> = message.chars().collect();
    let mut result = vec![' '; (chars.len() + i as usize - 1) / i as usize * i as usize];
    let mut index = 0;
    for _ in 0..i {
        for j in (0..chars.len()).step(i as usize) {
            if j + _ as usize < chars.len() {
                result[index] = chars[j + _ as usize];
                index += 1;
            }
        }
    }
    result.into_iter().collect()
}