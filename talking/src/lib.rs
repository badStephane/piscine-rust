pub fn talking(text: &str) -> &str {
    println!("questions: {}", text);
    if text.trim().is_empty() {
        return "Just say something!";
    }

    if !text.chars().any(|c| c.is_lowercase()) && !text.chars().any(|c| c.is_uppercase()) {
        if text.ends_with("?") {
            "Quiet, I am thinking!"
        }else{
            "There is no need to yell, calm down!"
        }
    } else if text.ends_with("?") {
        "Sure."
    } else {
        "Interesting"
    }
}