use std::f64;

pub fn nbr_function(c: i32) -> (i32, f64, f64) {
    let exp_c = (c as f64).exp();
    let ln_c = (c.abs() as f64).ln();
    (c, exp_c, ln_c)
}

pub fn str_function(a: String) -> (String, String) {
    let exp_str = a.split_whitespace()
        .map(|s| s.parse::<f64>().unwrap().exp().to_string())
        .collect::<Vec<String>>()
        .join(" ");
    (a, exp_str)
}

pub fn vec_function(b: Vec<i32>) -> (Vec<i32>, Vec<f64>) {
    let ln_vec = b.iter()
        .map(|&x| (x.abs() as f64).ln())
        .collect::<Vec<f64>>();
    (b, ln_vec)
}