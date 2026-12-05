//! Shared meshes, palette materials and the procedural "part lists" that make up every plane/ship.

use bevy::platform::collections::HashMap;
use bevy::prelude::*;

pub struct ShapesPlugin;

impl Plugin for ShapesPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PreStartup, build_shapes);
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Pal {
    PlayerBody,
    PlayerWing,
    PlayerAccent,
    Canopy,
    Prop,
    EnemyBody,
    EnemyWing,
    EnemyAccent,
    RedBody,
    RedWing,
    BomberBody,
    BomberWing,
    ShipHull,
    ShipDeck,
    Turret,
    BossBody,
    BossWing,
    BossAccent,
    PlayerShot,
    EnemyShot,
    EnemyShotBig,
    ShotCore,
    PowerUp,
    BombPickup,
    MissilePickup,
    LaserPickup,
    Missile,
    LaserGlow,
    LaserCore,
    HitboxRing,
    White,
    Island,
    IslandDark,
    Sand,
    Shallow,
    Wave,
    Cloud,
    Wake,
}

impl Pal {
    const ALL: [Pal; 38] = [
        Pal::PlayerBody,
        Pal::PlayerWing,
        Pal::PlayerAccent,
        Pal::Canopy,
        Pal::Prop,
        Pal::EnemyBody,
        Pal::EnemyWing,
        Pal::EnemyAccent,
        Pal::RedBody,
        Pal::RedWing,
        Pal::BomberBody,
        Pal::BomberWing,
        Pal::ShipHull,
        Pal::ShipDeck,
        Pal::Turret,
        Pal::BossBody,
        Pal::BossWing,
        Pal::BossAccent,
        Pal::PlayerShot,
        Pal::EnemyShot,
        Pal::EnemyShotBig,
        Pal::ShotCore,
        Pal::PowerUp,
        Pal::BombPickup,
        Pal::MissilePickup,
        Pal::LaserPickup,
        Pal::Missile,
        Pal::LaserGlow,
        Pal::LaserCore,
        Pal::HitboxRing,
        Pal::White,
        Pal::Island,
        Pal::IslandDark,
        Pal::Sand,
        Pal::Shallow,
        Pal::Wave,
        Pal::Cloud,
        Pal::Wake,
    ];

    pub fn color(self) -> Color {
        match self {
            Pal::PlayerBody => Color::srgb(0.78, 0.82, 0.9),
            Pal::PlayerWing => Color::srgb(0.55, 0.62, 0.76),
            Pal::PlayerAccent => Color::srgb(0.15, 0.25, 0.62),
            Pal::Canopy => Color::srgb(0.3, 0.78, 0.96),
            Pal::Prop => Color::srgb(0.18, 0.18, 0.2),
            Pal::EnemyBody => Color::srgb(0.46, 0.5, 0.3),
            Pal::EnemyWing => Color::srgb(0.36, 0.42, 0.24),
            Pal::EnemyAccent => Color::srgb(0.88, 0.86, 0.78),
            Pal::RedBody => Color::srgb(0.82, 0.22, 0.16),
            Pal::RedWing => Color::srgb(0.62, 0.12, 0.1),
            Pal::BomberBody => Color::srgb(0.52, 0.54, 0.47),
            Pal::BomberWing => Color::srgb(0.41, 0.43, 0.37),
            Pal::ShipHull => Color::srgb(0.43, 0.45, 0.5),
            Pal::ShipDeck => Color::srgb(0.6, 0.52, 0.4),
            Pal::Turret => Color::srgb(0.24, 0.25, 0.28),
            Pal::BossBody => Color::srgb(0.34, 0.38, 0.32),
            Pal::BossWing => Color::srgb(0.27, 0.31, 0.25),
            Pal::BossAccent => Color::srgb(0.72, 0.26, 0.16),
            Pal::PlayerShot => Color::srgb(1.0, 0.92, 0.35),
            Pal::EnemyShot => Color::srgb(1.0, 0.28, 0.55),
            Pal::EnemyShotBig => Color::srgb(1.0, 0.55, 0.12),
            Pal::ShotCore => Color::srgb(1.0, 0.97, 0.95),
            Pal::PowerUp => Color::srgb(0.95, 0.3, 0.25),
            Pal::BombPickup => Color::srgb(0.25, 0.6, 1.0),
            Pal::MissilePickup => Color::srgb(0.2, 0.7, 0.3),
            Pal::LaserPickup => Color::srgb(0.7, 0.3, 0.95),
            Pal::Missile => Color::srgb(0.85, 0.88, 0.92),
            Pal::LaserGlow => Color::srgba(0.75, 0.45, 1.0, 0.55),
            Pal::LaserCore => Color::srgb(0.97, 0.92, 1.0),
            Pal::HitboxRing => Color::srgb(1.0, 0.15, 0.2),
            Pal::White => Color::WHITE,
            Pal::Island => Color::srgb(0.27, 0.56, 0.26),
            Pal::IslandDark => Color::srgb(0.19, 0.43, 0.21),
            Pal::Sand => Color::srgb(0.88, 0.8, 0.56),
            Pal::Shallow => Color::srgb(0.16, 0.48, 0.6),
            Pal::Wave => Color::srgba(0.65, 0.85, 1.0, 0.3),
            Pal::Cloud => Color::srgba(1.0, 1.0, 1.0, 0.22),
            Pal::Wake => Color::srgba(0.9, 0.95, 1.0, 0.45),
        }
    }
}

