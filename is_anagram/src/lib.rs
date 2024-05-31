use std::collections::HashMap;

pub fn is_anagram(s1: &str, s2: &str) -> bool {
    let s1 = s1.to_lowercase();
    let s2 = s2.to_lowercase();

    if s1.len() != s2.len() {
        return false;
    }

    let mut freq1 = HashMap::new();
    let mut freq2 = HashMap::new();

    for ch in s1.chars() {
        *freq1.entry(ch).or_insert(0) += 1;
    }

    for ch in s2.chars() {
        *freq2.entry(ch).or_insert(0) += 1;
    }

    freq1 == freq2
}