use doubtful::*;

fn main() {
	let mut s = String::from("Hello");

	println!("Before changing the string: {}", s);

	doubtful(&s);

	println!("After changing the string: {}", s);
}