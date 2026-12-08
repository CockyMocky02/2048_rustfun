use rand::{self, distr::Distribution, distr::weighted::WeightedIndex, seq::IndexedRandom};
use std::ops::{Index, IndexMut};
use std::{cell::Cell, fmt};

pub type CellValue = u8;
pub type Position = (usize, usize);

#[derive(PartialEq)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

trait Line: IndexMut<usize, Output = CellValue> {
    fn len(&self) -> usize;
    fn swap(&mut self, a: usize, b: usize);
}

struct Lineview<
    'a,
    const ROWS: usize,
    const COLUMNS: usize,
    const VERTICAL: bool,
    const REVERSED: bool,
> {
    idx: usize,
    board: &'a mut Board<ROWS, COLUMNS>,
}

impl<'a, const ROWS: usize, const COLUMNS: usize, const VERTICAL: bool, const REVERSED: bool>
    std::ops::Index<usize> for Lineview<'a, ROWS, COLUMNS, VERTICAL, REVERSED>
{
    type Output = CellValue;

    fn index(&self, index: usize) -> &Self::Output {
        self.board.get(self.position(index))
    }
}

impl<'a, const ROWS: usize, const COLUMNS: usize, const VERTICAL: bool, const REVERSED: bool>
    std::ops::IndexMut<usize> for Lineview<'a, ROWS, COLUMNS, VERTICAL, REVERSED>
{
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        self.board.get_mut(self.position(index))
    }
}

impl<'a, const ROWS: usize, const COLUMNS: usize, const VERTICAL: bool, const REVERSED: bool> Line
    for Lineview<'a, ROWS, COLUMNS, VERTICAL, REVERSED>
{
    fn swap(&mut self, a: usize, b: usize) {
        let temp = self[a];
        self[a] = self[b];
        self[b] = temp;
    }

    fn len(&self) -> usize {
        if VERTICAL {
            return ROWS;
        } else {
            return COLUMNS;
        }
    }
}

impl<'a, const ROWS: usize, const COLUMNS: usize, const VERTICAL: bool, const REVERSED: bool>
    Lineview<'a, ROWS, COLUMNS, VERTICAL, REVERSED>
{
    fn position(&self, index: usize) -> Position {
        // Use VERTICAL and REVERSED
        if VERTICAL == false && REVERSED == false {
            // left

            return (self.idx, index);
        } else if VERTICAL == false && REVERSED == true {
            // right

            return (self.idx, COLUMNS - index - 1);
        } else if VERTICAL == true && REVERSED == false {
            // up

            return (index, self.idx);
        } else {
            // down
            //VERTICAL == true && REVERSED == true
            return (ROWS - index - 1, self.idx);
        }
    }
}

fn apply_move(line: &mut impl Line) -> bool {
    let mut something_changed = false;
    let mut write = 0;

    for read in 1..line.len() {
        if line[read] == 0 {
            continue;
        }
        // Read has a value, and write is empty, swap!
        if line[write] == 0 {
            // read is nonzero, so swap
            line.swap(write, read);
            something_changed = true;
            continue;
        }
        // Read has a value, write has a value and they are equal!
        if line[write] == line[read] {
            // Write is always smaller than read here!
            line[write] += 1;
            line[read] = 0;
            something_changed = true;
            write += 1;

            continue;
        }
        // Both have values, not equal (if is optional)
        if line[write] != line[read] {
            write += 1;
            if line[write] == 0 {
                // read is nonzero, so swap
                line.swap(write, read);
                something_changed = true;
            }
            continue;
        }
    }

    something_changed
}

#[derive(Clone, Copy)]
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

    pub fn get(&self, pos: Position) -> &CellValue {
        &self.values[pos.0][pos.1]
    }

    fn get_mut(&mut self, pos: Position) -> &mut CellValue {
        &mut self.values[pos.0][pos.1]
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
            let mut line = Lineview::<ROWS, COLUMNS, VERTICAL, REVERSED> {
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

/*impl<const ROWS: usize, const COLUMNS: usize> Board<ROWS, COLUMNS, 2> {
    pub const fn new_default() -> Self {
        Self::new([1, 2], [90, 10])
    }
}*/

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

impl<const N: usize> Line for [CellValue; N] {
    fn len(&self) -> usize {
        N
    }

    fn swap(&mut self, a: usize, b: usize) {
        self.as_mut_slice().swap(a, b);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_apply_move() {
        let cases = [
            // (input, expected output, expected change)
            ([1, 1, 0, 0], [2, 0, 0, 0], true),
            ([0, 1, 1, 0], [2, 0, 0, 0], true),
            ([1, 0, 2, 0], [1, 2, 0, 0], true),
            ([1, 1, 1, 1], [2, 2, 0, 0], true),
            ([1, 1, 2, 0], [2, 2, 0, 0], true),
            ([1, 2, 3, 4], [1, 2, 3, 4], false),
            ([0, 0, 0, 0], [0, 0, 0, 0], false),
            ([1, 2, 0, 2], [1, 3, 0, 0], true),
            ([1, 0, 2, 2], [1, 3, 0, 0], true),
            ([1, 1, 1, 1], [2, 2, 0, 0], true),
        ];

        for (input, expected, expected_changed) in cases {
            let mut line = input;

            let changed = apply_move(&mut line);

            assert_eq!(line, expected, "Input: {:?}", input);
            assert_eq!(changed, expected_changed, "Input: {:?}", input);
        }
    }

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
