fn scytale_cipher(message: String, i: u32) -> String {
    let cleaned_message: String = message.chars().filter(|&c| c != ' ').collect();
    let columns = (cleaned_message.len() as f64 / i as f64).ceil() as usize;
    let mut grid: Vec<Vec<char>> = vec![vec![' '; columns]; i as usize];

    for (index, c) in cleaned_message.chars().enumerate() {
        let row = index % i as usize;
        let col = index / i as usize;
        grid[row][col] = c;
    }

    let mut result = String::new();
    for col in 0..columns {
        for row in 0..i as usize {
            if grid[row][col] != ' ' {
                result.push(grid[row][col]);
            }
        }
    }

    result
}