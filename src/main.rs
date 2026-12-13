use bevy::prelude::*;

#[derive(Component)]
struct PlayerCar;

#[derive(Component)]
struct FollowCamera;

#[derive(Component)]
struct LoadingScreen;
#[derive(Component)]
struct LoadingBar;
#[derive(Resource)]
struct HondaAssetLoading(Handle<WorldAsset>);

#[derive(Component)]
struct VehicleMotion {
    speed: f32,
    vertical_speed: f32,
    steering_angle: f32,
    wheel_spin: f32,
    suspension_pitch: f32,
    suspension_roll: f32,
}

impl Default for VehicleMotion {
    fn default() -> Self {
        Self {
            speed: 0.0,
            vertical_speed: 0.0,
            steering_angle: 0.0,
            wheel_spin: 0.0,
            suspension_pitch: 0.0,
            suspension_roll: 0.0,
        }
    }
}

#[derive(Component)]
struct WheelVisual {
    base_rotation: Quat,
    front: bool,
}

const HONDA_MODEL: &str = "honda-civic-ek9.glb";
const ROAD_HALF_WIDTH: f32 = 4.5;
const ROAD_THICKNESS: f32 = 0.22;
const CAR_WHEELBASE: f32 = 2.62;
const WHEEL_X: f32 = 0.74;
const WHEEL_Z: f32 = 1.31;
const MODEL_BOTTOM: f32 = -0.1264;

