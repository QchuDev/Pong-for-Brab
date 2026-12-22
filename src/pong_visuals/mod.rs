use crate::pong_core::{Ball, Goal, MatchScore, Pad, ScoreEvent};
use avian2d::debug_render::PhysicsDebugPlugin;
use bevy::{
    camera::ScalingMode,
    prelude::*,
    window::{WindowMode, WindowResolution},
};

// CONSTANTS ======================
pub const SCREEN_WIDTH: u32 = 1280;
pub const SCREEN_HEIGHT: u32 = 720;

// Files
pub const BALL_HIT_MP3: &str = "sounds/hit.mp3";
pub const GOAL_MP3: &str = "sounds/goal.mp3";

#[derive(Component)]
struct ScoreDisplay;

// THIS PLUGIN SHOULD HAVE VISUALS & SOUNDS
pub struct PongVisualsPlugin;
impl Plugin for PongVisualsPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(
            DefaultPlugins
                .set(ImagePlugin::default_nearest())
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "Brab Pong".into(),
                        resolution: WindowResolution::new(SCREEN_WIDTH, SCREEN_HEIGHT),
                        ..default()
                    }),
                    ..default()
                }),
        )
        //.add_plugins(PhysicsDebugPlugin)
        .add_observer(update_score_display)
        .add_systems(Startup, (spawn_camera, add_sprites).chain());

        info!("Pong's Visuals Plugin enabled");
    }
}

fn spawn_camera(mut commands: Commands) {
    commands.spawn((
        Camera2d::default(),
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::WindowSize,
            scale: 0.25,
            ..OrthographicProjection::default_2d()
        }),
    ));
}

fn add_sprites(
    mut commands: Commands,
    asset_server: ResMut<AssetServer>,
    pads: Query<Entity, With<Pad>>,
    goals: Query<Entity, With<Goal>>,
    ball: Single<Entity, With<Ball>>,
) {
    // Pads sprites
    for p in pads {
        commands
            .entity(p)
            .insert(Sprite::from_image(asset_server.load("sprites/pad.png")));
    }

    // Ball sprite
    commands
        .entity(ball.into_inner())
        .insert(Sprite::from_image(asset_server.load("sprites/ball.png")));

    // Goals sprites
    for g in goals {
        commands
            .entity(g)
            .insert(Sprite::from_image(asset_server.load("sprites/goal.png")));
    }

    // Score Display
    commands.spawn((
        ScoreDisplay,
        Node {
            position_type: PositionType::Absolute,
            top: percent(5),
            width: percent(100),
            justify_content: JustifyContent::Center,
            ..default()
        },
        Text("0 - 0".to_string()),
        TextFont {
            font_size: FontSize::Px(60.),
            ..default()
        },
        TextLayout::justify(Justify::Center),
    ));
}

fn update_score_display(
    _: On<ScoreEvent>, // is not needed for updating the display
    display: Single<&mut Text, With<ScoreDisplay>>,
    match_score: Res<MatchScore>,
) {
    let mut txt = display.into_inner();
    txt.0 = String::from(format!("{} - {}", match_score.0, match_score.1));
}
