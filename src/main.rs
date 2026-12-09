use rust_2048::{
    board::{Board, Direction}, game::Game, strategy::{Strategy, expectimax::Expectimax, heuristic::{FreeTileScore, QuadraticScore, SnakeScore}},
};

fn main() {
    let mut game = Game::<4, 4>::new();
    game.init();
    let strategy = Expectimax::new(10, SnakeScore,0.01,false);

    while let Some(bestmove) = strategy.best_move(game.get_board(), game.get_rules()) {
        game.step(bestmove);
    }

    println!("Game over!");
}