#[derive(Clone, Copy)]
pub enum Shape {
    Circle,
    Rect,
}

/// One flat piece of a composite sprite: position/size in local pixels, z relative to the parent.
#[derive(Clone, Copy)]
pub struct Part {
    pub shape: Shape,
    pub pal: Pal,
    pub pos: Vec2,
    pub size: Vec2,
    pub z: f32,
}

const fn c(pal: Pal, x: f32, y: f32, w: f32, h: f32, z: f32) -> Part {
    Part { shape: Shape::Circle, pal, pos: Vec2::new(x, y), size: Vec2::new(w, h), z }
}

const fn r(pal: Pal, x: f32, y: f32, w: f32, h: f32, z: f32) -> Part {
    Part { shape: Shape::Rect, pal, pos: Vec2::new(x, y), size: Vec2::new(w, h), z }
}

#[derive(Resource)]
pub struct Shapes {
    /// Circle of diameter 1.
    pub circle: Handle<Mesh>,
    /// 1x1 square.
    pub rect: Handle<Mesh>,
    mats: HashMap<Pal, Handle<ColorMaterial>>,
}

impl Shapes {
    pub fn mat(&self, pal: Pal) -> Handle<ColorMaterial> {
        self.mats[&pal].clone()
    }

    pub fn mesh(&self, shape: Shape) -> Handle<Mesh> {
        match shape {
            Shape::Circle => self.circle.clone(),
            Shape::Rect => self.rect.clone(),
        }
    }

    /// Bundle for a single part.
    pub fn part(&self, p: &Part) -> impl Bundle {
        (
            Mesh2d(self.mesh(p.shape)),
            MeshMaterial2d(self.mat(p.pal)),
            Transform::from_xyz(p.pos.x, p.pos.y, p.z).with_scale(p.size.extend(1.0)),
        )
    }

    /// Attach a list of parts as children of an entity.
    pub fn attach(&self, entity: &mut EntityCommands, parts: &[Part]) {
        entity.with_children(|c| {
            for p in parts {
                c.spawn(self.part(p));
            }
        });
    }
}

fn build_shapes(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    let mats = Pal::ALL
        .iter()
        .map(|&p| (p, materials.add(p.color())))
        .collect();
    commands.insert_resource(Shapes {
        circle: meshes.add(Circle::new(0.5)),
        rect: meshes.add(Rectangle::new(1.0, 1.0)),
        mats,
    });
}

// ---------------------------------------------------------------------------
// Part lists. All are drawn facing +Y (nose up); enemies are rotated 180°.
// ---------------------------------------------------------------------------

pub const PLAYER: &[Part] = &[
    r(Pal::PlayerWing, 0.0, 2.0, 38.0, 7.0, 0.1),
    r(Pal::PlayerAccent, -13.0, 2.0, 3.0, 7.0, 0.15),
    r(Pal::PlayerAccent, 13.0, 2.0, 3.0, 7.0, 0.15),
    r(Pal::PlayerWing, 0.0, -13.0, 16.0, 5.0, 0.1),
    c(Pal::PlayerBody, 0.0, 0.0, 8.0, 34.0, 0.2),
    r(Pal::PlayerAccent, 0.0, -12.0, 2.0, 9.0, 0.3),
    c(Pal::Canopy, 0.0, 5.0, 5.0, 9.0, 0.3),
    r(Pal::Prop, 0.0, 17.0, 13.0, 2.0, 0.3),
];

