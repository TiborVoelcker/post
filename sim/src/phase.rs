//! Defines the [`Phase`] struct. The phase represents a section of the
//! trajectory between two events. Each phase is initialized with
//! configuration parameters and then integrated until the next event.
//!
//! The main logic of the equations of motion is implemented here.

use crate::atmosphere::Atmosphere;
use crate::config::{InitConfig, PhaseConfig};
use crate::error::PhaseError;
use crate::integration::Integrator;
use crate::planet::Planet;
use crate::state::{State, StateVariable};
use crate::steering::Steering;
use crate::transformations::{inertial_to_body, inertial_to_planet};
use crate::utils::constants::{MAX_TARGET_TRIES, METER_PER_FOOT, MIN_ALTITUDE};
use crate::utils::OneTimeWarning;
use crate::vehicle::Vehicle;
use nalgebra::{vector, Vector3};

/// Represents a phase.
#[derive(Debug, Clone)]
pub struct Phase {
    /// The current state.
    pub state: State,
    /// The vehicle which is simulated.
    vehicle: Vehicle,
    /// The steering of the vehicle.
    steering: Steering,
    /// The atmosphere of the planet.
    atmosphere: Atmosphere,
    /// The attracting planet.
    planet: Planet,
    /// Defines the launch frame. The array consists of the geodetic latitude,
    /// longitude and azimuth in rad.
    launch: [f64; 3],
    /// The integrator used to integrate the equations of motion.
    integrator: Integrator,
    /// The specified maximum acceleration allowed in m/s^2, if there is a limit.
    max_acceleration: Option<f64>,
    /// The specified time step size in sec.
    stepsize: f64,
    /// The specified maximum simulation time in sec.
    max_time: f64,
    /// The specified maximum altitude in m.
    max_altitude: f64,
    /// The variable and its target value to end the current phase.
    end_criterion: (StateVariable, f64),
    /// Whether the current phase has ended.
    pub ended: bool,
    /// Warning that the maximum acceleration is exceeded.
    acceleration_warning: OneTimeWarning,
}

impl Phase {
    /// Represents the equations of motion. The input is a state where the primary
    /// state is set by the integrator, and the rest are the values of the last
    /// time step. This function overwrites them one after another.
    ///
    /// This function will call all the other functions of the [`Planet`],
    /// [`Vehicle`], [`Atmosphere`] and [`Steering`]. See the different modules
    /// for their methods.
    ///
    /// The steering can use every state variable. If a variable is calculated
    /// after the steering, it is the value of the last time step, similar to a
    /// control computer. Tables can only use variables which are calculated
    /// before them (see [`StateVariable::is_available_for_tables`]).
    fn system(&self, mut state: State) -> State {
        // Order of calculation is important, as they are dependent on each other
        // Faulty order will not raise warnings, but use values of the last time step!

        // Additional primary state values
        state.velocity_planet = self.planet.velocity_planet(state.position, state.velocity);
        state.altitude = self.planet.altitude(state.position);
        state.altitude_geopotential = self.planet.geopotential_altitude(state.position);
        state.propellant_mass = state.mass - self.vehicle.structure_mass;

        // Gravity acceleration
        state.gravity_acceleration = self.planet.gravity(state.position);

        // Atmospheric data
        state.velocity_atmosphere = self.atmosphere.velocity_atmosphere(&state);
        state.temperature = self.atmosphere.temperature(&state);
        state.pressure = self.atmosphere.pressure(&state);
        state.density = self.atmosphere.density(&state);
        state.mach_number = self.atmosphere.mach_number(&state);
        state.dynamic_pressure = self.atmosphere.dynamic_pressure(&state);

        // Attitude
        state.euler_angles = self.steering.euler_angles(&state);
        let inertial_to_body = inertial_to_body(self.launch, state.euler_angles);

        // Aerodynamic acceleration
        state.alpha = Vehicle::alpha(inertial_to_body.transform_vector(&state.velocity_atmosphere));
        state.aero_force_body = self.vehicle.aero_force(&state);

        // Thrust acceleration
        state.throttle = self.vehicle.auto_throttle(
            self.max_acceleration,
            state.mass,
            state.pressure,
            state.aero_force_body,
        );
        state.thrust_force_body = self.vehicle.thrust_force(state.throttle, state.pressure);
        state.massflow = self.vehicle.massflow(state.throttle);

        // Vehicle acceleration
        state.vehicle_acceleration_body =
            (state.aero_force_body + state.thrust_force_body) / state.mass;

        // Acceleration
        state.acceleration = inertial_to_body
            .transpose()
            .transform_vector(&state.vehicle_acceleration_body)
            + state.gravity_acceleration;

        self.auxiliary(state)
    }

