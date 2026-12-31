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
use crate::state::{
    Attitude, ConditionVariable, Dynamics, FlightConditions, PrimaryState, State, StateVariable,
};
use crate::steering::Steering;
use crate::transformations::{inertial_to_body, inertial_to_planet};
use crate::utils::constants::{MAX_TARGET_TRIES, METER_PER_FOOT, MIN_ALTITUDE};
use crate::utils::OneTimeWarning;
use crate::vehicle::Vehicle;
use nalgebra::{vector, Rotation3, Vector3};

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
    /// Represents the equations of motion. It calculates the complete state from
    /// the primary state (set by the integrator).
    ///
    /// The stages of the [`State`] are calculated one after another, as each one
    /// depends on the ones before it.
    fn system(&self, primary: PrimaryState) -> State {
        let conditions = self.flight_conditions(&primary);

        let euler_angles = self.steering.euler_angles(&primary, &conditions);
        let inertial_to_body = inertial_to_body(self.launch, euler_angles);
        let velocity_body = inertial_to_body.transform_vector(&conditions.velocity_atmosphere);
        let attitude = Attitude {
            euler_angles,
            alpha: Vehicle::alpha(velocity_body),
        };

        let dynamics = self.dynamics(&primary, &conditions, &attitude, inertial_to_body);

        State {
            primary,
            conditions,
            attitude,
            dynamics,
        }
    }

    /// Calculates everything which does not depend on the attitude: the state
    /// relative to the planet, the gravity and the atmospheric data.
    fn flight_conditions(&self, primary: &PrimaryState) -> FlightConditions {
        let inertial_to_planet = inertial_to_planet(primary.time, self.planet.rotation_rate);
        let velocity_planet = self
            .planet
            .velocity_planet(primary.position, primary.velocity);
        let altitude_geopotential = self.planet.geopotential_altitude(primary.position);
        let velocity_atmosphere = self.atmosphere.velocity_atmosphere(velocity_planet);
        let density = self.atmosphere.density(altitude_geopotential);

        FlightConditions {
            propellant_mass: primary.mass - self.vehicle.burnout_mass,
            position_planet: inertial_to_planet.transform_vector(&primary.position),
            velocity_planet,
            flight_path_angle: Planet::flight_path_angle(primary.position, primary.velocity),
            flight_path_angle_planet: Planet::flight_path_angle(primary.position, velocity_planet),
            altitude: self.planet.altitude(primary.position),
            altitude_geopotential,
            gravity_acceleration: self.planet.gravity(primary.position),
            velocity_atmosphere,
            flight_path_angle_atmosphere: Planet::flight_path_angle(
                primary.position,
                velocity_atmosphere,
            ),
            temperature: self.atmosphere.temperature(altitude_geopotential),
            pressure: self.atmosphere.pressure(altitude_geopotential),
            density,
            mach_number: self
                .atmosphere
                .mach_number(altitude_geopotential, velocity_atmosphere),
            dynamic_pressure: self
                .atmosphere
                .dynamic_pressure(density, velocity_atmosphere),
        }
    }

    /// Calculates the forces on the vehicle and the resulting acceleration.
    fn dynamics(
        &self,
        primary: &PrimaryState,
        conditions: &FlightConditions,
        attitude: &Attitude,
        inertial_to_body: Rotation3<f64>,
    ) -> Dynamics {
        let aero_force_body = self.vehicle.aero_force(primary, conditions, attitude);

        let throttle = self.vehicle.auto_throttle(
            self.max_acceleration,
            primary.mass,
            conditions.pressure,
            aero_force_body,
        );
        let thrust_force_body = self.vehicle.thrust_force(throttle, conditions.pressure);

        let vehicle_acceleration_body = (aero_force_body + thrust_force_body) / primary.mass;
        let acceleration = inertial_to_body
            .transpose()
            .transform_vector(&vehicle_acceleration_body)
            + conditions.gravity_acceleration;

        Dynamics {
            aero_force_body,
            throttle,
            thrust_force_body,
            massflow: self.vehicle.massflow(throttle),
            vehicle_acceleration_body,
            acceleration,
        }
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
        self.integrator.step(
            |primary| self.system(primary),
            &self.state.primary,
            stepsize,
        )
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
        if !self.state.primary.to_vec().iter().all(|x| x.is_finite()) {
            return Err(PhaseError::Diverged);
        }
        if self.state.conditions.altitude > self.max_altitude {
            return Err(PhaseError::AboveMaxAltitude {
                max_altitude: self.max_altitude,
            });
        }
        if self.state.conditions.altitude < MIN_ALTITUDE {
            return Err(PhaseError::BelowMinAltitude {
                altitude: self.state.conditions.altitude,
            });
        }
        if self.state.primary.mass <= 0. {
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
        if !self.ended && self.state.primary.time > self.max_time {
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
        let acceleration = self.state.dynamics.vehicle_acceleration_body.norm();
        if acceleration > max_acceleration * 1.001 {
            self.acceleration_warning.print(&format!(
                "The acceleration at {:.1} s is {acceleration:.2} m/s^2. Throttling cannot \
                keep it below \"max_acceleration\" ({max_acceleration} m/s^2). Check the aerodynamic \
                forces and the angle of attack.",
                self.state.primary.time
            ));
        }
    }

    /// Runs the Phase.
    ///
    /// This function repeatedly runs [`Phase::step`] until the phase has ended.
    /// Also, it will write the current time step to output, and warn if the
    /// acceleration limit is exceeded.
    pub fn run(&mut self) -> Result<(), PhaseError> {
        self.warn_if_acceleration_exceeded();
        while !self.ended {
            self.step()?;
            self.warn_if_acceleration_exceeded();
            println!(
                "Time: {:.0}\nPosition: {:.0}\nVelocity: {:.0}\nAltitude: {:.0}\nProp mass: {:.0}\n",
                self.state.primary.time,
                self.state.conditions.position_planet,
                self.state.primary.velocity,
                self.state.conditions.altitude,
                self.state.conditions.propellant_mass
            );
        }

        Ok(())
    }
}

impl Default for Phase {
    /// The default Phase or Phase 0. The first phase will inherit from this
    /// phase and overwrite its parameters with its configuration.
    ///
    /// It has no propellant, and its Euler angles are zero. The rest of its state
    /// is calculated by [`Phase::reset`].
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
            end_criterion: (
                StateVariable::Condition(ConditionVariable::TimeSinceEvent),
                0.,
            ),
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

            // Masses at the beginning of the phase, according to [3, p. V-1] and
            // [4, p. 6.A.24.1 ff.].
            let mut mass = phase.state.primary.mass;
            let mut propellant_mass = phase.state.conditions.propellant_mass;
            if let Some(config) = config.mass {
                mass = config;
            } else {
                mass -= config.jettison_mass.unwrap_or(0.);
                if config.jettison_propellant == Some(true) {
                    // It is negative if the engines burned more than available
                    mass -= propellant_mass.max(0.);
                    propellant_mass = 0.;
                }
            }
            let propellant_mass = config.propellant_mass.unwrap_or(propellant_mass);
            phase.state.primary.mass = mass;
            phase.vehicle.burnout_mass = mass - propellant_mass;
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

        if phase.state.primary.mass <= 0. {
            return Err(PhaseError::InvalidConfig(
                "the vehicle must have a positive mass. Check `mass` and `jettison_mass`",
            ));
        }
        if phase.vehicle.burnout_mass < 0. {
            return Err(PhaseError::InvalidConfig(
                "the vehicle must not have more propellant than mass. \
                Check `mass`, `jettison_mass` and `propellant_mass`",
            ));
        }

        phase.reset();
        Ok(phase)
    }

    /// Reset the phase.
    ///
    /// It will set the time since last event to zero, initialize the steering
    /// with [`Steering::init`], sets `ended` to false and allows the warnings to be
    /// printed again. As the parameters of the phase can differ from the previous
    /// one, it calculates the complete state again.
    fn reset(&mut self) {
        self.state.primary.time_since_event = 0.;
        self.steering.init(self.state.attitude.euler_angles);
        self.ended = false;
        self.acceleration_warning = OneTimeWarning::default();
        self.state = self.system(self.state.primary.clone());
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

        self.state.primary.position = (distance_to_surface + config.altitude)
            * vector![
                geocentric_lat.cos() * long.cos(),
                geocentric_lat.cos() * long.sin(),
                geocentric_lat.sin()
            ];

        self.state.primary.velocity = -self
            .planet
            .velocity_planet(self.state.primary.position, Vector3::zeros());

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
        let position = phase.state.primary.position;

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

        assert_relative_eq!(
            phase.state.primary.mass,
            DATA_POINTS[0].mass,
            max_relative = 0.001
        );
        assert_relative_eq!(
            phase.state.primary.position,
            DATA_POINTS[0].position,
            max_relative = 0.001
        );
        assert_relative_eq!(
            phase.state.primary.velocity,
            DATA_POINTS[0].velocity,
            max_relative = 0.001
        );

        phase.run().unwrap();

        assert_eq!(phase.state.primary.time, DATA_POINTS[1].time);
        assert_relative_eq!(
            phase.state.primary.mass,
            DATA_POINTS[1].mass,
            max_relative = 0.001
        );
        assert_relative_eq!(
            phase.state.primary.position,
            DATA_POINTS[1].position,
            max_relative = 0.001
        );
        assert_relative_eq!(
            phase.state.primary.velocity,
            DATA_POINTS[1].velocity,
            max_relative = 0.001
        );

        // [4, p. 8.B.0.14]. Both are the same, as there is no wind.
        let conditions = &phase.state.conditions;
        for angle in [
            conditions.flight_path_angle_planet,
            conditions.flight_path_angle_atmosphere,
        ] {
            assert_relative_eq!(angle, 89.6287597_f64.to_radians(), max_relative = 1e-5);
        }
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
        phase.state.primary.mass = DATA_POINTS[2].mass;
        phase.state.primary.position = DATA_POINTS[2].position;
        phase.state.primary.velocity = DATA_POINTS[2].velocity;
        phase.vehicle.burnout_mass = DATA_POINTS[2].mass - DATA_POINTS[2].propellant_mass;
        phase.state.attitude.euler_angles =
            [0., 0., DATA_POINTS[2].steering_coeffs[0].to_radians()];
        phase.steering.update_with_config(&SteeringConfig {
            roll: None,
            yaw: None,
            pitch: Some((
                ConditionVariable::TimeSinceEvent,
                [DATA_POINTS[2].steering_coeffs[1], 0., 0.],
            )),
        });
        phase.reset();

        phase.run().unwrap();

        assert_relative_eq!(
            phase.state.primary.time_since_event,
            DATA_POINTS[3].time_since_event,
            max_relative = 0.001
        );
        assert_relative_eq!(
            phase.state.primary.mass,
            DATA_POINTS[3].mass,
            max_relative = 0.001
        );
        assert_relative_eq!(
            phase.state.primary.position,
            DATA_POINTS[3].position,
            max_relative = 0.001
        );
        assert_relative_eq!(
            phase.state.primary.velocity,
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
        phase.end_criterion = (StateVariable::Condition(ConditionVariable::Altitude), 100.);
        phase.reset();
        phase.run().unwrap();

        assert_relative_eq!(phase.state.conditions.altitude, 100., max_relative = 1e-5);
        assert!(phase.state.primary.time > 15.);
    }

    #[test]
    fn jettison_keeps_propellant() {
        let phase = first_phase();
        let config = serde_json::from_str(r#"{"vehicle": {"jettison_mass": 1000}}"#).unwrap();
        let next_phase = Phase::new(Some(&phase), &config).unwrap();

        assert_relative_eq!(
            next_phase.state.primary.mass,
            phase.state.primary.mass - 1000.
        );
        assert_relative_eq!(
            next_phase.state.conditions.propellant_mass,
            phase.state.conditions.propellant_mass
        );
    }

    #[test]
    fn jettison_drops_leftover_propellant() {
        let phase = first_phase();
        let config = serde_json::from_str(
            r#"{"vehicle": {"jettison_mass": 1000, "jettison_propellant": true}}"#,
        )
        .unwrap();
        let next_phase = Phase::new(Some(&phase), &config).unwrap();

        assert_relative_eq!(
            next_phase.state.primary.mass,
            phase.vehicle.burnout_mass - 1000.
        );
        assert_eq!(next_phase.state.conditions.propellant_mass, 0.);
    }

    #[test]
    fn mass_overrides_jettison() {
        let phase = first_phase();
        let config = serde_json::from_str(
            r#"{"vehicle": {"mass": 2e6, "jettison_mass": 1000, "jettison_propellant": true}}"#,
        )
        .unwrap();
        let next_phase = Phase::new(Some(&phase), &config).unwrap();

        assert_eq!(next_phase.state.primary.mass, 2e6);
        assert_relative_eq!(
            next_phase.state.conditions.propellant_mass,
            phase.state.conditions.propellant_mass
        );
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

    #[test]
    fn aborts_after_max_time() {
        let mut phase = first_phase();
        phase.end_criterion = (StateVariable::Condition(ConditionVariable::Time), -1.);
        phase.max_time = 10.;

        let error = PhaseError::MaxTimeReached { max_time: 10. };
        assert_eq!(phase.run(), Err(error));
    }

    #[test]
    fn aborts_below_min_altitude() {
        let mut phase = first_phase();
        phase.vehicle = Vehicle::default(); // without engines
        phase.end_criterion = (StateVariable::Condition(ConditionVariable::Time), 1000.);

        let result = phase.run();
        assert!(matches!(result, Err(PhaseError::BelowMinAltitude { .. })));
    }

    #[test]
    fn aborts_without_mass() {
        let mut phase = first_phase();
        phase.max_altitude = f64::INFINITY;
        phase.end_criterion = (
            StateVariable::Condition(ConditionVariable::VelocityNorm),
            30_000.,
        );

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
        phase.state.primary.velocity.x = f64::NAN;

        assert_eq!(phase.run(), Err(PhaseError::Diverged));
    }
}
