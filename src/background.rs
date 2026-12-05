//! Endlessly scrolling ocean with procedurally generated islands, wave streaks and clouds.

use bevy::prelude::*;

use crate::rng::Rng;
use crate::shapes::{Pal, Shapes};
use crate::{HALF_H, HALF_W, HEIGHT};

pub struct BackgroundPlugin;

impl Plugin for BackgroundPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_tiles).add_systems(Update, scroll);
    }
}

pub const SCROLL_SPEED: f32 = 55.0;
const CLOUD_SPEED: f32 = SCROLL_SPEED * 1.7;
const Z_SEA: f32 = 1.0;
const Z_CLOUD: f32 = 12.0;

#[derive(Component, Clone, Copy, PartialEq)]
enum Layer {
    Sea,
    Clouds,
}

fn spawn_tiles(mut commands: Commands, shapes: Res<Shapes>, mut rng: ResMut<Rng>) {
    for layer in [Layer::Sea, Layer::Clouds] {
        for i in 0..2 {
            let z = if layer == Layer::Sea { Z_SEA } else { Z_CLOUD };
            let mut e = commands.spawn((
                layer,
                Transform::from_xyz(0.0, i as f32 * HEIGHT, z),
                Visibility::default(),
            ));
            fill(&mut e, layer, &shapes, &mut rng, i == 0);
        }
    }
}

fn fill(e: &mut EntityCommands, layer: Layer, shapes: &Shapes, rng: &mut Rng, first: bool) {
    let blob = |c: &mut ChildSpawnerCommands, pal: Pal, pos: Vec2, size: Vec2, z: f32| {
        c.spawn((
            Mesh2d(shapes.circle.clone()),
            MeshMaterial2d(shapes.mat(pal)),
            Transform::from_xyz(pos.x, pos.y, z).with_scale(size.extend(1.0)),
        ));
    };
    match layer {
        Layer::Sea => {
            // Pre-compute random values so the closure borrow and rng don't clash.
            let waves: Vec<(Vec2, f32)> = (0..28)
                .map(|_| {
                    (
                        Vec2::new(rng.range(-HALF_W, HALF_W), rng.range(-HALF_H, HALF_H)),
                        rng.range(8.0, 22.0),
                    )
                })
                .collect();
            // Keep the starting screen calmer, with no island right under the player.
            let n_islands = if first || rng.chance(0.5) { 1 } else { 2 };
            let mut islands = Vec::new();
            for i in 0..n_islands {
                let side = if rng.chance(0.5) { -1.0 } else { 1.0 };
                let x = side * rng.range(60.0, HALF_W + 20.0);
                let y = if first {
                    rng.range(80.0, HALF_H - 110.0)
                } else {
                    rng.range(-HALF_H + 110.0, HALF_H - 110.0) * if i == 0 { 1.0 } else { -1.0 }
                };
                let blobs: Vec<(Vec2, f32)> = (0..rng.range(3.0, 7.0) as usize)
                    .map(|_| (Vec2::new(rng.range(-45.0, 45.0), rng.range(-35.0, 35.0)), rng.range(18.0, 40.0)))
                    .collect();
                islands.push((Vec2::new(x, y), blobs));
            }
            e.with_children(|c| {
                for (p, w) in &waves {
                    c.spawn((
                        Mesh2d(shapes.rect.clone()),
                        MeshMaterial2d(shapes.mat(Pal::Wave)),
                        Transform::from_xyz(p.x, p.y, 0.05).with_scale(Vec3::new(*w, 2.0, 1.0)),
                    ));
                }
                for (center, blobs) in &islands {
                    for &(off, r) in blobs {
                        let p = *center + off;
                        blob(c, Pal::Shallow, p, Vec2::splat(r * 2.0 + 30.0), 0.1);
                        blob(c, Pal::Sand, p, Vec2::splat(r * 2.0 + 10.0), 0.2);
                        blob(c, Pal::Island, p, Vec2::splat(r * 2.0), 0.3);
                        blob(c, Pal::IslandDark, p + Vec2::new(r * 0.2, -r * 0.15), Vec2::splat(r), 0.4);
                    }
                }
            });
        }
        Layer::Clouds => {
            let clouds: Vec<Vec<(Vec2, Vec2)>> = (0..rng.range(1.0, 3.5) as usize)
                .map(|_| {
                    let center = Vec2::new(rng.range(-HALF_W, HALF_W), rng.range(-HALF_H + 80.0, HALF_H - 80.0));
                    (0..rng.range(5.0, 10.0) as usize)
                        .map(|_| {
                            let off = Vec2::new(rng.range(-70.0, 70.0), rng.range(-30.0, 30.0));
                            let s = rng.range(40.0, 90.0);
                            (center + off, Vec2::new(s * 1.3, s))
                        })
                        .collect()
                })
                .collect();
            e.with_children(|c| {
                for cloud in &clouds {
                    for (i, (p, s)) in cloud.iter().enumerate() {
                        blob(c, Pal::Cloud, *p, *s, i as f32 * 0.01);
                    }
                }
            });
        }
    }
}

fn scroll(
    mut commands: Commands,
    time: Res<Time>,
    shapes: Res<Shapes>,
    mut rng: ResMut<Rng>,
    mut q: Query<(Entity, &Layer, &mut Transform)>,
) {
    let dt = time.delta_secs();
    for (e, layer, mut t) in &mut q {
        let speed = match layer {
            Layer::Sea => SCROLL_SPEED,
            Layer::Clouds => CLOUD_SPEED,
        };
        t.translation.y -= speed * dt;
        if t.translation.y <= -HEIGHT {
            t.translation.y += 2.0 * HEIGHT;
            let mut ec = commands.entity(e);
            ec.despawn_children();
            fill(&mut ec, *layer, &shapes, &mut rng, false);
        }
    }
}
