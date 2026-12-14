use bevy::prelude::*;

pub const MASS_KG: f32 = 1_065.0;
pub const WHEEL_RADIUS_M: f32 = 0.2975;
pub const WHEELBASE_M: f32 = 2.620;
pub const TRACK_M: f32 = 1.480;
pub const CG_HEIGHT_M: f32 = 0.48;
pub const GEAR_RATIOS: [f32; 5] = [3.230, 2.105, 1.458, 1.107, 0.848];
pub const FINAL_DRIVE: f32 = 4.400;
pub const MAX_ENGINE_RPM: f32 = 8_600.0;
const FRONT_SPRING_N_M: f32 = 35_300.0;
const REAR_SPRING_N_M: f32 = 19_600.0;
const FRONT_DAMPER_N_S_M: f32 = 3_200.0;
const REAR_DAMPER_N_S_M: f32 = 2_100.0;
const FRONT_WEIGHT: f32 = 0.60;
const YAW_INERTIA: f32 = 1_450.0;
const PITCH_INERTIA: f32 = 1_300.0;
const ROLL_INERTIA: f32 = 430.0;
const WHEEL_INERTIA: f32 = 1.15;
// EK9 has a torque-sensing helical LSD; Honda does not publish its TBR.
// This is an exposed calibration estimate, not a factory specification.
const HELICAL_LSD_TBR_ESTIMATE: f32 = 2.0;
const TIRE_MU_DRY: f32 = 1.02;
const TIRE_MU_WET: f32 = 0.68;
const TIRE_CORNERING_STIFFNESS: f32 = 62_000.0;
const TIRE_LONGITUDINAL_STIFFNESS: f32 = 82_000.0;
const AIR_DENSITY: f32 = 1.225;
const DRAG_AREA: f32 = 0.68;
const ROLLING_COEFFICIENT: f32 = 0.014;

#[derive(Clone, Copy, Debug)]
pub struct DriverInput {
    pub throttle: f32,
    pub brake: f32,
    pub steering: f32,
}

