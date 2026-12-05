//! The end-of-level boss: a giant four-engine bomber with three attack phases.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;

use crate::bullet::{BulletKind, EnemyBullet, angle_to, dir, fire, ring, spread};
use crate::enemy::Enemy;
use crate::fx::Fx;
use crate::player::Player;
use crate::rng::Rng;
use crate::shapes::{BOSS, Shapes};
use crate::{GameState, HALF_H, Phase, Score};

pub struct BossPlugin;

impl Plugin for BossPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(GameState::Playing), |mut c: Commands| {
            c.insert_resource(VictoryTimer(None))
        })
        .add_systems(Update, (boss_ai, boss_death).chain().in_set(Phase::Act))
        .add_systems(Update, victory_countdown.in_set(Phase::Post));
    }
}

pub const BOSS_HP: f32 = 1400.0;
const HOME_Y: f32 = 190.0;
const ENTER_SPEED: f32 = 55.0;
const Z_BOSS: f32 = 18.0;
const DEATH_DURATION: f32 = 2.8;
const DEFEAT_SCORE: u32 = 50_000;

#[derive(Component)]
pub struct Boss {
    t: f32,
    pub phase: u8,
    pub max_hp: f32,
    entering: bool,
    timers: [f32; 3],
    angle: f32,
    spin_dir: f32,
    alt: bool,
    dying: Option<f32>,
    next_boom: f32,
}

#[derive(Resource)]
struct VictoryTimer(Option<f32>);

pub fn spawn_boss(commands: &mut Commands, shapes: &Shapes) {
    let mut e = commands.spawn((
        Boss {
            t: 0.0,
            phase: 1,
            max_hp: BOSS_HP,
            entering: true,
            timers: [1.0, 1.5, 2.5],
            angle: 0.0,
            spin_dir: 1.0,
            alt: false,
            dying: None,
            next_boom: 0.0,
        },
        Enemy {
            hp: BOSS_HP,
            radius: 24.0,
            half_len: 125.0,
            score: 0,
            drop: None,
            armored: true,
            ground: false,
        },
        Transform::from_xyz(0.0, HALF_H + 140.0, Z_BOSS).with_rotation(Quat::from_rotation_z(PI)),
        Visibility::default(),
        DespawnOnExit(GameState::Playing),
    ));
    shapes.attach(&mut e, BOSS);
}

fn clear_bullets(commands: &mut Commands, fx: &mut MessageWriter<Fx>, score: &mut Score, bullets: &Query<(Entity, &Transform), (With<EnemyBullet>, Without<Boss>)>) {
    for (i, (e, t)) in bullets.iter().enumerate() {
        score.add(10);
        if i % 3 == 0 {
            fx.write(Fx::Spark { pos: t.translation.truncate() });
        }
        commands.entity(e).despawn();
    }
}

