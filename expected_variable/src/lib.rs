extern crate case;

use case::CaseExt;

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

fn expected_variable(input: &str, expected: &str) -> Option<String> {
    if !(input.is_camel_case() || input.is_snake_case()) {
        return None;
    }

    let distance = edit_distance(&input.to_lowercase(), &expected.to_lowercase());

    let expected_length = expected.len();
    let similarity_percentage = (1.0 - (distance as f64 / expected_length as f64)) * 100.0;

    if similarity_percentage > 50.0 {
        Some(format!("{:.0}%", similarity_percentage))
    } else {
        None
    }
}