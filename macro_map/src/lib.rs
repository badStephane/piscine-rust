#[macro_export]
macro_rules! hash_map {
    // Handle case with no elements
    () => {
        std::collections::HashMap::new()
    };

    // Handle single element without trailing comma
    ($key:expr => $value:expr) => {
        {
            let mut map = std::collections::HashMap::new();
            map.insert($key, $value);
            map
        }
    };

    // Handle multiple elements with trailing comma
    ($($key:expr => $value:expr,)+) => {
        hash_map!($($key => $value),+)
    };

    // Handle multiple elements without trailing comma
    ($($key:expr => $value:expr),*) => {
        {
            let mut map = std::collections::HashMap::new();
            $(
                map.insert($key, $value);
            )*
            map
        }
    };
}

