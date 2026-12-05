//! Level 1 timeline: when and where each enemy appears, followed by the boss.

use bevy::prelude::*;

use crate::boss::spawn_boss;
use crate::enemy::{EnemyKind, Motion, ship_motion, spawn_enemy};
use crate::rng::Rng;
use crate::shapes::Shapes;
use crate::{GameState, HALF_H, HALF_W, Phase};

pub struct LevelPlugin;

impl Plugin for LevelPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(GameState::Playing), start_level)
            .add_systems(Update, (run_timeline, debug_skip).in_set(Phase::Act));
    }
}

/// Seconds into the level when the boss warning starts and the boss appears.
pub const BOSS_WARNING: f32 = 92.0;
pub const BOSS_TIME: f32 = 96.0;

struct SpawnEvent {
    time: f32,
    kind: EnemyKind,
    pos: Vec2,
    motion: Motion,
}

#[derive(Resource)]
pub struct Level {
    pub t: f32,
    next: usize,
    events: Vec<SpawnEvent>,
    boss_spawned: bool,
}

impl Level {
    pub fn warning_active(&self) -> bool {
        self.t >= BOSS_WARNING && self.t < BOSS_TIME + 1.0
    }
}

fn start_level(mut commands: Commands) {
    commands.insert_resource(Level { t: 0.0, next: 0, events: build_timeline(), boss_spawned: false });
}

fn run_timeline(
    mut commands: Commands,
    time: Res<Time>,
    shapes: Res<Shapes>,
    mut rng: ResMut<Rng>,
    mut level: ResMut<Level>,
) {
    level.t += time.delta_secs();
    while level.next < level.events.len() && level.events[level.next].time <= level.t {
        let ev = &level.events[level.next];
        spawn_enemy(&mut commands, &shapes, &mut rng, ev.kind, ev.pos, ev.motion);
        level.next += 1;
    }
    if !level.boss_spawned && level.t >= BOSS_TIME {
        level.boss_spawned = true;
        spawn_boss(&mut commands, &shapes);
    }
}

/// F9 jumps straight to the boss warning (for testing).
fn debug_skip(keys: Res<ButtonInput<KeyCode>>, mut level: ResMut<Level>) {
    if keys.just_pressed(KeyCode::F9) && level.t < BOSS_WARNING {
        level.t = BOSS_WARNING;
        level.next = level.events.len();
    }
}

// ---------------------------------------------------------------------------
// Formation helpers
// ---------------------------------------------------------------------------

const TOP: f32 = HALF_H + 40.0;

struct Builder {
    events: Vec<SpawnEvent>,
}

impl Builder {
    fn add(&mut self, time: f32, kind: EnemyKind, pos: Vec2, motion: Motion) {
        self.events.push(SpawnEvent { time, kind, pos, motion });
    }

    /// A stream of fighters entering from a top corner and curving across the screen.
    fn swoop(&mut self, time: f32, from_left: bool, count: u32, kind: EnemyKind) {
        let s = if from_left { -1.0 } else { 1.0 };
        for i in 0..count {
            self.add(
                time + i as f32 * 0.32,
                kind,
                Vec2::new(s * (HALF_W - 40.0), TOP),
                Motion::Swoop {
                    ctrl: Vec2::new(s * (HALF_W - 60.0), -HALF_H * 0.6),
                    end: Vec2::new(-s * (HALF_W + 60.0), 60.0),
                    duration: 3.2,
                },
            );
        }
    }

    /// A V of fighters diving straight down.
    fn vee(&mut self, time: f32, x: f32, size: u32, speed: f32) {
        for i in 0..size {
            let rank = (i as f32 / 2.0).ceil();
            let side = if i % 2 == 0 { 1.0 } else { -1.0 };
            let pos = Vec2::new(x + side * rank * 34.0, TOP + rank * 30.0);
            self.add(time, EnemyKind::Fighter, pos, Motion::Straight { vel: Vec2::new(0.0, -speed) });
        }
    }

    /// A column of weaving fighters.
    fn sine_column(&mut self, time: f32, x: f32, count: u32) {
        for i in 0..count {
            self.add(
                time + i as f32 * 0.45,
                EnemyKind::Fighter,
                Vec2::new(x, TOP),
                Motion::SineDive { speed: 140.0, amp: 70.0, freq: 2.4 },
            );
        }
    }