fn main() {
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
    let road_mesh = meshes.add(Cuboid::new(9.0, ROAD_THICKNESS, 7.25));
    let edge_mesh = meshes.add(Cuboid::new(0.12, 0.025, 7.25));
    let rail_mesh = meshes.add(Cuboid::new(0.16, 0.18, 7.0));
    let post_mesh = meshes.add(Cuboid::new(0.13, 0.85, 0.13));
    let trunk_mesh = meshes.add(Cuboid::new(0.42, 2.8, 0.42));
    let canopy_mesh = meshes.add(Cuboid::new(2.7, 3.4, 2.7));

    let mut previous = track_point(0);
    for i in 0..190 {
        let next = track_point(i + 1);
        let delta = next - previous;
        let length = delta.length();
        let mid = (previous + next) * 0.5;
        let yaw = (-delta.x).atan2(-delta.z);
        let rotation = Quat::from_rotation_y(yaw);

        commands.spawn((
            Mesh3d(road_mesh.clone()),
            MeshMaterial3d(asphalt.clone()),
            Transform::from_xyz(mid.x, mid.y, mid.z)
                .with_rotation(rotation)
                .with_scale(Vec3::new(1.0, 1.0, length / 7.25)),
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
                    .with_scale(Vec3::new(1.0, 1.0, length / 7.25)),
            ));

            if i % 2 == 0 {
                let rail_pos = mid + side_offset * 5.0 + Vec3::Y * 0.72;
                commands.spawn((
                    Mesh3d(rail_mesh.clone()),
                    MeshMaterial3d(rail_mat.clone()),
                    Transform::from_translation(rail_pos)
                        .with_rotation(rotation)
                        .with_scale(Vec3::new(1.0, 1.0, length / 7.0)),
                ));
                let post_pos = mid + side_offset * 5.0 + Vec3::Y * 0.22;
                commands.spawn((
                    Mesh3d(post_mesh.clone()),
                    MeshMaterial3d(rail_mat.clone()),
                    Transform::from_translation(post_pos),
                ));
            }

            if i % 3 == 0 {
                let tree_pos = mid + side_offset * (10.0 + ((i * 13) % 8) as f32);
                commands.spawn((
                    Mesh3d(trunk_mesh.clone()),
                    MeshMaterial3d(trunk.clone()),
                    Transform::from_translation(tree_pos + Vec3::Y * 1.4),
                ));
                commands.spawn((
                    Mesh3d(canopy_mesh.clone()),
                    MeshMaterial3d(forest.clone()),
                    Transform::from_translation(tree_pos + Vec3::Y * 4.0),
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
    let t = i as f32 * 0.055;
    let z = -(i as f32) * 7.0;
    let x = (t * 0.92).sin() * 25.0 + (t * 0.31).sin() * 13.0;
    let y = 0.025 * i as f32 + (t * 0.72).sin() * 2.2;
    Vec3::new(x, y, z)
}

// Returns the top of the nearest road segment and its local tangent.
fn road_sample(position: Vec3) -> (f32, Vec3, f32) {
    let mut best_distance = f32::MAX;
    let mut best_height = 0.11;
    let mut best_tangent = Vec3::NEG_Z;
    let mut best_lateral = 0.0;

    for i in 0..190 {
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
        let n = name.as_str();
        let is_wheel_part = ["_LF_", "_RF_", "_LR_", "_RR_"]
            .iter()
            .any(|suffix| n.contains(suffix));
        if is_wheel_part {
            commands.entity(entity).insert(WheelVisual {
                base_rotation: transform.rotation,
                front: n.contains("_LF_") || n.contains("_RF_"),
            });
        }
    }
}

fn drive_car(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mut car: Query<(&mut Transform, &mut VehicleMotion), With<PlayerCar>>,
) {
    let Ok((mut transform, mut motion)) = car.single_mut() else { return; };
    let dt = time.delta_secs().min(0.033);

    let throttle = (keys.pressed(KeyCode::KeyW) || keys.pressed(KeyCode::ArrowUp)) as i32 as f32
        - (keys.pressed(KeyCode::KeyS) || keys.pressed(KeyCode::ArrowDown)) as i32 as f32;
    let steer_input = (keys.pressed(KeyCode::KeyA) || keys.pressed(KeyCode::ArrowLeft)) as i32 as f32
        - (keys.pressed(KeyCode::KeyD) || keys.pressed(KeyCode::ArrowRight)) as i32 as f32;

    // Engine, braking and rolling resistance.
    let acceleration = if throttle < -0.5 && motion.speed > 1.0 {
        -27.0
    } else {
        throttle * 10.5
    };
    motion.speed += acceleration * dt;
    if throttle.abs() < 0.01 {
        motion.speed *= 1.0 - 0.42 * dt;
    }
    motion.speed = motion.speed.clamp(-7.0, 52.0);

    let steer_target = steer_input * 0.52;
    motion.steering_angle += (steer_target - motion.steering_angle) * (dt * 8.0).min(1.0);

    // Bicycle-model yaw rate with a speed-sensitive steering response.
    let yaw_rate = (motion.speed / CAR_WHEELBASE) * motion.steering_angle.tan();
    transform.rotate_y(yaw_rate * dt);

    let forward = transform.forward();
    let right = transform.right();
    transform.translation += forward * motion.speed * dt;

    // Keep the car on the actual generated road profile using four wheel contact samples.
    // Spring/damper response gives visible body movement instead of allowing the chassis to fall.
    let mut heights = [0.0_f32; 4];
    let offsets = [
        Vec3::new(-WHEEL_X, 0.0, -WHEEL_Z),
        Vec3::new(WHEEL_X, 0.0, -WHEEL_Z),
        Vec3::new(-WHEEL_X, 0.0, WHEEL_Z),
        Vec3::new(WHEEL_X, 0.0, WHEEL_Z),
    ];
    let mut lateral = 0.0;
    for (idx, offset) in offsets.iter().enumerate() {
        let wheel_world = transform.translation + transform.rotation * *offset;
        let (height, _, side) = road_sample(wheel_world);
        heights[idx] = height;
        lateral += side;
    }
    let average_road = heights.iter().sum::<f32>() * 0.25;
    let target_y = average_road - MODEL_BOTTOM + 0.012;
    let spring_accel = (target_y - transform.translation.y) * 48.0
        - motion.vertical_speed * 13.0;
    motion.vertical_speed += spring_accel * dt;
    transform.translation.y += motion.vertical_speed * dt;

    // Pitch and roll react to slope and cornering, with damping.
    let front_height = (heights[0] + heights[1]) * 0.5;
    let rear_height = (heights[2] + heights[3]) * 0.5;
    let target_pitch = ((front_height - rear_height) / CAR_WHEELBASE).atan() * 0.75;
    let corner_force = (motion.speed * yaw_rate / 9.81).clamp(-0.65, 0.65);
    let target_roll = -corner_force * 0.12;
    motion.suspension_pitch += (target_pitch - motion.suspension_pitch) * (dt * 5.0).min(1.0);
    motion.suspension_roll += (target_roll - motion.suspension_roll) * (dt * 6.0).min(1.0);

    let yaw = transform.rotation.to_euler(EulerRot::YXZ).0;
    transform.rotation = Quat::from_euler(
        EulerRot::YXZ,
        yaw,
        motion.suspension_pitch,
        motion.suspension_roll,
    );

    // Softly pull the car toward the road centre if it drifts beyond the usable surface.
    let (_, tangent, _) = road_sample(transform.translation);
    let road_right = Vec3::new(-tangent.z, 0.0, tangent.x);
    let (_, _, side_offset) = road_sample(transform.translation);
    if side_offset.abs() > ROAD_HALF_WIDTH - 1.15 {
        let correction = (side_offset.abs() - (ROAD_HALF_WIDTH - 1.15)).min(1.5);
        transform.translation -= road_right * side_offset.signum() * correction * dt * 2.0;
        motion.speed *= 1.0 - 0.65 * dt;
    }

    motion.wheel_spin += motion.speed * dt / 0.31;
    let _ = right;
}

fn animate_wheels(
    car: Query<&VehicleMotion, With<PlayerCar>>,
    mut wheels: Query<(&WheelVisual, &mut Transform)>,
) {
    let Ok(motion) = car.single() else { return; };
    for (wheel, mut transform) in &mut wheels {
        let steer = if wheel.front { motion.steering_angle } else { 0.0 };
        transform.rotation = wheel.base_rotation
            * Quat::from_rotation_y(steer)
            * Quat::from_rotation_x(motion.wheel_spin);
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
            TextFont { font_size: 58.0, ..default() },
            TextColor(Color::srgb(0.92, 0.95, 1.0)),
        ));
        root.spawn((
            Text::new("HONDA CIVIC EK9  /  TOUGE PROJECT"),
            TextFont { font_size: 15.0, ..default() },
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
            Text::new("LOADING ASSETS  •  PLEASE WAIT"),
            TextFont { font_size: 12.0, ..default() },
            TextColor(Color::srgb(0.55, 0.61, 0.70)),
        ));
    });
}

fn update_loading_screen(
    time: Res<Time>,
    asset_server: Res<AssetServer>,
    loading: Res<HondaAssetLoading>,
    mut commands: Commands,
    screen: Query<Entity, With<LoadingScreen>>,
    mut bars: Query<&mut Node, With<LoadingBar>>,
) {
    if asset_server.is_loaded_with_dependencies(loading.0.id()) {
        for entity in &screen { commands.entity(entity).despawn(); }
        return;
    }
    let phase = (time.elapsed_secs() * 0.72).sin() * 0.5 + 0.5;
    for mut node in &mut bars { node.width = Val::Percent(24.0 + phase * 54.0); }
}

// Loading screen build trigger.
