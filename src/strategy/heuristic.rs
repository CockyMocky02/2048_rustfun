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

                let snake_c = if r % 2 == 0 { c } else { COLUMNS - c - 1 };

                let weight = ROWS * COLUMNS - (r * COLUMNS + snake_c);

                score += weight as f64 * 4.0f64.powi(v as i32);
            }
        }

        score
    }
}

pub struct XiaoScore;

impl XiaoScore {
    fn line_score(line: impl Iterator<Item = u8>) -> f64 {
        let mut empty = 0.0;
        let mut merges = 0.0;
        let mut sum = 0.0;

        let mut increasing = 0.0;
        let mut decreasing = 0.0;

        let mut prev_rank = 0;
        let mut merge_count = 0;

        let mut prev_power: Option<f64> = None;

        for rank in line {
            let v = rank as f64;

            sum += v.powf(3.5);

            // Empty cells and merge groups
            if rank == 0 {
                empty += 1.0;
            } else {
                if prev_rank == rank {
                    merge_count += 1;
                } else if merge_count > 0 {
                    merges += (merge_count + 1) as f64;
                    merge_count = 0;
                }

                prev_rank = rank;
            }

            // Monotonicity, including empty cells
            let power = v.powi(4);

            if let Some(prev) = prev_power {
                if power > prev {
                    increasing += power - prev;
                } else {
                    decreasing += prev - power;
                }
            }

            prev_power = Some(power);
        }

        if merge_count > 0 {
            merges += (merge_count + 1) as f64;
        }

        200_000.0 + 270.0 * empty + 700.0 * merges - 47.0 * increasing.min(decreasing) - 11.0 * sum
    }
}

impl Heuristic for XiaoScore {
    fn board_score<const ROWS: usize, const COLUMNS: usize>(
        &self,
        board: &Board<ROWS, COLUMNS>,
    ) -> HeuristicScore {
        let values = board.get_values();
        let mut score = 0.0;

        for row in values {
            score += Self::line_score(row.iter().copied());
        }

        for c in 0..COLUMNS {
            score += Self::line_score(values.iter().map(|row| row[c]));
        }

        score
    }
}
