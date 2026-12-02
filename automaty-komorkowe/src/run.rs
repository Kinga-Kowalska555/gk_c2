use std::{fs, path::Path};

use rand::{Rng, rngs::ThreadRng};

use crate::rules::{AntCell, BrainCell, Color, Direction, LifeCell};
use crate::{Cell, EdgeMode, Error, Grid};

// 5(c)
pub fn prepare_grid<C: Cell>(
    width: usize,
    height: usize,
    edge_mode: EdgeMode,
    pattern_path: Option<&Path>,
    mut random_cell: impl FnMut(&mut ThreadRng) -> C,
) -> Result<Grid<C>, Error> {
    let mut grid = Grid::new(width, height, edge_mode)?;
    match pattern_path {
        Some(path) => {
            let pattern = Grid::parse(&fs::read_to_string(path)?, edge_mode)?;
            let x = width.saturating_sub(pattern.width()) / 2;
            let y = height.saturating_sub(pattern.height()) / 2;
            grid.paste(&pattern, x, y)?;
        }
        None => {
            let mut rng = rand::rng();
            for cell in grid.cells_mut() {
                *cell = random_cell(&mut rng);
            }
        }
    }
    Ok(grid)
}

pub fn random_life(rng: &mut impl Rng) -> LifeCell {
    if rng.random_bool(0.25) {
        LifeCell::Alive
    } else {
        LifeCell::Dead
    }
}

pub fn random_brain(rng: &mut impl Rng) -> BrainCell {
    match rng.random_range(0..10) {
        0..=1 => BrainCell::On,
        2 => BrainCell::Dying,
        _ => BrainCell::Off,
    }
}

pub fn random_ant(rng: &mut impl Rng) -> AntCell {
    let color = if rng.random_bool(0.5) {
        Color::White
    } else {
        Color::Black
    };
    match (color, rng.random_bool(1.0 / 16.0)) {
        (_, true) => AntCell::WithAnt {
            color,
            direction: match rng.random_range(0..4) {
                0 => Direction::Up,
                1 => Direction::Right,
                2 => Direction::Down,
                _ => Direction::Left,
            },
        },
        (Color::White, false) => AntCell::White,
        (Color::Black, false) => AntCell::Black,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn blinker_path() -> &'static Path {
        Path::new(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/wzorce/life_blinker.txt"
        ))
    }

    // 6(b)
    #[test]
    fn centers_a_pattern_with_odd_padding() -> Result<(), Error> {
        let grid = prepare_grid(6, 6, EdgeMode::Dead, Some(blinker_path()), random_life)?;
        assert_eq!(
            grid.to_string(),
            "......\n......\n.###..\n......\n......\n......"
        );
        Ok(())
    }

    #[test]
    fn rejects_a_pattern_wider_than_the_grid() {
        let result = prepare_grid(2, 4, EdgeMode::Wrap, Some(blinker_path()), random_life);
        assert!(matches!(result, Err(Error::PatternDoesNotFit { .. })));
    }

    #[test]
    fn propagates_a_pattern_read_failure() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml/missing.txt");
        let result = prepare_grid(3, 3, EdgeMode::Dead, Some(&path), random_life);
        assert!(matches!(result, Err(Error::IoError(_))));
    }

    #[test]
    fn fills_every_cell_if_no_pattern_was_given() -> Result<(), Error> {
        let mut calls = 0;
        let grid = prepare_grid(2, 3, EdgeMode::Wrap, None, |_| {
            calls += 1;
            LifeCell::Alive
        })?;
        assert_eq!(calls, 6);
        assert_eq!(grid.to_string(), "##\n##\n##");
        Ok(())
    }
}
