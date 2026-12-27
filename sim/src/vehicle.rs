//! Defines the [`Vehicle`] struct, which handles all functions
//! regarding the vehicle.

use crate::config::VehicleConfig;
use crate::state::{Attitude, FlightConditions, PrimaryState};
use crate::utils::constants::STD_GRAVITY;
use crate::utils::Table;
use nalgebra::{vector, Vector3};
use serde::Deserialize;
use std::f64::consts::PI;

/// Airspeed in m/s below which the angle-of-attack is not defined, as the
/// velocity only consists of rounding errors (e.g. on the launch pad).
const MIN_AIRSPEED: f64 = 1e-3;

/// Calculates the third side of a triangle using two sides and
/// an angle.
///
/// This is used for auto-throttling, refer to the
/// [user manual](https://tiborvoelcker.github.io/post/manual.pdf) for more info.
/// Referring to Fig. 6, `a` corresponds to A_SB, and `b` corresponds to A_AB.
fn side_side_angle(a: f64, b: f64, alpha: f64) -> Option<f64> {
    if alpha == 0. {
        if b > a {
            return Some(b - a);
        }
        return Some(a + b);
    }

    if alpha == PI {
        return Some(a - b);
    }

    // No intersection possible (arcsin not defined)
    if alpha.sin() * b > a {
        return None;
    }

    let mut beta = (alpha.sin() * b / a).asin();

    // Use the shorter solution of the two possible solutions
    if b > a {
        beta = PI - beta;
    }

    let gamma = PI - beta - alpha;

    Some(a * gamma.sin() / alpha.sin())
}

/// Represents the vehicle.
///
/// Its methods use the parameters together with some state variables to
/// calculate derived state variables.
#[derive(Debug, Default, Clone)]
pub struct Vehicle {
    /// Mass of the vehicle without propellant in kg.
    pub structure_mass: f64,
    /// Initial mass of the propellant in kg.
    pub initial_propellant_mass: f64,
    /// Reference area of the vehicle in m^2. Used for aerodynamic calculations.
    reference_area: f64,
    /// Table used to calculate the drag coefficients.
    drag_coeff: Table,
    /// Table used to calculate the lift coefficients.
    lift_coeff: Table,
    /// Table used to calculate the side-force coefficients.
    side_force_coeff: Table,
    /// Engines of the vehicle.
    engines: Vec<Engine>,
}

impl Vehicle {
    /// Updates itself with the new configuration parameters.
    pub fn update_with_config(&mut self, config: &VehicleConfig) {
        if let Some(config) = config.structure_mass {
            self.structure_mass = config;
        }
        if let Some(config) = config.propellant_mass {
            self.initial_propellant_mass = config;
        }
        if let Some(config) = config.reference_area {
            self.reference_area = config;
        }
        if let Some(config) = &config.drag_coeff {
            self.drag_coeff = config.clone();
        }
        if let Some(config) = &config.lift_coeff {
            self.lift_coeff = config.clone();
        }
        if let Some(config) = &config.side_force_coeff {
            self.side_force_coeff = config.clone();
        }
        if let Some(config) = &config.engines {
            self.engines.clone_from(config);
        }
    }
}

impl Vehicle {
    /// Calculates the angle-of-attack in rad, between -PI and PI. `velocity`
    /// should be the velocity with respect to the atmosphere in body frame.
    pub fn alpha(velocity: Vector3<f64>) -> f64 {
        if velocity.norm() < MIN_AIRSPEED {
            return 0.;
        }

        f64::atan2(velocity.z, velocity.x)
    }

    /// Calculates the thrust force of the vehicle at the current throttle
    /// and atmospheric pressure, according to [3, eq. V-6].
    ///
    /// Only the vacuum thrust is throttled. The loss due to the atmospheric
    /// pressure at the engine exit does not depend on the throttle.
    pub fn thrust_force(&self, throttle: f64, pressure_atmos: f64) -> Vector3<f64> {
        throttle * self.vacuum_thrust() - self.pressure_loss(pressure_atmos)
    }

    /// Adds up the unthrottled vacuum thrust of each engine.
    fn vacuum_thrust(&self) -> Vector3<f64> {
        self.engines
            .iter()
            .map(|eng| eng.direction() * eng.thrust_vac)
            .sum()
    }

    /// Adds up the thrust loss of each engine due to the atmospheric pressure.
    fn pressure_loss(&self, pressure_atmos: f64) -> Vector3<f64> {
        self.engines
            .iter()
            .map(|eng| eng.direction() * eng.exit_area * pressure_atmos)
            .sum()
    }

