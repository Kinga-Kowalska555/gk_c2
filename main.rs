#![forbid(unsafe_code)]

use std::{
    io::{self, IsTerminal, Write},
    process::ExitCode,
    thread,
    time::Duration,
};

use automaty_komorkowe::{
    Cell, Error, Rule, Simulation,
    rules::{AntRule, BrainRule, LifeRule},
    run::{prepare_grid, random_ant, random_brain, random_life},
};
use clap::Parser;
use rand::rngs::ThreadRng;

// 5(a)
mod cli;

use cli::{Arguments, RuleChoice};

// 5(e)
fn main() -> io::Result<ExitCode> {
    let arguments = Arguments::parse();
    let stdout = io::stdout();
    let clear = stdout.is_terminal();
    match run(&arguments, &mut stdout.lock(), clear) {
        Ok(()) => Ok(ExitCode::SUCCESS),
        Err(error) => {
            writeln!(io::stderr().lock(), "Błąd: {error}")?;
            Ok(ExitCode::FAILURE)
        }
    }
}

fn run(arguments: &Arguments, output: &mut impl Write, clear: bool) -> Result<(), Error> {
    match arguments.rule {
        RuleChoice::Life => animate(arguments, output, clear, LifeRule, random_life),
        RuleChoice::Brain => animate(arguments, output, clear, BrainRule, random_brain),
        RuleChoice::Ant => animate(arguments, output, clear, AntRule, random_ant),
    }
}

// 5(d)
fn animate<C: Cell, R: Rule<C>>(
    arguments: &Arguments,
    output: &mut impl Write,
    clear: bool,
    rule: R,
    random_cell: impl FnMut(&mut ThreadRng) -> C,
) -> Result<(), Error> {
    let grid = prepare_grid(
        arguments.width,
        arguments.height,
        arguments.edge.into(),
        arguments.pattern.as_deref(),
        random_cell,
    )?;
    let mut simulation = Simulation::new(grid, rule);
    let delay = Duration::from_millis(arguments.delay);
    write_frame(output, clear, &simulation)?;
    for _ in 0..arguments.steps {
        thread::sleep(delay);
        simulation.step()?;
        write_frame(output, clear, &simulation)?;
    }
    Ok(())
}

fn write_frame<C: Cell, R: Rule<C>>(
    output: &mut impl Write,
    clear: bool,
    simulation: &Simulation<C, R>,
) -> io::Result<()> {
    if clear {
        output.write_all(b"\x1b[2J\x1b[H")?;
    }
    writeln!(
        output,
        "{}\nPokolenie: {}",
        simulation.grid(),
        simulation.generation()
    )?;
    output.flush()
}

#[cfg(test)]
mod tests {
    use super::*;
    use automaty_komorkowe::{EdgeMode, Grid, rules::LifeCell};

    // 6(b)
    #[test]
    fn writes_a_terminal_frame_with_clear_screen_sequence() -> Result<(), Error> {
        let grid = Grid::<LifeCell>::parse(".#\n#.", EdgeMode::Dead)?;
        let simulation = Simulation::new(grid, LifeRule);
        let mut output = Vec::new();
        write_frame(&mut output, true, &simulation)?;
        assert_eq!(output, b"\x1b[2J\x1b[H.#\n#.\nPokolenie: 0\n");
        Ok(())
    }

    #[test]
    fn propagates_output_errors() -> Result<(), Error> {
        let grid = Grid::<LifeCell>::new(1, 1, EdgeMode::Dead)?;
        let simulation = Simulation::new(grid, LifeRule);
        let mut output = &mut [][..];
        assert!(write_frame(&mut output, false, &simulation).is_err());
        Ok(())
    }
}
