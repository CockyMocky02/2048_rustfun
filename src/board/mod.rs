use std::{cell::Cell, fmt};

mod line;
mod movement;

use line::LineView;
use movement::apply_move;

use crate::board::line::Line;

pub type CellValue = u8;
pub type Position = (usize, usize);

#[derive(PartialEq, Clone, Copy, Debug)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    pub const ALL: [Self; 4] = [Self::Up, Self::Down, Self::Left, Self::Right];
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Board<const ROWS: usize, const COLUMNS: usize> {
    values: [[CellValue; COLUMNS]; ROWS],
}

impl<const ROWS: usize, const COLUMNS: usize> Board<ROWS, COLUMNS> {
    // "Constructor"
    pub const fn new() -> Self {
        Self {
            values: [[0; COLUMNS]; ROWS],
        }
    }

    pub fn get_position_value(&self, pos: Position) -> &CellValue {
        &self.values[pos.0][pos.1]
    }

    pub(crate) fn get_position_value_mut(&mut self, pos: Position) -> &mut CellValue {
        &mut self.values[pos.0][pos.1]
    }

    pub fn get_values(&self) -> [[CellValue; COLUMNS]; ROWS] {
        self.values
    }

    pub fn get_values_mut(&mut self) -> &mut [[CellValue; COLUMNS]; ROWS] {
        &mut self.values
    }

    pub fn free_tiles(&self) -> usize {
        self.values.iter().flatten().filter(|&&v| v == 0).count()
    }

    pub fn free_positions(&self) -> impl Iterator<Item = Position> + '_ {
        self.values.iter().enumerate().flat_map(|(r, row)| {
            row.iter()
                .enumerate()
                .filter(|(_, v)| **v == 0)
                .map(move |(c, _)| (r, c))
        })
    }

    fn get_row(&self, r: usize) -> impl DoubleEndedIterator<Item = &CellValue> + '_ {
        self.values[r].iter()
    }

    fn get_column(&self, c: usize) -> impl DoubleEndedIterator<Item = &CellValue> + '_ {
        self.values.iter().map(move |row| &row[c])
    }

    fn get_mut_row(&mut self, r: usize) -> impl DoubleEndedIterator<Item = &mut CellValue> + '_ {
        self.values[r].iter_mut()
    }

    fn get_mut_column(&mut self, c: usize) -> impl DoubleEndedIterator<Item = &mut CellValue> + '_ {
        self.values.iter_mut().map(move |row| &mut row[c])
    }

    pub fn has_legal_move(&self) -> bool {
        // Your implementation
        for col in 0..COLUMNS {
            let line = LineView::<_,ROWS, COLUMNS, true, false> {
                idx: col,
                board: self,
            };
            if line[0] == 0 {
                return true;
            }

            for i in 1..line.len() {
                if line[i] == line[i - 1] || line[i] == 0 {
                    return true;
                }
            }
        }
        for row in 0..ROWS {
            let line = LineView::<_,ROWS, COLUMNS, false, false> {
                idx: row,
                board: self,
            };
            for i in 1..line.len() {
                if line[i] == line[i - 1] || line[i] == 0 {
                    return true;
                }
            }
        }
        false
    }

    fn move_lines<const VERTICAL: bool, const REVERSED: bool>(&mut self) -> (bool, u32) {
        let mut changed = false;
        let line_count = if VERTICAL { COLUMNS } else { ROWS };
        let mut score_gain: u32 = 0;

        for r in 0..line_count {
            let mut line = LineView::<_,ROWS, COLUMNS, VERTICAL, REVERSED> {
                idx: r,
                board: &mut *self,
            };
            let res = apply_move(&mut line);
            changed |= res.0;
            score_gain += res.1;
        }
        (changed, score_gain)
    }

    pub fn move_board(&mut self, dir: Direction) -> (bool, u32) {
        match dir {
            Direction::Left => self.move_lines::<false, false>(),
            Direction::Right => self.move_lines::<false, true>(),
            Direction::Up => self.move_lines::<true, false>(),
            Direction::Down => self.move_lines::<true, true>(),
        }
    }

    fn transformed(&self, transpose: bool, flip_rows: bool, flip_columns: bool) -> Self {
        assert!(!transpose || ROWS == COLUMNS);

        let mut result = Self::new();

        for r in 0..ROWS {
            for c in 0..COLUMNS {
                let src_r = if flip_rows { ROWS - 1 - r } else { r };

                let src_c = if flip_columns { COLUMNS - 1 - c } else { c };

                result.values[r][c] = if transpose {
                    self.values[src_c][src_r]
                } else {
                    self.values[src_r][src_c]
                };
            }
        }

        result
    }

    pub fn canonicalized(&self) -> Self {
        let mut canonical = *self;

        for transpose in [false, true] {
            if transpose && ROWS != COLUMNS {
                continue;
            }

            for flip_rows in [false, true] {
                for flip_columns in [false, true] {
                    // Identity is already considered.
                    if !transpose && !flip_rows && !flip_columns {
                        continue;
                    }

                    let candidate = self.transformed(transpose, flip_rows, flip_columns);

                    if candidate < canonical {
                        canonical = candidate;
                    }
                }
            }
        }

        canonical
    }
}

