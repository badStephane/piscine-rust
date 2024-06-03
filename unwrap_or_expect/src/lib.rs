pub enum Security {
    Unknown,
    High,
    Medium,
    Low,
    BlockServer,
}

pub fn fetch_data(server: Result<String, String>, security_level: Security) -> String {
    match security_level {
        Security::Unknown => {
            server.unwrap();
            String::new() // This line will never be reached
        }
        Security::High => {
            server.expect("ERROR: program stops");
            String::new() // This line will never be reached
        }
        Security::Medium => {
            server.unwrap_or_else(|_| "WARNING: check the server".to_string())
        }
        Security::Low => {
            server.unwrap_or_else(|err| format!("Not found: {}", err))
        }
        Security::BlockServer => {
            if let Ok(server_url) = server {
                panic!("{}", server_url);
            } else {
                server.unwrap_err(); // to get the error message out
                String::new() // This line will never be reached
            }
        }
    }
}
