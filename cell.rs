// 1(a)
pub trait Cell: Clone + PartialEq + Default {
    fn from_char(symbol: char) -> Option<Self>;
    fn to_char(&self) -> char;
}

// 1(b)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Neighbourhood {
    Moore,
    VonNeumann,
}

impl Neighbourhood {
    pub fn offsets(self) -> &'static [(isize, isize)] {
        match self {
            Self::Moore => &[
                (0, -1),
                (1, -1),
                (1, 0),
                (1, 1),
                (0, 1),
                (-1, 1),
                (-1, 0),
                (-1, -1),
            ],
            Self::VonNeumann => &[(0, -1), (1, 0), (0, 1), (-1, 0)],
        }
    }
}

// 1(c)
pub trait Rule<C: Cell> {
    fn neighbourhood(&self) -> Neighbourhood;
    fn next(&self, current: &C, neighbors: &[&C]) -> C;
}

// 6(b)
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn moore_offsets_start_north_and_continue_clockwise() {
        assert_eq!(
            Neighbourhood::Moore.offsets(),
            &[
                (0, -1),
                (1, -1),
                (1, 0),
                (1, 1),
                (0, 1),
                (-1, 1),
                (-1, 0),
                (-1, -1),
            ]
        );
    }

    #[test]
    fn von_neumann_offsets_start_north_and_continue_clockwise() {
        assert_eq!(
            Neighbourhood::VonNeumann.offsets(),
            &[(0, -1), (1, 0), (0, 1), (-1, 0)]
        );
    }
}
