pub fn delete_and_backspace(s: &mut String) {
    let mut result = String::new();
    let mut skip_next = 0;
    
    for c in s.chars() {
        if c == '-' {
            result.pop();
        } else if c == '+' {
            skip_next += 1;
        } else {
            if skip_next > 0 {
                skip_next -= 1;
            } else {
                result.push(c);
            }
        }
    }
    
    *s = result;
}

pub fn do_operations(v: &mut Vec<String>) {
    for operation in v.iter_mut() {
        let parts: Vec<&str> = operation.split(|c| c == '+' || c == '-').collect();
        if parts.len() == 2 {
            let left: i32 = parts[0].parse().unwrap_or(0);
            let right: i32 = parts[1].parse().unwrap_or(0);
            let result = if operation.contains('+') {
                left + right
            } else {
                left - right
            };
            *operation = result.to_string();
        }
    }
}
