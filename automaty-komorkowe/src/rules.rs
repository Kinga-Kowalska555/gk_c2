use crate::{Cell, Neighbourhood, Rule};

// 3(a)
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum LifeCell {
    #[default]
    Dead,
    Alive,
}

impl Cell for LifeCell {
    fn from_char(symbol: char) -> Option<Self> {
        match symbol {
            '.' => Some(Self::Dead),
            '#' => Some(Self::Alive),
            _ => None,
        }
    }

    fn to_char(&self) -> char {
        match self {
            Self::Dead => '.',
            Self::Alive => '#',
        }
    }
}

#[derive(Debug, Default)]
pub struct LifeRule;

impl Rule<LifeCell> for LifeRule {
    fn neighbourhood(&self) -> Neighbourhood {
        Neighbourhood::Moore
    }

    fn next(&self, current: &LifeCell, neighbors: &[&LifeCell]) -> LifeCell {
        let alive = neighbors
            .iter()
            .filter(|cell| matches!(cell, LifeCell::Alive))
            .count();

        match (current, alive) {
            (_, 3) | (LifeCell::Alive, 2) => LifeCell::Alive,
            _ => LifeCell::Dead,
        }
    }
}

// 3(b)
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum BrainCell {
    #[default]
    Off,
    On,
    Dying,
}

impl Cell for BrainCell {
    fn from_char(symbol: char) -> Option<Self> {
        match symbol {
            '.' => Some(Self::Off),
            '#' => Some(Self::On),
            'o' => Some(Self::Dying),
            _ => None,
        }
    }

    fn to_char(&self) -> char {
        match self {
            Self::Off => '.',
            Self::On => '#',
            Self::Dying => 'o',
        }
    }
}

#[derive(Debug, Default)]
pub struct BrainRule;

impl Rule<BrainCell> for BrainRule {
    fn neighbourhood(&self) -> Neighbourhood {
        Neighbourhood::Moore
    }

    fn next(&self, current: &BrainCell, neighbors: &[&BrainCell]) -> BrainCell {
        use BrainCell::{Dying, Off, On};

        match current {
            On => Dying,
            Dying => Off,
            Off => {
                let on = neighbors.iter().filter(|cell| matches!(cell, On)).count();
                if on == 2 { On } else { Off }
            }
        }
    }
}

// 3(c)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Color {
    White,
    Black,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Up,
    Right,
    Down,
    Left,
}

impl Direction {
    fn turn(self, color: Color) -> Self {
        use Color::{Black, White};

        match (self, color) {
            (Self::Up, White) | (Self::Down, Black) => Self::Right,
            (Self::Right, White) | (Self::Left, Black) => Self::Down,
            (Self::Down, White) | (Self::Up, Black) => Self::Left,
            (Self::Left, White) | (Self::Right, Black) => Self::Up,
        }
    }