    /// Calculates the auxiliary variables. The equations of motion do not depend
    /// on them, so they are calculated last and can use every other variable.
    fn auxiliary(&self, mut state: State) -> State {
        let inertial_to_planet = inertial_to_planet(state.time, self.planet.rotation_rate);
        state.position_planet = inertial_to_planet.transform_vector(&state.position);

        state
    }

    /// Difference between the current and the target value of the end criterion.
    fn distance_to_target(&self, state: &State) -> f64 {
        self.end_criterion.0.get_value(state) - self.end_criterion.1
    }

    /// Checks whether the target value is reached within the tolerance.
    fn target_is_reached(&self, state: &State) -> bool {
        self.distance_to_target(state).abs() < 1e-3
    }

    /// Checks whether the target value was crossed between the current state and
    /// `new_state`.
    ///
    /// A target value which was already passed before the phase started is only
    /// crossed if the variable returns to it.
    fn target_is_crossed(&self, new_state: &State) -> bool {
        self.distance_to_target(&self.state) * self.distance_to_target(new_state) < 0.
    }

    /// Estimates the time from the current state until the target value is
    /// reached, according to [3, eq. VI-1].
    ///
    /// It does this by estimating the derivative of the distance to the target
    /// using the change to `new_state`, which is `stepsize` ahead.
    fn time_to_go(&self, new_state: &State, stepsize: f64) -> f64 {
        let y_t = self.distance_to_target(&self.state);
        let y_t_1 = self.distance_to_target(new_state);

        -y_t * stepsize / (y_t_1 - y_t)
    }

    /// Integrates the equations of motion for one time step, starting from the
    /// current state.
    fn integrate(&self, stepsize: f64) -> State {
        self.integrator
            .step(|state| self.system(state), &self.state, stepsize)
    }

    /// Finds the state where the target value is reached, given a `state` which
    /// overshot it, according to [3, p. VI-3 f.].
    ///
    /// If a step crosses the target, it is tried again with the step size from
    /// [`Phase::time_to_go`]. Otherwise, the search continues from the new
    /// state.
    fn find_target(&mut self, mut state: State) -> Result<State, PhaseError> {
        let mut stepsize = self.stepsize;

        for _ in 0..=MAX_TARGET_TRIES {
            if self.target_is_reached(&state) {
                return Ok(state);
            }

            if self.target_is_crossed(&state) {
                stepsize = self.time_to_go(&state, stepsize);
            } else {
                self.state = state;
                self.check_limits()?;
            }
            state = self.integrate(stepsize);
        }

        Err(PhaseError::TargetNotFound)
    }

    /// Checks that the state only contains finite numbers, and that the vehicle is
    /// within the altitude limits and has mass left.
    fn check_limits(&self) -> Result<(), PhaseError> {
        if !self.state.to_primary_vec().iter().all(|x| x.is_finite()) {
            return Err(PhaseError::Diverged);
        }
        if self.state.altitude > self.max_altitude {
            return Err(PhaseError::AboveMaxAltitude {
                max_altitude: self.max_altitude,
            });
        }
        if self.state.altitude < MIN_ALTITUDE {
            return Err(PhaseError::BelowMinAltitude {
                altitude: self.state.altitude,
            });
        }
        if self.state.mass <= 0. {
            return Err(PhaseError::NoMass);
        }

        Ok(())
    }

    /// Does one integration step.
    ///
    /// It integrates the equations of motion for one time step. If the step
    /// crossed the target value of the end criterion, it is replaced by the
    /// state which reaches the target (see [`Phase::find_target`]). If the
    /// target is reached, the phase has ended. Otherwise, it is aborted if the
    /// maximum simulation time has passed. It is always aborted if
    /// [`Phase::check_limits`] fails.
    pub fn step(&mut self) -> Result<(), PhaseError> {
        // Did the phase start being on target?
        if self.target_is_reached(&self.state) {
            self.ended = true;
            return self.check_limits();
        }

        let mut state = self.integrate(self.stepsize);

        if self.target_is_crossed(&state) {
            state = self.find_target(state)?;
        }

        self.ended = self.target_is_reached(&state);
        self.state = state;

        self.check_limits()?;
        if !self.ended && self.state.time > self.max_time {
            return Err(PhaseError::MaxTimeReached {
                max_time: self.max_time,
            });
        }

        Ok(())
    }

