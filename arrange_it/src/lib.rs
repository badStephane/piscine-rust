pub fn arrange_phrase(phrase: &str) -> String {
    let mut words: Vec<&str> = phrase.split_whitespace().collect();
    
    words.sort_by(|a, b| {
        let first_num = a.chars().filter_map(|c| c.to_digit(10)).next().unwrap();
        let second_num = b.chars().filter_map(|c| c.to_digit(10)).next().unwrap();
        first_num.cmp(&second_num)
    });

    words.iter().map(|w| w.chars().filter(|c| !c.is_digit(10)).collect::<String>())
    .collect::<Vec<String>>()
    .join(" ")
}