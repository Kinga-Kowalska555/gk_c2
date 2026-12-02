use crate::{Cell, Error, Rule};
use std::fmt::{self, Write};

// 2(a)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EdgeMode {
    Dead,
    Wrap,
}

// 2(a)
#[derive(Debug)]
pub struct Grid<C: Cell> {
    width: usize,
    height: usize,
    edge: EdgeMode,
    cells: Vec<C>,
}

impl<C: Cell> Grid<C> {
    // 2(b)
    pub fn new(width: usize, height: usize, edge: EdgeMode) -> Result<Self, Error> {
        let size = Self::checked_area(width, height)?;
        let mut cells = Self::reserve_cells(size)?;
        cells.resize_with(size, C::default);
        Ok(Self {
            width,
            height,
            edge,
            cells,
        })
    }

    fn checked_area(width: usize, height: usize) -> Result<usize, Error> {
        width
            .checked_mul(height)
            .filter(|&size| size > 0)
            .ok_or(Error::InvalidDimensions { width, height })
    }

    fn reserve_cells(size: usize) -> Result<Vec<C>, Error> {
        let mut cells = Vec::new();
        cells.try_reserve_exact(size)?;
        Ok(cells)
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    // 2(b)
    pub fn get(&self, x: usize, y: usize) -> Result<&C, Error> {
        Ok(&self.cells[self.index(x, y)?])
    }

    // 2(b)
    pub fn set(&mut self, x: usize, y: usize, cell: C) -> Result<(), Error> {
        let index = self.index(x, y)?;
        self.cells[index] = cell;
        Ok(())
    }

    fn index(&self, x: usize, y: usize) -> Result<usize, Error> {
        if x >= self.width || y >= self.height {
            return Err(Error::OutOfBounds {
                x,
                y,
                width: self.width,
                height: self.height,
            });
        }
        Ok(y * self.width + x)
    }

    // 5(c)
    pub(crate) fn cells_mut(&mut self) -> &mut [C] {
        &mut self.cells
    }

    // 2(c)
    pub fn step<R: Rule<C> + ?Sized>(&mut self, rule: &R) -> Result<(), Error> {
        let mut next = Self::reserve_cells(self.cells.len())?;
        let offsets = rule.neighbourhood().offsets();
        let empty = C::default();
        for (index, current) in self.cells.iter().enumerate() {
            let x = index % self.width;
            let y = index / self.width;
            let mut neighbors = [&empty; 8];
            for (position, &(dx, dy)) in offsets.iter().enumerate() {
                if let Some(neighbor) = self.neighbor(x, y, dx, dy) {
                    neighbors[position] = neighbor;
                }
            }
            next.push(rule.next(current, &neighbors[..offsets.len()]));
        }
        self.cells = next;
        Ok(())
    }

    fn neighbor(&self, x: usize, y: usize, dx: isize, dy: isize) -> Option<&C> {
        let x = self.offset_coordinate(x, dx, self.width)?;
        let y = self.offset_coordinate(y, dy, self.height)?;
        Some(&self.cells[y * self.width + x])
    }

    fn offset_coordinate(&self, coordinate: usize, offset: isize, limit: usize) -> Option<usize> {
        match coordinate.checked_add_signed(offset) {
            Some(next) if next < limit => Some(next),
            _ if self.edge == EdgeMode::Dead => None,
            Some(_) => Some(0),
            None => Some(limit - 1),
        }
    }

    // 4(a)
    pub fn parse(text: &str, edge: EdgeMode) -> Result<Self, Error> {
        let (width, height) = Self::pattern_dimensions(text)?;
        let mut cells = Self::reserve_cells(Self::checked_area(width, height)?)?;
        for (row, line) in text.lines().enumerate() {
            for (column, symbol) in line.chars().enumerate() {
                let cell = C::from_char(symbol).ok_or(Error::UnknownSymbol {
                    symbol,
                    line: row + 1,
                    column: column + 1,
                })?;
                cells.push(cell);
            }
        }
        Ok(Self {
            width,
            height,
            edge,
            cells,
        })
    }

    // 4(c)
    fn pattern_dimensions(text: &str) -> Result<(usize, usize), Error> {
        let mut lines = text.lines();
        let first = lines.next().ok_or(Error::EmptyPattern)?;
        let width = first.chars().count();
        let mut height = 1;
        for line in lines {
            height += 1;
            let actual = line.chars().count();
            if actual != width {
                return Err(Error::UnevenRows {
                    line: height,
                    expected: width,
                    actual,
                });
            }
        }
        if width == 0 {
            return Err(Error::EmptyPattern);
        }
        Ok((width, height))
    }

    // 4(b)
    pub fn paste(&mut self, pattern: &Self, x: usize, y: usize) -> Result<(), Error> {
        if pattern.width > self.width.saturating_sub(x)
            || pattern.height > self.height.saturating_sub(y)
        {
            return Err(Error::PatternDoesNotFit {
                x,
                y,
                pattern_width: pattern.width,
                pattern_height: pattern.height,
                width: self.width,
                height: self.height,
            });
        }
        for (row, source) in pattern.cells.chunks_exact(pattern.width).enumerate() {
            let start = (y + row) * self.width + x;
            self.cells[start..start + pattern.width].clone_from_slice(source);
        }
        Ok(())
    }
}

// 2(d)
impl<C: Cell> fmt::Display for Grid<C> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (index, row) in self.cells.chunks_exact(self.width).enumerate() {
            if index != 0 {
                formatter.write_char('\n')?;
            }
            for cell in row {
                formatter.write_char(cell.to_char())?;
            }
        }
        Ok(())
    }
}

