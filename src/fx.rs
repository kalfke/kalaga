//! Visual effects: explosions, sparks, screen flash. Requested through the `Fx` message.

use bevy::prelude::*;

use crate::rng::Rng;
use crate::shapes::Shapes;
use crate::{HEIGHT, WIDTH};

pub struct FxPlugin;

impl Plugin for FxPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<Fx>()
            .add_systems(Update, (spawn_fx, update_fx).chain());
    }
}

#[derive(Message, Clone, Copy)]
pub enum Fx {
    /// Explosion of the given radius.
    Explosion { pos: Vec2, size: f32 },
    /// Small hit spark.
    Spark { pos: Vec2 },
    /// Full-screen white flash (bombs).
    Flash,
}

#[derive(Component)]
struct Particle {
    life: f32,
    max_life: f32,
    vel: Vec2,
    grow: f32,
    alpha: f32,
}

const Z_FX: f32 = 35.0;

fn spawn_fx(
    mut commands: Commands,
    mut msgs: MessageReader<Fx>,
    shapes: Res<Shapes>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    mut rng: ResMut<Rng>,
) {
    let mut particle = |commands: &mut Commands,
                        mesh: Handle<Mesh>,
                        color: Color,
                        pos: Vec3,
                        scale: Vec2,
                        vel: Vec2,
                        grow: f32,
                        life: f32| {
        let alpha = color.alpha();
        let mat = materials.add(ColorMaterial {
            color,
            alpha_mode: bevy::sprite_render::AlphaMode2d::Blend,
            ..default()
        });
        commands.spawn((
            Particle { life, max_life: life, vel, grow, alpha },
            Mesh2d(mesh),
            MeshMaterial2d(mat),
            Transform::from_translation(pos).with_scale(scale.extend(1.0)),
        ));
    };

    for fx in msgs.read() {
        match *fx {
            Fx::Explosion { pos, size } => {
                // Fireball.
                particle(
                    &mut commands,
                    shapes.circle.clone(),
                    Color::srgb(1.0, 0.75, 0.3),
                    pos.extend(Z_FX),
                    Vec2::splat(size),
                    Vec2::ZERO,
                    size * 2.5,
                    0.45,
                );
                particle(
                    &mut commands,
                    shapes.circle.clone(),
                    Color::srgb(1.0, 1.0, 0.85),
                    pos.extend(Z_FX + 0.1),
                    Vec2::splat(size * 0.6),
                    Vec2::ZERO,
                    size * 1.5,
                    0.25,
                );
                // Debris / smoke puffs.
                let n = (size / 4.0).clamp(5.0, 18.0) as u32;
                for _ in 0..n {
                    let a = rng.range(0.0, std::f32::consts::TAU);
                    let speed = rng.range(40.0, 160.0) * (size / 30.0).sqrt();
                    let s = rng.range(3.0, 7.0) * (size / 30.0).sqrt();
                    let warm = rng.chance(0.5);
                    let color = if warm {
                        Color::srgb(1.0, rng.range(0.35, 0.7), 0.15)
                    } else {
                        Color::srgba(0.3, 0.3, 0.3, 0.8)
                    };
                    particle(
                        &mut commands,
                        shapes.circle.clone(),
                        color,
                        pos.extend(Z_FX + 0.2),
                        Vec2::splat(s),
                        Vec2::new(a.cos(), a.sin()) * speed,
                        -s,
                        rng.range(0.4, 0.8),
                    );
                }
            }
            Fx::Spark { pos } => {
                particle(
                    &mut commands,
                    shapes.circle.clone(),
                    Color::srgb(1.0, 1.0, 0.8),
                    pos.extend(Z_FX + 0.3),
                    Vec2::splat(6.0),
                    Vec2::new(0.0, 60.0),
                    20.0,
                    0.12,
                );
            }
            Fx::Flash => {
                particle(
                    &mut commands,
                    shapes.rect.clone(),
                    Color::srgba(1.0, 1.0, 1.0, 0.85),
                    Vec3::new(0.0, 0.0, 90.0),
                    Vec2::new(WIDTH, HEIGHT),
                    Vec2::ZERO,
                    0.0,
                    0.6,
                );
            }
        }
    }
}

fn update_fx(
    mut commands: Commands,
    time: Res<Time>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    mut q: Query<(Entity, &mut Particle, &mut Transform, &MeshMaterial2d<ColorMaterial>)>,
) {
    let dt = time.delta_secs();
    for (e, mut p, mut t, mat) in &mut q {
        p.life -= dt;
        if p.life <= 0.0 {
            commands.entity(e).despawn();
            continue;
        }
        t.translation += (p.vel * dt).extend(0.0);
        let s = (t.scale.x + p.grow * dt).max(0.5);
        let ratio = t.scale.y / t.scale.x;
        t.scale = Vec3::new(s, s * ratio, 1.0);
        if let Some(mut m) = materials.get_mut(&mat.0) {
            let a = p.alpha * (p.life / p.max_life);
            m.color.set_alpha(a);
        }
    }
}
