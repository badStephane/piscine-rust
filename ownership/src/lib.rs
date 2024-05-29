pub fn first_subword(s: String) -> String {
    let mut result = String::new();
    let mut chars = s.chars();
    
    if let Some(first_char) = chars.next() {
        result.push(first_char);
    }
    
    for c in chars {
        if c.is_uppercase() || c == '_' {
            break;
        } else {
            result.push(c);
        }
    }
    result = result.replace('_', "");
    
    result
}