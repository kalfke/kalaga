//! The player's plane: movement, focus mode, shooting, bombs, lives and respawning.

use bevy::prelude::*;

use crate::boss::Boss;
use crate::bullet::{EnemyBullet, spawn_player_bullet};
use crate::enemy::Enemy;
use crate::fx::Fx;
use crate::shapes::{PLAYER, Pal, Shapes};
use crate::{GameState, HALF_H, HALF_W, Phase, Score};

pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<PlayerKilled>()
            .add_systems(OnEnter(GameState::Playing), (reset_stats, spawn_player).chain())
            .add_systems(
                Update,
                (move_player, shoot, bomb, blink_and_hitbox).in_set(Phase::Act),
            )
            .add_systems(Update, (on_killed, respawn).chain().in_set(Phase::Post));
    }
}

pub const SPEED: f32 = 290.0;
pub const FOCUS_SPEED: f32 = 130.0;
pub const HITBOX_RADIUS: f32 = 3.0;
pub const MAX_POWER: u8 = 4;
pub const MAX_BOMBS: u32 = 5;
pub const MAX_SUB_LEVEL: u8 = 3;
const FIRE_INTERVAL: f32 = 0.075;
const SHOT_SPEED: f32 = 950.0;
const RESPAWN_DELAY: f32 = 1.4;
const RESPAWN_INVULN: f32 = 3.0;
const BOMB_INVULN: f32 = 2.0;
const BOMB_DAMAGE: f32 = 25.0;
const START_LIVES: u32 = 3;
const START_BOMBS: u32 = 3;
const Z_PLAYER: f32 = 30.0;

#[derive(Component)]
pub struct Player {
    fire_cd: f32,
    pub invuln: f32,
}

#[derive(Component)]
struct HitboxMarker;

#[derive(Resource)]
pub struct PlayerStats {
    pub lives: u32,
    pub bombs: u32,
    pub power: u8,
    /// Secondary weapon fired alongside the main gun, and its level (1..=MAX_SUB_LEVEL).
    pub sub: Option<SubWeapon>,
    pub sub_level: u8,
    respawn_timer: Option<f32>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SubWeapon {
    Missile,
    Laser,
}

impl PlayerStats {
    /// Picking up the weapon already held levels it up; a different one swaps but keeps the level.
    pub fn equip(&mut self, weapon: SubWeapon) {
        if self.sub == Some(weapon) {
            self.sub_level = (self.sub_level + 1).min(MAX_SUB_LEVEL);
        } else {
            self.sub = Some(weapon);
            self.sub_level = self.sub_level.max(1);
        }
    }

    pub fn sub_label(&self) -> String {
        let name = match self.sub {
            None => return String::new(),
            Some(SubWeapon::Missile) => "MSL",
            Some(SubWeapon::Laser) => "LSR",
        };
        if self.sub_level >= MAX_SUB_LEVEL { format!("{name} MAX") } else { format!("{name} {}", self.sub_level) }
    }
}

#[derive(Message)]
pub struct PlayerKilled {
    pub pos: Vec2,
}

fn reset_stats(mut commands: Commands) {
    commands.insert_resource(PlayerStats {
        lives: START_LIVES,
        bombs: START_BOMBS,
        power: 1,
        sub: None,
        sub_level: 0,
        respawn_timer: None,
    });
}

fn spawn_player(mut commands: Commands, shapes: Res<Shapes>) {
    spawn_player_at(&mut commands, &shapes, Vec2::new(0.0, -HALF_H + 90.0), 1.0);
}

fn spawn_player_at(commands: &mut Commands, shapes: &Shapes, pos: Vec2, invuln: f32) {
    let mut e = commands.spawn((
        Player { fire_cd: 0.0, invuln },
        Transform::from_translation(pos.extend(Z_PLAYER)),
        Visibility::default(),
        DespawnOnExit(GameState::Playing),
    ));
    shapes.attach(&mut e, PLAYER);
    e.with_children(|c| {
        c.spawn((
            HitboxMarker,
            Mesh2d(shapes.circle.clone()),
            MeshMaterial2d(shapes.mat(Pal::HitboxRing)),
            Transform::from_xyz(0.0, 0.0, 1.0).with_scale(Vec3::splat(HITBOX_RADIUS * 2.0 + 3.0)),
            Visibility::Hidden,
        ))
        .with_child((
            Mesh2d(shapes.circle.clone()),
            MeshMaterial2d(shapes.mat(Pal::White)),
            Transform::from_xyz(0.0, 0.0, 0.1).with_scale(Vec3::splat(0.6)),
        ));
    });
}

pub fn focused(keys: &ButtonInput<KeyCode>) -> bool {
    keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight])
}

pub fn fire_held(keys: &ButtonInput<KeyCode>) -> bool {
    keys.any_pressed([KeyCode::KeyZ, KeyCode::Space, KeyCode::KeyJ])
}

fn move_player(
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut q: Query<(&mut Transform, &mut Player)>,
) {
    let Ok((mut t, mut player)) = q.single_mut() else {
        return;
    };
    let mut d = Vec2::ZERO;
    if keys.any_pressed([KeyCode::ArrowLeft, KeyCode::KeyA]) {
        d.x -= 1.0;
    }
    if keys.any_pressed([KeyCode::ArrowRight, KeyCode::KeyD]) {
        d.x += 1.0;
    }
    if keys.any_pressed([KeyCode::ArrowUp, KeyCode::KeyW]) {
        d.y += 1.0;
    }
    if keys.any_pressed([KeyCode::ArrowDown, KeyCode::KeyS]) {
        d.y -= 1.0;
    }
    let speed = if focused(&keys) { FOCUS_SPEED } else { SPEED };
    let dt = time.delta_secs();
    let p = t.translation.truncate() + d.normalize_or_zero() * speed * dt;
    t.translation.x = p.x.clamp(-HALF_W + 16.0, HALF_W - 16.0);
    t.translation.y = p.y.clamp(-HALF_H + 20.0, HALF_H - 40.0);
    // Bank slightly when moving sideways.
    t.rotation = Quat::from_rotation_y(d.x * 0.5);
    player.invuln = (player.invuln - dt).max(0.0);
    player.fire_cd -= dt;
}

