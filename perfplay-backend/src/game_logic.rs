use crate::models::Room;

pub fn check_win(board: &[Option<String>; 9], player: &str) -> bool {
    const WINNING_COMBOS: [[usize; 3]; 8] = [
        [0, 1, 2], [3, 4, 5], [6, 7, 8], // Rows
        [0, 3, 6], [1, 4, 7], [2, 5, 8], // Cols
        [0, 4, 8], [2, 4, 6],             // Diagonals
    ];

    WINNING_COMBOS.iter().any(|combo| {
        combo.iter().all(|&idx| board[idx] == Some(player.to_string()))
    })
}

pub fn check_draw(board: &[Option<String>; 9]) -> bool {
    board.iter().all(|cell| cell.is_some())
}

pub fn apply_move(room: &mut Room, index: usize, player_symbol: String) -> Result<(), &'static str> {
    if room.status != "playing" {
        return Err("Game not active");
    }
    if room.turn != player_symbol {
        return Err("Not your turn");
    }
    if index > 8 {
        return Err("Invalid index");
    }
    if room.board[index].is_some() {
        return Err("Cell occupied");
    }

    room.board[index] = Some(player_symbol.clone());

    if check_win(&room.board, &player_symbol) {
        room.status = "finished".to_string();
        room.winner = Some(player_symbol);
    } else if check_draw(&room.board) {
        room.status = "finished".to_string();
    } else {
        room.turn = if player_symbol == "X" { "O" } else { "X" }.to_string();
    }

    Ok(())
}