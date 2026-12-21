use std::time::Duration;

use avian2d::{
    PhysicsPlugins,
    collision::{
        collider::Collider,
        collision_events::{CollisionEventsEnabled, CollisionStart},
    },
    dynamics::{
        ccd::{CcdFilter, SweepMode, SweptCcd},
        integrator::Gravity,
        rigid_body::{Friction, LinearVelocity, LockedAxes, Restitution, RigidBody},
        solver::schedule::SolverSystems::ContinuousCollision,
    },
};
use bevy::{input::keyboard::KeyboardInput, prelude::*, sprite::Anchor, ui::AlignContent::Center};

// Pong
pub const PLAYER_SPEED: f32 = 200.0; // pixels per second 
pub const BALL_SPEED: f32 = 220.0;
pub const BALL_WAIT: f32 = 2.0;
const PAD_DISPLACEMENT: f32 = 160.;
const FIELD_SIZE: Vec2 = vec2(380., 216.);

// Agents, Player and I/O
#[derive(Resource, Default)]
pub struct AgentAction(pub f32); // -1, 0, 1

#[derive(Component)]
pub struct PlayerInput(pub f32); // -1, 0, 1

#[derive(Component)]
pub struct Human;
#[derive(Component)]
pub struct Bot;
#[derive(Component)]
pub struct Agent;

// Basic elements of pong
#[derive(Component)]
pub struct Pad;
#[derive(Component)]
pub struct Ball;
#[derive(Component)]
pub struct Goal;

#[derive(Component)]
enum Team {
    Left = 0,
    Right = 1,
}

#[derive(Resource)]
pub struct MatchScore(usize, usize); // TEAM LEFT - TEAM RIGHT

pub struct PongCorePlugin;
impl Plugin for PongCorePlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(MatchScore(0, 0))
            .insert_resource(Gravity::ZERO)
            .add_plugins(PhysicsPlugins::default())
            .add_observer(check_for_goal)
            .add_systems(PreStartup, (spawn_map, reset_match).chain())
            .add_systems(FixedUpdate, (move_players, limit_ball_speed).chain())
            .add_systems(Update, (bot_input, human_input));

        info!("Pong's Core Plugin enabled");
    }
}

// SPAWN EVERYTHING
fn spawn_map(mut commands: Commands) {
    // Simple Bot
    commands.spawn((
        Team::Left,
        Bot,
        PlayerInput(0.),
        Transform::from_xyz(-PAD_DISPLACEMENT, 0., 0.),
        Pad,
        Collider::rectangle(8., 30.),
        RigidBody::Dynamic,
        LockedAxes::ROTATION_LOCKED.lock_translation_x(),
        Restitution::new(1.),
    ));

    // Brab Agent
    commands.spawn((
        Team::Right,
        //Agent,
        Human,
        PlayerInput(0.),
        Transform::from_xyz(PAD_DISPLACEMENT, 0., 0.),
        Pad,
        Collider::rectangle(8., 30.),
        RigidBody::Dynamic,
        LockedAxes::ROTATION_LOCKED.lock_translation_x(),
        Restitution::new(1.),
    ));

    // Ball
    commands.spawn((
        Transform::from_xyz(0., 0., 0.),
        Ball,
        Collider::circle(4.),
        RigidBody::Dynamic,
        LockedAxes::ROTATION_LOCKED,
        LinearVelocity::from(vec2(rand::random(), rand::random()).normalize() * BALL_SPEED),
        Restitution::new(1.),
        SweptCcd {
            filter: CcdFilter::DEFAULT,
            mode: SweepMode::NonLinear,
            threshold: 0.5,
        },
        Friction::ZERO,
        CollisionEventsEnabled,
    ));

    // Spawn goals
    commands.spawn((
        Team::Left, // objective of Team Left
        Transform::from_xyz(FIELD_SIZE.x * 0.5, 0., 0.),
        Goal,
        Collider::rectangle(8., FIELD_SIZE.y),
        RigidBody::Static,
        Restitution::new(1.),
    ));
    commands.spawn((
        Team::Right,
        Transform::from_xyz(-FIELD_SIZE.x * 0.5, 0., 0.),
        Goal,
        Collider::rectangle(8., FIELD_SIZE.y),
        RigidBody::Static,
        Restitution::new(1.),
    ));

    // Spawn top & down walls
    commands.spawn((
        Transform::from_xyz(0., FIELD_SIZE.y * 0.5, 0.),
        Collider::rectangle(FIELD_SIZE.x, 8.),
        RigidBody::Static,
        Restitution::new(1.),
        Friction::ZERO,
    ));
    commands.spawn((
        Transform::from_xyz(0., -FIELD_SIZE.y * 0.5, 0.),
        Collider::rectangle(FIELD_SIZE.x, 8.),
        RigidBody::Static,
        Restitution::new(1.),
        Friction::ZERO,
    ));

    // Score Display
    commands.spawn((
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

fn reset_match(mut match_score: ResMut<MatchScore>) {
    *match_score = MatchScore(0, 0);
}

fn move_players(players: Query<(&mut LinearVelocity, &PlayerInput)>) {
    for (mut p_vel, p_in) in players {
        p_vel.y = p_vel.y.lerp(p_in.0 as f32 * PLAYER_SPEED, 0.4);
    }
}

fn bot_input(
    bots: Query<(&Transform, &mut PlayerInput), With<Bot>>,
    ball: Single<&Transform, With<Ball>>,
) {
    for (b_transform, mut b_in) in bots {
        let diff_y = ball.translation.y - b_transform.translation.y;
        b_in.0 = diff_y.clamp(-1., 1.);
    }
}

fn human_input(
    kb_input: Res<ButtonInput<KeyCode>>,
    mut human: Single<&mut PlayerInput, With<Human>>,
) {
    let mut dir = 0.;
    if kb_input.pressed(KeyCode::KeyJ) {
        dir = -1.;
    } else if kb_input.pressed(KeyCode::KeyK) {
        dir = 1.;
    }
    human.0 = dir;
}

fn check_for_goal(
    event: On<CollisionStart>,
    goals: Query<(Entity, &Team), With<Goal>>,
    mut match_score: ResMut<MatchScore>,
) {
    for (g_e, g_t) in goals {
        if g_e == event.collider1 || g_e == event.collider2 {
            match g_t {
                Team::Left => {
                    match_score.0 += 1;
                }
                Team::Right => {
                    match_score.1 += 1;
                }
            }
        }
    }
}
const BALL_MIN_SPEED_X: f32 = 200.;
fn limit_ball_speed(ball: Single<&mut LinearVelocity, With<Ball>>) {
    let mut ball_vel = ball.into_inner();
    ball_vel.x = ball_vel.x.signum() * ball_vel.x.max(BALL_MIN_SPEED_X);
}
