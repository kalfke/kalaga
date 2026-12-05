#![allow(clippy::too_many_arguments, clippy::type_complexity)]

mod background;
mod boss;
mod bullet;
mod collision;
mod enemy;
mod fx;
mod hud;
mod level;
mod pickups;
mod player;
mod rng;
mod shapes;
mod weapons;

use bevy::prelude::*;
use bevy::window::WindowResolution;

pub const WIDTH: f32 = 480.0;
pub const HEIGHT: f32 = 720.0;
pub const HALF_W: f32 = WIDTH / 2.0;
pub const HALF_H: f32 = HEIGHT / 2.0;

#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum GameState {
    #[default]
    Title,
    Playing,
    GameOver,
    Victory,
}

/// Ordering of gameplay systems within a frame while playing.
#[derive(SystemSet, Debug, Clone, PartialEq, Eq, Hash)]
pub enum Phase {
    /// Spawning from the level timeline, input, AI decisions, firing.
    Act,
    /// Applying velocities / motion paths.
    Move,
    /// Hit detection.
    Collide,
    /// Deaths, drops, cleanup.
    Post,
}

#[derive(Resource, Default)]
pub struct Score {
    pub value: u32,
    pub hi: u32,
}

impl Score {
    pub fn add(&mut self, points: u32) {
        self.value += points;
        self.hi = self.hi.max(self.value);
    }
}

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Kalaga".into(),
                resolution: WindowResolution::new(WIDTH as u32, HEIGHT as u32),
                resizable: false,
                ..default()
            }),
            ..default()
        }))
        .insert_resource(ClearColor(Color::srgb(0.07, 0.27, 0.45)))
        .init_state::<GameState>()
        .init_resource::<Score>()
        .insert_resource(rng::Rng::new(0x5EED_1941))
        .configure_sets(
            Update,
            (Phase::Act, Phase::Move, Phase::Collide, Phase::Post)
                .chain()
                .run_if(in_state(GameState::Playing)),
        )
        .add_plugins((
            shapes::ShapesPlugin,
            background::BackgroundPlugin,
            fx::FxPlugin,
            bullet::BulletPlugin,
            player::PlayerPlugin,
            enemy::EnemyPlugin,
            level::LevelPlugin,
            boss::BossPlugin,
            collision::CollisionPlugin,
            pickups::PickupsPlugin,
            hud::HudPlugin,
            weapons::WeaponsPlugin,
        ))
        .add_systems(Startup, spawn_camera)
        .add_systems(OnEnter(GameState::Playing), reset_score)
        .run();
}

fn spawn_camera(mut commands: Commands) {
    commands.spawn(Camera2d);
}

fn reset_score(mut score: ResMut<Score>) {
    score.value = 0;
}

/// True if a point is inside the visible play field, with an optional margin.
pub fn on_screen(p: Vec2, margin: f32) -> bool {
    p.x.abs() < HALF_W + margin && p.y.abs() < HALF_H + margin
}
