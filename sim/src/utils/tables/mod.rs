//! Defines the [`Table`] struct.

mod deserialization;
mod linear_interpolation;

pub use init::TableInitError;

use crate::state::{Attitude, FlightConditions, PrimaryState, TableVariable};
use serde::Deserialize;
use std::{default, fmt::Debug};

/// Represents a table of arbitrary dimension.
#[derive(Debug, Clone, Deserialize, PartialEq, Default)]
#[serde(try_from = "deserialization::TableUnchecked")]
pub struct Table {
    /// The state variables and their bases to interpolate with. Each one is a
    /// dimension of the table.
    vars: Vec<(TableVariable, Box<[f64]>)>,
    /// The table data. It is nested once per state variable, starting with the
    /// first one. Each array must have the same length as the bases of its
    /// state variable.
    data: TableData,
    /// The type of interpolation.
    interpolator: Interpolator,
}

/// Holds the data of a table. Arbitrarily nested arrays of f64s.
#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(untagged, expecting = "Table data must be (nested) arrays of numbers")]
pub enum TableData {
    Values(Box<[f64]>),
    Table(Box<[Self]>),
}

impl default::Default for TableData {
    fn default() -> Self {
        Self::Values(Box::default())
    }
}

impl Table {
    /// Retrieves a value from the table by interpolating based on the
    /// specified variables.
    pub(crate) fn at(
        &self,
        primary: &PrimaryState,
        conditions: &FlightConditions,
        attitude: &Attitude,
    ) -> f64 {
        match self.interpolator {
            Interpolator::Linear => {
                let (at, bases): (Vec<_>, Vec<_>) = self
                    .vars
                    .iter()
                    .map(|(var, bases)| {
                        let value = var.get_value(primary, conditions, attitude);
                        (value, bases.as_ref())
                    })
                    .unzip();

                linear_interpolation::interpolate(&bases, &at, &self.data)
            }
        }
    }
}

/// Defines the interpolation type.
///
/// For now only includes linear interpolation, but cubic interpolation
/// can be added in the future.
#[derive(Debug, Default, Clone, Copy, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Interpolator {
    #[default]
    /// Use linear interpolation between the bases.
    Linear,
}

mod init {
    //! Handles the initialization of the tables. Defines [`Table::try_new`],
    //! which tries to create a valid table from unchecked data. This is used
    //! for the deserialization.

    use super::*;
    use std::error::Error;
    use std::fmt::Display;

    /// Represents an error in initialization.
    #[derive(Debug, PartialEq)]
    pub enum TableInitError {
        /// The state variables were not sorted.
        ///
        /// They must be sorted for easier interpolation.
        NotSorted,
        /// The data and state variable lengths did not match.
        InvalidLength,
        /// The data is not nested once per state variable.
        InvalidDimension,
    }

