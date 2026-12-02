use crate::{Cell, Error, Grid, Rule};

// 2(e)
#[derive(Debug)]
pub struct Simulation<C: Cell, R: Rule<C>> {
    grid: Grid<C>,
    rule: R,
    generation: usize,
}

impl<C: Cell, R: Rule<C>> Simulation<C, R> {
    pub fn new(grid: Grid<C>, rule: R) -> Self {
        Self {
            grid,
            rule,
            generation: 0,
        }
    }

    pub fn grid(&self) -> &Grid<C> {
        &self.grid
    }

    pub fn generation(&self) -> usize {
        self.generation
    }

    pub fn step(&mut self) -> Result<(), Error> {
        let next_generation = self
            .generation
            .checked_add(1)
            .ok_or(Error::GenerationOverflow)?;
        self.grid.step(&self.rule)?;
        self.generation = next_generation;
        Ok(())
    }
}

// 6(b)
#[cfg(test)]
mod tests {
    use super::*;
    use crate::EdgeMode;
    use crate::rules::{LifeCell, LifeRule};

    #[test]
    fn each_successful_step_advances_the_generation() -> Result<(), Error> {
        let grid = Grid::<LifeCell>::parse("...\n###\n...", EdgeMode::Dead)?;
        let mut simulation = Simulation::new(grid, LifeRule);
        assert_eq!(simulation.generation(), 0);

        simulation.step()?;
        assert_eq!(simulation.generation(), 1);
        assert_eq!(simulation.grid().to_string(), ".#.\n.#.\n.#.");

        simulation.step()?;
        assert_eq!(simulation.generation(), 2);
        assert_eq!(simulation.grid().to_string(), "...\n###\n...");
        Ok(())
    }

    #[test]
    fn generation_overflow_preserves_the_grid_and_counter() -> Result<(), Error> {
        let grid = Grid::<LifeCell>::parse("#", EdgeMode::Dead)?;
        let mut simulation = Simulation::new(grid, LifeRule);
        simulation.generation = usize::MAX;

        assert!(matches!(simulation.step(), Err(Error::GenerationOverflow)));
        assert_eq!(simulation.generation(), usize::MAX);
        assert_eq!(simulation.grid().to_string(), "#");
        Ok(())
    }
}
