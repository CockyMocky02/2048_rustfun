use super::{Board, CellValue, Position};
use std::ops::{Deref, DerefMut, Index, IndexMut};

pub(super) trait Line: Index<usize, Output = CellValue> {
    fn len(&self) -> usize;
}

pub(super) trait LineMut: Line + IndexMut<usize, Output = CellValue> {
    fn swap(&mut self, a: usize, b: usize);
}

impl<const N: usize> Line for [CellValue; N] {
    fn len(&self) -> usize {
        N
    }
}

impl<const N: usize> LineMut for [CellValue; N] {
    fn swap(&mut self, a: usize, b: usize) {
        self.as_mut_slice().swap(a, b);
    }
}

pub(super) struct LineView<
    B,
    const ROWS: usize,
    const COLUMNS: usize,
    const VERTICAL: bool,
    const REVERSED: bool,
> {
    pub(super) idx: usize,
    pub(super) board: B,
}

impl<B, const ROWS: usize, const COLUMNS: usize, const VERTICAL: bool, const REVERSED: bool>
    Index<usize> for LineView<B, ROWS, COLUMNS, VERTICAL, REVERSED>
where
    B: Deref<Target = Board<ROWS, COLUMNS>>,
{
    type Output = CellValue;

    fn index(&self, index: usize) -> &Self::Output {
        self.board.get_position_value(self.position(index))
    }
}

impl<B, const ROWS: usize, const COLUMNS: usize, const VERTICAL: bool, const REVERSED: bool>
    IndexMut<usize> for LineView<B, ROWS, COLUMNS, VERTICAL, REVERSED>
where
    B: DerefMut<Target = Board<ROWS, COLUMNS>>,
{
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        let position = self.position(index);
        self.board.get_position_value_mut(position)
    }
}

impl<B, const ROWS: usize, const COLUMNS: usize, const VERTICAL: bool, const REVERSED: bool> LineMut
    for LineView<B, ROWS, COLUMNS, VERTICAL, REVERSED>
where
    B: DerefMut<Target = Board<ROWS, COLUMNS>>,
{
    fn swap(&mut self, a: usize, b: usize) {
        let temp = self[a];
        self[a] = self[b];
        self[b] = temp;
    }
}

impl<B, const ROWS: usize, const COLUMNS: usize, const VERTICAL: bool, const REVERSED: bool> Line
    for LineView<B, ROWS, COLUMNS, VERTICAL, REVERSED>
where
    B: Deref<Target = Board<ROWS, COLUMNS>>,
{
    fn len(&self) -> usize {
        if VERTICAL {
            return ROWS;
        } else {
            return COLUMNS;
        }
    }
}

impl<B, const ROWS: usize, const COLUMNS: usize, const VERTICAL: bool, const REVERSED: bool>
    LineView<B, ROWS, COLUMNS, VERTICAL, REVERSED>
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
