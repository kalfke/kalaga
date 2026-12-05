//! Hit detection between bullets, enemies and the player.

use bevy::prelude::*;

use crate::bullet::{Bullet, EnemyBullet, PlayerBullet};
use crate::enemy::{Enemy, TallHitbox, enemy_distance};
use crate::fx::Fx;
use crate::player::{HITBOX_RADIUS, Player, PlayerKilled};
use crate::{Phase, Score};

pub struct CollisionPlugin;

impl Plugin for CollisionPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (player_bullets_vs_enemies, enemy_hits_player).chain().in_set(Phase::Collide),
        );
    }
}

fn player_bullets_vs_enemies(
    mut commands: Commands,
    mut fx: MessageWriter<Fx>,
    mut score: ResMut<Score>,
    bullets: Query<(Entity, &Bullet, &PlayerBullet, &Transform)>,
    mut enemies: Query<(&mut Enemy, &Transform, Has<TallHitbox>)>,
) {
    for (be, b, pb, bt) in &bullets {
        let bp = bt.translation.truncate();
        for (mut enemy, et, tall) in &mut enemies {
            if enemy.hp <= 0.0 {
                continue;
            }
            let ep = et.translation.truncate();
            if enemy_distance(&enemy, tall, ep, bp) > b.radius {
                continue;
            }
            if !enemy.armored {
                enemy.hp -= pb.damage;
                score.add(10);
            }
            fx.write(Fx::Spark { pos: bp });
            commands.entity(be).despawn();
            break;
        }
    }
}

fn enemy_hits_player(
    mut killed: MessageWriter<PlayerKilled>,
    player: Query<(&Player, &Transform)>,
    bullets: Query<(&Bullet, &Transform), With<EnemyBullet>>,
    enemies: Query<(&Enemy, &Transform, Has<TallHitbox>)>,
) {
    let Ok((player, pt)) = player.single() else {
        return;
    };
    if player.invuln > 0.0 {
        return;
    }
    let pp = pt.translation.truncate();
    let bullet_hit = bullets
        .iter()
        .any(|(b, t)| t.translation.truncate().distance(pp) < b.radius + HITBOX_RADIUS);
    // Ramming planes is deadly; ships on the sea are flown over.
    let body_hit = enemies.iter().any(|(e, t, tall)| {
        !e.ground && e.hp > 0.0 && enemy_distance(e, tall, t.translation.truncate(), pp) < HITBOX_RADIUS - 4.0
    });
    if bullet_hit || body_hit {
        killed.write(PlayerKilled { pos: pp });
    }
}
