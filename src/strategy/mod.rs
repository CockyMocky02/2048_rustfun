use crate::board::{Board, Direction};
use crate::boardrules::BoardRules;

pub mod expectimax;
pub mod heuristic;

pub trait Strategy {
    fn best_move<const ROWS: usize, const COLUMNS: usize>(
        &self,
        board: &Board<ROWS, COLUMNS>,
        rules: &BoardRules,
    ) -> Option<Direction>;
}