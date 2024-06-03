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
            String::new()
        }
        Security::High => {
            server.expect("ERROR: program stops"); 
            String::new()
        }
        Security::Medium => {
            match server {
                Ok(url) => url,
                Err(_) => "WARNING: check the server".to_string(),
            }
        }
        Security::Low => {
            match server {
                Ok(url) => url,
                Err(err) => format!("Not found: {}", err),
            }
        }
        Security::BlockServer => {
            if let Ok(server_url) = server {
                panic!("{}", server_url);
            } else {
                server.expect_err(""); 
                String::new()
            }
        }
    }
}