    impl Display for TableInitError {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            match self {
                TableInitError::NotSorted => {
                    write!(f, "Table argument values are not sorted")
                }
                TableInitError::InvalidLength => {
                    write!(f, "Argument length and data length does not match")
                }
                TableInitError::InvalidDimension => {
                    write!(f, "Table data must be nested once per variable")
                }
            }
        }
    }

    impl Error for TableInitError {}

    /// Helper function to validate the state variables and the corresponding
    /// table data.
    ///
    /// Checks the first state variable and calls itself for each inner array
    /// with the remaining ones. The bases must be sorted, and the data must
    /// have the same length and be nested once per state variable.
    fn validate(
        vars: &[(TableVariable, Box<[f64]>)],
        data: &TableData,
    ) -> Result<(), TableInitError> {
        let Some(((_, bases), inner_vars)) = vars.split_first() else {
            return Err(TableInitError::InvalidDimension);
        };

        if !bases.windows(2).all(|w| w[0] < w[1]) {
            return Err(TableInitError::NotSorted);
        }

        match data {
            TableData::Values(values) => {
                if !inner_vars.is_empty() {
                    return Err(TableInitError::InvalidDimension);
                }
                if bases.len() != values.len() {
                    return Err(TableInitError::InvalidLength);
                }
            }
            TableData::Table(table) => {
                if bases.len() != table.len() {
                    return Err(TableInitError::InvalidLength);
                }

                for elem in table.iter() {
                    validate(inner_vars, elem)?;
                }
            }
        }

        Ok(())
    }

    impl Table {
        /// Tries to create a table from unchecked data. Checks whether the
        /// arrays in the state variables are sorted, and their lengths match
        /// the corresponding one in the `"data"` field.
        pub fn try_new(
            vars: Vec<(TableVariable, Box<[f64]>)>,
            data: TableData,
            interpolator: Interpolator,
        ) -> Result<Self, TableInitError> {
            validate(&vars, &data)?;

            Ok(Self {
                vars,
                data,
                interpolator,
            })
        }
    }

    #[cfg(test)]
    mod tests {
        use std::vec;

        use super::*;
        use crate::state::ConditionVariable;

        const TIME: TableVariable = TableVariable::Condition(ConditionVariable::Time);
        const MASS: TableVariable = TableVariable::Condition(ConditionVariable::Mass);

        #[test]
        fn not_sorted() {
            let result = Table::try_new(
                vec![(TIME, [0., 0.].into())],
                TableData::Values([10., 20.].into()),
                Interpolator::default(),
            )
            .unwrap_err();

            assert_eq!(result, TableInitError::NotSorted);
        }

        #[test]
        fn invalid_length() {
            let result = Table::try_new(
                vec![(TIME, [0., 1.].into())],
                TableData::Values([10., 20., 30.].into()),
                Interpolator::default(),
            )
            .unwrap_err();

            assert_eq!(result, TableInitError::InvalidLength);
        }

        #[test]
        fn invalid_dimension() {
            let result = Table::try_new(
                vec![(TIME, [0., 1.].into()), (MASS, [0., 1.].into())],
                TableData::Values([10., 20.].into()),
                Interpolator::default(),
            )
            .unwrap_err();

            assert_eq!(result, TableInitError::InvalidDimension);
        }

        #[test]
        fn not_sorted_2d_x() {
            let result = Table::try_new(
                vec![(TIME, [0., -1.].into()), (TIME, [0., 1.].into())],
                TableData::Table(
                    [
                        TableData::Values([10., 20.].into()),
                        TableData::Values([10., 20.].into()),
                    ]
                    .into(),
                ),
                Interpolator::default(),
            )
            .unwrap_err();

            assert_eq!(result, TableInitError::NotSorted);
        }

        #[test]
        fn not_sorted_2d_y() {
            let result = Table::try_new(
                vec![(TIME, [0., 1.].into()), (TIME, [0., 0.].into())],
                TableData::Table(
                    [
                        TableData::Values([10., 20.].into()),
                        TableData::Values([10., 20.].into()),
                    ]
                    .into(),
                ),
                Interpolator::default(),
            )
            .unwrap_err();

            assert_eq!(result, TableInitError::NotSorted);
        }

        #[test]
        fn invalid_length_2d_x() {
            let result = Table::try_new(
                vec![(TIME, [0., 1.].into()), (TIME, [0., 1.].into())],
                TableData::Table(
                    [
                        TableData::Values([10., 20.].into()),
                        TableData::Values([10., 20.].into()),
                        TableData::Values([10., 20.].into()),
                    ]
                    .into(),
                ),
                Interpolator::default(),
            )
            .unwrap_err();

            assert_eq!(result, TableInitError::InvalidLength);
        }

        #[test]
        fn invalid_length_2d_y() {
            let result = Table::try_new(
                vec![(TIME, [0., 1.].into()), (TIME, [0., 1.].into())],
                TableData::Table(
                    [
                        TableData::Values([10., 20.].into()),
                        TableData::Values([10., 20., 30.].into()),
                    ]
                    .into(),
                ),
                Interpolator::default(),
            )
            .unwrap_err();

            assert_eq!(result, TableInitError::InvalidLength);
        }

        #[test]
        fn invalid_length_3d_z() {
            let result = Table::try_new(
                vec![
                    (TIME, [0.].into()),
                    (TIME, [0., 1.].into()),
                    (TIME, [0., 1.].into()),
                ],
                TableData::Table(
                    [TableData::Table(
                        [
                            TableData::Values([10., 20., 30.].into()),
                            TableData::Values([10., 20.].into()),
                        ]
                        .into(),
                    )]
                    .into(),
                ),
                Interpolator::default(),
            )
            .unwrap_err();

            assert_eq!(result, TableInitError::InvalidLength);
        }
    }
}