    /// Prints a warning the first time the acceleration exceeds the limit.
    fn warn_if_acceleration_exceeded(&mut self) {
        let Some(max_acceleration) = self.max_acceleration else {
            return;
        };
        let acceleration = self.state.vehicle_acceleration_body.norm();
        if acceleration > max_acceleration * 1.001 {
            self.acceleration_warning.print(&format!(
                "The acceleration at {:.1} s is {acceleration:.2} m/s^2. Throttling cannot \
                keep it below \"max_acceleration\" ({max_acceleration} m/s^2). Check the aerodynamic \
                forces and the angle of attack.",
                self.state.time
            ));
        }
    }

    /// Runs the Phase.
    ///
    /// This function repeatedly runs [`Phase::step`] until the phase has ended.
    /// Also, it will write the current time step to output, and warn if the
    /// acceleration limit is exceeded.
    pub fn run(&mut self) -> Result<(), PhaseError> {
        // Calculate initial full state
        self.state = self.system(self.state.clone());

        self.warn_if_acceleration_exceeded();
        while !self.ended {
            self.step()?;
            self.warn_if_acceleration_exceeded();
            println!(
                "Time: {:.0}\nPosition: {:.0}\nVelocity: {:.0}\nAltitude: {:.0}\nProp mass: {:.0}\n",
                self.state.time,
                self.state.position_planet,
                self.state.velocity,
                self.state.altitude,
                self.state.propellant_mass
            );
        }

        Ok(())
    }
}

impl Default for Phase {
    /// The default Phase or Phase 0. The first phase will inherit from this
    /// phase and overwrite its parameters with its configuration.
    fn default() -> Self {
        Self {
            state: State::default(),
            vehicle: Vehicle::default(),
            max_acceleration: None,
            steering: Steering::default(),
            planet: Planet::default(),
            launch: [0., 0., 0.],
            atmosphere: Atmosphere::default(),
            integrator: Integrator::RK4,
            stepsize: 1.,
            max_time: 1e10,
            max_altitude: 1e20 * METER_PER_FOOT,
            end_criterion: (StateVariable::TimeSinceEvent, 0.),
            ended: false,
            acceleration_warning: OneTimeWarning::default(),
        }
    }
}
impl Phase {
    /// Create a new phase from the previous phase and a configuration. The
    /// phase is ready to run.
    ///
    /// # Errors
    /// The function errors if a parameter is invalid, either on its own or in
    /// combination with the parameters of the previous phase.
    pub fn new(prev_phase: Option<&Phase>, config: &PhaseConfig) -> Result<Self, PhaseError> {
        config.validate().map_err(PhaseError::InvalidConfig)?;

        let mut phase;
        if let Some(prev_phase) = prev_phase {
            phase = prev_phase.clone();
        } else {
            phase = Self::default();
        }

        // Update previous phase with values from config
        if let Some(config) = &config.planet_model {
            phase.planet = Planet::update_with_config(config);
        }
        if let Some(config) = &config.atmosphere {
            phase.atmosphere.update_with_config(config);
        }
        if let Some(config) = &config.vehicle {
            phase.vehicle.update_with_config(config);

            // If structure mass changed, we need to update the state
            if let Some(config) = config.structure_mass {
                phase.state.mass = phase.state.propellant_mass + config;
            }
            // If initial propellant mass changed, we need to update the state
            if let Some(config) = config.propellant_mass {
                phase.state.mass = phase.vehicle.structure_mass + config;
            }
        }
        if let Some(config) = config.max_acceleration {
            phase.max_acceleration = config;
        }
        if let Some(config) = &config.steering {
            phase.steering.update_with_config(config);
        }
        if let Some(config) = config.stepsize {
            phase.stepsize = config;
        }
        if let Some(config) = config.max_time {
            phase.max_time = config;
        }
        if let Some(config) = config.max_altitude {
            phase.max_altitude = config;
        }
        if let Some(config) = config.end_criterion {
            phase.end_criterion = config;
        }

        if prev_phase.is_none() {
            let config = config.init.as_ref().ok_or(PhaseError::MissingInit)?;
            phase.init(config);
        }

        if phase.state.mass <= 0. {
            return Err(PhaseError::InvalidConfig(
                "the sum of `structure_mass` and `propellant_mass` must be positive",
            ));
        }

        phase.reset();
        if prev_phase.is_none() {
            // The steering needs the values of a last time step
            phase.state = phase.system(phase.state.clone());
        }
        Ok(phase)
    }

