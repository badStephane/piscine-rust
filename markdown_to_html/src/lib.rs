pub fn markdown_to_html(s: &str) -> String {
    let mut result = String::new();
    let mut lines = s.lines();
    let mut in_blockquote = false;

    while let Some(line) = lines.next() {
        let trimmed = line.trim();

        if trimmed.starts_with("# ") {
            result.push_str(&format!("<h1>{}</h1>\n", convert_inline_markdown(&trimmed[2..].trim())));
        } else if trimmed.starts_with("## ") {
            result.push_str(&format!("<h2>{}</h2>\n", convert_inline_markdown(&trimmed[3..].trim())));
        } else if trimmed.starts_with("### ") {
            result.push_str(&format!("<h3>{}</h3>\n", convert_inline_markdown(&trimmed[4..].trim())));
        } else if trimmed.starts_with("> ") {
            if !in_blockquote {
                result.push_str("<blockquote>");
                in_blockquote = true;
            } else {
                result.push('\n');
            }
            result.push_str(&format!("{}", &trimmed[2..].trim()));
        } else {
            if in_blockquote {
                result.push_str("</blockquote>\n");
                in_blockquote = false;
            }
            result.push_str(&format!("{}\n", convert_inline_markdown(trimmed)));
        }
    }

    if in_blockquote {
        result.push_str("</blockquote>\n");
    }

    result
}

fn convert_inline_markdown(line: &str) -> String {
    let mut result = String::new();
    let mut chars = line.chars().peekable();

    while let Some(c) = chars.next() {
        match c {
            '*' => {
                if let Some('*') = chars.peek() {
                    chars.next(); // Consume the second '*'
                    result.push_str("<strong>");
                    while let Some(inner_c) = chars.next() {
                        if inner_c == '*' {
                            if let Some('*') = chars.peek() {
                                chars.next(); // Consume the second '*'
                                result.push_str("</strong>");
                                break;
                            } else {
                                result.push('*');
                            }
                        } else {
                            result.push(inner_c);
                        }
                    }
                } else {
                    result.push_str("<em>");
                    while let Some(inner_c) = chars.next() {
                        if inner_c == '*' {
                            result.push_str("</em>");
                            break;
                        } else {
                            result.push(inner_c);
                        }
                    }
                }
            },
            _ => result.push(c),
        }
    }

    result
}

