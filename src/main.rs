//! # Welcome to the code documentation!
//! This is the main crate. Everything related to the simulation is included in
//! the [`sim`] crate.
//! Later, there will be also an `optimization` crate.
//!
//! A good starting point for discovering the code is the [`sim`] library
//! crate, or the [`sim::phase::Phase`] documentation. Simply click through the
//! links or the left panel to find out more.
//!
//! __Info:__ The references refer to the references in the user manual.
//! Although there should be only one reference: [3] which is the formulation
//! manual.

use std::error::Error;
use std::process;

use clap::Parser;
use sim::Simulation;

/// Used to parse the CLI options, which is done by the external `clap` crate.
#[derive(Parser)]
#[command(version, about)]
struct Cli {
    /// The configuration file
    #[arg(short, long, value_name = "FILE")]
    config: std::path::PathBuf,
}

/// The main entry point for the CLI.
/// Parses the CLI options and calls the appropriate function
/// from the [`sim`] crate.
///
/// If there is an error, it is printed to stderr and the exit code is 1.
fn main() {
    let args = Cli::parse();

    if let Err(error) = run(&args) {
        eprintln!("Error: {error}");
        process::exit(1);
    }
}

/// Runs the simulation.
///
/// # Errors
/// The function errors if the configuration could not be parsed or if a phase
/// could not be simulated.
fn run(args: &Cli) -> Result<(), Box<dyn Error>> {
    let sim = Simulation::from_file(&args.config)
        .map_err(|error| format!("{}: {error}", args.config.display()))?;

    sim.run()?;

    Ok(())
}