    /// Calculates the massflow of the vehicle at the current throttle.
    ///
    /// The function simply adds up the massflow of each engine.
    pub fn massflow(&self, throttle: f64) -> f64 {
        throttle * self.engines.iter().map(|eng| eng.massflow()).sum::<f64>()
    }

    /// Calculates the throttle setting to stay within the specified maximum
    /// acceleration. Without a limit, the throttle is 1.
    ///
    /// The function first splits the forces into the vacuum thrust, which can
    /// be throttled, and the fixed forces, which cannot (aerodynamic force and
    /// thrust loss due to the atmospheric pressure). It then uses the
    /// [`side_side_angle`] algorithm to figure out the required vacuum thrust
    /// to reach the maximum allowed acceleration. Lastly it will clamp the
    /// throttle to be between 0 and 1.
    ///
    /// __Attention:__ The function does not guarantee that the throttle will
    /// lead to an allowed acceleration, because it clamps the throttle.
    /// Imagine a huge aerodynamic acceleration: The vehicle could stay within
    /// the allowed acceleration if it compensates the big aerodynamic
    /// acceleration with a huge thrust. As the throttle needs to be clamped,
    /// it could have resulted in an invalid acceleration.
    ///
    /// If the limit cannot be held with any amount of thrust, the throttle is 0,
    /// according to [4, p. 7.0.0.7].
    pub fn auto_throttle(
        &self,
        max_acceleration: Option<f64>,
        mass: f64,
        pressure_atmos: f64,
        aero: Vector3<f64>,
    ) -> f64 {
        let Some(max_acceleration) = max_acceleration else {
            return 1.;
        };

        let max_thrust = self.vacuum_thrust();

        if max_thrust == Vector3::zeros() {
            // We cannot generate thrust
            return 1.;
        }

        let fixed_force = aero - self.pressure_loss(pressure_atmos);
        let angle = PI - fixed_force.angle(&max_thrust);

        // Required thrust vector to exactly reach max acceleration
        let opt_req_thrust = side_side_angle(max_acceleration * mass, fixed_force.norm(), angle);

        match opt_req_thrust {
            // The clamping can lead to a throttle which violates the maximum acceleration
            // e.g. if the aero forces are very big
            Some(req_thrust) => (req_thrust / max_thrust.norm()).clamp(0., 1.),
            None => 0.,
        }
    }

    /// Calculates the aerodynamic force on the vehicle.
    ///
    /// The aerodynamic coefficients are calculated with tables. An empty table
    /// evaluates to NaN, which means that there is no force in its direction.
    pub fn aero_force(
        &self,
        primary: &PrimaryState,
        conditions: &FlightConditions,
        attitude: &Attitude,
    ) -> Vector3<f64> {
        // Without dynamic pressure there is no force, and the mach number might
        // not be defined
        if conditions.dynamic_pressure == 0. {
            return Vector3::zeros();
        }

        let coefficient = |table: &Table| {
            let value = table.at(primary, conditions, attitude);
            if value.is_nan() {
                0.
            } else {
                value
            }
        };
        let cd = coefficient(&self.drag_coeff);
        let cl = coefficient(&self.lift_coeff);
        let cy = coefficient(&self.side_force_coeff);

        let ca = attitude.alpha.cos() * cd - attitude.alpha.sin() * cl;
        let cn = attitude.alpha.sin() * cd + attitude.alpha.cos() * cl;

        conditions.dynamic_pressure * self.reference_area * vector![-ca, cy, -cn]
    }
}

/// Represents an engine of the vehicle.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Engine {
    /// Thrust vector incidence (angle between thrust vector and body frame)
    /// in rad. First entry is Pitch, second is Yaw.
    incidence: [f64; 2],
    /// Vacuum thrust in N.
    pub thrust_vac: f64,
    /// Specific impulse in sec.
    pub isp_vac: f64,
    /// Exit area in m^2
    pub exit_area: f64,
}

impl Engine {
    /// Calculates the direction of the thrust in the body frame using the
    /// incidence angles.
    fn direction(&self) -> Vector3<f64> {
        vector![
            self.incidence[1].cos() * self.incidence[0].cos(),
            self.incidence[1].sin(),
            self.incidence[1].cos() * self.incidence[0].sin()
        ]
    }

