use rand::{self, distr::Distribution, distr::weighted::WeightedIndex, seq::IndexedRandom};
use std::fmt;

pub type CellValue = u8;
pub type Position = (usize, usize);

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
