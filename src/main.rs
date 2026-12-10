use bevy::prelude::*;

#[derive(Component)]
struct PlayerCar;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "KANJO RUN".into(),
                resolution: (1280, 720).into(),
                ..default()
            }),
            ..default()
        }))
        .add_systems(Startup, setup)
        .add_systems(Update, drive_car)
        .run();
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // Temporary greybox environment. The licensed EK9 model and Irohazaka
    // road geometry will be integrated after format conversion and validation.
    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(200.0, 200.0))),
        MeshMaterial3d(materials.add(Color::srgb(0.10, 0.12, 0.14))),
    ));

    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(12.0, 0.08, 200.0))),
        MeshMaterial3d(materials.add(Color::srgb(0.22, 0.23, 0.25))),
        Transform::from_xyz(0.0, 0.05, 0.0),
    ));

    commands.spawn((
        PlayerCar,
        Mesh3d(meshes.add(Cuboid::new(1.8, 0.8, 3.8))),
        MeshMaterial3d(materials.add(Color::srgb(0.78, 0.08, 0.06))),
        Transform::from_xyz(0.0, 0.65, 8.0),
    ));

    commands.spawn((
        DirectionalLight {
            illuminance: 12_000.0,
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_xyz(-8.0, 16.0, 8.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(0.0, 12.0, 22.0).looking_at(Vec3::new(0.0, 0.0, 5.0), Vec3::Y),
    ));
}

fn drive_car(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mut car: Query<&mut Transform, With<PlayerCar>>,
) {
    let Ok(mut transform) = car.single_mut() else {
        return;
    };

    let dt = time.delta_secs();
    let mut throttle = 0.0;
    if keys.pressed(KeyCode::KeyW) || keys.pressed(KeyCode::ArrowUp) {
        throttle += 1.0;
    }
    if keys.pressed(KeyCode::KeyS) || keys.pressed(KeyCode::ArrowDown) {
        throttle -= 1.0;
    }

    let mut steering = 0.0;
    if keys.pressed(KeyCode::KeyA) || keys.pressed(KeyCode::ArrowLeft) {
        steering += 1.0;
    }
    if keys.pressed(KeyCode::KeyD) || keys.pressed(KeyCode::ArrowRight) {
        steering -= 1.0;
    }

    transform.rotate_y(steering * dt * 1.8);
    let forward = transform.forward();
    transform.translation += forward * throttle * dt * 12.0;
}
