//! Regular enemies: their stats, motion paths and guns.

use std::f32::consts::{FRAC_PI_2, PI};

use bevy::prelude::*;

use crate::background::SCROLL_SPEED;
use crate::boss::Boss;
use crate::bullet::{BulletKind, angle_to, dir, fire, ring, spread};
use crate::fx::Fx;
use crate::pickups::{PickupKind, spawn_pickup};
use crate::player::Player;
use crate::rng::Rng;
use crate::shapes::{BOMBER, GUNBOAT, Pal, Shapes, fighter};
use crate::{GameState, HALF_H, HALF_W, Phase, Score, on_screen};

pub struct EnemyPlugin;

impl Plugin for EnemyPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, shoot.in_set(Phase::Act))
            .add_systems(Update, move_enemies.in_set(Phase::Move))
            .add_systems(Update, (enemy_deaths, cull).chain().in_set(Phase::Post));
    }
}

const Z_SHIP: f32 = 10.0;
const Z_PLANE: f32 = 20.0;

#[derive(Component)]
pub struct Enemy {
    pub hp: f32,
    /// Hit shape is a horizontal capsule: a segment of half-length `half_len` with this radius.
    pub radius: f32,
    pub half_len: f32,
    pub score: u32,
    pub drop: Option<PickupKind>,
    /// Takes no damage (e.g. boss entering).
    pub armored: bool,
    /// On the sea surface: the player can fly over it.
    pub ground: bool,
}

impl Enemy {
    /// Signed distance from `p` to this enemy's hit shape centred at `center`.
    pub fn distance(&self, center: Vec2, p: Vec2) -> f32 {
        let d = p - center;
        let dx = (d.x.abs() - self.half_len).max(0.0);
        Vec2::new(dx, d.y).length() - self.radius
    }
}

#[derive(Clone, Copy)]
pub enum Motion {
    Straight { vel: Vec2 },
    /// Fly down while weaving side to side.
    SineDive { speed: f32, amp: f32, freq: f32 },
    /// Quadratic Bézier from the spawn point via `ctrl` to `end`, then continue along the exit tangent.
    Swoop { ctrl: Vec2, end: Vec2, duration: f32 },
    /// Ease down to `stop_y`, hold, then accelerate away with `leave`.
    Hover { stop_y: f32, enter: f32, hold: f32, leave: Vec2 },
}

#[derive(Component)]
pub struct Mover {
    pub motion: Motion,
    pub t: f32,
    pub origin: Vec2,
    pub face_velocity: bool,
}

impl Mover {
    pub fn new(motion: Motion, origin: Vec2, face_velocity: bool) -> Self {
        Self { motion, t: 0.0, origin, face_velocity }
    }

    fn position(&self) -> Vec2 {
        let t = self.t;
        let o = self.origin;
        match self.motion {
            Motion::Straight { vel } => o + vel * t,
            Motion::SineDive { speed, amp, freq } => {
                Vec2::new(o.x + amp * (t * freq).sin(), o.y - speed * t)
            }
            Motion::Swoop { ctrl, end, duration } => {
                if t < duration {
                    let s = t / duration;
                    o * (1.0 - s) * (1.0 - s) + ctrl * 2.0 * s * (1.0 - s) + end * s * s
                } else {
                    let tangent = (end - ctrl) * 2.0 / duration;
                    end + tangent * (t - duration)
                }
            }
            Motion::Hover { stop_y, enter, hold, leave } => {
                if t < enter {
                    let s = t / enter;
                    let e = 1.0 - (1.0 - s) * (1.0 - s);
                    Vec2::new(o.x, o.y + (stop_y - o.y) * e)
                } else if t < enter + hold {
                    Vec2::new(o.x, stop_y)
                } else {
                    let d = t - enter - hold;
                    Vec2::new(o.x, stop_y) + leave * 0.5 * d * d
                }
            }
        }
    }
}

#[derive(Clone, Copy)]
pub enum Pattern {
    Aimed { speed: f32 },
    AimedSpread { n: u32, arc: f32, speed: f32 },
    Ring { n: u32, speed: f32 },
}

#[derive(Component)]
pub struct Shooter {
    pub pattern: Pattern,
    pub interval: f32,
    pub timer: f32,
    /// Rotates ring patterns between volleys.
    pub spin: f32,
}

#[derive(Clone, Copy, Debug)]
pub enum EnemyKind {
    Fighter,
    Ace,
    Bomber,
    Gunboat,
}

