use std::fs::{File, OpenOptions};
use std::io::{Write, Error};

pub fn open_or_create(file: &str, content: &str) {
    let mut file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .open(file)
        .unwrap_or_else(|err| panic!("Failed to open or create file: {}", err));

    if let Err(err) = file.write_all(content.as_bytes()) {
        panic!("Failed to write to file: {}", err);
    }
}
