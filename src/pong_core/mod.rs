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
    },
    physics_transform::Position,
};
use bevy::prelude::*;
use brab::{
    bevy::{
        agent::{Action, Brain, Observation, think},
        algorithms::neuroevo::NextGeneration,
        fitness::Fitness,
    },
    network::{config::NetworkConfig, neural_functions::ReLu, neural_network::NeuralNetwork},
};
use nalgebra::dvector;

// Pong
pub const PLAYER_SPEED: f32 = 200.0; // pixels per second 
pub const BALL_SPEED: f32 = 220.0;
const PAD_DISPLACEMENT: f32 = 160.;
const PAD_STIFNESS: f32 = 0.6;
pub const FIELD_SIZE: Vec2 = vec2(380., 216.);
const NUMBER_OF_PARALLEL_MATCHES: usize = 16;
const BALL_MIN_SPEED_X: f32 = 200.;
const SPACING: Vec2 = vec2(420., 300.);
const COLS: usize = 4;

#[derive(Component)]
pub struct PlayerInput(pub f32); // -1, 0, 1
#[derive(Component)]
pub struct Human;
#[derive(Component)]
pub struct Bot;
#[derive(Component)]
pub struct Pad;
#[derive(Component)]
pub struct Ball;
#[derive(Component)]
pub struct Goal;
#[derive(Component, Clone, PartialEq, Debug)]
pub enum Team {
    Left = 0,
    Right = 1,
}

// Match has: 1ball, 2pads, 1score and 1 origin
#[derive(Resource, Default)]
pub struct MatchIndex(pub Vec<MatchEntities>);
pub struct MatchEntities {
    pub ball: Entity,
    pub pads: [Entity; 2],
    pub score: Entity,
    pub origin: Vec2,
}
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub struct MatchId(pub usize);
#[derive(Component)]
pub struct MatchScore(pub usize, pub usize); // TEAM LEFT - TEAM RIGHT

#[derive(Event)]
pub struct ScoreEvent {
    pub match_id: usize,
    pub team: Team,
}
#[derive(Event)]
pub struct RespawnBall(pub usize);

pub struct PongCorePlugin;
impl Plugin for PongCorePlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Gravity::ZERO)
            .add_plugins(PhysicsPlugins::default())
            .add_observer(check_for_goal)
            .add_observer(on_respawn_ball)
            .add_observer(reset_matches)
            .add_systems(PreStartup, (spawn_multiple_maps).chain())
            .add_systems(
                FixedUpdate,
                (move_players, limit_ball_speed, sense, think, act).chain(),
            )
            .add_systems(Update, (bot_input, human_input));

        info!("Pong's Core Plugin enabled");
    }
}

fn spawn_multiple_maps(mut commands: Commands) {
    let mut index = MatchIndex::default();
    for i in 0..NUMBER_OF_PARALLEL_MATCHES {
        index.0.push(spawn_match(&mut commands, i)); // spawn_map devuelve MatchEntities
    }
    commands.insert_resource(index);
}

fn match_origin(idx: usize) -> Vec2 {
    vec2(
        (idx % COLS) as f32 * SPACING.x,
        (idx / COLS) as f32 * SPACING.y,
    )
}

// SPAWN EVERYTHING
fn spawn_match(commands: &mut Commands, idx: usize) -> MatchEntities {
    let origin = match_origin(idx);
    // Every entity of the match is placed at origin + local position
    let at = |x: f32, y: f32| Transform::from_translation((origin + vec2(x, y)).extend(0.));
    let id = MatchId(idx);

    let score = commands.spawn((id, MatchScore(0, 0))).id();

    // Agents
    let agent = |team: Team, x: f32| {
        (
            id,
            team,
            // Brab agent components
            Observation(dvector![0., 0., 0., 0., 0., 0.]),
            Brain(NeuralNetwork::from_config(
                NetworkConfig::default()
                    .with_shape(&[6, 6, 3])
                    .with_activation(ReLu),
            )),
            Action(dvector![0., 0., 0.]),
            //
            PlayerInput(0.),
            at(x, 0.),
            Pad,
            Collider::rectangle(8., 30.),
            RigidBody::Dynamic,
            LockedAxes::ROTATION_LOCKED.lock_translation_x(),
            Restitution::new(1.),
        )
    };

    let bot = |team: Team, x: f32| {
        (
            id,
            Bot,
            team,
            PlayerInput(0.),
            at(x, 0.),
            Pad,
            Collider::rectangle(8., 30.),
            RigidBody::Dynamic,
            LockedAxes::ROTATION_LOCKED.lock_translation_x(),
            Restitution::new(1.),
        )
    };

    let p1 = commands.spawn(agent(Team::Left, -PAD_DISPLACEMENT)).id();
    let p2 = commands.spawn(bot(Team::Right, PAD_DISPLACEMENT)).id();

    // Ball
    let ball = commands
        .spawn((
            id,
            at(0., 0.),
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
        ))
        .id();

    // Goals
    commands.spawn((
        id,
        Team::Left, // objective of Team Left
        at(FIELD_SIZE.x * 0.5, 0.),
        Goal,
        Collider::rectangle(8., FIELD_SIZE.y),
        RigidBody::Static,
        Restitution::new(1.),
    ));
    commands.spawn((
        id,
        Team::Right,
        at(-FIELD_SIZE.x * 0.5, 0.),
        Goal,
        Collider::rectangle(8., FIELD_SIZE.y),
        RigidBody::Static,
        Restitution::new(1.),
    ));

    // Top & bottom walls
    for y in [FIELD_SIZE.y * 0.5, -FIELD_SIZE.y * 0.5] {
        commands.spawn((
            id,
            at(0., y),
            Collider::rectangle(FIELD_SIZE.x, 8.),
            RigidBody::Static,
            Restitution::new(1.),
            Friction::ZERO,
        ));
    }

    MatchEntities {
        ball,
        pads: [p1, p2],
        score,
        origin,
    }
}