pub fn fighter(body: Pal, wing: Pal) -> [Part; 8] {
    [
        r(wing, 0.0, 2.0, 30.0, 6.0, 0.1),
        c(Pal::EnemyAccent, -10.0, 2.0, 5.0, 5.0, 0.15),
        c(Pal::EnemyAccent, 10.0, 2.0, 5.0, 5.0, 0.15),
        r(wing, 0.0, -10.0, 13.0, 4.0, 0.1),
        c(body, 0.0, 0.0, 7.0, 26.0, 0.2),
        c(Pal::Canopy, 0.0, 4.0, 4.0, 7.0, 0.3),
        r(Pal::Prop, 0.0, 13.5, 10.0, 2.0, 0.3),
        r(body, 0.0, -9.0, 2.0, 6.0, 0.3),
    ]
}

pub const BOMBER: &[Part] = &[
    r(Pal::BomberWing, 0.0, 4.0, 78.0, 12.0, 0.1),
    c(Pal::BomberBody, -19.0, 8.0, 10.0, 18.0, 0.2),
    c(Pal::BomberBody, 19.0, 8.0, 10.0, 18.0, 0.2),
    r(Pal::Prop, -19.0, 18.0, 13.0, 2.0, 0.3),
    r(Pal::Prop, 19.0, 18.0, 13.0, 2.0, 0.3),
    r(Pal::BomberWing, 0.0, -23.0, 32.0, 7.0, 0.1),
    c(Pal::BomberBody, 0.0, 0.0, 14.0, 58.0, 0.2),
    c(Pal::Canopy, 0.0, 24.0, 8.0, 8.0, 0.3),
    c(Pal::Turret, 0.0, -4.0, 7.0, 7.0, 0.3),
    c(Pal::EnemyAccent, -32.0, 4.0, 7.0, 7.0, 0.15),
    c(Pal::EnemyAccent, 32.0, 4.0, 7.0, 7.0, 0.15),
];

pub const GUNBOAT: &[Part] = &[
    c(Pal::Wake, 0.0, -44.0, 22.0, 26.0, -0.1),
    c(Pal::ShipHull, 0.0, 0.0, 30.0, 92.0, 0.1),
    r(Pal::ShipDeck, 0.0, -4.0, 18.0, 52.0, 0.2),
    r(Pal::ShipHull, 0.0, 6.0, 12.0, 16.0, 0.3),
    r(Pal::Turret, 0.0, 37.0, 3.0, 10.0, 0.35),
    c(Pal::Turret, 0.0, 30.0, 11.0, 11.0, 0.4),
    r(Pal::Turret, 0.0, -33.0, 3.0, 10.0, 0.35),
    c(Pal::Turret, 0.0, -26.0, 11.0, 11.0, 0.4),
];

pub const BOSS: &[Part] = &[
    r(Pal::BossWing, 0.0, 10.0, 280.0, 30.0, 0.1),
    c(Pal::BossWing, -140.0, 10.0, 30.0, 30.0, 0.1),
    c(Pal::BossWing, 140.0, 10.0, 30.0, 30.0, 0.1),
    c(Pal::BossBody, -50.0, 22.0, 18.0, 36.0, 0.2),
    c(Pal::BossBody, 50.0, 22.0, 18.0, 36.0, 0.2),
    c(Pal::BossBody, -100.0, 20.0, 16.0, 32.0, 0.2),
    c(Pal::BossBody, 100.0, 20.0, 16.0, 32.0, 0.2),
    r(Pal::Prop, -50.0, 41.0, 22.0, 3.0, 0.3),
    r(Pal::Prop, 50.0, 41.0, 22.0, 3.0, 0.3),
    r(Pal::Prop, -100.0, 37.0, 20.0, 3.0, 0.3),
    r(Pal::Prop, 100.0, 37.0, 20.0, 3.0, 0.3),
    r(Pal::BossWing, 0.0, -80.0, 112.0, 18.0, 0.1),
    r(Pal::BossAccent, -50.0, -80.0, 6.0, 26.0, 0.15),
    r(Pal::BossAccent, 50.0, -80.0, 6.0, 26.0, 0.15),
    c(Pal::BossBody, 0.0, 0.0, 40.0, 190.0, 0.2),
    r(Pal::BossAccent, 0.0, -40.0, 40.0, 6.0, 0.25),
    c(Pal::Canopy, 0.0, 72.0, 16.0, 20.0, 0.3),
    c(Pal::Turret, 0.0, 30.0, 15.0, 15.0, 0.3),
    c(Pal::BossAccent, 0.0, 30.0, 7.0, 7.0, 0.35),
    c(Pal::Turret, -75.0, 6.0, 13.0, 13.0, 0.3),
    c(Pal::Turret, 75.0, 6.0, 13.0, 13.0, 0.3),
    r(Pal::BossAccent, -120.0, 10.0, 6.0, 30.0, 0.15),
    r(Pal::BossAccent, 120.0, 10.0, 6.0, 30.0, 0.15),
];
