pub fn inv_pyramid(v: String, i: u32) -> Vec<String> {
    let mut res = Vec::new();
    let mut spaces = i as usize;
    let mut v = v.clone();
    for _ in 0..i {
        res.push(format!("{:1$}", v, spaces));
        v = v.clone() + &v;
        spaces -= 1;
    }
    spaces = 2;
    for _ in 0..i - 1 {
        res.push(format!("{:1$}", v, spaces));
        v.truncate(v.len() / 2);
        spaces += 1;
    }
    res
}