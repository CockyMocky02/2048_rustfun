use super::board::Board;
use super::board::Direction;
use super::boardrules::BoardRules;

pub struct Game<const ROWS: usize, const COLUMNS: usize> {
    // What state belongs to the game?
    board: Board<ROWS, COLUMNS>,
    rules: BoardRules,
    score: u32,
}

impl<const ROWS: usize, const COLUMNS: usize> Game<ROWS, COLUMNS> {
    pub fn step(&mut self, direction: Direction) -> bool {
        let res = self.board.move_board(direction);

        if res.0 {
            self.rules.spawn_round(&mut self.board);
        }

        self.score += res.1;

        res.0
    }

    pub fn print_board(&self) {
        println!("{}", self.board);
        println!("score: {}", self.score);
    }

    pub fn get_score(&self) -> u32 {
        self.score
    }

    pub fn new(board: Board<ROWS, COLUMNS>, rules: BoardRules) -> Self {
        Self {
            board: board,
            rules: rules,
            score: 0,
        }
    }

    pub fn get_rules_mut(&mut self) -> &mut BoardRules {
        &mut self.rules
    }

    pub fn standard_2048() -> Self {
        Self {
            board: Board::<ROWS, COLUMNS>::new(),
            rules: BoardRules::new(vec![(90, 1), (10, 2)], 1),
            score: 0,
        }
    }

    pub fn is_game_over(&self) -> bool {
        for dir in Direction::ALL {
            let mut temp_board = *self.get_board();
            if temp_board.move_board(dir).0{
                return false;
            }
        }

        true
    }

    pub fn init(&mut self) {
        self.score = 0;
        self.board = Board::<ROWS, COLUMNS>::new();
        self.rules.spawn_tile(&mut self.board);
        self.rules.spawn_tile(&mut self.board);
    }

    pub fn get_board(&self) -> &Board<ROWS, COLUMNS> {
        &self.board
    }

    pub fn get_rules(&self) -> &BoardRules {
        &self.rules
    }
}
