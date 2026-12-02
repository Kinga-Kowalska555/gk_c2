#![forbid(unsafe_code)]

// 5(a)
mod cell;
mod error;
mod grid;
pub mod rules;
pub mod run;
mod simulation;

pub use cell::{Cell, Neighbourhood, Rule};
pub use error::Error;
pub use grid::{EdgeMode, Grid};
pub use simulation::Simulation;
