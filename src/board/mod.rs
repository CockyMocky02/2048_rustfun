use std::fmt;

mod line;
mod movement;

use line::LineView;
use movement::apply_move;

pub type CellValue = u8;
pub type Position = (usize, usize);

#[derive(PartialEq, Clone, Copy, Debug)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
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

    fn move_lines<const VERTICAL: bool, const REVERSED: bool>(&mut self) -> bool {
        let mut changed = false;
        let line_count = if VERTICAL { COLUMNS } else { ROWS };

        for r in 0..line_count {
            let mut line = LineView::<ROWS, COLUMNS, VERTICAL, REVERSED> {
                idx: r,
                board: self,
            };

            changed |= apply_move(&mut line);
        }
        changed
    }

    pub fn move_board(&mut self, dir: Direction) -> bool {
        match dir {
            Direction::Left => self.move_lines::<false, false>(),
            Direction::Right => self.move_lines::<false, true>(),
            Direction::Up => self.move_lines::<true, false>(),
            Direction::Down => self.move_lines::<true, true>(),
        }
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

        assert!(board.move_board(Direction::Left));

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

            assert!(board.move_board(direction));
            assert_eq!(board.values, expected);
        }
    }

    #[test]
    fn test_no_possible_moves() {
        let original = Board {
            values: [[1, 2, 1], [2, 1, 2], [1, 2, 1]],
        };

        for direction in [
            Direction::Left,
            Direction::Right,
            Direction::Up,
            Direction::Down,
        ] {
            let mut board = original;

            assert!(!board.move_board(direction));
            assert_eq!(board.values, original.values);
        }
    }

    #[test]
    fn test_no_double_merge() {
        let mut board = Board {
            values: [[1, 1, 2, 0]],
        };

        assert!(board.move_board(Direction::Left));
        assert_eq!(board.values, [[2, 2, 0, 0]]);
    }
}
