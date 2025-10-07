use bevy::{input::mouse::MouseMotion, math::Isometry3d, prelude::*};
use std::f32::consts::FRAC_PI_2;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_systems(Startup, setup)
        .add_systems(Update, (draw_grid, rotate_camera))
        .run();
}

fn setup(mut commands: Commands) {
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(15.0, 15.0, 15.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}

fn draw_grid(mut gizmos: Gizmos) {
    gizmos
        .grid(
            Isometry3d::from_rotation(Quat::from_rotation_x(-FRAC_PI_2)), // Grid liew on the XZ plane on the floor
            UVec2::new(16, 16), // Grid dimension: 16 cells wide (x) x 16 cells deep (z)
            Vec2::ONE, // Cell size: 1 unit x 1 unit
            LinearRgba::gray(0.05), // 5% Brightness
        )
        .outer_edges();

    // Draw thicker axis lines
    gizmos.axes(Isometry3d::IDENTITY, 8.0);
}

fn rotate_camera(
    mut camera: Query<&mut Transform, With<Camera3d>>,
    mouse_button: Res<ButtonInput<MouseButton>>,
    mut mouse_motion: MessageReader<MouseMotion>,
) {
    if mouse_button.pressed(MouseButton::Right) {
        let Ok(mut transform) = camera.single_mut() else {
            return;
        };

        for motion in mouse_motion.read() {
            let delta = motion.delta; // how much the mouse moved in one event
            let sensitivity = 0.005;

            // Get the radius and direction from the origin
            let radius = transform.translation.length();

            // unit vector that tells the direction of the camera
            let Some(mut direction) = transform.translation.try_normalize() else { return; };

            // yaw = horizontal rotation (around Y axis: global vertical axis)
            let yaw = Quat::from_rotation_y(-delta.x * sensitivity);

            // updates the current direction to the new, horizontally rotated direction
            direction = yaw * direction;

            // cross product of unit vector on the Y-axis and direction unit vector = vector perpendicular to both = new x-axis that's perpendicular to the plane that has camera and the origin
            let Some(right) = Vec3::Y.cross(direction).try_normalize() else { return; };

            // pitch = vertical rotation (around "right" axis: the new horizontal axis (or you can say a vector on the camera's local X-axis to the right direction) after applying yaw)
            let pitch = Quat::from_axis_angle(right, -delta.y * sensitivity);

            // updates the current direction to the new, vertically rotated direction
            direction = pitch * direction;

            // reasign the new camera position gotten by vector x magnitude
            transform.translation = direction * radius;
            transform.look_at(Vec3::ZERO, Vec3::Y);
        }
    }
}
