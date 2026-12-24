use std::ops::{Index, IndexMut};

use crate::IVec2;

/// A rectangular grid addressed by [`IVec2`], with the origin at the top left.
///
/// `grid[position]` panics when out of bounds; `grid.get(position)` returns `None`.
#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub struct Grid<T> {
    cells: Vec<T>,
    width: usize,
    height: usize,
}

impl<T> Grid<T> {
    /// Builds a grid from lines of text, converting each character with `cell`.
    /// Panics if the lines differ in length.
    pub fn parse(s: &str, mut cell: impl FnMut(char) -> T) -> Self {
        let mut cells = Vec::with_capacity(s.len());
        let mut width = 0;
        let mut height = 0;
        for line in s.lines() {
            let start = cells.len();
            cells.extend(line.chars().map(&mut cell));
            let len = cells.len() - start;
            if height == 0 {
                width = len;
            }
            assert_eq!(len, width, "Line {} has a different length", height + 1);
            height += 1;
        }
        Grid {
            cells,
            width,
            height,
        }
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    fn index_of(&self, position: IVec2) -> Option<usize> {
        let x = usize::try_from(position.x).ok()?;
        let y = usize::try_from(position.y).ok()?;
        (x < self.width && y < self.height).then_some(y * self.width + x)
    }

    pub fn contains(&self, position: IVec2) -> bool {
        self.index_of(position).is_some()
    }

    pub fn get(&self, position: IVec2) -> Option<&T> {
        self.index_of(position).map(|i| &self.cells[i])
    }

    pub fn get_mut(&mut self, position: IVec2) -> Option<&mut T> {
        self.index_of(position).map(|i| &mut self.cells[i])
    }

    /// Every cell with its position, row by row.
    pub fn iter(&self) -> impl Iterator<Item = (IVec2, &T)> + '_ {
        let width = self.width;
        self.cells
            .iter()
            .enumerate()
            .map(move |(i, cell)| (IVec2::new((i % width) as i32, (i / width) as i32), cell))
    }

    /// The cells of row `y`, left to right. Panics when out of bounds.
    pub fn row(&self, y: usize) -> impl Iterator<Item = &T> + '_ {
        assert!(y < self.height, "Row {y} is out of bounds");
        self.cells[y * self.width..(y + 1) * self.width].iter()
    }

    /// The cells of column `x`, top to bottom. Panics when out of bounds.
    pub fn column(&self, x: usize) -> impl Iterator<Item = &T> + '_ {
        assert!(x < self.width, "Column {x} is out of bounds");
        self.cells.iter().skip(x).step_by(self.width)
    }

    /// The position of the first cell equal to `target`.
    pub fn find(&self, target: &T) -> Option<IVec2>
    where
        T: PartialEq,
    {
        self.iter()
            .find(|(_, cell)| *cell == target)
            .map(|(position, _)| position)
    }

    /// The orthogonal neighbors that are in bounds.
    pub fn neighbors_4(&self, position: IVec2) -> impl Iterator<Item = (IVec2, &T)> + '_ {
        self.neighbors(position, &IVec2::DIRECTIONS_4)
    }

    /// The orthogonal and diagonal neighbors that are in bounds.
    pub fn neighbors_8(&self, position: IVec2) -> impl Iterator<Item = (IVec2, &T)> + '_ {
        self.neighbors(position, &IVec2::DIRECTIONS_8)
    }

    fn neighbors(
        &self,
        position: IVec2,
        directions: &'static [IVec2],
    ) -> impl Iterator<Item = (IVec2, &T)> + '_ {
        directions.iter().filter_map(move |&direction| {
            let neighbor = position + direction;
            self.get(neighbor).map(|cell| (neighbor, cell))
        })
    }
}

impl<T> Index<IVec2> for Grid<T> {
    type Output = T;

    fn index(&self, position: IVec2) -> &T {
        self.get(position)
            .unwrap_or_else(|| panic!("{position:?} is out of bounds"))
    }
}

impl<T> IndexMut<IVec2> for Grid<T> {
    fn index_mut(&mut self, position: IVec2) -> &mut T {
        self.get_mut(position)
            .unwrap_or_else(|| panic!("{position:?} is out of bounds"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lookup() {
        let mut grid = Grid::parse("ab\ncd\nef", |c| c);
        assert_eq!((grid.width(), grid.height()), (2, 3));
        assert_eq!(grid[IVec2::new(1, 2)], 'f');
        assert_eq!(grid.get(IVec2::new(2, 0)), None);
        assert_eq!(grid.get(IVec2::new(0, -1)), None);
        assert_eq!(grid.find(&'c'), Some(IVec2::new(0, 1)));
        grid[IVec2::ZERO] = 'z';
        assert_eq!(grid.get(IVec2::ZERO), Some(&'z'));
    }

    #[test]
    fn rows_and_columns() {
        let grid = Grid::parse("ab\ncd\nef", |c| c);
        assert_eq!(grid.row(1).collect::<String>(), "cd");
        assert_eq!(grid.column(1).collect::<String>(), "bdf");
    }

    #[test]
    #[should_panic(expected = "Column 2 is out of bounds")]
    fn rejects_missing_column() {
        let _ = Grid::parse("ab\ncd\nef", |c| c).column(2);
    }

    #[test]
    fn neighbors_stay_in_bounds() {
        let grid = Grid::parse("123\n456\n789", |c| c.to_digit(10).unwrap());
        let sum = |cells: Vec<(IVec2, &u32)>| cells.iter().map(|(_, n)| **n).sum::<u32>();
        assert_eq!(sum(grid.neighbors_4(IVec2::ZERO).collect()), 2 + 4);
        assert_eq!(sum(grid.neighbors_8(IVec2::ZERO).collect()), 2 + 4 + 5);
        assert_eq!(grid.neighbors_8(IVec2::new(1, 1)).count(), 8);
    }

    #[test]
    #[should_panic(expected = "Line 2 has a different length")]
    fn rejects_ragged_input() {
        Grid::parse("ab\nc", |c| c);
    }
}