    fn symbol(self, color: Color) -> char {
        use Color::{Black, White};

        match (color, self) {
            (White, Self::Up) => '^',
            (White, Self::Right) => '>',
            (White, Self::Down) => 'v',
            (White, Self::Left) => '<',
            (Black, Self::Up) => 'U',
            (Black, Self::Right) => 'R',
            (Black, Self::Down) => 'D',
            (Black, Self::Left) => 'L',
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum AntCell {
    #[default]
    White,
    Black,
    WithAnt {
        color: Color,
        direction: Direction,
    },
}

impl AntCell {
    fn color_after_departure(self) -> Color {
        match self {
            Self::White
            | Self::WithAnt {
                color: Color::Black,
                ..
            } => Color::White,
            Self::Black
            | Self::WithAnt {
                color: Color::White,
                ..
            } => Color::Black,
        }
    }
}

impl Cell for AntCell {
    fn from_char(symbol: char) -> Option<Self> {
        use Color::{Black, White};
        use Direction::{Down, Left, Right, Up};

        let (color, direction) = match symbol {
            '.' => return Some(Self::White),
            '#' => return Some(Self::Black),
            '^' => (White, Up),
            '>' => (White, Right),
            'v' => (White, Down),
            '<' => (White, Left),
            'U' => (Black, Up),
            'R' => (Black, Right),
            'D' => (Black, Down),
            'L' => (Black, Left),
            _ => return None,
        };
        Some(Self::WithAnt { color, direction })
    }

    fn to_char(&self) -> char {
        match self {
            Self::White => '.',
            Self::Black => '#',
            Self::WithAnt { color, direction } => direction.symbol(*color),
        }
    }
}

#[derive(Debug, Default)]
pub struct AntRule;

impl AntRule {
    fn incoming_ant(neighbors: &[&AntCell]) -> Option<Direction> {
        use Direction::{Down, Left, Right, Up};

        let directions_to_center = [Down, Left, Up, Right];
        neighbors
            .iter()
            .zip(directions_to_center)
            .find_map(|(&&neighbor, toward_center)| {
                let AntCell::WithAnt { color, direction } = neighbor else {
                    return None;
                };
                (direction.turn(color) == toward_center).then_some(toward_center)
            })
    }
}

impl Rule<AntCell> for AntRule {
    fn neighbourhood(&self) -> Neighbourhood {
        Neighbourhood::VonNeumann
    }

    fn next(&self, current: &AntCell, neighbors: &[&AntCell]) -> AntCell {
        match (
            current.color_after_departure(),
            Self::incoming_ant(neighbors),
        ) {
            (color, Some(direction)) => AntCell::WithAnt { color, direction },
            (Color::White, None) => AntCell::White,
            (Color::Black, None) => AntCell::Black,
        }
    }
}

// 6(b)
#[cfg(test)]
mod tests {
    use super::*;
    use crate::{EdgeMode, Error, Grid};

    fn check_symbols<C: Cell>(symbols: &str) {
        for symbol in symbols.chars() {
            assert_eq!(
                C::from_char(symbol).map(|cell| cell.to_char()),
                Some(symbol)
            );
        }
        assert!(C::from_char('?').is_none());
    }

    #[test]
    fn cell_symbols_round_trip() {
        check_symbols::<LifeCell>(".#");
        check_symbols::<BrainCell>(".#o");
        check_symbols::<AntCell>(".#^>v<URDL");
    }

    #[test]
    fn life_changes_by_number_of_alive_neighbors() {
        use LifeCell::{Alive, Dead};

        for alive in 0..=8 {
            let mut neighbors = [&Dead; 8];
            neighbors[..alive].fill(&Alive);
            let expected_birth = if alive == 3 { Alive } else { Dead };
            let expected_survival = if (2..=3).contains(&alive) {
                Alive
            } else {
                Dead
            };
            assert_eq!(LifeRule.next(&Dead, &neighbors), expected_birth);
            assert_eq!(LifeRule.next(&Alive, &neighbors), expected_survival);
        }
    }

    #[test]
    fn blinker_repeats_every_two_generations() -> Result<(), Error> {
        let horizontal = ".....\n.....\n.###.\n.....\n.....";
        let vertical = ".....\n..#..\n..#..\n..#..\n.....";
        let mut grid = Grid::parse(horizontal, EdgeMode::Dead)?;

        grid.step(&LifeRule)?;
        assert_eq!(grid.to_string(), vertical);
        grid.step(&LifeRule)?;
        assert_eq!(grid.to_string(), horizontal);
        Ok(())
    }

    #[test]
    fn brain_counts_only_on_neighbors_and_advances_all_states() {
        use BrainCell::{Dying, Off, On};

        for on in 0..=8 {
            let mut neighbors = [&Dying; 8];
            neighbors[..on].fill(&On);
            let expected_birth = if on == 2 { On } else { Off };
            assert_eq!(BrainRule.next(&Off, &neighbors), expected_birth);
            assert_eq!(BrainRule.next(&On, &neighbors), Dying);
            assert_eq!(BrainRule.next(&Dying, &neighbors), Off);
        }
    }

    #[test]
    fn brain_updates_neighboring_cells_simultaneously() -> Result<(), Error> {
        let mut grid = Grid::parse("##.\n...", EdgeMode::Dead)?;
        grid.step(&BrainRule)?;
        assert_eq!(grid.to_string(), "oo.\n##.");
        grid.step(&BrainRule)?;
        assert_eq!(grid.to_string(), "...\noo.");
        Ok(())
    }

    #[test]
    fn ant_arrives_from_each_direction_after_turning() {
        use Color::{Black, White};
        use Direction::{Down, Left, Right, Up};

        let turns = [
            (Right, Left, Down),
            (Down, Up, Left),
            (Left, Right, Up),
            (Up, Down, Right),
        ];
        for (index, (right_turn, left_turn, direction)) in turns.into_iter().enumerate() {
            for (color, facing) in [(White, right_turn), (Black, left_turn)] {
                let source = AntCell::WithAnt {
                    color,
                    direction: facing,
                };
                let mut neighbors = [&AntCell::White; 4];
                neighbors[index] = &source;
                let expected = AntCell::WithAnt {
                    color: Black,
                    direction,
                };
                assert_eq!(AntRule.next(&AntCell::Black, &neighbors), expected);
            }
        }
    }

    #[test]
    fn ant_vacates_cell_and_flips_color() {
        let neighbors = [&AntCell::White; 4];
        let black = AntCell::WithAnt {
            color: Color::Black,
            direction: Direction::Up,
        };
        let white = AntCell::WithAnt {
            color: Color::White,
            direction: Direction::Up,
        };
        assert_eq!(AntRule.next(&black, &neighbors), AntCell::White);
        assert_eq!(AntRule.next(&white, &neighbors), AntCell::Black);
    }

    #[test]
    fn ant_collision_prioritizes_north_and_preserves_departure_flip() {
        let north = AntCell::WithAnt {
            color: Color::White,
            direction: Direction::Right,
        };
        let east = AntCell::WithAnt {
            color: Color::White,
            direction: Direction::Down,
        };
        let center = AntCell::WithAnt {
            color: Color::Black,
            direction: Direction::Right,
        };
        let neighbors = [&north, &east, &AntCell::White, &AntCell::White];
        let expected = AntCell::WithAnt {
            color: Color::White,
            direction: Direction::Down,
        };
        assert_eq!(AntRule.next(&center, &neighbors), expected);
    }

    #[test]
    fn ant_wraps_or_leaves_at_east_edge() -> Result<(), Error> {
        let mut dead = Grid::parse("..^", EdgeMode::Dead)?;
        let mut wrap = Grid::parse("..^", EdgeMode::Wrap)?;

        dead.step(&AntRule)?;
        wrap.step(&AntRule)?;
        assert_eq!(dead.to_string(), "..#");
        assert_eq!(wrap.to_string(), ">.#");
        Ok(())
    }
}
