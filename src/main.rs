use bevy::prelude::*;
mod vehicle;
use std::fs::{self, File};
use std::io::{BufWriter, Write};

#[derive(Component)]
struct PlayerCar;

#[derive(Component)]
struct FollowCamera;

#[derive(Component)]
struct LoadingScreen;
#[derive(Component)]
struct LoadingBar;
#[derive(Component)]
struct LoadingStatus;
#[derive(Resource)]
struct HondaAssetLoading(Handle<WorldAsset>);

#[derive(Component, Default)]
struct VehicleMotion {
    state: vehicle::VehicleState,
}

#[derive(Resource)]
struct TelemetryLog {
    writer: Option<BufWriter<File>>,
    accumulator: f32,
    frame: u64,
}

impl Default for TelemetryLog {
    fn default() -> Self {
        let writer = (|| {
            fs::create_dir_all("telemetry").ok()?;
            let file = File::create("telemetry/ek9_telemetry.csv").ok()?;
            let mut writer = BufWriter::new(file);
            writeln!(writer, "time_s,frame,speed_mps,vx_mps,vy_mps,yaw_rad,yaw_rate_rps,ax_mps2,ay_mps2,steer_rad,gear,engine_rpm,engine_torque_nm,fl_omega,fr_omega,rl_omega,rr_omega,fl_slip_ratio,fr_slip_ratio,rl_slip_ratio,rr_slip_ratio,fl_slip_angle,fr_slip_angle,rl_slip_angle,rr_slip_angle,fl_normal_n,fr_normal_n,rl_normal_n,rr_normal_n,fl_suspension_m,fr_suspension_m,rl_suspension_m,rr_suspension_m") .ok()?;
            Some(writer)
        })();
        Self { writer, accumulator: 0.0, frame: 0 }
    }
}

#[derive(Component)]
struct WheelVisual {
    base_rotation: Quat,
    wheel_index: usize,
}

const HONDA_MODEL: &str = "honda-civic-ek9.glb";
const ROAD_HALF_WIDTH: f32 = 4.5;
const ROAD_THICKNESS: f32 = 0.22;
const TRACK_SEGMENTS: usize = 950;
const TRACK_STEP_M: f32 = 1.4;
const CAR_WHEELBASE: f32 = 2.62;
const WHEEL_X: f32 = 0.74;
const MODEL_BOTTOM: f32 = -0.1264;

fn main() {
    // Resolve all relative game assets from the installed executable directory,
    // not from the process working directory chosen by Windows/the launcher.
    if let Ok(executable) = std::env::current_exe() {
        if let Some(game_dir) = executable.parent() {
            if let Err(error) = std::env::set_current_dir(game_dir) {
                eprintln!("KANJO RUN: could not set game directory: {error}");
            }
        }
    }

    App::new()
        .insert_resource(GlobalAmbientLight {
            color: Color::srgb(0.82, 0.88, 1.0),
            brightness: 420.0,
            ..default()
        })
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "KANJO RUN — Honda Civic EK9".into(),
                resolution: (1600, 900).into(),
                ..default()
            }),
            ..default()
        }))
        .init_resource::<TelemetryLog>()
        .add_systems(Startup, setup)
        .add_systems(Update, (
            update_loading_screen,
            discover_wheel_nodes,
            drive_car,
            animate_wheels,
            follow_camera,
        ).chain())
        .run();
}