impl<const ROWS: usize, const COLUMNS: usize> fmt::Display for Board<ROWS, COLUMNS> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for row in &self.values {
            for value in row {
                write!(f, "{} ", value)?;
            }
            writeln!(f)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_move_left() {
        let mut board = Board {
            values: [[1, 0, 1, 2], [1, 1, 1, 1], [0, 0, 0, 1], [1, 2, 3, 4]],
        };

        assert!(board.move_board(Direction::Left).0);

        assert_eq!(
            board.values,
            [[2, 2, 0, 0], [2, 2, 0, 0], [1, 0, 0, 0], [1, 2, 3, 4],]
        );
    }

    #[test]
    fn test_all_directions() {
        let original = Board {
            values: [[1, 0, 1, 2], [0, 2, 0, 2], [1, 2, 1, 0]],
        };

        let cases = [
            (Direction::Left, [[2, 2, 0, 0], [3, 0, 0, 0], [1, 2, 1, 0]]),
            (Direction::Right, [[0, 0, 2, 2], [0, 0, 0, 3], [0, 1, 2, 1]]),
            (Direction::Up, [[2, 3, 2, 3], [0, 0, 0, 0], [0, 0, 0, 0]]),
            (Direction::Down, [[0, 0, 0, 0], [0, 0, 0, 0], [2, 3, 2, 3]]),
        ];

        for (direction, expected) in cases {
            let mut board = original;

            assert!(board.move_board(direction).0);
            assert_eq!(board.values, expected);
        }
    }

    #[test]
    fn test_no_possible_moves() {
        let original = Board {
            values: [[1, 2, 1], [2, 1, 2], [1, 2, 1]],
        };

        for direction in Direction::ALL {
            let mut board = original;

            assert!(!board.move_board(direction).0);
            assert_eq!(board.values, original.values);
        }
    }

    #[test]
    fn test_no_double_merge() {
        let mut board = Board {
            values: [[1, 1, 2, 0]],
        };

        assert!(board.move_board(Direction::Left).0);
        assert_eq!(board.values, [[2, 2, 0, 0]]);
    }

    #[test]
    fn test_canonical_square() {
        let board = Board {
            values: [[1, 2, 3], [4, 5, 6], [7, 8, 9]],
        };

        let canonical = board.canonicalized();

        for transpose in [false, true] {
            for flip_rows in [false, true] {
                for flip_columns in [false, true] {
                    let transformed = board.transformed(transpose, flip_rows, flip_columns);

                    assert!(transformed.canonicalized() == canonical);
                }
            }
        }
    }

    #[test]
    fn test_canonical_rectangular() {
        let board = Board {
            values: [[6, 5, 4], [3, 2, 1]],
        };

        assert_eq!(board.canonicalized().values, [[1, 2, 3], [4, 5, 6],],);
    }

    #[test]
    fn test_canonical_idempotent() {
        let board = Board {
            values: [[3, 1, 0], [4, 2, 5]],
        };

        let canonical = board.canonicalized();

        assert!(canonical.canonicalized() == canonical);
    }
}
