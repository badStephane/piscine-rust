use std::fs::File;
use std::fs;

fn open_file(s: &str) -> File {
    let path = std::path::Path::new(s);
    File::open(path).expect("File not found")
}