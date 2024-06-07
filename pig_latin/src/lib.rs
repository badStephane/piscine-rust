pub fn pig_latin(text: &str) -> String {
    let vowels = "aeiou";

    text.split_whitespace()
        .map(|word| {
            let word = word.to_lowercase();
            let chars: Vec<char> = word.chars().collect();
            if vowels.contains(chars[0]) {
                format!("{}ay", word)
            } else {
                match word.find(|c: char| vowels.contains(c)) {
                    Some(index) => {
                        if index > 1 && &word[index - 1..index + 1] == "qu" {
                            format!("{}{}ay", &word[index + 1..], &word[..index + 1])
                        } else {
                            format!("{}{}ay", &word[index..], &word[..index])
                        }
                    }
                    None => format!("{}ay", word),
                }
            }
        })
        .collect::<Vec<String>>()
        .join(" ")
}