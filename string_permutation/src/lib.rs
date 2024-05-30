use std::collections::HashMap;

pub fn is_permutation(s1: &str, s2: &str) -> bool {
    if s1.len() != s2.len() {
        return false;
    }

    let mut char_count = HashMap::new();
    for ch in s1.chars() {
        *char_count.entry(ch).or_insert(0) += 1;
    }

    for ch in s2.chars() {
        let count = char_count.entry(ch).or_insert(0);
        if *count == 0 {
            return false;
        }
        *count -= 1;
    }

    char_count.values().all(|&count| count == 0)
}