impl Default for DriverInput {
    fn default() -> Self {
        Self { throttle: 0.0, brake: 0.0, steering: 0.0 }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct WheelTelemetry {
    pub omega: f32,
    pub rotation_angle: f32,
    pub slip_ratio: f32,
    pub slip_angle: f32,
    pub normal_load: f32,
    pub longitudinal_force: f32,
    pub lateral_force: f32,
    pub suspension_travel: f32,
    pub damper_velocity: f32,
    pub steer_angle: f32,
}

#[derive(Clone, Debug)]
pub struct VehicleState {
    pub position: Vec3,
    pub velocity: Vec3,
    pub yaw: f32,
    pub yaw_rate: f32,
    pub pitch: f32,
    pub pitch_rate: f32,
    pub roll: f32,
    pub roll_rate: f32,
    pub heave: f32,
    pub heave_rate: f32,
    pub wheels: [WheelTelemetry; 4],
    pub engine_rpm: f32,
    pub gear: usize,
    pub engine_torque_nm: f32,
    pub steering_angle: f32,
    pub longitudinal_accel: f32,
    pub lateral_accel: f32,
    pub wet_surface: bool,
}

impl Default for VehicleState {
    fn default() -> Self {
        Self {
            position: Vec3::new(0.0, 0.0, -3.2),
            velocity: Vec3::ZERO,
            yaw: 0.0,
            yaw_rate: 0.0,
            pitch: 0.0,
            pitch_rate: 0.0,
            roll: 0.0,
            roll_rate: 0.0,
            heave: 0.0,
            heave_rate: 0.0,
            wheels: [WheelTelemetry::default(); 4],
            engine_rpm: 950.0,
            gear: 0,
            engine_torque_nm: 0.0,
            steering_angle: 0.0,
            longitudinal_accel: 0.0,
            lateral_accel: 0.0,
            wet_surface: false,
        }
    }
}

#[derive(Clone, Copy)]
struct WheelLocation {
    x: f32,
    z: f32,
    front: bool,
}

// Longitudinal coordinates are measured from the estimated CG, not the
// geometric midpoint: 60/40 static axle loads imply 1.048 m forward and
// 1.572 m rearward of the CG, preserving the 2.620 m wheelbase.
const WHEEL_LOCATIONS: [WheelLocation; 4] = [
    WheelLocation { x: -0.74, z: -1.048, front: true },
    WheelLocation { x:  0.74, z: -1.048, front: true },
    WheelLocation { x: -0.74, z:  1.572, front: false },
    WheelLocation { x:  0.74, z:  1.572, front: false },
];

fn engine_torque(rpm: f32) -> f32 {
    // Factory peak anchors; intermediate points are a conservative estimated curve,
    // not a published stock dynamometer trace.
    const MAP: [(f32, f32); 9] = [
        (950.0, 92.0), (1_500.0, 112.0), (2_500.0, 128.0),
        (3_500.0, 138.0), (4_500.0, 146.0), (5_500.0, 153.0),
        (6_500.0, 157.0), (7_500.0, 160.0), (8_200.0, 158.5),
    ];
    let r = rpm.clamp(950.0, 8_400.0);
    for pair in MAP.windows(2) {
        let (r0, t0) = pair[0];
        let (r1, t1) = pair[1];
        if r <= r1 {
            let f = (r - r0) / (r1 - r0);
            return t0 + (t1 - t0) * f;
        }
    }
    150.0 - (r - 8_200.0) * 0.025
}

fn fiala_lateral_force(slip_angle: f32, load: f32, mu: f32) -> f32 {
    if load <= 1.0 { return 0.0; }
    let stiffness = TIRE_CORNERING_STIFFNESS * (load / (MASS_KG * 9.81 / 4.0)).powf(0.82);
    let z = slip_angle.tan();
    let z_sl = (3.0 * mu * load / stiffness.max(1.0)).max(0.0001);
    let az = z.abs();
    if az < z_sl {
        -stiffness * z * (1.0 - az / z_sl + z * z / (3.0 * z_sl * z_sl))
    } else {
        -mu * load * z.signum()
    }
}

fn helical_lsd_split(left_omega: f32, right_omega: f32) -> [f32; 2] {
    // A simple torque-bias approximation: bias torque toward the slower
    // front wheel, capped by the estimated torque-bias ratio. This is not
    // a full worm-gear/contact model and must be calibrated against data.
    let left_speed = left_omega.abs();
    let right_speed = right_omega.abs();
    let speed_difference = (left_speed - right_speed) / (left_speed + right_speed + 2.0);
    let max_bias = (HELICAL_LSD_TBR_ESTIMATE - 1.0)
        / (2.0 * (HELICAL_LSD_TBR_ESTIMATE + 1.0));
    let left_share = (0.5 - speed_difference.clamp(-1.0, 1.0) * max_bias * 2.0)
        .clamp(1.0 / (HELICAL_LSD_TBR_ESTIMATE + 1.0),
               HELICAL_LSD_TBR_ESTIMATE / (HELICAL_LSD_TBR_ESTIMATE + 1.0));
    [left_share, 1.0 - left_share]
}

fn ackermann_angles(steer: f32) -> [f32; 4] {
    if steer.abs() < 0.0001 { return [0.0; 4]; }
    let radius = WHEELBASE_M / steer.tan().abs().max(0.0001);
    let half_track = TRACK_M * 0.5;
    let (left, right) = if steer > 0.0 {
        (
            (WHEELBASE_M / (radius + half_track)).atan(),
            (WHEELBASE_M / (radius - half_track).max(0.1)).atan(),
        )
    } else {
        (
            -(WHEELBASE_M / (radius - half_track).max(0.1)).atan(),
            -(WHEELBASE_M / (radius + half_track)).atan(),
        )
    };
    [left, right, 0.0, 0.0]
}

pub fn step(state: &mut VehicleState, input: DriverInput, road_heights: [f32; 4], dt: f32) {
    let dt = dt.clamp(1.0 / 2_000.0, 1.0 / 60.0);
    let steer_target = input.steering.clamp(-1.0, 1.0) * 0.56;
    state.steering_angle += (steer_target - state.steering_angle) * (1.0 - (-dt * 9.0).exp());
    let steer_angles = ackermann_angles(state.steering_angle);

    let forward = Vec3::new(-state.yaw.sin(), 0.0, -state.yaw.cos());
    let right = Vec3::new(state.yaw.cos(), 0.0, -state.yaw.sin());
    let speed = state.velocity.dot(forward);
    let speed_abs = state.velocity.length();

    // Sequential 5-speed gearbox with a small shift cut. Gear ratios and final drive
    // are published EK9 specifications; shift logic is a simulation convenience.
    let driven_omega = (state.wheels[0].omega.abs() + state.wheels[1].omega.abs()) * 0.5;
    let ratio = GEAR_RATIOS[state.gear] * FINAL_DRIVE;
    let estimated_rpm = (driven_omega * ratio * 60.0 / std::f32::consts::TAU).max(950.0);
    state.engine_rpm = if speed_abs < 0.5 && input.throttle < 0.05 {
        950.0
    } else {
        estimated_rpm.clamp(950.0, MAX_ENGINE_RPM)
    };
    if state.engine_rpm > 8_350.0 && state.gear < 4 {
        state.gear += 1;
    } else if state.engine_rpm < 3_200.0 && state.gear > 0 {
        state.gear -= 1;
    }
    let ratio = GEAR_RATIOS[state.gear] * FINAL_DRIVE;
    state.engine_torque_nm = engine_torque(state.engine_rpm);
    let engine_force = state.engine_torque_nm * ratio * 0.88 / WHEEL_RADIUS_M;
    let lsd_split = helical_lsd_split(state.wheels[0].omega, state.wheels[1].omega);
    let throttle = input.throttle.clamp(0.0, 1.0);

    let mu = if state.wet_surface { TIRE_MU_WET } else { TIRE_MU_DRY };
    let static_front = MASS_KG * 9.81 * FRONT_WEIGHT * 0.5;
    let static_rear = MASS_KG * 9.81 * (1.0 - FRONT_WEIGHT) * 0.5;
    let mut total_force_world = Vec3::ZERO;
    let mut yaw_moment = 0.0_f32;
    let mut total_normal = 0.0_f32;
    let mut vertical_moment_pitch = 0.0_f32;
    let mut vertical_moment_roll = 0.0_f32;
    let mut pitch_moment_from_traction = 0.0_f32;
    let mut roll_moment_from_cornering = 0.0_f32;
    let mut valid_height_sum = 0.0_f32;
    let mut valid_height_count = 0_u32;
    for height in road_heights {
        if height.is_finite() {
            valid_height_sum += height;
            valid_height_count += 1;
        }
    }
    let avg_road = if valid_height_count == 0 { 0.0 } else {
        valid_height_sum / valid_height_count as f32
    };

    for i in 0..4 {
        let loc = WHEEL_LOCATIONS[i];
        let base_load = if loc.front { static_front } else { static_rear };
        if !road_heights[i].is_finite() {
            let wheel = &mut state.wheels[i];
            wheel.normal_load = 0.0;
            wheel.suspension_travel = -(base_load / if loc.front { FRONT_SPRING_N_M } else { REAR_SPRING_N_M });
            wheel.damper_velocity = 0.0;
            wheel.longitudinal_force = 0.0;
            wheel.lateral_force = 0.0;
            wheel.steer_angle = steer_angles[i];
            wheel.omega *= (-dt * 0.08).exp();
            wheel.rotation_angle += wheel.omega * dt;
            continue;
        }
        let body_vertical_at_wheel = state.heave
            + state.pitch * (-loc.z)
            + state.roll * loc.x;
        let road_delta = road_heights[i] - avg_road;
        let spring = if loc.front { FRONT_SPRING_N_M } else { REAR_SPRING_N_M };
        let damper = if loc.front { FRONT_DAMPER_N_S_M } else { REAR_DAMPER_N_S_M };
        let static_deflection = base_load / spring;
        let compression = (static_deflection + road_delta - body_vertical_at_wheel).clamp(0.0, 0.19);
        let compression_rate = -state.heave_rate
            - state.pitch_rate * (-loc.z)
            - state.roll_rate * loc.x;
        let normal = (spring * compression + damper * compression_rate).clamp(0.0, MASS_KG * 9.81 * 0.9);
        let wheel = &mut state.wheels[i];
        wheel.normal_load = normal;
        wheel.suspension_travel = compression - static_deflection;
        wheel.damper_velocity = compression_rate;
        wheel.steer_angle = steer_angles[i];

        let wheel_forward = forward * steer_angles[i].cos() + right * steer_angles[i].sin();
        let wheel_right = right * steer_angles[i].cos() - forward * steer_angles[i].sin();
        let wheel_offset_world = right * loc.x + forward * (-loc.z);
        let point_velocity = state.velocity
            + Vec3::new(state.yaw_rate * wheel_offset_world.z, 0.0, -state.yaw_rate * wheel_offset_world.x);
        let vx = point_velocity.dot(wheel_forward);
        let vy = point_velocity.dot(wheel_right);
        let slip_angle = if vx.abs() > 0.25 { (vy / vx.abs()).atan() } else { 0.0 };
        let circumferential = wheel.omega * WHEEL_RADIUS_M;
        let slip_ratio = (circumferential - vx) / circumferential.abs().max(vx.abs()).max(1.0);
        wheel.slip_angle = slip_angle;
        wheel.slip_ratio = slip_ratio;

        let mut fx = TIRE_LONGITUDINAL_STIFFNESS * slip_ratio;
        let max_force = mu * normal;
        fx = fx.clamp(-max_force, max_force);
        let mut fy = fiala_lateral_force(slip_angle, normal, mu);
        // Friction circle enforces combined braking/traction and cornering.
        let utilization = ((fx / max_force.max(1.0)).powi(2)
            + (fy / max_force.max(1.0)).powi(2)).sqrt();
        if utilization > 1.0 {
            fx /= utilization;
            fy /= utilization;
        }
        wheel.longitudinal_force = fx;
        wheel.lateral_force = fy;

        let force_world = wheel_forward * fx + wheel_right * fy;
        total_force_world += force_world;
        let force_right = force_world.dot(right);
        let force_forward = force_world.dot(forward);
        yaw_moment += loc.z * force_right + loc.x * force_forward;
        pitch_moment_from_traction += CG_HEIGHT_M * force_forward;
        roll_moment_from_cornering += CG_HEIGHT_M * force_right;

        let drive_torque = if loc.front {
            engine_force * throttle * lsd_split[i] * WHEEL_RADIUS_M
        } else { 0.0 };
        let brake_torque = input.brake.clamp(0.0, 1.0) * 1_450.0;
        let brake_sign = wheel.omega.signum();
        let angular_accel = (drive_torque - fx * WHEEL_RADIUS_M - brake_torque * brake_sign)
            / WHEEL_INERTIA;
        wheel.omega += angular_accel * dt;
        wheel.rotation_angle += wheel.omega * dt;
        if wheel.omega.abs() < 0.5 && input.brake > 0.05 { wheel.omega = 0.0; }

        total_normal += normal;
        vertical_moment_pitch += -loc.z * normal;
        vertical_moment_roll += loc.x * normal;
    }

    // Longitudinal aero drag and rolling resistance act opposite the direction of travel.
    if speed_abs > 0.01 {
        total_force_world += state.velocity.normalize()
            * (-0.5 * AIR_DENSITY * DRAG_AREA * speed_abs * speed_abs
                - ROLLING_COEFFICIENT * total_normal);
    }
    let accel = total_force_world / MASS_KG;
    state.velocity += accel * dt;
    state.longitudinal_accel = accel.dot(forward);
    state.lateral_accel = accel.dot(right);
    state.yaw_rate += (yaw_moment / YAW_INERTIA - state.yaw_rate * 0.12) * dt;
    state.yaw += state.yaw_rate * dt;

    // Four independent spring/damper forces drive heave, pitch and roll.
    state.heave_rate += (total_normal / MASS_KG - 9.81) * dt;
    state.heave += state.heave_rate * dt;
    state.pitch_rate += ((vertical_moment_pitch + pitch_moment_from_traction) / PITCH_INERTIA
        - state.pitch * 5.0 - state.pitch_rate * 2.2) * dt;
    state.pitch += state.pitch_rate * dt;
    state.roll_rate += ((vertical_moment_roll + roll_moment_from_cornering) / ROLL_INERTIA
        - state.roll * 8.0 - state.roll_rate * 2.8) * dt;
    state.roll += state.roll_rate * dt;

    // Avoid numerical runaway while preserving genuine loss of grip.
    state.velocity = state.velocity.clamp_length_max(90.0);
    state.yaw_rate = state.yaw_rate.clamp(-5.0, 5.0);
    state.heave = state.heave.clamp(-0.25, 0.25);
    state.pitch = state.pitch.clamp(-0.30, 0.30);
    state.roll = state.roll.clamp(-0.35, 0.35);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn static_suspension_loads_sum_to_vehicle_weight() {
        let front = FRONT_SPRING_N_M * (MASS_KG * 9.81 * FRONT_WEIGHT * 0.5 / FRONT_SPRING_N_M);
        let rear = REAR_SPRING_N_M * (MASS_KG * 9.81 * (1.0 - FRONT_WEIGHT) * 0.5 / REAR_SPRING_N_M);
        let sum = front * 2.0 + rear * 2.0;
        assert!((sum - MASS_KG * 9.81).abs() < 0.1);
    }

    #[test]
    fn static_axle_loads_balance_about_estimated_center_of_gravity() {
        let front_per_wheel = MASS_KG * 9.81 * FRONT_WEIGHT * 0.5;
        let rear_per_wheel = MASS_KG * 9.81 * (1.0 - FRONT_WEIGHT) * 0.5;
        let pitch_moment = 2.0 * WHEEL_LOCATIONS[0].z * front_per_wheel
            + 2.0 * WHEEL_LOCATIONS[2].z * rear_per_wheel;
        assert!(pitch_moment.abs() < 0.1, "static pitch moment was {pitch_moment}");
        assert!((WHEEL_LOCATIONS[2].z - WHEEL_LOCATIONS[0].z - WHEELBASE_M).abs() < 0.001);
    }

    #[test]
    fn tire_force_never_exceeds_friction_limit() {
        let load = MASS_KG * 9.81 / 4.0;
        let force = fiala_lateral_force(1.2, load, TIRE_MU_DRY);
        assert!(force.abs() <= TIRE_MU_DRY * load + 0.1);
    }

    #[test]
    fn engine_map_contains_factory_peak_torque_anchor() {
        assert!((engine_torque(7_500.0) - 160.0).abs() < 0.01);
    }

    #[test]
    fn no_input_does_not_create_large_vehicle_speed() {
        let mut state = VehicleState::default();
        for _ in 0..6_000 {
            step(&mut state, DriverInput::default(), [0.0; 4], 1.0 / 1_000.0);
        }
        assert!(state.velocity.length() < 0.5);
    }

    #[test]
    fn throttle_accelerates_and_turns_wheels() {
        let mut state = VehicleState::default();
        for _ in 0..2_000 {
            step(&mut state, DriverInput { throttle: 1.0, brake: 0.0, steering: 0.0 }, [0.0; 4], 1.0 / 1_000.0);
        }
        assert!(state.velocity.length() > 2.0);
        assert!(state.wheels[0].rotation_angle.abs() > 1.0);
        assert!(state.wheels[1].rotation_angle.abs() > 1.0);
    }

    #[test]
    fn helical_lsd_biases_torque_away_from_faster_front_wheel() {
        let equal = helical_lsd_split(10.0, 10.0);
        assert!((equal[0] - 0.5).abs() < 0.001);
        let left_spinning = helical_lsd_split(30.0, 5.0);
        assert!(left_spinning[0] < left_spinning[1]);
        assert!((left_spinning[0] + left_spinning[1] - 1.0).abs() < 0.001);
        assert!(left_spinning[0] >= 1.0 / (HELICAL_LSD_TBR_ESTIMATE + 1.0));
    }

    #[test]
    fn steering_moves_front_wheels_independently() {
        let mut state = VehicleState::default();
        step(&mut state, DriverInput { throttle: 0.0, brake: 0.0, steering: 1.0 }, [0.0; 4], 1.0 / 1_000.0);
        assert!(state.wheels[0].steer_angle.abs() > 0.0);
        assert!(state.wheels[1].steer_angle.abs() > 0.0);
        assert_eq!(state.wheels[2].steer_angle, 0.0);
        assert_eq!(state.wheels[3].steer_angle, 0.0);
    }
}