fn move_players(players: Query<(&mut LinearVelocity, &PlayerInput)>) {
    for (mut p_vel, p_in) in players {
        p_vel.y = p_vel.y.lerp(p_in.0 as f32 * PLAYER_SPEED, PAD_STIFNESS);
    }
}

fn bot_input(
    bots: Query<(&MatchId, &Transform, &mut PlayerInput), With<Bot>>,
    balls: Query<&Transform, With<Ball>>,
    index: Res<MatchIndex>,
) {
    for (id, b_transform, mut b_in) in bots {
        let Ok(ball) = balls.get(index.0[id.0].ball) else {
            continue;
        };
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
    ev: On<CollisionStart>,
    mut commands: Commands,
    balls: Query<&MatchId, With<Ball>>,
    goals: Query<(&MatchId, &Team), With<Goal>>,
    index: Res<MatchIndex>,
    mut scores: Query<&mut MatchScore>,
) {
    let (a, b) = (ev.collider1, ev.collider2);
    let (ball_id, goal_id, team) = match (balls.get(a), goals.get(b), balls.get(b), goals.get(a)) {
        (Ok(ball), Ok((goal, team)), _, _) => (ball, goal, team),
        (_, _, Ok(ball), Ok((goal, team))) => (ball, goal, team),
        _ => return,
    };
    // Matches are isolated in space, so this should always hold
    if ball_id != goal_id {
        return;
    }
    if let Ok(mut score) = scores.get_mut(index.0[ball_id.0].score) {
        match team {
            Team::Left => score.0 += 1,
            Team::Right => score.1 += 1,
        }
    }
    commands.trigger(ScoreEvent {
        match_id: ball_id.0,
        team: team.clone(),
    });
    commands.trigger(RespawnBall(ball_id.0));
}

fn limit_ball_speed(balls: Query<&mut LinearVelocity, With<Ball>>) {
    for mut ball_vel in balls {
        ball_vel.x = ball_vel.x.signum() * ball_vel.x.max(BALL_MIN_SPEED_X);
    }
}

fn on_respawn_ball(
    ev: On<RespawnBall>,
    index: Res<MatchIndex>,
    mut balls: Query<(&mut Position, &mut LinearVelocity), With<Ball>>,
) {
    let m = &index.0[ev.0];
    let Ok((mut b_pos, mut b_vel)) = balls.get_mut(m.ball) else {
        return;
    };
    *b_pos = Position(m.origin);
    let rand_dir = vec2(
        2. * rand::random::<f32>() - 1.,
        200. * rand::random::<f32>() - 100.,
    );
    b_vel.0 = rand_dir;
}

// Agents sensing (positions are relative to the match origin)
fn sense(
    index: Res<MatchIndex>,
    balls: Query<(&Position, &LinearVelocity), With<Ball>>,
    agents: Query<(&MatchId, &Position, &mut Observation)>,
) {
    for (id, agent_pos, mut o) in agents {
        let m = &index.0[id.0];
        let Ok((ball_pos, ball_vel)) = balls.get(m.ball) else {
            continue;
        };
        let ball_rel = ball_pos.0 - m.origin;
        let agent_rel = agent_pos.0 - m.origin;
        o.0 = dvector![
            ball_rel.x as f64,
            ball_rel.y as f64,
            ball_vel.x as f64,
            ball_vel.y as f64,
            agent_rel.x as f64,
            agent_rel.y as f64
        ];
    }
}

// Agents action
fn act(agent: Query<(&mut PlayerInput, &Action)>) {
    for (mut input, action) in agent {
        input.0 = action.0.argmax().0 as f32 - 1.;
    }
}

fn reset_matches(
    _: On<NextGeneration>,
    mut commands: Commands,
    balls: Query<&MatchId, With<Ball>>,
    scores: Query<&mut MatchScore>,
    fitness: Query<&mut Fitness>,
) {
    for mut score in scores {
        *score = MatchScore(0, 0);
    }

    for mut f in fitness {
        f.0 = 0.;
    }

    for id in &balls {
        commands.trigger(RespawnBall(id.0));
    }
}
