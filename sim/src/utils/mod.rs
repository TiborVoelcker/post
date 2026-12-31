//! This module contains some constants used throughout the crate, the tables
//! used for the aerodynamic coefficients, and a warning which is printed once.

pub mod constants;
mod one_time_warning;
mod tables;

pub use one_time_warning::OneTimeWarning;
pub use tables::{Interpolator, Table, TableData, TableInitError};
