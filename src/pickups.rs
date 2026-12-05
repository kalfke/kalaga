//! Power-up and bomb pickups dropped by enemies.

use bevy::prelude::*;

use crate::player::{MAX_BOMBS, MAX_POWER, Player, PlayerStats, SubWeapon};
use crate::shapes::{Pal, Shapes};
use crate::{GameState, HALF_H, HALF_W, Phase, Score};

pub struct PickupsPlugin;

impl Plugin for PickupsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, move_pickups.in_set(Phase::Move))
            .add_systems(Update, collect.in_set(Phase::Collide));
    }
}

const Z_PICKUP: f32 = 22.0;
const PICKUP_RADIUS: f32 = 12.0;
const COLLECT_RADIUS: f32 = 22.0;

#[derive(Clone, Copy, Debug)]
pub enum PickupKind {
    Power,
    Bomb,
    Missile,
    Laser,
}

#[derive(Component)]
pub struct Pickup {
    kind: PickupKind,
    vel: Vec2,
}

pub fn spawn_pickup(commands: &mut Commands, shapes: &Shapes, pos: Vec2, kind: PickupKind) {
    let (pal, label) = match kind {
        PickupKind::Power => (Pal::PowerUp, "P"),
        PickupKind::Bomb => (Pal::BombPickup, "B"),
        PickupKind::Missile => (Pal::MissilePickup, "M"),
        PickupKind::Laser => (Pal::LaserPickup, "L"),
    };
    commands
        .spawn((
            // Pop upward first, then drift down.
            Pickup { kind, vel: Vec2::new(0.0, 90.0) },
            Transform::from_translation(pos.extend(Z_PICKUP)),
            Visibility::default(),
            DespawnOnExit(GameState::Playing),
        ))
        .with_children(|c| {
            c.spawn((
                Mesh2d(shapes.circle.clone()),
                MeshMaterial2d(shapes.mat(Pal::White)),
                Transform::from_scale(Vec3::splat(PICKUP_RADIUS * 2.0 + 4.0)),
            ));
            c.spawn((
                Mesh2d(shapes.circle.clone()),
                MeshMaterial2d(shapes.mat(pal)),
                Transform::from_xyz(0.0, 0.0, 0.1).with_scale(Vec3::splat(PICKUP_RADIUS * 2.0)),
            ));
            c.spawn((
                Text2d::new(label),
                TextFont { font_size: FontSize::Px(16.0), ..default() },
                TextColor(Color::WHITE),
                Transform::from_xyz(0.0, 0.0, 0.2),
            ));
        });
}

fn move_pickups(
    mut commands: Commands,
    time: Res<Time>,
    mut q: Query<(Entity, &mut Pickup, &mut Transform)>,
) {
    let dt = time.delta_secs();
    for (e, mut p, mut t) in &mut q {
        p.vel.y = (p.vel.y - 160.0 * dt).max(-55.0);
        p.vel.x = (time.elapsed_secs() * 2.0 + t.translation.y * 0.01).sin() * 30.0;
        t.translation += (p.vel * dt).extend(0.0);
        t.translation.x = t.translation.x.clamp(-HALF_W + 14.0, HALF_W - 14.0);
        if t.translation.y < -HALF_H - 20.0 {
            commands.entity(e).despawn();
        }
    }
}

fn collect(
    mut commands: Commands,
    mut stats: ResMut<PlayerStats>,
    mut score: ResMut<Score>,
    player: Query<&Transform, With<Player>>,
    pickups: Query<(Entity, &Pickup, &Transform)>,
) {
    let Ok(pt) = player.single() else {
        return;
    };
    let pp = pt.translation.truncate();
    for (e, p, t) in &pickups {
        if t.translation.truncate().distance(pp) > COLLECT_RADIUS {
            continue;
        }
        match p.kind {
            PickupKind::Power if stats.power < MAX_POWER => stats.power += 1,
            PickupKind::Bomb if stats.bombs < MAX_BOMBS => stats.bombs += 1,
            PickupKind::Missile => stats.equip(SubWeapon::Missile),
            PickupKind::Laser => stats.equip(SubWeapon::Laser),
            _ => {}
        }
        score.add(1000);
        commands.entity(e).despawn();
    }
}
