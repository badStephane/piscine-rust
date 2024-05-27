pub fn sum(a: u8, b: u8) -> u8 {
    a.checked_add(b).expect("ERROR: attempt to add with overflow")
}

pub fn diff(a: i32, b: i32) -> i32 {
    if a < b {
        panic!("ERROR: attempt to subtract with overflow")
    }else{
        a - b
    }
}

pub fn pro(a: i8, b: i8) -> i8 {
    a.checked_mul(b).expect("ERROR: attempt to multiply with overflow")
}

pub fn quo(a: f32, b: f32) -> f32 {
    if b == 0.0 {
        panic!()
    } else{
        a/b
    }
}

pub fn rem(a: f32, b: f32) -> f32 {
    if b == 0.0{
        panic!()
    } else {
        a % b
    }
}