    /// An enemy that descends, holds position while shooting, then leaves sideways.
    fn hover(&mut self, time: f32, kind: EnemyKind, x: f32, stop_y: f32, hold: f32) {
        let leave = Vec2::new(if x < 0.0 { -60.0 } else { 60.0 }, 40.0);
        self.add(time, kind, Vec2::new(x, TOP + 30.0), Motion::Hover { stop_y, enter: 2.0, hold, leave });
    }

    fn gunboat(&mut self, time: f32, x: f32) {
        self.add(time, EnemyKind::Gunboat, Vec2::new(x, HALF_H + 60.0), ship_motion());
    }

    /// Fighters crossing horizontally in a line.
    fn cross(&mut self, time: f32, from_left: bool, y: f32, count: u32) {
        let s = if from_left { -1.0 } else { 1.0 };
        for i in 0..count {
            self.add(
                time + i as f32 * 0.28,
                EnemyKind::Fighter,
                Vec2::new(s * (HALF_W + 30.0), y),
                Motion::Straight { vel: Vec2::new(-s * 210.0, -40.0) },
            );
        }
    }
}

fn build_timeline() -> Vec<SpawnEvent> {
    use EnemyKind::*;
    let mut b = Builder { events: Vec::new() };

    // --- Opening: light fighter waves ---
    b.swoop(3.0, true, 5, Fighter);
    b.swoop(6.5, false, 5, Fighter);
    b.vee(10.0, 0.0, 5, 150.0);
    b.sine_column(13.5, -120.0, 4);
    b.sine_column(14.0, 120.0, 4);
    b.hover(18.0, Ace, 0.0, 180.0, 3.0);

    // --- First bomber ---
    b.hover(22.0, Bomber, -90.0, 200.0, 4.0);
    b.swoop(24.0, false, 4, Fighter);
    b.cross(27.0, true, 150.0, 6);

    // --- Gunboats on the sea ---
    b.gunboat(30.0, -130.0);
    b.gunboat(31.5, 140.0);
    b.vee(33.0, -110.0, 5, 160.0);
    b.vee(34.5, 110.0, 5, 160.0);
    b.hover(37.0, Ace, -140.0, 220.0, 2.5);
    b.hover(37.0, Ace, 140.0, 220.0, 2.5);

    // --- Bomber pair with escort ---
    b.hover(41.0, Bomber, -110.0, 210.0, 4.5);
    b.hover(41.5, Bomber, 110.0, 160.0, 4.5);
    b.sine_column(44.0, 0.0, 6);
    b.cross(47.0, false, 200.0, 7);

    // --- Convoy ---
    b.gunboat(50.0, -170.0);
    b.gunboat(51.0, 0.0);
    b.gunboat(52.0, 170.0);
    b.swoop(53.0, true, 5, Fighter);
    b.swoop(54.5, false, 5, Fighter);
    b.hover(57.0, Ace, 0.0, 240.0, 3.0);

    // --- Dense section ---
    b.hover(61.0, Bomber, 0.0, 220.0, 5.0);
    b.cross(62.0, true, 120.0, 6);
    b.cross(63.5, false, 240.0, 6);
    b.vee(66.0, -130.0, 7, 170.0);
    b.vee(66.0, 130.0, 7, 170.0);
    b.gunboat(68.0, -90.0);
    b.gunboat(68.0, 90.0);
    b.hover(70.0, Ace, -150.0, 200.0, 2.5);
    b.hover(70.5, Ace, 150.0, 200.0, 2.5);

    // --- Final rush ---
    b.swoop(74.0, true, 6, Fighter);
    b.swoop(74.0, false, 6, Fighter);
    b.hover(77.0, Bomber, -120.0, 230.0, 4.0);
    b.hover(77.0, Bomber, 120.0, 230.0, 4.0);
    b.sine_column(80.0, -60.0, 5);
    b.sine_column(80.5, 60.0, 5);
    b.cross(84.0, true, 180.0, 8);
    b.hover(86.0, Ace, 0.0, 200.0, 3.0);

    b.events.sort_by(|a, b| a.time.total_cmp(&b.time));
    b.events
}
