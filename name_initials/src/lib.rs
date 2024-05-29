pub fn initials(names: Vec<&str>) -> Vec<String> {
    let mut result = Vec::with_capacity(names.len());
    for name in names {
        let parts: Vec<&str> = name.split_whitespace().collect();
        let mut initials = String::new();
        for part in parts {
            if let Some(first_char) = part.chars().next() {
                initials.push(first_char);
                initials.push('.');
                initials.push(' ');
            }
        }
        initials.pop();
        result.push(initials);
    }
    result
}