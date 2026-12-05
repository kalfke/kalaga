//! Secondary weapons fired alongside the main gun: homing missiles and a piercing-to-first-hit laser.

use bevy::prelude::*;

use crate::bullet::{Bullet, PlayerBullet};
use crate::enemy::{Enemy, TallHitbox};
use crate::fx::Fx;
use crate::player::{Player, PlayerStats, SubWeapon, fire_held};
use crate::shapes::{Pal, Shapes};
use crate::{GameState, HALF_H, Phase, Score, on_screen};

pub struct WeaponsPlugin;

impl Plugin for WeaponsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(GameState::Playing), spawn_laser)
            .add_systems(Update, (fire_missiles, steer_missiles).in_set(Phase::Act))
            .add_systems(Update, laser.in_set(Phase::Collide));
    }
}

const Z_MISSILE: f32 = 24.0;
const Z_LASER: f32 = 24.5;

// --- Missiles --------------------------------------------------------------

const MISSILE_DAMAGE: f32 = 2.5;
const MISSILE_LAUNCH_SPEED: f32 = 160.0;
const MISSILE_MAX_SPEED: f32 = 640.0;
const MISSILE_ACCEL: f32 = 1100.0;
const MISSILE_TURN_RATE: f32 = 6.0;

#[derive(Component)]
struct Missile {
    target: Option<Entity>,
}

fn fire_missiles(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    shapes: Res<Shapes>,
    stats: Res<PlayerStats>,
    player: Query<&Transform, With<Player>>,
    mut cooldown: Local<f32>,
) {
    *cooldown -= time.delta_secs();
    let Ok(t) = player.single() else {
        return;
    };
    if stats.sub != Some(SubWeapon::Missile) || !fire_held(&keys) || *cooldown > 0.0 {
        return;
    }
    // (missiles per side, seconds between volleys)
    let (per_side, interval) = match stats.sub_level {
        1 => (1, 0.55),
        2 => (1, 0.35),
        _ => (2, 0.4),
    };
    *cooldown = interval;
    let pos = t.translation.truncate();
    for side in [-1.0, 1.0] {
        for i in 0..per_side {
            let offset = Vec2::new(side * (12.0 + 6.0 * i as f32), -2.0 - 4.0 * i as f32);
            // Kick out sideways first so the pair visibly fans before homing in.
            let vel = Vec2::new(side * (110.0 + 50.0 * i as f32), 60.0).normalize() * MISSILE_LAUNCH_SPEED;
            spawn_missile(&mut commands, &shapes, pos + offset, vel);
        }
    }
}

fn spawn_missile(commands: &mut Commands, shapes: &Shapes, pos: Vec2, vel: Vec2) {
    commands
        .spawn((
            Missile { target: None },
            Bullet { vel, radius: 6.0, curve: 0.0 },
            PlayerBullet { damage: MISSILE_DAMAGE },
            Transform::from_translation(pos.extend(Z_MISSILE)).with_rotation(heading(vel)),
            Visibility::default(),
            DespawnOnExit(GameState::Playing),
        ))
        .with_children(|c| {
            c.spawn((
                Mesh2d(shapes.circle.clone()),
                MeshMaterial2d(shapes.mat(Pal::EnemyShotBig)),
                Transform::from_xyz(0.0, -7.0, -0.1).with_scale(Vec3::new(4.0, 7.0, 1.0)),
            ));
            c.spawn((
                Mesh2d(shapes.rect.clone()),
                MeshMaterial2d(shapes.mat(Pal::Missile)),
                Transform::from_scale(Vec3::new(3.5, 11.0, 1.0)),
            ));
            c.spawn((
                Mesh2d(shapes.circle.clone()),
                MeshMaterial2d(shapes.mat(Pal::MissilePickup)),
                Transform::from_xyz(0.0, 5.5, 0.1).with_scale(Vec3::splat(3.5)),
            ));
        });
}

/// Rotation pointing a +Y-facing sprite along `vel`.
fn heading(vel: Vec2) -> Quat {
    Quat::from_rotation_z(vel.y.atan2(vel.x) - std::f32::consts::FRAC_PI_2)
}

