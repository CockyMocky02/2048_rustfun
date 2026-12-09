use super::board::Board;
use super::board::Direction;
use super::boardrules::BoardRules;

pub struct Game<const ROWS: usize, const COLUMNS: usize> {
    // What state belongs to the game?
    board: Board<ROWS, COLUMNS>,
    rules: BoardRules,
}

impl<const ROWS: usize, const COLUMNS: usize> Game<ROWS, COLUMNS> {
    pub fn step(&mut self, direction: Direction) -> bool {
        let something_changed = self.board.move_board(direction);

        if something_changed {
            self.rules.spawn_round(&mut self.board);
        }

        println!("{}",self.board);

        something_changed
    }

    pub fn new() -> Self {
        Self {
            board: Board::<ROWS, COLUMNS>::new(),
            rules: BoardRules::new(vec![(90, 1), (10, 2)], 1),
        }
    }

    pub fn init(&mut self){
        self.rules.spawn_round(&mut self.board);
        self.rules.spawn_round(&mut self.board);
    }

    pub fn get_board(&self)->&Board<ROWS, COLUMNS>{
        &self.board
    }

    pub fn get_rules(&self)->&BoardRules{
        &self.rules
    }
}
