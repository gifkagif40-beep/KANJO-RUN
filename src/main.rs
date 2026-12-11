use bevy::prelude::*;

#[derive(Component)]
struct PlayerCar;

#[derive(Component, Default)]
struct VehicleMotion { speed: f32 }

#[derive(Component)]
struct FollowCamera;

const HONDA_MODEL: &str = "honda-civic-ek9.glb";

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "KANJO RUN — Honda Civic EK9".into(),
                resolution: (1600, 900).into(),
                ..default()
            }),
            ..default()
        }))
        .add_systems(Startup, setup)
        .add_systems(Update, (drive_car, follow_camera))
        .run();
}

fn setup(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let asphalt = materials.add(Color::srgb(0.105, 0.115, 0.13));
    let line = materials.add(Color::srgb(0.88, 0.89, 0.86));
    let forest = materials.add(Color::srgb(0.075, 0.19, 0.105));
    let trunk = materials.add(Color::srgb(0.19, 0.12, 0.075));
    let rail_mat = materials.add(Color::srgb(0.58, 0.62, 0.64));
    let ground = materials.add(Color::srgb(0.105, 0.16, 0.105));

    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(1800.0, 1800.0))),
        MeshMaterial3d(ground),
        Transform::from_xyz(0.0, -2.0, -600.0),
    ));

    // Procedural winding touge test road with guardrails and roadside forest.
    let road_mesh = meshes.add(Cuboid::new(9.0, 0.22, 7.25));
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

    // Load the real supplied Honda Civic EK9 model, not a procedural car proxy.
    // The converted GLB retains the mesh hierarchy and four wheel-centre nodes.
    let honda_scene: Handle<WorldAsset> = asset_server.load(
        GltfAssetLabel::Scene(0).from_asset(HONDA_MODEL),
    );
    commands.spawn((
        PlayerCar,
        VehicleMotion::default(),
        Transform::from_xyz(0.0, 0.24, -3.2),
        WorldAssetRoot(honda_scene),
    ));

    commands.spawn((
        DirectionalLight {
            illuminance: 18_000.0,
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_xyz(-80.0, 140.0, 60.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    commands.spawn((
        Camera3d::default(),
        FollowCamera,
        Transform::from_xyz(0.0, 3.8, 7.5)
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

fn drive_car(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mut car: Query<(&mut Transform, &mut VehicleMotion), With<PlayerCar>>,
) {
    let Ok((mut transform, mut motion)) = car.single_mut() else { return; };
    let dt = time.delta_secs().min(0.05);

    let mut throttle = 0.0;
    if keys.pressed(KeyCode::KeyW) || keys.pressed(KeyCode::ArrowUp) { throttle += 1.0; }
    if keys.pressed(KeyCode::KeyS) || keys.pressed(KeyCode::ArrowDown) { throttle -= 1.0; }

    let mut steering = 0.0;
    if keys.pressed(KeyCode::KeyA) || keys.pressed(KeyCode::ArrowLeft) { steering += 1.0; }
    if keys.pressed(KeyCode::KeyD) || keys.pressed(KeyCode::ArrowRight) { steering -= 1.0; }

    motion.speed = (motion.speed + throttle * 15.0 * dt).clamp(-8.0, 48.0);
    let drag = if throttle.abs() < 0.01 { 0.30 } else { 0.055 };
    motion.speed *= 1.0 - drag * dt;

    let speed_factor = (motion.speed / 14.0).clamp(-1.0, 1.0);
    transform.rotate_y(steering * speed_factor * 1.35 * dt);
    let forward = transform.forward();
    transform.translation += forward * motion.speed * dt;
}

fn follow_camera(
    time: Res<Time>,
    car: Query<&Transform, (With<PlayerCar>, Without<FollowCamera>)>,
    mut camera: Query<&mut Transform, (With<FollowCamera>, Without<PlayerCar>)>,
) {
    let (Ok(car), Ok(mut camera)) = (car.single(), camera.single_mut()) else { return; };
    let target = car.translation + car.rotation * Vec3::new(0.0, 3.6, 8.5);
    let smooth = 1.0 - (-time.delta_secs() * 5.5).exp();
    camera.translation = camera.translation.lerp(target, smooth);
    camera.look_at(car.translation + Vec3::new(0.0, 0.85, 0.0), Vec3::Y);
}
