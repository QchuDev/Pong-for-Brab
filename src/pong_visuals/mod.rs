use crate::{
    brab_training::GenerationsTracker,
    pong_core::{
        Ball, Bot, FIELD_SIZE, Goal, Human, MatchId, MatchIndex, MatchScore, Pad, ScoreEvent,
    },
    pong_visuals::camera::PongCameraPlugin,
};
use avian2d::collision::collision_events::CollisionStart;
use bevy::{prelude::*, window::WindowResolution};
use brab::bevy::{agent::Brain, algorithms::neuroevo::NextGeneration};
mod camera;

// CONSTANTS ======================
pub const SCREEN_WIDTH: u32 = 1280;
pub const SCREEN_HEIGHT: u32 = 720;

// Files
pub const BALL_HIT_MP3: &str = "sounds/bounce.wav";

#[derive(Component)]
struct ScoreDisplay;

// THIS PLUGIN SHOULD HAVE VISUALS & SOUNDS
pub struct PongVisualsPlugin;
impl Plugin for PongVisualsPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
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
            PongCameraPlugin,
        ))
        //.add_plugins(PhysicsDebugPlugin)
        .add_observer(update_score_display)
        .add_observer(play_bounce)
        .add_observer(update_gen_track_display)
        .add_systems(PostStartup, (add_sprites).chain());

        info!("Pong's Visuals Plugin enabled");
    }
}

fn add_sprites(
    mut commands: Commands,
    asset_server: ResMut<AssetServer>,
    agents: Query<Entity, (With<Pad>, With<Brain>)>,
    bots: Query<Entity, (With<Pad>, With<Bot>)>,
    humans: Query<Entity, (With<Pad>, With<Human>)>,
    goals: Query<Entity, With<Goal>>,
    ball: Query<Entity, With<Ball>>,
    index: Res<MatchIndex>,
    gen_tracker: Single<Entity, With<GenerationsTracker>>,
) {
    // Pads sprites
    agents.iter().for_each(|agent| {
        commands
            .entity(agent)
            .insert(Sprite::from_image(asset_server.load("sprites/agent.png")));
    });

    bots.iter().for_each(|bot| {
        commands
            .entity(bot)
            .insert(Sprite::from_image(asset_server.load("sprites/bot.png")));
    });

    humans.iter().for_each(|human| {
        commands
            .entity(human)
            .insert(Sprite::from_image(asset_server.load("sprites/human.png")));
    });

    // Ball sprite
    ball.iter().for_each(|ball| {
        commands
            .entity(ball)
            .insert(Sprite::from_image(asset_server.load("sprites/ball.png")));
    });

    // Goals sprites
    goals.iter().for_each(|goal| {
        commands
            .entity(goal)
            .insert(Sprite::from_image(asset_server.load("sprites/goal.png")));
    });

    // Score display: one Text2d per match, centered, at 80% of the field height
    // (measured from the bottom edge of the field)
    for (id, m) in index.0.iter().enumerate() {
        let local_y = (SCORE_HEIGHT_RATIO - 0.5) * FIELD_SIZE.y;
        commands.spawn((
            ScoreDisplay,
            MatchId(id),
            Text2d::new("0 - 0"),
            TextFont {
                font_size: FontSize::Px(SCORE_FONT_SIZE),
                ..default()
            },
            TextLayout::justify(Justify::Center),
            Transform::from_translation((m.origin + vec2(0., local_y)).extend(1.)),
        ));
    }

    commands.entity(gen_tracker.into_inner()).insert((
        Text2d::new("Gen: 0"),
        TextFont {
            font_size: FontSize::Px(GEN_TRACK_FONT_SIZE),
            ..default()
        },
        TextLayout::justify(Justify::Center),
    ));
}

const SCORE_HEIGHT_RATIO: f32 = 0.8; // 0 = bottom of the field, 1 = top
const SCORE_FONT_SIZE: f32 = 24.; // world units
const GEN_TRACK_FONT_SIZE: f32 = 48.; // world units

fn update_score_display(
    event: On<ScoreEvent>,
    mut displays: Query<(&MatchId, &mut Text2d), With<ScoreDisplay>>,
    index: Res<MatchIndex>,
    scores: Query<&MatchScore>,
) {
    let Ok(score) = scores.get(index.0[event.match_id].score) else {
        return;
    };
    for (id, mut txt) in &mut displays {
        if id.0 == event.match_id {
            txt.0 = format!("{} - {}", score.0, score.1);
        }
    }
}

fn update_gen_track_display(
    _: On<NextGeneration>,
    tracker: Single<(&GenerationsTracker, &mut Text2d)>,
) {
    let (track, mut text) = tracker.into_inner();
    text.0.clear();
    text.0.push_str(format!("Gen: {}", track.0).as_str());
}

// The bounce sound only follows match 0
const WATCHED_MATCH: usize = 0;

fn play_bounce(
    event: On<CollisionStart>,
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    balls: Query<&MatchId, With<Ball>>,
) {
    let watched = |e: Entity| balls.get(e).is_ok_and(|id| id.0 == WATCHED_MATCH);
    if watched(event.collider1) || watched(event.collider2) {
        commands.spawn((
            AudioPlayer::new(asset_server.load(BALL_HIT_MP3)),
            PlaybackSettings::DESPAWN,
        ));
    }
}
