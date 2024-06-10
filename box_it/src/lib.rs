pub fn transform_and_save_on_heap(s: String) -> Box<Vec<u32>> {
    Box::new(
      s.split_whitespace()
      .map(|s| {
        let (s, mul) = if s.ends_with('k') {
            (&s[..s.len()-1], 1000)
        } else {
            (s,1)
        };
        let n: f64 = s.parse().unwrap_or_else(|_| {
            eprintln!("Could not parse the string: {}", s);
            0.0
        });

        (n * mul as f64) as u32
      }) 
      .collect()
    )

}
pub fn take_value_ownership(a: Box<Vec<u32>>) -> Vec<u32> {
    *a
}