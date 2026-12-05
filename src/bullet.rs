//! Bullets and reusable bullet-pattern helpers.

use std::f32::consts::TAU;

use bevy::prelude::*;

use crate::shapes::{Pal, Shapes};
use crate::{GameState, Phase, on_screen};

pub struct BulletPlugin;

impl Plugin for BulletPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, move_bullets.in_set(Phase::Move));
    }
}

const Z_PLAYER_BULLET: f32 = 25.0;
const Z_ENEMY_BULLET: f32 = 40.0;

#[derive(Component)]
pub struct Bullet {
    pub vel: Vec2,
    pub radius: f32,
    /// Angular velocity applied to `vel` (radians/second) for curving shots.
    pub curve: f32,
}

#[derive(Component)]
pub struct PlayerBullet {
    pub damage: f32,
}

#[derive(Component)]
pub struct EnemyBullet;

#[derive(Clone, Copy)]
pub enum BulletKind {
    Small,
    Big,
}

pub fn spawn_player_bullet(commands: &mut Commands, shapes: &Shapes, pos: Vec2, vel: Vec2, damage: f32) {
    let angle = vel.y.atan2(vel.x) - std::f32::consts::FRAC_PI_2;
    commands.spawn((
        Bullet { vel, radius: 5.0, curve: 0.0 },
        PlayerBullet { damage },
        Mesh2d(shapes.rect.clone()),
        MeshMaterial2d(shapes.mat(Pal::PlayerShot)),
        Transform::from_translation(pos.extend(Z_PLAYER_BULLET))
            .with_rotation(Quat::from_rotation_z(angle))
            .with_scale(Vec3::new(3.0, 14.0, 1.0)),
        DespawnOnExit(GameState::Playing),
    ));
}

pub fn spawn_enemy_bullet(
    commands: &mut Commands,
    shapes: &Shapes,
    pos: Vec2,
    vel: Vec2,
    kind: BulletKind,
    curve: f32,
) {
    let (radius, pal) = match kind {
        BulletKind::Small => (4.5, Pal::EnemyShot),
        BulletKind::Big => (7.5, Pal::EnemyShotBig),
    };
    commands
        .spawn((
            Bullet { vel, radius, curve },
            EnemyBullet,
            Transform::from_translation(pos.extend(Z_ENEMY_BULLET)),
            Visibility::default(),
            DespawnOnExit(GameState::Playing),
        ))
        .with_children(|c| {
            // Visual is slightly bigger than the hit circle, as is customary for bullet hells.
            c.spawn((
                Mesh2d(shapes.circle.clone()),
                MeshMaterial2d(shapes.mat(pal)),
                Transform::from_scale(Vec3::splat(radius * 2.4)),
            ));
            c.spawn((
                Mesh2d(shapes.circle.clone()),
                MeshMaterial2d(shapes.mat(Pal::ShotCore)),
                Transform::from_xyz(0.0, 0.0, 0.1).with_scale(Vec3::splat(radius * 1.2)),
            ));
        });
}

/// Fire a set of velocities from one point.
pub fn fire(
    commands: &mut Commands,
    shapes: &Shapes,
    pos: Vec2,
    vels: impl IntoIterator<Item = Vec2>,
    kind: BulletKind,
    curve: f32,
) {
    for v in vels {
        spawn_enemy_bullet(commands, shapes, pos, v, kind, curve);
    }
}

// --- Pattern helpers -------------------------------------------------------

pub fn dir(angle: f32) -> Vec2 {
    Vec2::new(angle.cos(), angle.sin())
}

/// Angle from `from` pointing at `to`.
pub fn angle_to(from: Vec2, to: Vec2) -> f32 {
    let d = to - from;
    d.y.atan2(d.x)
}

/// `n` bullets fanned over `arc` radians centred on `center_angle`.
pub fn spread(center_angle: f32, n: u32, arc: f32, speed: f32) -> impl Iterator<Item = Vec2> {
    (0..n).map(move |i| {
        let t = if n == 1 { 0.0 } else { i as f32 / (n - 1) as f32 - 0.5 };
        dir(center_angle + t * arc) * speed
    })
}

/// `n` bullets evenly around a full circle, starting at `offset`.
pub fn ring(n: u32, offset: f32, speed: f32) -> impl Iterator<Item = Vec2> {
    (0..n).map(move |i| dir(offset + i as f32 / n as f32 * TAU) * speed)
}

fn move_bullets(
    mut commands: Commands,
    time: Res<Time>,
    mut q: Query<(Entity, &mut Bullet, &mut Transform)>,
) {
    let dt = time.delta_secs();
    for (e, mut b, mut t) in &mut q {
        if b.curve != 0.0 {
            b.vel = Vec2::from_angle(b.curve * dt).rotate(b.vel);
        }
        t.translation += (b.vel * dt).extend(0.0);
        if !on_screen(t.translation.truncate(), 30.0) {
            commands.entity(e).despawn();
        }
    }
}
