use rust_2048::{
    board::{Board, Direction}, game::Game, strategy::{Strategy, expectimax::Expectimax, heuristic::{FreeTileScore, QuadraticScore, SnakeScore, XiaoScore}},
};

use std::time::Instant;

fn main() {
    let mut game = Game::<4, 4>::standard_2048();
    game.init();

    let strategy =
        Expectimax::new(40, XiaoScore, 0.001, false);

    loop {
        let start = Instant::now();

        let bestmove = strategy.best_move(
            game.get_board(),
            game.get_rules(),
        );

        let elapsed = start.elapsed();

        let Some(direction) = bestmove else {
            break;
        };

        game.step(direction);

        game.print_board();

        println!(
            "Search time: {:.2} ms",
            elapsed.as_secs_f64() * 1000.0
        );
    }

    println!("Game over!");
}