// 6(b)
#[cfg(test)]
mod tests {
    use super::*;
    use crate::Neighbourhood;

    #[derive(Debug, Clone, Default, PartialEq, Eq)]
    enum TestCell {
        #[default]
        Empty,
        Filled,
    }

    impl Cell for TestCell {
        fn from_char(symbol: char) -> Option<Self> {
            match symbol {
                '.' => Some(Self::Empty),
                '#' | '●' => Some(Self::Filled),
                _ => None,
            }
        }

        fn to_char(&self) -> char {
            match self {
                Self::Empty => '.',
                Self::Filled => '#',
            }
        }
    }

    struct CopyWest;

    impl Rule<TestCell> for CopyWest {
        fn neighbourhood(&self) -> Neighbourhood {
            Neighbourhood::VonNeumann
        }

        fn next(&self, _: &TestCell, neighbors: &[&TestCell]) -> TestCell {
            let west = neighbors
                .iter()
                .zip(self.neighbourhood().offsets())
                .find_map(|(&cell, &offset)| (offset == (-1, 0)).then_some(cell));
            match west {
                Some(TestCell::Filled) => TestCell::Filled,
                _ => TestCell::Empty,
            }
        }
    }

    #[test]
    fn creates_reads_and_updates_cells() -> Result<(), Error> {
        let mut grid = Grid::<TestCell>::new(3, 2, EdgeMode::Dead)?;
        assert_eq!((grid.width(), grid.height()), (3, 2));
        assert_eq!(grid.get(2, 1)?, &TestCell::Empty);
        grid.set(2, 1, TestCell::Filled)?;
        assert_eq!(grid.get(2, 1)?, &TestCell::Filled);
        assert_eq!(grid.to_string(), "...\n..#");
        Ok(())
    }

    #[test]
    fn rejects_zero_or_overflowing_dimensions() {
        for (width, height) in [(0, 1), (1, 0), (usize::MAX, 2)] {
            assert!(matches!(
                Grid::<TestCell>::new(width, height, EdgeMode::Dead),
                Err(Error::InvalidDimensions { width: w, height: h })
                    if (w, h) == (width, height)
            ));
        }
    }

    #[test]
    fn reports_unrepresentable_allocation() {
        assert!(matches!(
            Grid::<TestCell>::new(usize::MAX, 1, EdgeMode::Dead),
            Err(Error::Allocation(_))
        ));
    }