pub fn spawn_enemy(
    commands: &mut Commands,
    shapes: &Shapes,
    rng: &mut Rng,
    kind: EnemyKind,
    pos: Vec2,
    motion: Motion,
) {
    let (enemy, shooter, z, face) = match kind {
        EnemyKind::Fighter => (
            Enemy { hp: 3.0, radius: 12.0, half_len: 4.0, score: 100, drop: None, armored: false, ground: false },
            Shooter {
                pattern: Pattern::Aimed { speed: 185.0 },
                interval: rng.range(3.0, 4.2),
                timer: rng.range(0.5, 1.6),
                spin: 0.0,
            },
            Z_PLANE,
            true,
        ),
        EnemyKind::Ace => (
            Enemy {
                hp: 12.0,
                radius: 12.0,
                half_len: 4.0,
                score: 600,
                drop: Some(PickupKind::Power),
                armored: false,
                ground: false,
            },
            Shooter {
                pattern: Pattern::AimedSpread { n: 3, arc: 0.45, speed: 200.0 },
                interval: 1.9,
                timer: rng.range(0.4, 0.9),
                spin: 0.0,
            },
            Z_PLANE,
            true,
        ),
        EnemyKind::Bomber => (
            Enemy {
                hp: 45.0,
                radius: 14.0,
                half_len: 26.0,
                score: 1500,
                drop: Some(if rng.chance(0.5) { PickupKind::Missile } else { PickupKind::Laser }),
                armored: false,
                ground: false,
            },
            Shooter {
                pattern: Pattern::AimedSpread { n: 3, arc: 0.6, speed: 160.0 },
                interval: 2.5,
                timer: 0.9,
                spin: 0.0,
            },
            Z_PLANE - 1.0,
            false,
        ),
        EnemyKind::Gunboat => (
            Enemy {
                hp: 55.0,
                radius: 14.0,
                half_len: 0.0,
                score: 2000,
                drop: Some(PickupKind::Bomb),
                armored: false,
                ground: true,
            },
            Shooter {
                pattern: Pattern::Ring { n: 9, speed: 110.0 },
                interval: 3.2,
                timer: 1.2,
                spin: 0.0,
            },
            Z_SHIP,
            false,
        ),
    };

    let mut e = commands.spawn((
        Transform::from_translation(pos.extend(z)).with_rotation(Quat::from_rotation_z(PI)),
        Visibility::default(),
        Mover::new(motion, pos, face),
        DespawnOnExit(GameState::Playing),
    ));
    e.insert((enemy, shooter));
    match kind {
        EnemyKind::Fighter => shapes.attach(&mut e, &fighter(Pal::EnemyBody, Pal::EnemyWing)),
        EnemyKind::Ace => shapes.attach(&mut e, &fighter(Pal::RedBody, Pal::RedWing)),
        EnemyKind::Bomber => shapes.attach(&mut e, BOMBER),
        EnemyKind::Gunboat => {
            // Gunboats are tall: give them a vertical hit capsule by rotating the shape check.
            shapes.attach(&mut e, GUNBOAT);
            e.insert(TallHitbox);
        }
    }
}

/// Marks enemies whose hit capsule is vertical rather than horizontal.
#[derive(Component)]
pub struct TallHitbox;

/// Distance taking the hitbox orientation into account.
pub fn enemy_distance(enemy: &Enemy, tall: bool, center: Vec2, p: Vec2) -> f32 {
    if tall {
        let d = p - center;
        let dy = (d.y.abs() - 34.0).max(0.0);
        Vec2::new(d.x, dy).length() - enemy.radius
    } else {
        enemy.distance(center, p)
    }
}

fn move_enemies(time: Res<Time>, mut q: Query<(&mut Mover, &mut Transform)>) {
    let dt = time.delta_secs();
    for (mut m, mut t) in &mut q {
        let old = t.translation.truncate();
        m.t += dt;
        let new = m.position();
        t.translation.x = new.x;
        t.translation.y = new.y;
        if m.face_velocity {
            let d = new - old;
            if d.length_squared() > 1e-4 {
                t.rotation = Quat::from_rotation_z(d.y.atan2(d.x) - FRAC_PI_2);
            }
        }
    }
}

fn shoot(
    mut commands: Commands,
    time: Res<Time>,
    shapes: Res<Shapes>,
    player: Query<&Transform, With<Player>>,
    mut q: Query<(&Transform, &mut Shooter), Without<Boss>>,
) {
    let Ok(pt) = player.single() else {
        return;
    };
    let target = pt.translation.truncate();
    let dt = time.delta_secs();
    for (t, mut s) in &mut q {
        let pos = t.translation.truncate();
        s.timer -= dt;
        if s.timer > 0.0 {
            continue;
        }
        s.timer = s.interval;
        // Only shoot when visible and not from right on top of / behind the player.
        if !on_screen(pos, -16.0) || pos.y < target.y + 70.0 {
            continue;
        }
        let aim = angle_to(pos, target);
        match s.pattern {
            Pattern::Aimed { speed } => {
                fire(&mut commands, &shapes, pos, [dir(aim) * speed], BulletKind::Small, 0.0)
            }
            Pattern::AimedSpread { n, arc, speed } => fire(
                &mut commands,
                &shapes,
                pos,
                spread(aim, n, arc, speed),
                BulletKind::Small,
                0.0,
            ),
            Pattern::Ring { n, speed } => {
                fire(&mut commands, &shapes, pos, ring(n, s.spin, speed), BulletKind::Big, 0.0);
                s.spin += PI / n as f32;
            }
        }
    }
}

fn enemy_deaths(
    mut commands: Commands,
    shapes: Res<Shapes>,
    mut score: ResMut<Score>,
    mut fx: MessageWriter<Fx>,
    q: Query<(Entity, &Enemy, &Transform), Without<Boss>>,
) {
    for (e, enemy, t) in &q {
        if enemy.hp > 0.0 {
            continue;
        }
        let pos = t.translation.truncate();
        score.add(enemy.score);
        fx.write(Fx::Explosion { pos, size: enemy.radius * 2.0 + enemy.half_len });
        if let Some(kind) = enemy.drop {
            spawn_pickup(&mut commands, &shapes, pos, kind);
        }
        commands.entity(e).despawn();
    }
}

fn cull(mut commands: Commands, q: Query<(Entity, &Mover, &Transform, &Enemy), Without<Boss>>) {
    for (e, m, t, enemy) in &q {
        if enemy.hp <= 0.0 {
            continue; // already handled this frame
        }
        let p = t.translation.truncate();
        let gone = p.y < -HALF_H - 80.0
            || p.x.abs() > HALF_W + 140.0
            || (m.t > 4.0 && p.y > HALF_H + 120.0);
        if gone {
            commands.entity(e).despawn();
        }
    }
}

/// Gunboats sail with the sea scroll.
pub fn ship_motion() -> Motion {
    Motion::Straight { vel: Vec2::new(0.0, -SCROLL_SPEED - 12.0) }
}
