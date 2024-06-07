pub fn pig_latin(text: &str) -> String {
    let mut words: Vec<String> = text.split_whitespace().map(|s| s.to_string()).collect();

    for word in &mut words {
        let mut chars: Vec<char> = word.chars().collect();
        if chars.len() > 1 && !is_vowel(chars[0]) && !is_vowel(chars[1]) {
            chars.swap(0, 1);
            word.clear();
            word.push_str(&chars.into_iter().collect::<String>());
            word.push_str("ay");
        } else {
            word.push_str("ay");
        }
    }

    words.join(" ")
}

fn is_vowel(c: char) -> bool {
    "aeiou".contains(c)
}