

use rust_2048::board::{Board, Direction};

fn main() {
    let mut board = Board::<4, 4>::new();

    board.move_board(Direction::Left);

    println!("{}", board);
}