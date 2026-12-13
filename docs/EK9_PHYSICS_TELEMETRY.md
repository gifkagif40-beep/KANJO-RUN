# EK9 physics calibration and telemetry plan

This document separates verified factory data, model assumptions, and measurements that still need to be collected. Do not label the vehicle simulation "validated" until repeatable tests have been compared against reference measurements.

## Verified EK9 baseline

For the 1997 E-EK9 Civic Type R, Honda's period specifications list:
- Engine: B16B, 1,595 cm^3, naturally aspirated inline-four, 185 PS at 8,200 rpm and 160 N m at 7,500 rpm.
- 5-speed manual transmission; front-wheel drive.
- Wheelbase: 2.620 m.
- Front/rear track: 1.480 / 1.480 m.
- Dimensions: 4.180 x 1.695 x 1.360 m.
- Curb mass depends on equipment: approximately 1,040 kg base, rising to 1,090 kg with options.
- Double-wishbone suspension at both axles.
- Period tyre specification: Bridgestone POTENZA RE010, 195/55R15 84V.
- Helical torque-sensing limited-slip differential.

Sources:
- Honda 1997 press information: https://www.honda.co.jp/factbook/auto/CIVIC/19970822/cv97-013.html
- Honda EK9 brochure reproduction with full drivetrain/tyre details: https://www.nengun.com/oem/honda/civic-type-r-ek9/civic-type-r-october-1997-brochure

These are not enough to reconstruct exact dynamics. Factory spring/damper curves, suspension hardpoint coordinates, bushing compliance, alignment curves, tire force curves, differential maps, brake bias, aerodynamic coefficients, and mass moments of inertia are not assumed to be known.

## Required measurement sources

A genuine reference EK9 is required for vehicle-level validation. Suitable acquisition:
- GNSS/INS logger (10-20 Hz minimum; 100 Hz preferred) for speed, position, longitudinal/lateral acceleration, yaw rate, pitch/roll rates.
- OBD/CAN logger where supported for engine RPM, throttle, coolant temperature and vehicle speed. Validate scaling and timestamps; do not assume every signal is exposed by the ECU.
- Wheel-speed sensors on all four corners (50-100 Hz) to measure slip and detect wheel lock/spin.
- Steering angle sensor at the steering wheel plus a measured steering-rack/road-wheel ratio.
- Brake pressure transducers (front/rear circuits) for braking calibration.
- Suspension travel sensors at all four corners (50-100 Hz) to obtain bump/rebound and damper velocity.
- Tire pressure and temperature measurements; record exact tire make/model, size, age, tread and hot/cold pressures.
- Scales for corner weights and axle loads; measure driver/fuel payload and ride height.
- Optional wind-tunnel/coastdown tests for aerodynamic drag and lift.

A phone GPS trace alone is not adequate to identify tire, suspension, or yaw dynamics.

## Simulator telemetry contract

Record a synchronized CSV row at a fixed 100 Hz simulation rate. Use SI units and monotonic simulation time. Suggested columns:

`time_s, frame, pos_x_m, pos_y_m, pos_z_m, speed_mps, vx_body_mps, vy_body_mps, yaw_rad, yaw_rate_rps, pitch_rad, roll_rad, ax_mps2, ay_mps2, az_mps2, steering_wheel_rad, steer_fl_rad, steer_fr_rad, throttle_0_1, brake_0_1, clutch_0_1, gear, engine_rpm, engine_torque_nm, wheel_fl_omega_radps, wheel_fr_omega_radps, wheel_rl_omega_radps, wheel_rr_omega_radps, wheel_fl_slip_ratio, wheel_fr_slip_ratio, wheel_rl_slip_ratio, wheel_rr_slip_ratio, wheel_fl_slip_angle_rad, wheel_fr_slip_angle_rad, wheel_rl_slip_angle_rad, wheel_rr_slip_angle_rad, normal_fl_n, normal_fr_n, normal_rl_n, normal_rr_n, suspension_fl_m, suspension_fr_m, suspension_rl_m, suspension_rr_m, damper_fl_mps, damper_fr_mps, damper_rl_mps, damper_rr_mps, tire_fx_fl_n, tire_fx_fr_n, tire_fx_rl_n, tire_fx_rr_n, tire_fy_fl_n, tire_fy_fr_n, tire_fy_rl_n, tire_fy_rr_n, road_height_fl_m, road_height_fr_m, road_height_rl_m, road_height_rr_m`

Every run must also save a metadata JSON containing build commit, physics timestep, solver/substep count, vehicle configuration ID, mass, corner weights, CG estimate, tire model/parameters, tire pressures, road surface/material, ambient temperature, and input device.

## Validation sequence

Run on a closed test course. Do not calibrate on public roads.

1. Static geometry and scale: verify wheelbase, track, tire rolling radius, ride height, wheel positions and model axes against measured car dimensions.
2. Static load: compare four simulated normal loads to measured corner weights. Total normal load should agree with mass times gravity on level ground.
3. Free rolling/coastdown: compare speed decay and wheel angular speed; investigate drag and rolling resistance separately.
4. Straight-line acceleration: compare speed, engine RPM, gear shifts and driven-wheel slip; use GPS/INS plus wheel speed.
5. Constant-radius skidpad: compare lateral acceleration, yaw rate, steering angle and understeer gradient at increasing speeds.
6. Step steer / sine-with-dwell: compare yaw-rate gain, phase delay and transient response.
7. Braking: compare deceleration, axle load transfer, wheel slip and ABS behaviour (only if the reference car has the same equipment).
8. Bump / rough-road: compare all four suspension travel and damper velocity traces; inspect wheel contact and chassis acceleration.
9. Combined braking and cornering: compare tire force saturation and load sensitivity.
10. Drift/transient: compare yaw-rate, sideslip, steering correction and driven-wheel slip; treat drift as a validation case, not as the primary tire calibration case.

For every test, retain raw reference data, simulator CSV, a plot overlay, error metrics (RMSE, peak error, phase/time lag), and a short note describing the parameter change. Change one parameter group at a time and rerun regression tests.

## Acceptance gates

- No wheel may tunnel through the road at the chosen fixed physics step and substep count.
- Four wheel angular velocities must be independently driven by contact-patch longitudinal velocity and tire radius; wheel visual transforms must be children of the correct wheel pivots, not inferred from arbitrary mesh-name substrings.
- Steering geometry must move front wheel pivots and produce corresponding tire slip angles.
- Each corner has its own spring/damper force and suspension travel limit.
- Tire forces are bounded by a load-sensitive friction model and combined-slip constraint; no artificial road-centering force may conceal loss of grip.
- Energy, momentum and force signs are covered by automated unit tests; fixed-step replay must be deterministic within defined tolerances.
- No "realistic/validated" claim until reference telemetry is available and the comparisons pass.

## Current implementation warning

The current `src/main.rs` uses direct `Transform` translation, a bicycle-model yaw approximation, a single averaged vertical spring, and name-substring-based wheel discovery. It does not yet implement a four-wheel rigid-body chassis, independent suspension, tire contact forces, drivetrain simulation, or telemetry capture. These must be replaced, not tuned around.
