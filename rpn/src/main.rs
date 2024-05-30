pub fn rpn(s: &str) {
    let mut stack = Vec::new();
    for token in s.split_whitespace() {
        match token {
            "+" => {
                let b = stack.pop().unwrap();
                let a = stack.pop().unwrap();
                stack.push(a + b);
            }
            "-" => {
                let b = stack.pop().unwrap();
                let a = stack.pop().unwrap();
                stack.push(a - b);
            }
            "*" => {
                let b = stack.pop().unwrap();
                let a = stack.pop().unwrap();
                stack.push(a * b);
            }
            "/" => {
                let b = stack.pop().unwrap();
                let a = stack.pop().unwrap();
                stack.push(a / b);
            }
            "%" => {
                let b = stack.pop().unwrap();
                let a = stack.pop().unwrap();
                stack.push(a % b);
            }
            _ => {
                if let Ok(n) = token.parse::<i64>() {
                    stack.push(n);
                } else {
                    println!("Error");
                    return;
                }
            }
        }
    }

    if stack.len() == 1 && !stack.is_empty() {
        println!("{}", stack[0]);
    } else {
        println!("Error");
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();

    rpn(&args[1]);
}