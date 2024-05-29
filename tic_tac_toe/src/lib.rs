pub fn tic_tac_toe(table: Vec<Vec<&str>>) -> String {

    let players = ["X" , "O"];

    for &player in &players{
        if diagonals(player, &table) || horizontal(player, &table) || vertical(player, &table){
            return format!("player {} won", player);
        }
    }
    "tie".to_string()
}

pub fn diagonals(player: &str, table: &Vec<Vec<&str>>) -> bool {
    let n = table.len();
    let mut main_diagonal = true;
    let mut anti_diagonal = true;

    for i in 0..n {
        if table[i][i] != player {
            main_diagonal = false;
        }

        if table[i][n - i - 1] != player {
            anti_diagonal = false;
        }
    }

    main_diagonal || anti_diagonal
}

pub fn horizontal(player: &str, table: &Vec<Vec<&str>>) -> bool {
    for row in table{
        if row.iter().all(|&cell| cell == player){
            return true;
        }
    }
    return false;
}

pub fn vertical(player: &str, table: &Vec<Vec<&str>>) -> bool {
    let n = table.len();
    for col in 0..n {
        if (0..n).all(|row| table[row][col] == player){
            return true;
        }
    }
    return false;
}