    /// Reset the phase.
    ///
    /// It will set the time since last event to zero, initialize the steering
    /// with [`Steering::init`], sets `ended` to false and allows the warnings to be
    /// printed again.
    fn reset(&mut self) {
        self.state.time_since_event = 0.;
        self.steering.init(self.state.euler_angles);
        self.ended = false;
        self.acceleration_warning = OneTimeWarning::default();
    }

    /// Initialize the phase.
    ///
    /// Only the first phase will be initialized. The function initializes the
    /// launch frame and sets the state position and velocity.
    pub fn init(&mut self, config: &InitConfig) -> &mut Self {
        let (lat, long, az) = (
            config.latitude.to_radians(),
            config.longitude.to_radians(),
            config.azimuth.to_radians(),
        );

        let k = (self.planet.equatorial_radius / self.planet.polar_radius).powi(2);

        // [3, eq. VI-4] gives `atan(k^2 * tan(lat))`, which requires `k = R_P / R_E`.
        // With `k = (R_E / R_P)^2` from [3, eq. IV-1], we get `atan(tan(lat) / k)`.
        let geocentric_lat = f64::atan(lat.tan() / k);

        self.launch = [lat, long, az];

        let distance_to_surface =
            self.planet.equatorial_radius / f64::sqrt(1. + (k - 1.) * geocentric_lat.sin().powi(2));

        self.state.position = (distance_to_surface + config.altitude)
            * vector![
                geocentric_lat.cos() * long.cos(),
                geocentric_lat.cos() * long.sin(),
                geocentric_lat.sin()
            ];

        self.state.velocity = -self
            .planet
            .velocity_planet(self.state.position, Vector3::zeros());

        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{PlanetConfig, SteeringConfig};
    use crate::example_data::DATA_POINTS;
    use crate::transformations::inertial_to_launch;
    use approx::{assert_abs_diff_eq, assert_relative_eq};

    #[test]
    fn init_on_oblate_planet() {
        let mut phase = Phase {
            planet: Planet::update_with_config(&PlanetConfig::Fisher1960),
            ..Default::default()
        };
        phase.init(&InitConfig {
            latitude: 28.5,
            longitude: 279.4,
            azimuth: 90.,
            altitude: 5000.,
        });
        let position = phase.state.position;

        assert_abs_diff_eq!(phase.planet.altitude(position), 5000., epsilon = 1e-6);

        // The launch frame's x-axis is normal to the ellipsoid
        let (a, b) = (phase.planet.equatorial_radius, phase.planet.polar_radius);
        let normal = position.component_div(&vector![a * a, a * a, b * b]);
        let [lat, long, az] = phase.launch;
        let vertical = inertial_to_launch(lat, long, az) * normal.normalize();
        assert_abs_diff_eq!(vertical, Vector3::<f64>::x(), epsilon = 1e-9);
    }

    #[test]
    fn phase_1() {
        let str = include_str!("../../utils/example.json");

        let configs: Vec<PhaseConfig> = serde_json::from_str(str).unwrap();

        let mut phase = Phase::new(None, &configs[0]).unwrap();

        assert_relative_eq!(phase.state.mass, DATA_POINTS[0].mass, max_relative = 0.001);
        assert_relative_eq!(
            phase.state.position,
            DATA_POINTS[0].position,
            max_relative = 0.001
        );
        assert_relative_eq!(
            phase.state.velocity,
            DATA_POINTS[0].velocity,
            max_relative = 0.001
        );

        phase.run().unwrap();

        assert_eq!(phase.state.time, DATA_POINTS[1].time);
        assert_relative_eq!(phase.state.mass, DATA_POINTS[1].mass, max_relative = 0.001);
        assert_relative_eq!(
            phase.state.position,
            DATA_POINTS[1].position,
            max_relative = 0.001
        );
        assert_relative_eq!(
            phase.state.velocity,
            DATA_POINTS[1].velocity,
            max_relative = 0.001
        );
    }

    #[test]
    fn phase_11() {
        let str = include_str!("../../utils/example.json");

        let configs: Vec<PhaseConfig> = serde_json::from_str(str).unwrap();

        // Cycle through phases to finally build the last one
        let mut phase = Phase::new(None, &configs[0]).unwrap();
        for config in &configs[1..] {
            phase = Phase::new(Some(&phase), config).unwrap();
        }

        // Set initial state
        phase.state.mass = DATA_POINTS[2].mass;
        phase.state.position = DATA_POINTS[2].position;
        phase.state.velocity = DATA_POINTS[2].velocity;
        phase
            .steering
            .init([0., 0., DATA_POINTS[2].steering_coeffs[0].to_radians()]);
        phase.steering.update_with_config(&SteeringConfig {
            roll: None,
            yaw: None,
            pitch: Some((
                StateVariable::TimeSinceEvent,
                [DATA_POINTS[2].steering_coeffs[1], 0., 0.],
            )),
        });

        phase.run().unwrap();

        assert_relative_eq!(
            phase.state.time_since_event,
            DATA_POINTS[3].time_since_event,
            max_relative = 0.001
        );
        assert_relative_eq!(phase.state.mass, DATA_POINTS[3].mass, max_relative = 0.001);
        assert_relative_eq!(
            phase.state.position,
            DATA_POINTS[3].position,
            max_relative = 0.001
        );
        assert_relative_eq!(
            phase.state.velocity,
            DATA_POINTS[3].velocity,
            max_relative = 0.001
        );
    }

    /// First phase of the example. It climbs from the launch pad to 284 m at
    /// 15 s.
    fn first_phase() -> Phase {
        let str = include_str!("../../utils/example.json");
        let configs: Vec<PhaseConfig> = serde_json::from_str(str).unwrap();
        Phase::new(None, &configs[0]).unwrap()
    }

    #[test]
    fn ends_when_falling_back_to_target() {
        let mut phase = first_phase();
        phase.run().unwrap();

        phase.vehicle = Vehicle::default(); // without engines
        phase.end_criterion = (StateVariable::Altitude, 100.);
        phase.reset();
        phase.run().unwrap();

        assert_relative_eq!(phase.state.altitude, 100., max_relative = 1e-5);
        assert!(phase.state.time > 15.);
    }

    #[test]
    fn null_switches_max_acceleration_off() {
        let mut phase = first_phase();
        phase.max_acceleration = Some(30.);

        let config = serde_json::from_str(r#"{"max_acceleration": null}"#).unwrap();
        assert_eq!(
            Phase::new(Some(&phase), &config).unwrap().max_acceleration,
            None
        );
    }

    /// The steering of the example only uses the time, so nothing should depend on
    /// the last time step. If this fails, a variable is used before it is
    /// calculated.
    #[test]
    fn only_steering_uses_last_time_step() {
        let mut phase = first_phase();
        phase.max_acceleration = Some(10.);
        phase.run().unwrap();

        let state = phase.state.clone();
        let time = vector![state.time, state.time_since_event];
        let empty_state = State::default().with_primary_vec(time, state.to_primary_vec());

        assert_eq!(phase.system(empty_state), phase.system(state));
    }

    #[test]
    fn steering_uses_acceleration_of_last_time_step() {
        let mut phase = first_phase();
        phase.steering.update_with_config(&SteeringConfig {
            roll: None,
            yaw: None,
            pitch: Some((StateVariable::VehicleAccelerationBodyNorm, [1., 0., 0.])),
        });
        let last_acceleration = phase.state.vehicle_acceleration_body.norm();
        phase.step().unwrap();

        assert!(last_acceleration > 0.);
        assert_relative_eq!(phase.state.euler_angles[2].to_degrees(), last_acceleration);
    }

    #[test]
    fn aborts_after_max_time() {
        let mut phase = first_phase();
        phase.end_criterion = (StateVariable::Time, -1.);
        phase.max_time = 10.;

        let error = PhaseError::MaxTimeReached { max_time: 10. };
        assert_eq!(phase.run(), Err(error));
    }

    #[test]
    fn aborts_below_min_altitude() {
        let mut phase = first_phase();
        phase.vehicle = Vehicle::default(); // without engines
        phase.end_criterion = (StateVariable::Time, 1000.);

        let result = phase.run();
        assert!(matches!(result, Err(PhaseError::BelowMinAltitude { .. })));
    }

    #[test]
    fn aborts_without_mass() {
        let mut phase = first_phase();
        phase.max_altitude = f64::INFINITY;
        phase.end_criterion = (StateVariable::VelocityNorm, 30_000.);

        assert_eq!(phase.run(), Err(PhaseError::NoMass));
    }

    #[test]
    fn aborts_above_max_altitude() {
        let mut phase = first_phase();
        phase.max_altitude = 100.;

        let error = PhaseError::AboveMaxAltitude { max_altitude: 100. };
        assert_eq!(phase.run(), Err(error));
    }

    #[test]
    fn aborts_when_diverged() {
        let mut phase = first_phase();
        phase.state.velocity.x = f64::NAN;

        assert_eq!(phase.run(), Err(PhaseError::Diverged));
    }
}