fn boss_ai(
    mut commands: Commands,
    time: Res<Time>,
    shapes: Res<Shapes>,
    mut score: ResMut<Score>,
    mut fx: MessageWriter<Fx>,
    player: Query<&Transform, (With<Player>, Without<Boss>)>,
    bullets: Query<(Entity, &Transform), (With<EnemyBullet>, Without<Boss>)>,
    mut q: Query<(&mut Boss, &mut Enemy, &mut Transform)>,
) {
    let Ok((mut boss, mut enemy, mut t)) = q.single_mut() else {
        return;
    };
    if boss.dying.is_some() {
        return;
    }
    let dt = time.delta_secs();

    if boss.entering {
        t.translation.y -= ENTER_SPEED * dt;
        if t.translation.y <= HOME_Y {
            t.translation.y = HOME_Y;
            boss.entering = false;
            enemy.armored = false;
        }
        return;
    }

    if enemy.hp <= 0.0 {
        boss.dying = Some(0.0);
        enemy.armored = true;
        clear_bullets(&mut commands, &mut fx, &mut score, &bullets);
        return;
    }

    boss.t += dt;
    t.translation.x = 95.0 * (boss.t * 0.45).sin();
    t.translation.y = HOME_Y + 12.0 * (boss.t * 0.9).sin();

    let frac = enemy.hp / boss.max_hp;
    let phase = if frac > 0.66 { 1 } else if frac > 0.33 { 2 } else { 3 };
    if phase != boss.phase {
        boss.phase = phase;
        boss.timers = [1.2, 1.6, 2.0];
        fx.write(Fx::Explosion { pos: t.translation.truncate() + Vec2::new(0.0, -10.0), size: 50.0 });
        clear_bullets(&mut commands, &mut fx, &mut score, &bullets);
        return;
    }

    // Player target; if the player is respawning, aim straight down.
    let pos = t.translation.truncate();
    let target = player.single().map(|p| p.translation.truncate()).unwrap_or(pos - Vec2::Y * 500.0);
    let nose = pos + Vec2::new(0.0, -70.0);
    let center = pos + Vec2::new(0.0, -30.0);
    let wings = [pos + Vec2::new(-75.0, -6.0), pos + Vec2::new(75.0, -6.0)];

    for timer in &mut boss.timers {
        *timer -= dt;
    }
    let c = &mut commands;
    let s = &*shapes;

    match boss.phase {
        1 => {
            if boss.timers[0] <= 0.0 {
                boss.timers[0] = 1.7;
                fire(c, s, nose, spread(angle_to(nose, target), 5, 0.8, 180.0), BulletKind::Small, 0.0);
            }
            if boss.timers[1] <= 0.0 {
                boss.timers[1] = 0.7;
                boss.alt = !boss.alt;
                let w = wings[boss.alt as usize];
                fire(c, s, w, [dir(angle_to(w, target)) * 240.0], BulletKind::Small, 0.0);
            }
            if boss.timers[2] <= 0.0 {
                boss.timers[2] = 4.5;
                boss.angle += 0.3;
                fire(c, s, center, ring(12, boss.angle, 100.0), BulletKind::Big, 0.0);
            }
        }
        2 => {
            if boss.timers[0] <= 0.0 {
                boss.timers[0] = 0.13;
                boss.angle += 0.21;
                let a = boss.angle;
                fire(c, s, center, [dir(a) * 150.0, dir(a + PI) * 150.0], BulletKind::Small, 0.0);
            }
            if boss.timers[1] <= 0.0 {
                boss.timers[1] = 2.6;
                for w in wings {
                    fire(c, s, w, spread(angle_to(w, target), 3, 0.5, 160.0), BulletKind::Big, 0.0);
                }
            }
        }
        _ => {
            if boss.timers[2] <= 0.0 {
                boss.timers[2] = 2.6;
                boss.spin_dir = -boss.spin_dir;
            }
            if boss.timers[0] <= 0.0 {
                boss.timers[0] = 0.18;
                boss.angle += 0.17 * boss.spin_dir;
                let a = boss.angle;
                fire(
                    c,
                    s,
                    center,
                    (0..3).map(|i| dir(a + i as f32 * TAU / 3.0) * 160.0),
                    BulletKind::Small,
                    0.0,
                );
            }
            if boss.timers[1] <= 0.0 {
                boss.timers[1] = 1.8;
                for (i, w) in wings.into_iter().enumerate() {
                    let curve = if i == 0 { 0.55 } else { -0.55 };
                    fire(c, s, w, ring(6, boss.angle, 115.0), BulletKind::Small, curve);
                }
                fire(c, s, nose, spread(angle_to(nose, target), 3, 0.25, 260.0), BulletKind::Big, 0.0);
            }
        }
    }
}

fn boss_death(
    mut commands: Commands,
    time: Res<Time>,
    mut rng: ResMut<Rng>,
    mut score: ResMut<Score>,
    mut fx: MessageWriter<Fx>,
    mut victory: ResMut<VictoryTimer>,
    mut q: Query<(Entity, &mut Boss, &mut Transform)>,
) {
    let Ok((e, mut boss, mut t)) = q.single_mut() else {
        return;
    };
    let Some(elapsed) = boss.dying.as_mut() else {
        return;
    };
    let dt = time.delta_secs();
    *elapsed += dt;
    let elapsed = *elapsed;
    t.translation.y -= 18.0 * dt;
    t.translation.x += (elapsed * 40.0).sin() * 1.5;
    let pos = t.translation.truncate();

    boss.next_boom -= dt;
    if boss.next_boom <= 0.0 {
        boss.next_boom = 0.1;
        let off = Vec2::new(rng.range(-135.0, 135.0), rng.range(-70.0, 70.0));
        fx.write(Fx::Explosion { pos: pos + off, size: rng.range(22.0, 45.0) });
    }

    if elapsed >= DEATH_DURATION {
        fx.write(Fx::Flash);
        fx.write(Fx::Explosion { pos, size: 150.0 });
        for x in [-110.0, -55.0, 55.0, 110.0] {
            fx.write(Fx::Explosion { pos: pos + Vec2::new(x, 10.0), size: 60.0 });
        }
        score.add(DEFEAT_SCORE);
        victory.0 = Some(2.5);
        commands.entity(e).despawn();
    }
}

fn victory_countdown(
    time: Res<Time>,
    mut timer: ResMut<VictoryTimer>,
    mut next: ResMut<NextState<GameState>>,
) {
    if let Some(t) = timer.0.as_mut() {
        *t -= time.delta_secs();
        if *t <= 0.0 {
            timer.0 = None;
            next.set(GameState::Victory);
        }
    }
}
