use super::{Board, CellValue, Position};
use std::ops::{Index, IndexMut};

pub(super) trait Line: IndexMut<usize, Output = CellValue> {
    fn len(&self) -> usize;
    fn swap(&mut self, a: usize, b: usize);
}

impl<const N: usize> Line for [CellValue; N] {
    fn len(&self) -> usize {
        N
    }

    fn swap(&mut self, a: usize, b: usize) {
        self.as_mut_slice().swap(a, b);
    }
}

pub(super) struct LineView<
    'a,
    const ROWS: usize,
    const COLUMNS: usize,
    const VERTICAL: bool,
    const REVERSED: bool,
> {
    pub(super) idx: usize,
    pub(super) board: &'a mut Board<ROWS, COLUMNS>,
}



impl<'a, const ROWS: usize, const COLUMNS: usize, const VERTICAL: bool, const REVERSED: bool>
    Index<usize> for LineView<'a, ROWS, COLUMNS, VERTICAL, REVERSED>
{
    type Output = CellValue;

    fn index(&self, index: usize) -> &Self::Output {
        self.board.get_position_value(self.position(index))
    }
}

impl<'a, const ROWS: usize, const COLUMNS: usize, const VERTICAL: bool, const REVERSED: bool>
    IndexMut<usize> for LineView<'a, ROWS, COLUMNS, VERTICAL, REVERSED>
{
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        self.board.get_position_value_mut(self.position(index))
    }
}

impl<'a, const ROWS: usize, const COLUMNS: usize, const VERTICAL: bool, const REVERSED: bool> Line
    for LineView<'a, ROWS, COLUMNS, VERTICAL, REVERSED>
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
    LineView<'a, ROWS, COLUMNS, VERTICAL, REVERSED>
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

