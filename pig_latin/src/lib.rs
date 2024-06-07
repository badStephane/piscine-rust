pub fn pig_latin(text: &str) -> String {
    let mut words: Vec<String> = text.split_whitespace().map(|s| s.to_string()).collect();

    for word in &mut words {
        let mut chars: Vec<char> = word.chars().collect();
        if chars.len() > 1 &&!is_vowel(chars[0]) &&!is_vowel(chars[1]) {
            chars.swap(0, 1);
        }
        let (consonants, rest) = chars.split_at(get_consonant_index(&chars));
        *word = rest.into_iter().chain(consonants.iter()).chain("ay".chars()).collect();
    }

    words.join(" ")
}

fn is_vowel(c: char) -> bool {
    "aeiou".contains(c)
}

fn get_consonant_index(chars: &Vec<char>) -> usize {
    let mut index = 0;
    while index < chars.len() &&!is_vowel(chars[index]) {
        if index < chars.len() - 1 && chars[index] == 'q' && chars[index + 1] == 'u' {
            index += 2;
            break;
        }
        index += 1;
    }
    index
}