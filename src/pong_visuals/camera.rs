use bevy::camera::ScalingMode;
use bevy::prelude::*;

const CAMERA_ZOOM_SPEED: f32 = 1.5; // scale change per second (exponential)
const MAX_ZOOM: f32 = 8.;
const CAMERA_SPEED: f32 = 300.; // world units per second

pub struct PongCameraPlugin;
impl Plugin for PongCameraPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_camera)
            .add_systems(Update, (move_camera, zoom_camera));
    }
}

pub fn spawn_camera(mut commands: Commands) {
    commands.spawn((
        Camera2d::default(),
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::WindowSize,
            scale: 0.25,
            ..OrthographicProjection::default_2d()
        }),
    ));
}

pub fn move_camera(
    kb_input: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut camera: Single<&mut Transform, With<Camera2d>>,
) {
    let mut dir = Vec2::ZERO;
    if kb_input.pressed(KeyCode::KeyW) {
        dir.y = 1.;
    }
    if kb_input.pressed(KeyCode::KeyS) {
        dir.y = -1.;
    }
    if kb_input.pressed(KeyCode::KeyA) {
        dir.x = -1.;
    }
    if kb_input.pressed(KeyCode::KeyD) {
        dir.x = 1.;
    }

    camera.translation += dir.normalize_or_zero().extend(0.) * CAMERA_SPEED * time.delta_secs();
}

pub fn zoom_camera(
    kb_input: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut projection: Single<&mut Projection, With<Camera2d>>,
) {
    let Projection::Orthographic(ortho) = projection.as_mut() else {
        return;
    };

    // Q: zoom in (smaller scale), E: zoom out (bigger scale)
    let mut dir = 0.;
    if kb_input.pressed(KeyCode::KeyQ) {
        dir -= 1.;
    }
    if kb_input.pressed(KeyCode::KeyE) {
        dir += 1.;
    }
    if dir == 0. {
        return;
    }

    // Multiplicative, so the zoom feels the same at any scale
    ortho.scale =
        (ortho.scale * (dir * CAMERA_ZOOM_SPEED * time.delta_secs()).exp()).clamp(0.1, MAX_ZOOM);
}
