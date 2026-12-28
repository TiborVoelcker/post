//! Flies the trajectories which NASA printed for its Space Shuttle example, and
//! compares their end states.

use sim::config::SteeringConfig;
use sim::state::ConditionVariable;
use sim::Simulation;

const KILOGRAM_PER_POUND: f64 = 0.45359237;
const METER_PER_FOOT: f64 = 0.3048;

/// Phases with an optimized pitch rate.
const PITCH_RATE_PHASES: [usize; 8] = [2, 3, 4, 5, 6, 7, 9, 10];

// Targets of the optimization
const TARGET_ALTITUDE: f64 = 303805.; // [ft]
const TARGET_VELOCITY: f64 = 25853.; // [ft / s]
const TARGET_FLIGHT_PATH_ANGLE: f64 = 0.; // [°]

/// One iteration of NASA's optimizer, in the units of the manual. The errors are
/// the final values minus the targets.
struct Trajectory {
    name: &'static str,
    /// Mass at launch in lb.
    launch_weight: f64,
    /// Pitch rates of the [`PITCH_RATE_PHASES`] in °/s.
    pitch_rates: [f64; 8],
    /// Altitude error in ft.
    altitude_error: f64,
    /// Inertial velocity error in ft/s.
    velocity_error: f64,
    /// Inertial flight path angle error in °.
    flight_path_angle_error: f64,
    /// Mass at the end in lb.
    final_weight: f64,
}

/// The data from [4, p. 8.B.0.2 ff.]. The last iteration is the solution, which is
/// also `utils/example.json`.
#[rustfmt::skip]
const TRAJECTORIES: [Trajectory; 8] = [
    Trajectory {
        name: "Nominal trajectory",
        launch_weight: 4031000.,
        pitch_rates: [
            -1.8, -0.5, -0.2, -0.3,
            -0.25, -0.3, -0.15, -0.05,
        ],
        altitude_error: 156612.474,
        velocity_error: -544.59727,
        flight_path_angle_error: 2.77641688,
        final_weight: 308000.,
    },
    Trajectory {
        name: "Iteration 1",
        launch_weight: 4028150.82,
        pitch_rates: [
            -1.84378758, -0.505604901, -0.201316794, -0.31125228,
            -0.257351877, -0.319577814, -0.166363036, -0.0522747414,
        ],
        altitude_error: -2746.60273,
        velocity_error: -5.63949384,
        flight_path_angle_error: 0.0233494442,
        final_weight: 305150.821,
    },
    Trajectory {
        name: "Iteration 2",
        launch_weight: 4027882.46,
        pitch_rates: [
            -1.83573102, -0.504752357, -0.201152913, -0.310491074,
            -0.257593894, -0.321000926, -0.167882649, -0.0525189431,
        ],
        altitude_error: -5.55636549,
        velocity_error: -0.0822574814,
        flight_path_angle_error: 8.91600009e-5,
        final_weight: 304882.464,
    },
    Trajectory {
        name: "Iteration 3",
        launch_weight: 4031320.84,
        pitch_rates: [
            -0.778703566, -0.46530499, -0.210937587, -0.511170366,
            -0.292377398, -0.282116845, -0.152569031, -0.0606181715,
        ],
        altitude_error: 816.111977,
        velocity_error: -0.166778899,
        flight_path_angle_error: -0.00093569303,
        final_weight: 308320.835,
    },
    Trajectory {
        name: "Iteration 4",
        launch_weight: 4031370.31,
        pitch_rates: [
            -0.780336623, -0.465492882, -0.21097884, -0.511376062,
            -0.292337894, -0.281845214, -0.152273369, -0.0605703539,
        ],
        altitude_error: -0.0267577171,
        velocity_error: -0.00303028245,
        flight_path_angle_error: 1.1878283e-5,
        final_weight: 308370.314,
    },
    Trajectory {
        name: "Iteration 5",
        launch_weight: 4032305.88,
        pitch_rates: [
            -0.846360301, -0.480188244, -0.206935431, -0.537778343,
            -0.26053331, -0.193916886, -0.155450389, -0.0786382535,
        ],
        altitude_error: 3.72149658,
        velocity_error: 0.0327485491,
        flight_path_angle_error: -0.000111727876,
        final_weight: 309305.883,
    },
    Trajectory {
        name: "Iteration 6",
        launch_weight: 4033084.12,
        pitch_rates: [
            -0.652383144, -0.470089721, -0.177426249, -0.641861132,
            -0.259023175, -0.0428781327, -0.141136039, -0.117892968,
        ],
        altitude_error: 13.6593395,
        velocity_error: -0.0324744396,
        flight_path_angle_error: -0.000840193823,
        final_weight: 310084.124,
    },
    Trajectory {
        name: "Iteration 7",
        launch_weight: 4033281.12,
        pitch_rates: [
            -0.40295911, -0.45585362, -0.167888963, -0.677243251,
            -0.287672429, -0.0685708451, -0.130635729, -0.116711775,
        ],
        altitude_error: -0.956351042,
        velocity_error: 0.0319537885,
        flight_path_angle_error: 1.64818263e-5,
        final_weight: 310281.123,
    },
];

#[test]
fn nasa_trajectories() {
    for trajectory in &TRAJECTORIES {
        let mut simulation = Simulation::from_file("../utils/example.json").unwrap();
        simulation.config[0].vehicle.as_mut().unwrap().mass =
            Some(trajectory.launch_weight * KILOGRAM_PER_POUND);
        for (phase, pitch_rate) in PITCH_RATE_PHASES.iter().zip(trajectory.pitch_rates) {
            simulation.config[phase - 1].steering = Some(SteeringConfig {
                pitch: Some((ConditionVariable::TimeSinceEvent, [pitch_rate, 0., 0.])),
                ..Default::default()
            });
        }

        let state = simulation.run(|_, _| ()).unwrap();

        let assert_close = |quantity, value: f64, expected: f64, tolerance: f64| {
            assert!(
                (value - expected).abs() < tolerance,
                "{}: {quantity} is {value}, but NASA printed {expected}",
                trajectory.name
            );
        };
        // The largest differences are 104 ft, 0.16 ft/s, 0.0023° and 0.006 lb. The end
        // state is sensitive to the numerics: Halving the step sizes changes the
        // altitude by up to 334 ft, and a 0.001 % bigger gravity constant by up to
        // 34 ft. The printed launch weights are rounded to 0.01 lb.
        assert_close(
            "altitude",
            state.conditions.altitude / METER_PER_FOOT,
            TARGET_ALTITUDE + trajectory.altitude_error,
            110.,
        );
        assert_close(
            "velocity",
            state.primary.velocity.norm() / METER_PER_FOOT,
            TARGET_VELOCITY + trajectory.velocity_error,
            0.2,
        );
        assert_close(
            "flight path angle",
            state.conditions.flight_path_angle.to_degrees(),
            TARGET_FLIGHT_PATH_ANGLE + trajectory.flight_path_angle_error,
            0.0025,
        );
        assert_close(
            "weight",
            state.primary.mass / KILOGRAM_PER_POUND,
            trajectory.final_weight,
            0.01,
        );
    }
}