fn shoot(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    shapes: Res<Shapes>,
    stats: Res<PlayerStats>,
    mut q: Query<(&Transform, &mut Player)>,
) {
    let Ok((t, mut player)) = q.single_mut() else {
        return;
    };
    if !fire_held(&keys) || player.fire_cd > 0.0 {
        return;
    }
    player.fire_cd = FIRE_INTERVAL;
    let pos = t.translation.truncate() + Vec2::new(0.0, 18.0);
    // Focus narrows the spread.
    let tight = if focused(&keys) { 0.35 } else { 1.0 };
    let up = std::f32::consts::FRAC_PI_2;
    let mut shot = |dx: f32, angle_deg: f32, dmg: f32| {
        let a = up + angle_deg.to_radians() * tight;
        let v = Vec2::new(a.cos(), a.sin()) * SHOT_SPEED;
        spawn_player_bullet(&mut commands, &shapes, pos + Vec2::new(dx, 0.0), v, dmg);
    };
    shot(-5.0, 0.0, 1.0);
    shot(5.0, 0.0, 1.0);
    if stats.power >= 2 {
        shot(-10.0, 6.0, 0.8);
        shot(10.0, -6.0, 0.8);
    }
    if stats.power >= 3 {
        shot(-14.0, 13.0, 0.7);
        shot(14.0, -13.0, 0.7);
    }
    if stats.power >= 4 {
        shot(-12.0, 0.0, 1.0);
        shot(12.0, 0.0, 1.0);
        shot(-16.0, 22.0, 0.6);
        shot(16.0, -22.0, 0.6);
    }
}

fn bomb(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    mut stats: ResMut<PlayerStats>,
    mut score: ResMut<Score>,
    mut fx: MessageWriter<Fx>,
    mut player: Query<&mut Player>,
    bullets: Query<(Entity, &Transform), With<EnemyBullet>>,
    mut enemies: Query<(&mut Enemy, &Transform, Has<Boss>)>,
) {
    if !keys.any_just_pressed([KeyCode::KeyX, KeyCode::KeyK]) || stats.bombs == 0 {
        return;
    }
    let Ok(mut player) = player.single_mut() else {
        return;
    };
    stats.bombs -= 1;
    player.invuln = player.invuln.max(BOMB_INVULN);
    fx.write(Fx::Flash);
    for (i, (e, t)) in bullets.iter().enumerate() {
        score.add(10);
        if i % 4 == 0 {
            fx.write(Fx::Spark { pos: t.translation.truncate() });
        }
        commands.entity(e).despawn();
    }
    for (mut enemy, t, is_boss) in &mut enemies {
        if crate::on_screen(t.translation.truncate(), -10.0) && !enemy.armored {
            enemy.hp -= if is_boss { BOMB_DAMAGE * 1.5 } else { BOMB_DAMAGE };
        }
    }
}

fn blink_and_hitbox(
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut players: Query<(&Player, &mut Visibility), Without<HitboxMarker>>,
    mut hitbox: Query<&mut Visibility, With<HitboxMarker>>,
) {
    let Ok((player, mut vis)) = players.single_mut() else {
        return;
    };
    let blink_on = player.invuln > 0.0 && (time.elapsed_secs() * 16.0) as i32 % 2 == 0;
    *vis = if blink_on { Visibility::Hidden } else { Visibility::Inherited };
    if let Ok(mut hv) = hitbox.single_mut() {
        *hv = if focused(&keys) { Visibility::Inherited } else { Visibility::Hidden };
    }
}

fn on_killed(
    mut commands: Commands,
    mut msgs: MessageReader<PlayerKilled>,
    mut stats: ResMut<PlayerStats>,
    mut fx: MessageWriter<Fx>,
    players: Query<Entity, With<Player>>,
) {
    let Some(msg) = msgs.read().last() else {
        return;
    };
    if stats.respawn_timer.is_some() {
        return;
    }
    for e in &players {
        commands.entity(e).despawn();
    }
    fx.write(Fx::Explosion { pos: msg.pos, size: 40.0 });
    stats.lives = stats.lives.saturating_sub(1);
    stats.power = stats.power.saturating_sub(1).max(1);
    stats.sub_level = stats.sub_level.saturating_sub(1);
    if stats.sub_level == 0 {
        stats.sub = None;
    }
    stats.bombs = stats.bombs.max(START_BOMBS - 1);
    stats.respawn_timer = Some(RESPAWN_DELAY);
}

fn respawn(
    mut commands: Commands,
    time: Res<Time>,
    shapes: Res<Shapes>,
    mut stats: ResMut<PlayerStats>,
    mut next: ResMut<NextState<GameState>>,
) {
    let Some(timer) = stats.respawn_timer.as_mut() else {
        return;
    };
    *timer -= time.delta_secs();
    if *timer > 0.0 {
        return;
    }
    stats.respawn_timer = None;
    if stats.lives == 0 {
        next.set(GameState::GameOver);
    } else {
        spawn_player_at(&mut commands, &shapes, Vec2::new(0.0, -HALF_H + 90.0), RESPAWN_INVULN);
    }
}
