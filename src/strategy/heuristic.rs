use super::Board;

pub type HeuristicScore = f64;

pub trait Heuristic {
    fn board_score<const ROWS: usize, const COLUMNS: usize>(
        &self,
        board: &Board<ROWS, COLUMNS>,
    ) -> HeuristicScore;
}

pub struct QuadraticScore;

impl Heuristic for QuadraticScore {
    fn board_score<const ROWS: usize, const COLUMNS: usize>(
        &self,
        board: &Board<ROWS, COLUMNS>,
    ) -> HeuristicScore {
        board
            .get_values()
            .iter()
            .flatten()
            .filter(|&&v| v > 0)
            .map(|&v| 4.0f64.powi(v as i32))
            .sum()
    }
}

pub struct FreeTileScore;

impl Heuristic for FreeTileScore {
    fn board_score<const ROWS: usize, const COLUMNS: usize>(
        &self,
        board: &Board<ROWS, COLUMNS>,
    ) -> f64 {
        board.free_tiles() as f64
    }
}
