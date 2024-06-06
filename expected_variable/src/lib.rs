extern crate core;
use case::CaseExt;

pub fn expected_variable(compare: &str, expected: &str) -> Option<String> {
    println!("compare: `{}`, expected: `{}`", compare, expected);
    if !test(compare) && !test(expected) {
        return None
    }
    let compare = compare.to_ascii_lowercase();
    let expected = expected.to_ascii_lowercase();
    let distance = edit_distance(&compare, &expected);
    println!("{}", distance);
    let max_len = compare.len().max(expected.len());
    let percent = (max_len as f64 - distance as f64) / max_len as f64 * 100.0;
    if percent < 50.0 {
        return None
    }
    Some(percent.round().to_string() + "%")
}

fn test(s: &str) -> bool {
    !s.contains(' ') && !s.contains('-')
}