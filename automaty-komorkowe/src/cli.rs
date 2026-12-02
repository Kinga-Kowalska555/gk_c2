use std::path::PathBuf;

use automaty_komorkowe::EdgeMode;
use clap::{Parser, ValueEnum};

// 5(b)
#[derive(Parser)]
#[command(version, about = "Symulacja automatów komórkowych w terminalu")]
pub(crate) struct Arguments {
    #[arg(long, value_enum, default_value = "life", help = "Reguła automatu")]
    pub(crate) rule: RuleChoice,
    #[arg(long, value_name = "PLIK", help = "Plik tekstowy ze wzorcem")]
    pub(crate) pattern: Option<PathBuf>,
    #[arg(long, default_value_t = 60, help = "Szerokość siatki")]
    pub(crate) width: usize,
    #[arg(long, default_value_t = 24, help = "Wysokość siatki")]
    pub(crate) height: usize,
    #[arg(long, value_enum, default_value = "dead", help = "Tryb krawędzi")]
    pub(crate) edge: EdgeChoice,
    #[arg(
        long,
        default_value_t = 100,
        help = "Liczba przejść między pokoleniami"
    )]
    pub(crate) steps: usize,
    #[arg(
        long,
        alias = "delay-ms",
        default_value_t = 100,
        value_name = "MS",
        help = "Opóźnienie między klatkami w milisekundach"
    )]
    pub(crate) delay: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub(crate) enum RuleChoice {
    Life,
    Brain,
    Ant,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub(crate) enum EdgeChoice {
    Dead,
    Wrap,
}

impl From<EdgeChoice> for EdgeMode {
    fn from(choice: EdgeChoice) -> Self {
        match choice {
            EdgeChoice::Dead => Self::Dead,
            EdgeChoice::Wrap => Self::Wrap,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // 6(b)
    #[test]
    fn parses_default_options() -> Result<(), clap::Error> {
        let arguments = Arguments::try_parse_from(["automaty-komorkowe"])?;
        assert_eq!(arguments.rule, RuleChoice::Life);
        assert_eq!(arguments.edge, EdgeChoice::Dead);
        assert_eq!((arguments.width, arguments.height), (60, 24));
        assert_eq!((arguments.steps, arguments.delay), (100, 100));
        assert!(arguments.pattern.is_none());
        Ok(())
    }

    #[test]
    fn parses_explicit_options() -> Result<(), clap::Error> {
        let arguments = Arguments::try_parse_from([
            "automaty-komorkowe",
            "--rule=ant",
            "--edge=wrap",
            "--width=7",
            "--height=5",
            "--pattern=ant_single.txt",
            "--steps=2",
            "--delay-ms=0",
        ])?;
        assert_eq!(arguments.rule, RuleChoice::Ant);
        assert_eq!(arguments.edge, EdgeChoice::Wrap);
        assert_eq!((arguments.width, arguments.height), (7, 5));
        assert_eq!((arguments.steps, arguments.delay), (2, 0));
        assert_eq!(arguments.pattern, Some(PathBuf::from("ant_single.txt")));
        Ok(())
    }

    #[test]
    fn rejects_unknown_rule_and_negative_delay() {
        assert!(Arguments::try_parse_from(["automaty-komorkowe", "--rule=other"]).is_err());
        assert!(Arguments::try_parse_from(["automaty-komorkowe", "--delay=-1"]).is_err());
    }
}
