extern crate core;

pub fn expected_variable(compare: &str, expected: &str) -> Option<String> {
    println!("compare: `{}`, expected: `{}`", compare, expected);
    
    if !(is_camel_case(compare) || is_snake_case(compare)) {
        return None;
    }
    
    let compare = compare.to_ascii_lowercase();
    let expected = expected.to_ascii_lowercase();
    let distance = edit_distance(&compare, &expected);
    println!("{}", distance);
    let max_len = compare.len().max(expected.len());
    let percent = (max_len as f64 - distance as f64) / max_len as f64 * 100.0;
    if percent < 50.0 {
        return None;
    }
    Some(percent.round().to_string() + "%")
}

fn is_camel_case(s: &str) -> bool {
    let mut chars = s.chars();
    chars.next().map_or(false, |c| c.is_ascii_lowercase())
        && chars.all(|c| c.is_ascii_alphanumeric() && (c.is_ascii_lowercase() || c.is_ascii_uppercase()))
}

fn is_snake_case(s: &str) -> bool {
    s.split('_').all(|part| part.chars().all(|c| c.is_ascii_lowercase()))
}

fn edit_distance(s1: &str, s2: &str) -> usize {
    let mut dp = vec![vec![0; s2.len() + 1]; s1.len() + 1];

    for i in 0..=s1.len() {
        for j in 0..=s2.len() {
            if i == 0 {
                dp[i][j] = j;
            } else if j == 0 {
                dp[i][j] = i;
            } else if s1.chars().nth(i - 1) == s2.chars().nth(j - 1) {
                dp[i][j] = dp[i - 1][j - 1];
            } else {
                dp[i][j] = 1 + *vec![dp[i][j - 1], dp[i - 1][j], dp[i - 1][j - 1]].iter().min().unwrap();
            }
        }
    }

    dp[s1.len()][s2.len()]
}