fn steer_missiles(
    time: Res<Time>,
    mut missiles: Query<(&mut Missile, &mut Bullet, &mut Transform)>,
    enemies: Query<(Entity, &Enemy, &Transform), Without<Missile>>,
) {
    let dt = time.delta_secs();
    let alive = |e: Entity| {
        enemies
            .get(e)
            .ok()
            .filter(|(_, en, t)| en.hp > 0.0 && on_screen(t.translation.truncate(), -8.0))
            .map(|(_, _, t)| t.translation.truncate())
    };
    for (mut m, mut b, mut t) in &mut missiles {
        let pos = t.translation.truncate();
        let mut target_pos = m.target.and_then(alive);
        if target_pos.is_none() {
            m.target = enemies
                .iter()
                .filter(|(_, en, et)| en.hp > 0.0 && on_screen(et.translation.truncate(), -8.0))
                .min_by(|a, b| {
                    let da = a.2.translation.truncate().distance_squared(pos);
                    let db = b.2.translation.truncate().distance_squared(pos);
                    da.total_cmp(&db)
                })
                .map(|(e, _, _)| e);
            target_pos = m.target.and_then(alive);
        }
        let want = target_pos.map_or(Vec2::Y, |tp| (tp - pos).normalize_or(Vec2::Y));
        let cur = b.vel.normalize_or(Vec2::Y);
        let turn = cur.angle_to(want).clamp(-MISSILE_TURN_RATE * dt, MISSILE_TURN_RATE * dt);
        let speed = (b.vel.length() + MISSILE_ACCEL * dt).min(MISSILE_MAX_SPEED);
        b.vel = Vec2::from_angle(turn).rotate(cur) * speed;
        t.rotation = heading(b.vel);
    }
}

// --- Laser -----------------------------------------------------------------

#[derive(Component)]
struct LaserBeam;

fn spawn_laser(mut commands: Commands, shapes: Res<Shapes>) {
    commands
        .spawn((
            LaserBeam,
            Transform::from_xyz(0.0, 0.0, Z_LASER),
            Visibility::Hidden,
            DespawnOnExit(GameState::Playing),
        ))
        .with_children(|c| {
            c.spawn((
                Mesh2d(shapes.rect.clone()),
                MeshMaterial2d(shapes.mat(Pal::LaserGlow)),
                Transform::default(),
            ));
            c.spawn((
                Mesh2d(shapes.rect.clone()),
                MeshMaterial2d(shapes.mat(Pal::LaserCore)),
                Transform::from_xyz(0.0, 0.0, 0.1).with_scale(Vec3::new(0.4, 1.0, 1.0)),
            ));
        });
}

/// Beam that runs straight up from the nose and stops at the first enemy it touches,
/// dealing damage every frame.
fn laser(
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    stats: Res<PlayerStats>,
    mut score: ResMut<Score>,
    mut fx: MessageWriter<Fx>,
    player: Query<&Transform, (With<Player>, Without<LaserBeam>)>,
    mut beam: Query<(&mut Transform, &mut Visibility), With<LaserBeam>>,
    mut enemies: Query<(&mut Enemy, &Transform, Has<TallHitbox>), (Without<Player>, Without<LaserBeam>)>,
    mut score_acc: Local<f32>,
    mut spark_cd: Local<f32>,
) {
    let Ok((mut bt, mut vis)) = beam.single_mut() else {
        return;
    };
    let active = stats.sub == Some(SubWeapon::Laser) && fire_held(&keys);
    let Some(pt) = player.single().ok().filter(|_| active) else {
        *vis = Visibility::Hidden;
        return;
    };
    *vis = Visibility::Inherited;

    let dt = time.delta_secs();
    let (width, dps) = match stats.sub_level {
        1 => (8.0, 14.0),
        2 => (13.0, 22.0),
        _ => (18.0, 32.0),
    };
    let half_w = width / 2.0;
    let origin = pt.translation.truncate() + Vec2::new(0.0, 20.0);

    // Find the nearest enemy above the nose that overlaps the beam's column.
    let mut hit: Option<(Mut<Enemy>, f32)> = None;
    for (enemy, et, tall) in &mut enemies {
        if enemy.hp <= 0.0 {
            continue;
        }
        let ep = et.translation.truncate();
        let (gap, bottom) = if tall {
            ((ep.x - origin.x).abs(), ep.y - 34.0 - enemy.radius)
        } else {
            (((ep.x - origin.x).abs() - enemy.half_len).max(0.0), ep.y - enemy.radius)
        };
        let top = ep.y + enemy.radius;
        if gap >= enemy.radius + half_w || top < origin.y || bottom > HALF_H {
            continue;
        }
        let bottom = bottom.max(origin.y);
        if hit.as_ref().is_none_or(|(_, b)| bottom < *b) {
            hit = Some((enemy, bottom));
        }
    }

    let end_y = match hit {
        Some((mut enemy, bottom)) => {
            if !enemy.armored {
                enemy.hp -= dps * dt;
                *score_acc += 100.0 * dt;
            }
            *spark_cd -= dt;
            if *spark_cd <= 0.0 {
                *spark_cd = 0.05;
                fx.write(Fx::Spark { pos: Vec2::new(origin.x, bottom) });
            }
            bottom
        }
        None => HALF_H + 10.0,
    };
    let whole = score_acc.floor();
    if whole >= 1.0 {
        score.add(whole as u32);
        *score_acc -= whole;
    }

    let len = (end_y - origin.y).max(0.0);
    let flicker = 1.0 + 0.15 * (time.elapsed_secs() * 45.0).sin();
    bt.translation.x = origin.x;
    bt.translation.y = origin.y + len / 2.0;
    bt.scale = Vec3::new(width * flicker, len.max(0.001), 1.0);
}