    /// Calculates the massflow using the vacuum thrust and specific impulse.
    fn massflow(&self) -> f64 {
        -self.thrust_vac / self.isp_vac / STD_GRAVITY
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::PhaseConfig;
    use crate::example_data::DATA_POINTS;
    use crate::transformations::inertial_to_body;
    use approx::assert_relative_eq;

    #[test]
    fn alpha_in_backward_flight() {
        let alpha = Vehicle::alpha(vector![-10., 0., 10.]);
        assert_relative_eq!(alpha, 0.75 * PI, max_relative = 1e-9);
    }

    #[test]
    fn drag_without_lift_table() {
        let vehicle = Vehicle {
            reference_area: 2.,
            drag_coeff: serde_json::from_str(r#"{"vars": [["time", [0]]], "data": [0.5]}"#)
                .unwrap(),
            ..Default::default()
        };
        let conditions = FlightConditions {
            dynamic_pressure: 100.,
            ..Default::default()
        };
        let force = vehicle.aero_force(&PrimaryState::default(), &conditions, &Attitude::default());

        assert_eq!(force, vector![-100., 0., 0.]);
    }

    #[test]
    fn test_force() {
        const TOLERANCE: f64 = 0.0005;

        let str = include_str!("../../utils/example.json");

        let configs: Vec<PhaseConfig> = serde_json::from_str(str).unwrap();

        // Cycle through phases to finally build the last one
        let mut vehicles = Vec::new();
        for config in &configs {
            if let Some(config) = &config.vehicle {
                let mut vehicle = Vehicle::default();
                vehicle.update_with_config(config);
                vehicles.push(vehicle);
            }
        }

        for data_point in DATA_POINTS.iter() {
            print!("Testing {} m altitude ... ", data_point.altitude);

            let inertial_to_body = inertial_to_body(data_point.launch, data_point.euler_angles);
            let vehicle = &vehicles[data_point.vehicle_idx];

            assert_relative_eq!(
                vehicle.auto_throttle(
                    data_point.max_acceleration,
                    data_point.mass,
                    data_point.pressure,
                    data_point.aero_force
                ),
                data_point.throttle,
                max_relative = TOLERANCE
            );
            assert_relative_eq!(
                vehicle.massflow(data_point.throttle),
                data_point.massflow,
                max_relative = TOLERANCE
            );
            assert_relative_eq!(
                data_point.mass - vehicle.structure_mass,
                data_point.propellant_mass,
                epsilon = 0.01,
                max_relative = TOLERANCE
            );
            assert_relative_eq!(
                vehicle.thrust_force(data_point.throttle, data_point.pressure),
                data_point.thrust_force,
                max_relative = TOLERANCE
            );
            assert_relative_eq!(
                Vehicle::alpha(inertial_to_body.transform_vector(&data_point.velocity_planet())),
                data_point.alpha.to_radians(),
                max_relative = TOLERANCE
            );

            let conditions = FlightConditions {
                mach_number: data_point.mach_number,
                dynamic_pressure: data_point.dynamic_pressure,
                ..Default::default()
            };
            let attitude = Attitude {
                alpha: data_point.alpha.to_radians(),
                ..Default::default()
            };

            assert_relative_eq!(
                vehicle.aero_force(&PrimaryState::default(), &conditions, &attitude),
                data_point.aero_force,
                max_relative = TOLERANCE
            );

            println!("ok");
        }
    }

    /// Vehicle with a vacuum thrust of 1000 N, which loses 200 N at 100 Pa.
    fn simple_vehicle() -> Vehicle {
        Vehicle {
            engines: vec![Engine {
                incidence: [0., 0.],
                thrust_vac: 1000.,
                isp_vac: 300.,
                exit_area: 2.,
            }],
            ..Default::default()
        }
    }

    #[test]
    fn only_vacuum_thrust_is_throttled() {
        let thrust = simple_vehicle().thrust_force(0.5, 100.);
        assert_eq!(thrust, vector![300., 0., 0.]);
    }

    #[test]
    fn auto_throttle_reaches_max_acceleration() {
        let vehicle = simple_vehicle();
        let aero = vector![-80., 20., -40.];

        let throttle = vehicle.auto_throttle(Some(50.), 10., 100., aero);
        let force = vehicle.thrust_force(throttle, 100.) + aero;

        assert_relative_eq!(force.norm() / 10., 50., max_relative = 1e-9);
    }

    #[test]
    fn auto_throttle_is_zero_if_limit_cannot_be_reached() {
        let aero = vector![0., -1000., 0.]; // 100 m/s^2 perpendicular to the thrust
        let throttle = simple_vehicle().auto_throttle(Some(50.), 10., 0., aero);
        assert_eq!(throttle, 0.);
    }
}
