//! # Welcome to the code documentation!
//! This is the main crate. Everything related to the simulation is included in
//! the [`sim`] crate.
//! Later, there will be also an `optimization` crate.
//!
//! A good starting point for discovering the code is the [`Simulation`]
//! documentation. Simply click through the links or the left panel to find out
//! more.
//!
//! __Info:__ The references refer to the references in the user manual.
//! \[3\] is the formulation manual, and \[4\] is the utilization manual.

use std::error::Error;
use std::process;

use clap::Parser;
use sim::state::State;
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

/// Runs the simulation and prints each time step.
///
/// # Errors
/// The function errors if the configuration could not be parsed or if a phase
/// could not be simulated.
fn run(args: &Cli) -> Result<(), Box<dyn Error>> {
    let sim = Simulation::from_file(&args.config)
        .map_err(|error| format!("{}: {error}", args.config.display()))?;

    let mut current_phase = 0;
    sim.run(|phase, state| {
        if phase != current_phase {
            println!("Starting Phase {phase}");
            current_phase = phase;
        }
        print_state(state);
    })?;

    Ok(())
}

/// Prints the state of one time step. The plotting tool parses this format.
fn print_state(state: &State) {
    println!(
        "Time: {:.0}\nPosition: {:.0}\nVelocity: {:.0}\nAltitude: {:.0}\nProp mass: {:.0}\n",
        state.primary.time,
        state.conditions.position_planet,
        state.primary.velocity,
        state.conditions.altitude,
        state.conditions.propellant_mass
    );
}
