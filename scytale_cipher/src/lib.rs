fn scytale_cipher(message: String, i: u32) -> String {
    let chars: Vec<char> = message.chars().collect();
    let mut result = vec![' '; (chars.len() + i as usize - 1) / i as usize * i as usize];
    let mut index = 0;
    for k in 0..i {
        for j in (k as usize..chars.len()).step_by(i as usize) {
            result[index] = chars[j];
            index += 1;
        }
    }
    result.into_iter().collect()
}