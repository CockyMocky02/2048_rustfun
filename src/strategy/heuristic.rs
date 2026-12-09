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


pub struct SnakeScore;

impl Heuristic for SnakeScore {
    fn board_score<const ROWS: usize, const COLUMNS: usize>(
        &self,
        board: &Board<ROWS, COLUMNS>,
    ) -> HeuristicScore {
        let mut score = 0.0;

        for (r, row) in board.get_values().iter().enumerate() {
            for (c, &v) in row.iter().enumerate() {
                if v == 0 {
                    continue;
                }

                let snake_c = if r % 2 == 0 {
                    c
                } else {
                    COLUMNS - c - 1
                };

                let weight = ROWS * COLUMNS - (r * COLUMNS + snake_c);

                score += weight as f64 * 4.0f64.powi(v as i32);
            }
        }

        score
    }
}