    #[test]
    fn rejects_out_of_bounds_reads_and_writes() -> Result<(), Error> {
        let mut grid = Grid::<TestCell>::new(3, 2, EdgeMode::Wrap)?;
        assert!(matches!(
            grid.get(3, 0),
            Err(Error::OutOfBounds {
                x: 3,
                y: 0,
                width: 3,
                height: 2,
            })
        ));
        assert!(matches!(
            grid.set(0, 2, TestCell::Filled),
            Err(Error::OutOfBounds {
                x: 0,
                y: 2,
                width: 3,
                height: 2,
            })
        ));
        assert_eq!(grid.to_string(), "...\n...");
        Ok(())
    }

    #[test]
    fn dead_edges_supply_default_and_steps_use_previous_generation() -> Result<(), Error> {
        let mut grid = Grid::<TestCell>::parse("#..\n..#", EdgeMode::Dead)?;
        grid.step(&CopyWest)?;
        assert_eq!(grid.to_string(), ".#.\n...");
        Ok(())
    }

    #[test]
    fn wrap_edges_receive_cells_from_opposite_side() -> Result<(), Error> {
        let mut grid = Grid::<TestCell>::parse("#..\n..#", EdgeMode::Wrap)?;
        grid.step(&CopyWest)?;
        assert_eq!(grid.to_string(), ".#.\n#..");
        Ok(())
    }

    #[test]
    fn parses_unicode_cells_and_crlf_lines() -> Result<(), Error> {
        let grid = Grid::<TestCell>::parse("●.\r\n.●\r\n", EdgeMode::Dead)?;
        assert_eq!((grid.width(), grid.height()), (2, 2));
        assert_eq!(grid.to_string(), "#.\n.#");
        Ok(())
    }

    #[test]
    fn reports_unknown_symbols_with_character_coordinates() {
        assert!(matches!(
            Grid::<TestCell>::parse("..\n●?", EdgeMode::Dead),
            Err(Error::UnknownSymbol {
                symbol: '?',
                line: 2,
                column: 2,
            })
        ));
    }

    #[test]
    fn reports_uneven_rows() {
        assert!(matches!(
            Grid::<TestCell>::parse("..\n.", EdgeMode::Dead),
            Err(Error::UnevenRows {
                line: 2,
                expected: 2,
                actual: 1,
            })
        ));
    }

    #[test]
    fn rejects_empty_patterns() {
        for text in ["", "\n", "\r\n"] {
            assert!(matches!(
                Grid::<TestCell>::parse(text, EdgeMode::Dead),
                Err(Error::EmptyPattern)
            ));
        }
    }

    #[test]
    fn pastes_all_cells_at_the_requested_position() -> Result<(), Error> {
        let mut destination = Grid::<TestCell>::parse("####\n####\n####", EdgeMode::Dead)?;
        let pattern = Grid::parse("#.\n.#", EdgeMode::Wrap)?;
        destination.paste(&pattern, 2, 1)?;
        assert_eq!(destination.to_string(), "####\n###.\n##.#");
        assert_eq!(pattern.to_string(), "#.\n.#");
        Ok(())
    }

    #[test]
    fn rejects_paste_outside_grid_without_changing_cells() -> Result<(), Error> {
        let mut destination = Grid::<TestCell>::new(3, 2, EdgeMode::Wrap)?;
        let pattern = Grid::parse("##", EdgeMode::Dead)?;
        for (x, y) in [(2, 0), (0, 2), (usize::MAX, 0)] {
            assert!(matches!(
                destination.paste(&pattern, x, y),
                Err(Error::PatternDoesNotFit {
                    x: error_x,
                    y: error_y,
                    pattern_width: 2,
                    pattern_height: 1,
                    width: 3,
                    height: 2,
                }) if (error_x, error_y) == (x, y)
            ));
        }
        assert_eq!(destination.to_string(), "...\n...");
        Ok(())
    }
}