fn setup(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let asphalt = materials.add(Color::srgb(0.105, 0.115, 0.13));
    let line = materials.add(Color::srgb(0.92, 0.93, 0.90));
    let forest = materials.add(Color::srgb(0.075, 0.19, 0.105));
    let trunk = materials.add(Color::srgb(0.19, 0.12, 0.075));
    let rail_mat = materials.add(Color::srgb(0.68, 0.72, 0.74));
    let ground = materials.add(Color::srgb(0.105, 0.16, 0.105));

    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(1800.0, 1800.0))),
        MeshMaterial3d(ground),
        Transform::from_xyz(0.0, -2.0, -600.0),
    ));

    // Road segments are 0.22 m thick; the physical contact surface is their top face.
    let road_mesh = meshes.add(Cuboid::new(9.0, ROAD_THICKNESS, 1.0));
    let edge_mesh = meshes.add(Cuboid::new(0.12, 0.025, 1.0));
    let rail_mesh = meshes.add(Cuboid::new(0.14, 0.34, 1.0));
    let post_mesh = meshes.add(Cuboid::new(0.14, 0.95, 0.14));
    let trunk_mesh = meshes.add(Cylinder::new(0.16, 2.8));
    let canopy_mesh = meshes.add(Sphere::new(2.0).mesh().uv(16, 12));

    let mut previous = track_point(0);
    for i in 0..TRACK_SEGMENTS {
        let next = track_point(i + 1);
        let delta = next - previous;
        let length = delta.length();
        let mid = (previous + next) * 0.5;
        // Follow the full 3D tangent instead of yaw-only blocks.
        let rotation = Quat::from_rotation_arc(Vec3::NEG_Z, delta.normalize_or_zero());

        commands.spawn((
            Mesh3d(road_mesh.clone()),
            MeshMaterial3d(asphalt.clone()),
            Transform::from_xyz(mid.x, mid.y, mid.z)
                .with_rotation(rotation)
                .with_scale(Vec3::new(1.0, 1.0, length)),
        ));

        for side in [-1.0_f32, 1.0] {
            let right = rotation * Vec3::X;
            let side_offset = Vec3::new(right.x, 0.0, right.z) * side;
            let edge_pos = mid + side_offset * 4.35 + Vec3::Y * 0.13;
            commands.spawn((
                Mesh3d(edge_mesh.clone()),
                MeshMaterial3d(line.clone()),
                Transform::from_translation(edge_pos)
                    .with_rotation(rotation)
                    .with_scale(Vec3::new(1.0, 1.0, length + 0.08)),
            ));

            if i % 1 == 0 {
                let rail_pos = mid + side_offset * 5.0 + Vec3::Y * 0.92;
                commands.spawn((
                    Mesh3d(rail_mesh.clone()),
                    MeshMaterial3d(rail_mat.clone()),
                    Transform::from_translation(rail_pos)
                        .with_rotation(rotation)
                        .with_scale(Vec3::new(1.0, 1.0, length + 0.12)),
                ));
                if i % 4 == 0 {
                    let post_pos = mid + side_offset * 5.0 + Vec3::Y * 0.38;
                    commands.spawn((
                        Mesh3d(post_mesh.clone()),
                        MeshMaterial3d(rail_mat.clone()),
                        Transform::from_translation(post_pos).with_rotation(rotation),
                    ));
                }
            }

            if i % 9 == 0 {
                let tree_pos = mid + side_offset * (13.0 + ((i * 13) % 10) as f32);
                commands.spawn((
                    Mesh3d(trunk_mesh.clone()),
                    MeshMaterial3d(trunk.clone()),
                    Transform::from_translation(tree_pos + Vec3::Y * 1.4),
                ));
                commands.spawn((
                    Mesh3d(canopy_mesh.clone()),
                    MeshMaterial3d(forest.clone()),
                    Transform::from_translation(tree_pos + Vec3::Y * 4.2),
                ));
            }
        }
        previous = next;
    }

    // The source GLB has separate named wheel/rim/brake nodes at the four real wheel hubs.
    let honda_scene: Handle<WorldAsset> =
        asset_server.load(GltfAssetLabel::Scene(0).from_asset(HONDA_MODEL));
    commands.insert_resource(HondaAssetLoading(honda_scene.clone()));
    spawn_loading_screen(&mut commands);
    commands.spawn((
        PlayerCar,
        VehicleMotion::default(),
        Transform::from_xyz(0.0, 0.0, -3.2),
        WorldAssetRoot(honda_scene),
    ));

    commands.spawn((
        DirectionalLight {
            illuminance: 24_000.0,
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_xyz(-80.0, 140.0, 60.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    commands.spawn((
        Camera3d::default(),
        FollowCamera,
        Transform::from_xyz(0.0, 3.5, 7.5)
            .looking_at(Vec3::new(0.0, 0.8, -3.2), Vec3::Y),
    ));
}

fn track_point(i: usize) -> Vec3 {
    // Dense 1.4 m samples form a continuous winding mountain pass.
    let distance = i as f32 * TRACK_STEP_M;
    let t = distance / 95.0;
    let z = -distance;
    let x = (t * 0.92).sin() * 25.0
        + (t * 0.31).sin() * 13.0
        + (t * 1.73).sin() * 3.8;
    let y = distance * 0.0036
        + (t * 0.72).sin() * 2.2
        + (t * 1.31).sin() * 0.45;
    Vec3::new(x, y, z)
}

// Returns the top of the nearest road segment and its local tangent.
fn road_sample(position: Vec3) -> (f32, Vec3, f32) {
    let mut best_distance = f32::MAX;
    let mut best_height = 0.11;
    let mut best_tangent = Vec3::NEG_Z;
    let mut best_lateral = 0.0;

    // Search near the current longitudinal station; the old fixed 190-step
    // loop sampled only the first 266 m of the 1.33 km course.
    let estimate = ((-position.z / TRACK_STEP_M).round() as isize)
        .clamp(0, TRACK_SEGMENTS as isize - 1) as usize;
    let start = estimate.saturating_sub(12);
    let end = (estimate + 13).min(TRACK_SEGMENTS);
    for i in start..end {
        let a = track_point(i);
        let b = track_point(i + 1);
        let ab = b - a;
        let denom = ab.x * ab.x + ab.z * ab.z;
        let t = (((position.x - a.x) * ab.x + (position.z - a.z) * ab.z)
            / denom.max(0.0001)).clamp(0.0, 1.0);
        let closest = a + ab * t;
        let dx = position.x - closest.x;
        let dz = position.z - closest.z;
        let distance = dx * dx + dz * dz;
        if distance < best_distance {
            best_distance = distance;
            best_height = closest.y + ROAD_THICKNESS * 0.5;
            best_tangent = ab.normalize_or_zero();
            let right = Vec3::new(-best_tangent.z, 0.0, best_tangent.x);
            best_lateral = (position - closest).dot(right);
        }
    }
    (best_height, best_tangent, best_lateral)
}

fn discover_wheel_nodes(
    mut commands: Commands,
    query: Query<(Entity, &Name, &Transform), Without<WheelVisual>>,
) {
    for (entity, name, transform) in &query {
        let n = name.as_str().to_ascii_uppercase();
        let compact: String = n.chars().filter(|ch| ch.is_ascii_alphanumeric()).collect();
        let tokens: Vec<&str> = n.split(|ch: char| !ch.is_ascii_alphanumeric())
            .filter(|part| !part.is_empty()).collect();
        let is_wheel_part = ["WHEEL", "TIRE", "TYRE", "RIM", "HUB"]
            .iter().any(|part| compact.contains(part));
        let has_position = |short: &str, long_a: &str, long_b: &str| {
            tokens.iter().any(|token| *token == short)
                || compact.contains(long_a) || compact.contains(long_b)
        };
        let wheel_index = if is_wheel_part && has_position("FL", "FRONTLEFT", "LEFTFRONT") { Some(0) }
            else if is_wheel_part && has_position("FR", "FRONTRIGHT", "RIGHTFRONT") { Some(1) }
            else if is_wheel_part && has_position("RL", "REARLEFT", "LEFTREAR") { Some(2) }
            else if is_wheel_part && has_position("RR", "REARRIGHT", "RIGHTREAR") { Some(3) }
            else { None };
        if let Some(wheel_index) = wheel_index {
            commands.entity(entity).insert(WheelVisual {
                base_rotation: transform.rotation,
                wheel_index,
            });
        }
    }
}

fn drive_car(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mut log: ResMut<TelemetryLog>,
    mut car: Query<(&mut Transform, &mut VehicleMotion), With<PlayerCar>>,
) {
    let Ok((mut transform, mut motion)) = car.single_mut() else { return; };
    let frame_dt = time.delta_secs().min(0.05);
    if frame_dt <= 0.0 { return; }

    let throttle = (keys.pressed(KeyCode::KeyW) || keys.pressed(KeyCode::ArrowUp)) as u8 as f32;
    let brake = (keys.pressed(KeyCode::KeyS) || keys.pressed(KeyCode::ArrowDown)) as u8 as f32;
    let steer = (keys.pressed(KeyCode::KeyD) || keys.pressed(KeyCode::ArrowRight)) as i8 as f32
        - (keys.pressed(KeyCode::KeyA) || keys.pressed(KeyCode::ArrowLeft)) as i8 as f32;

    let steps = (frame_dt * 1_000.0).ceil().max(1.0) as usize;
    let dt = frame_dt / steps as f32;
    let frame_start_time = time.elapsed_secs() - frame_dt;
    for step_index in 0..steps {
        let yaw = motion.state.yaw;
        let rotation = Quat::from_rotation_y(yaw);
        // Match the physics model's CG-relative axle positions.
        // Front axle is 1.048 m ahead of the estimated CG; rear axle is
        // 1.572 m behind it, preserving the 2.620 m wheelbase and 60/40 balance.
        let offsets = [
            Vec3::new(-WHEEL_X, 0.0, -1.048),
            Vec3::new(WHEEL_X, 0.0, -1.048),
            Vec3::new(-WHEEL_X, 0.0, 1.572),
            Vec3::new(WHEEL_X, 0.0, 1.572),
        ];
        let mut heights = [0.0_f32; 4];
        for i in 0..4 {
            let contact = transform.translation + rotation * offsets[i];
            let (height, _, lateral) = road_sample(contact);
            heights[i] = if lateral.abs() <= ROAD_HALF_WIDTH - 0.05 { height } else { f32::NAN };
        }
        vehicle::step(
            &mut motion.state,
            vehicle::DriverInput { throttle, brake, steering: steer },
            heights,
            dt,
        );
        transform.translation.x += motion.state.velocity.x * dt;
        transform.translation.z += motion.state.velocity.z * dt;

        // Guardrail response: constrain the chassis to the road corridor and
        // damp outward lateral velocity on impact.
        let (_barrier_height, tangent, lateral) = road_sample(transform.translation);
        let road_right = Vec3::new(-tangent.z, 0.0, tangent.x).normalize_or_zero();
        let safe_half_width = ROAD_HALF_WIDTH - 0.92;
        if lateral.abs() > safe_half_width {
            let side = lateral.signum();
            transform.translation -= road_right * (lateral - side * safe_half_width);
            let lateral_speed = motion.state.velocity.dot(road_right);
            if lateral_speed * side > 0.0 {
                motion.state.velocity -= road_right * lateral_speed * 1.12;
            }
        }
        let mut valid_height_sum = 0.0_f32;
        let mut valid_height_count = 0_u32;
        for height in heights {
            if height.is_finite() {
                valid_height_sum += height;
                valid_height_count += 1;
            }
        }
        let average_road = if valid_height_count == 0 {
            road_sample(transform.translation).0
        } else {
            valid_height_sum / valid_height_count as f32
        };
        transform.translation.y = average_road - MODEL_BOTTOM + motion.state.heave + 0.012;
        transform.rotation = Quat::from_euler(
            EulerRot::YXZ,
            motion.state.yaw,
            motion.state.pitch,
            motion.state.roll,
        );
        log.accumulator += dt;
        if log.accumulator >= 0.01 {
            log.accumulator -= 0.01;
            let sample_time = frame_start_time + dt * (step_index + 1) as f32;
            write_telemetry(&mut log, sample_time, &motion.state);
        }
    }
}

fn animate_wheels(
    car: Query<&VehicleMotion, With<PlayerCar>>,
    mut wheels: Query<(&WheelVisual, &mut Transform)>,
) {
    let Ok(motion) = car.single() else { return; };
    for (wheel, mut transform) in &mut wheels {
        let data = motion.state.wheels[wheel.wheel_index];
        transform.rotation = wheel.base_rotation
            * Quat::from_rotation_y(data.steer_angle)
            * Quat::from_rotation_x(data.rotation_angle);
    }
}

fn write_telemetry(log: &mut TelemetryLog, sample_time: f32, s: &vehicle::VehicleState) {
    log.frame += 1;
    let frame = log.frame;
    let speed = s.velocity.length();
    let vx = s.velocity.dot(Vec3::new(-s.yaw.sin(), 0.0, -s.yaw.cos()));
    let vy = s.velocity.dot(Vec3::new(s.yaw.cos(), 0.0, -s.yaw.sin()));
    let w = &s.wheels;
    if let Some(writer) = log.writer.as_mut() {
        let _ = writeln!(writer,
            "{:.4},{},{:.5},{:.5},{:.5},{:.6},{:.6},{:.5},{:.5},{:.6},{},{:.2},{:.2},{:.5},{:.5},{:.5},{:.5},{:.5},{:.5},{:.5},{:.5},{:.5},{:.5},{:.5},{:.5},{:.2},{:.2},{:.2},{:.2},{:.5},{:.5},{:.5},{:.5}",
            sample_time, frame, speed, vx, vy, s.yaw, s.yaw_rate,
            s.longitudinal_accel, s.lateral_accel, s.steering_angle, s.gear + 1,
            s.engine_rpm, s.engine_torque_nm,
            w[0].omega, w[1].omega, w[2].omega, w[3].omega,
            w[0].slip_ratio, w[1].slip_ratio, w[2].slip_ratio, w[3].slip_ratio,
            w[0].slip_angle, w[1].slip_angle, w[2].slip_angle, w[3].slip_angle,
            w[0].normal_load, w[1].normal_load, w[2].normal_load, w[3].normal_load,
            w[0].suspension_travel, w[1].suspension_travel, w[2].suspension_travel, w[3].suspension_travel,
        );
        let _ = writer.flush();
    }
}

fn follow_camera(
    time: Res<Time>,
    car: Query<&Transform, (With<PlayerCar>, Without<FollowCamera>)>,
    mut camera: Query<&mut Transform, (With<FollowCamera>, Without<PlayerCar>)>,
) {
    let (Ok(car), Ok(mut camera)) = (car.single(), camera.single_mut()) else { return; };
    let target = car.translation + car.rotation * Vec3::new(0.0, 3.4, 8.0);
    let smooth = 1.0 - (-time.delta_secs() * 5.5).exp();
    camera.translation = camera.translation.lerp(target, smooth);
    camera.look_at(car.translation + Vec3::new(0.0, 0.85, 0.0), Vec3::Y);
}

// suspension and wheel animation build trigger

// Rebuild after Bevy 0.20 lighting API correction.


fn spawn_loading_screen(commands: &mut Commands) {
    commands.spawn((
        LoadingScreen,
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(0.0), right: Val::Px(0.0),
            top: Val::Px(0.0), bottom: Val::Px(0.0),
            width: Val::Percent(100.0), height: Val::Percent(100.0),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            row_gap: Val::Px(18.0),
            ..default()
        },
        BackgroundColor(Color::srgb(0.012, 0.018, 0.032)),
        ZIndex(100),
    )).with_children(|root| {
        root.spawn((
            Text::new("KANJO RUN"),
            TextFont { font_size: bevy::text::FontSize::Px(58.0), ..default() },
            TextColor(Color::srgb(0.92, 0.95, 1.0)),
        ));
        root.spawn((
            Text::new("HONDA CIVIC EK9  /  TOUGE PROJECT"),
            TextFont { font_size: bevy::text::FontSize::Px(15.0), ..default() },
            TextColor(Color::srgb(0.35, 0.72, 0.95)),
        ));
        root.spawn((
            Node { width: Val::Px(380.0), height: Val::Px(3.0),
                margin: UiRect::top(Val::Px(20.0)), ..default() },
            BackgroundColor(Color::srgb(0.15, 0.19, 0.25)),
        )).with_children(|track| {
            track.spawn((
                LoadingBar,
                Node { width: Val::Percent(28.0), height: Val::Percent(100.0), ..default() },
                BackgroundColor(Color::srgb(0.22, 0.68, 0.96)),
            ));
        });
        root.spawn((
            LoadingStatus,
            Text::new("LOADING HONDA EK9  •  PLEASE WAIT"),
            TextFont { font_size: bevy::text::FontSize::Px(12.0), ..default() },
            TextColor(Color::srgb(0.55, 0.61, 0.70)),
        ));
    });
}

fn update_loading_screen(
    asset_server: Res<AssetServer>,
    loading: Res<HondaAssetLoading>,
    mut commands: Commands,
    screen: Query<Entity, With<LoadingScreen>>,
    mut bars: Query<&mut Node, With<LoadingBar>>,
    mut statuses: Query<&mut Text, With<LoadingStatus>>,
) {
    if asset_server.is_loaded_with_dependencies(loading.0.id()) {
        for entity in &screen { commands.entity(entity).despawn(); }
        return;
    }

    // Keep the indicator stable: it is intentionally indeterminate, not a fake
    // percentage that jumps back and forth while a large GLB is being parsed.
    for mut node in &mut bars {
        node.width = Val::Percent(28.0);
    }

    let Some((root_state, _, recursive_state)) = asset_server.get_load_states(loading.0.id()) else {
        return;
    };

    let failure = match root_state {
        bevy::asset::LoadState::Failed(error) => Some(format!("Honda model failed: {error}")),
        _ => match recursive_state {
            bevy::asset::RecursiveDependencyLoadState::Failed(error) => {
                Some(format!("Honda model dependency failed: {error}"))
            }
            _ => None,
        },
    };

    if let Some(message) = failure {
        eprintln!("KANJO RUN asset loading error: {message}");
        for mut status in &mut statuses {
            status.0 = format!("ASSET LOAD FAILED\\n{message}\\nCheck the assets folder and restart the game.");
        }
    }
}

// Loading screen build trigger.
