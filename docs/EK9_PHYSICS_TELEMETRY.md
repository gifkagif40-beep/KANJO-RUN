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

## First implementation now in the physics branch

The branch now contains `src/vehicle.rs`, integrated into the Bevy driving loop:
- Four individual wheel contact calculations, wheel angular speeds and spin angles.
- Front-wheel steering with Ackermann left/right angles.
- Front-wheel-drive torque through the published 5-speed ratios and 4.400 final drive; simplified automatic shifting is used because the prototype currently has no manual gear/clutch controls.
- A first-order helical-LSD torque split that biases drive torque toward the slower front wheel. Honda confirms the helical torque-sensing differential, but does not publish its torque-bias ratio; the 2.0:1 value in this branch is explicitly an estimate and not a factory figure.
- A Fiala brush-model lateral tyre force, longitudinal slip stiffness, and a combined-slip friction circle.
- Four separate spring/damper calculations, normal loads, suspension travel, heave, pitch and roll response.
- Aerodynamic drag and rolling resistance.
- Track-edge contact loss rather than an invisible force pulling the car back to the road centre.
- CSV telemetry at approximately 100 Hz in `telemetry/ek9_telemetry.csv`, including speed, accelerations, yaw, steering, engine state, four wheel speeds/slips/loads and suspension travel.
- Unit tests for static spring load balance, tyre friction bound, engine peak torque anchor, zero-input stability, throttle-driven wheel spin, front-wheel steering and the estimated LSD torque split.

## Important limits of this first implementation

This is a custom four-wheel vehicle-dynamics approximation, not a fully validated EK9 digital twin. The spring rates are secondary-source values; damper coefficients, front weight distribution, CG height, yaw/pitch/roll inertias, tire friction and stiffness, drag area, rolling resistance, and the intermediate B16B torque curve are provisional estimates. The model uses a Fiala brush tyre approximation, not measured RE010 Pacejka coefficients. Suspension is represented as four independent vertical spring/damper corners; it does not yet solve the EK9 double-wishbone hardpoint kinematics, camber gain, toe curves, anti-dive/anti-squat, bushing compliance, or anti-roll bar torsion explicitly. The driveline does not yet model clutch dynamics, engine inertia, gear synchronizers, or a full helical LSD gear/contact model; the current torque split is only a simplified estimate.

The next calibration pass must use published or measured EK9-specific values where available, then compare acceleration, braking, skidpad, step-steer and bump responses. The game must not be described as "indistinguishable from real life" until those comparisons pass. The current CI job is intended to run the physics unit tests and produce a Windows executable; successful compilation alone is not vehicle validation.


## Publicly sourced calibration inputs (13 December 2026)

The following values can be used as initial constraints. They are not raw synchronized driving telemetry and must not be presented as such.

### Engine reference curve anchors
A Spoon Sports distributor page lists stock B16B output as 185 PS at 8,200 rpm and 160 N m at 7,500 rpm. These are peak anchors, not a complete dynamometer curve. Until a trustworthy full stock dyno trace is found, the engine map must interpolate conservatively and be marked estimated. Source: https://www.gaijin-garage.com/products_EK9.html

### Spring-rate starting values
The same Spoon distributor page lists standard spring rates as 3.6 kgf/mm front and 2.0 kgf/mm rear (the page contrasts these with an aftermarket Spoon spring set). Converted:
- Front: 3.6 kgf/mm = approximately 35.3 kN/m.
- Rear: 2.0 kgf/mm = approximately 19.6 kN/m.

These appear to be spring rates, not wheel rates. Do not apply them directly at the tire contact patch without motion ratios, and do not invent damper coefficients from them. Treat as provisional secondary-source values pending confirmation from a Honda service manual or direct spring test. Source: https://www.gaijin-garage.com/products_EK9.html

### Period tyre geometry
The Bridgestone Pattern Digest lists 195/55 R15 dimensions including 595 mm nominal overall diameter and 1,814 mm nominal circumference for this size. These are catalogue dimensions, not loaded rolling radius under vehicle load. A simple unloaded geometric radius is 0.2975 m; actual effective rolling radius must be calibrated against measured wheel speed and ground speed. Source: https://www.allseasonsbanden.nl/media/bridgestone/bestanden/bridgestonedatabook.pdf

### Chassis and suspension architecture
Honda's period EK9 brochure describes double-wishbone suspension at all four corners and notes chassis tuning including rear stabilizer, spring rates and damper damping. Honda parts catalogues independently list front/rear dampers, lower arms and stabilizer components. These establish architecture and parts, but do not disclose the full kinematic hardpoints or damper force-velocity curves.
Sources:
- https://www.nengun.com/oem/honda/civic-type-r-ek9/civic-type-r-october-1997-brochure
- https://partsouq.com/en/catalog/genuine/vehicle?c=Honda&cid=570&q=EK9-1103116
- https://partsouq.com/en/catalog/genuine/vehicle?c=Honda&cid=570&q=EK9-1004944

### What is still missing online
No reliable, open, downloadable, synchronized EK9 data logger file was identified in this search for:
- four individual wheel speeds and wheel loads;
- steering angle against yaw rate and lateral acceleration;
- four-corner suspension displacement and damper velocity;
- stock RE010 lateral/longitudinal force curves over slip angle, slip ratio, load, pressure and temperature;
- EK9-specific coastdown drag, aerodynamic lift, yaw/pitch inertia and center-of-gravity coordinates.

Do not substitute telemetry from a different Civic generation, a modified race car, or an unrelated tyre compound as if it were stock EK9 data. Where such data is used for development, label it as a proxy and keep its parameters separate from the stock baseline.
