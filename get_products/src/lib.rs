pub fn get_products(arr: Vec<usize>) -> Vec<usize> {
    let n = arr.len();
    if n <= 1 {
        return vec![];
    }

    let mut prefix_products = vec![1; n];
    let mut suffix_products = vec![1; n];

    for i in 1..n {
        prefix_products[i] = prefix_products[i - 1] * arr[i - 1];
    }

    for i in (0..n-1).rev() {
        suffix_products[i] = suffix_products[i + 1] * arr[i + 1];
    }

    let mut result = vec![0; n];
    for i in 0..n {
        result[i] = prefix_products[i] * suffix_products[i];
    }

    result
}
