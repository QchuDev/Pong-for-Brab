use crate::consts::{PAD_DISPLACEMENT, PAD_SPEED};
use crate::pong::bot::Bot;
use crate::pong::player::Player;
use crate::pong::points::Team;
use avian2d::collision::collider::Collider;
use avian2d::collision::collision_events::CollisionEventsEnabled;
use avian2d::dynamics::rigid_body::{
    Dominance, LinearVelocity, LockedAxes, Restitution, RigidBody,
};
use bevy::prelude::*;

pub struct PadPlugin;
impl Plugin for PadPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_pads)
            .add_systems(FixedUpdate, move_pads);
    }
}

#[derive(Component)]
pub struct Pad;
#[derive(Component)]
pub struct PadInput(pub f32);

pub fn spawn_pads(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut atlas_layouts: ResMut<Assets<TextureAtlasLayout>>,
) {
    let texture = asset_server.load("sprites/pong-spritesheet.png");
    let layout = atlas_layouts.add(TextureAtlasLayout::from_grid(
        UVec2::splat(32),
        1,
        1,
        None,
        None,
    ));

    let pad_sprite = Sprite::from_atlas_image(texture, TextureAtlas { layout, index: 0 });

    // Spawn rivals pad
    commands.spawn((
        pad_sprite.clone(),
        Bot,
        // Pad and PadInput are the things that define the PAD
        Pad,
        PadInput(0.0),
        Team::RIGHT,
        RigidBody::Dynamic,
        Dominance(1),
        CollisionEventsEnabled,
        LockedAxes::ROTATION_LOCKED.lock_translation_x(),
        Restitution::default(),
        Transform::from_xyz(PAD_DISPLACEMENT, 0.0, 0.0),
        Collider::rectangle(6.0, 32.0),
    ));

    // Spawn Players pad
    commands.spawn((
        pad_sprite,
        Player,
        // Pad and PadInput are the things that define the PAD
        Pad,
        PadInput(0.0),
        Team::LEFT,
        RigidBody::Dynamic,
        Dominance(1),
        CollisionEventsEnabled,
        LockedAxes::ROTATION_LOCKED.lock_translation_x(),
        Restitution::default(),
        Transform::from_xyz(-PAD_DISPLACEMENT, 0.0, 0.0),
        Collider::rectangle(6.0, 32.0),
    ));
}

pub fn move_pads(pads_query: Query<(&PadInput, &mut LinearVelocity), With<Pad>>) {
    for (pad_in, mut pad_vel) in pads_query {
        pad_vel.y = pad_in.0 * PAD_SPEED;
    }
}
