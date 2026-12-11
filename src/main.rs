use bevy::prelude::*;
use std::f32::consts::FRAC_PI_2;

#[derive(Component)]
struct PlayerCar;

#[derive(Component)]
struct FollowCamera;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "KANJO RUN — Irohazaka Prototype".into(),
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
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let asphalt = materials.add(Color::srgb(0.105, 0.115, 0.13));
    let white = materials.add(Color::srgb(0.88, 0.89, 0.86));
    let body = materials.add(Color::srgb(0.88, 0.89, 0.87));
    let glass = materials.add(Color::srgb(0.035, 0.075, 0.095));
    let tire = materials.add(Color::srgb(0.025, 0.027, 0.03));
    let rim = materials.add(Color::srgb(0.72, 0.57, 0.22));
    let forest = materials.add(Color::srgb(0.075, 0.19, 0.105));
    let trunk = materials.add(Color::srgb(0.19, 0.12, 0.075));
    let rail_mat = materials.add(Color::srgb(0.58, 0.62, 0.64));

    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(1800.0, 1800.0))),
        MeshMaterial3d(materials.add(Color::srgb(0.105, 0.16, 0.105))),
        Transform::from_xyz(0.0, -2.0, -600.0),
    ));

    // Procedural winding uphill road: 190 connected sections, roadside forest and guardrails.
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
                MeshMaterial3d(white.clone()),
                Transform::from_translation(edge_pos).with_rotation(rotation)
                    .with_scale(Vec3::new(1.0, 1.0, length / 7.25)),
            ));

            if i % 2 == 0 {
                let rail_pos = mid + side_offset * 5.0 + Vec3::Y * 0.72;
                commands.spawn((
                    Mesh3d(rail_mesh.clone()),
                    MeshMaterial3d(rail_mat.clone()),
                    Transform::from_translation(rail_pos).with_rotation(rotation)
                        .with_scale(Vec3::new(1.0, 1.0, length / 7.0)),
                ));
                let post_pos = mid + side_offset * 5.0 + Vec3::Y * 0.22;
                commands.spawn((
                    Mesh3d(post_mesh.clone()),
                    MeshMaterial3d(rail_mat.clone()),
                    Transform::from_translation(post_pos).with_rotation(rotation),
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

    // Temporary EK9-shaped hatchback greybox. The supplied KN5 asset still
    // needs conversion to glTF/GLB before the actual mod mesh can be loaded.
    let body_mesh = meshes.add(Cuboid::new(1.78, 0.62, 3.95));
    let cabin_mesh = meshes.add(Cuboid::new(1.48, 0.68, 1.95));
    let hood_mesh = meshes.add(Cuboid::new(1.68, 0.18, 1.05));
    let wheel_mesh = meshes.add(Cylinder::new(0.37, 0.22));
    let hub_mesh = meshes.add(Cylinder::new(0.20, 0.235));

    commands.spawn((
        PlayerCar,
        Transform::from_xyz(0.0, 0.58, 1.0),
        Visibility::default(),
    )).with_children(|car| {
        car.spawn((
            Mesh3d(body_mesh),
            MeshMaterial3d(body.clone()),
            Transform::from_xyz(0.0, 0.12, 0.0),
        ));
        car.spawn((
            Mesh3d(cabin_mesh),
            MeshMaterial3d(glass.clone()),
            Transform::from_xyz(0.0, 0.70, 0.05),
        ));
        car.spawn((
            Mesh3d(hood_mesh),
            MeshMaterial3d(body.clone()),
            Transform::from_xyz(0.0, 0.41, -1.63),
        ));
        for x in [-0.91_f32, 0.91] {
            for z in [-1.25_f32, 1.25] {
                car.spawn((
                    Mesh3d(wheel_mesh.clone()),
                    MeshMaterial3d(tire.clone()),
                    Transform::from_xyz(x, -0.16, z).with_rotation(Quat::from_rotation_z(FRAC_PI_2)),
                ));
                car.spawn((
                    Mesh3d(hub_mesh.clone()),
                    MeshMaterial3d(rim.clone()),
                    Transform::from_xyz(x * 1.01, -0.16, z).with_rotation(Quat::from_rotation_z(FRAC_PI_2)),
                ));
            }
        }
    });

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
        Transform::from_xyz(0.0, 5.0, 12.0).looking_at(Vec3::new(0.0, 0.9, 1.0), Vec3::Y),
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
    mut car: Query<&mut Transform, With<PlayerCar>>,
) {
    let Ok(mut transform) = car.single_mut() else { return; };
    let dt = time.delta_secs().min(0.05);
    let mut throttle = 0.0;
    if keys.pressed(KeyCode::KeyW) || keys.pressed(KeyCode::ArrowUp) { throttle += 1.0; }
    if keys.pressed(KeyCode::KeyS) || keys.pressed(KeyCode::ArrowDown) { throttle -= 1.0; }

    let mut steering = 0.0;
    if keys.pressed(KeyCode::KeyA) || keys.pressed(KeyCode::ArrowLeft) { steering += 1.0; }
    if keys.pressed(KeyCode::KeyD) || keys.pressed(KeyCode::ArrowRight) { steering -= 1.0; }

    transform.rotate_y(steering * dt * 1.45);
    transform.translation += transform.forward() * throttle * dt * 22.0;
}

fn follow_camera(
    time: Res<Time>,
    car: Query<&Transform, (With<PlayerCar>, Without<FollowCamera>)>,
    mut camera: Query<&mut Transform, (With<FollowCamera>, Without<PlayerCar>)>,
) {
    let (Ok(car), Ok(mut camera)) = (car.single(), camera.single_mut()) else { return; };
    // Smooth third-person chase camera, kept behind the car and aimed at its body.
    let target = car.translation + car.rotation * Vec3::new(0.0, 4.2, 10.5);
    let smooth = 1.0 - (-time.delta_secs() * 5.5).exp();
    camera.translation = camera.translation.lerp(target, smooth);
    camera.look_at(car.translation + Vec3::new(0.0, 0.85, 0.0), Vec3::Y);
}
