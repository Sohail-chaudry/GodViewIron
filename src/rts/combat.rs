use bevy::prelude::*;

use crate::GameState;
use crate::assets_gen::particles::spawn_fire_smoke_burst;
use crate::god_sim::agent::{ChronicleLog, Faction, Unit};
use crate::rts::economy::{Building, BuildingKind};

/// Projectile flight component for parabolic arrows and flaming siege boulders.
#[derive(Component, Debug, Clone)]
pub struct Projectile {
    pub start: Vec3,
    pub end: Vec3,
    pub elapsed: f32,
    pub duration: f32,
    pub arc_height: f32,
    pub damage: f32,
    pub faction: Faction,
    pub is_boulder: bool,
}

/// Pure helper computing remaining HP after applying damage (never below `0.0`).
#[must_use]
pub fn resolve_damage(current_hp: f32, damage: f32) -> f32 {
    (current_hp - damage.max(0.0)).max(0.0)
}

/// Runs melee attacks, parabolic arrow launches, trebuchet fire, and watchtower defense.
#[allow(clippy::too_many_arguments)]
pub fn combat_system(
    time: Res<Time>,
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut units: Query<(Entity, &Transform, &mut Unit)>,
    mut buildings: Query<(Entity, &Transform, &mut Building), Without<Unit>>,
) {
    let dt = time.delta_secs();

    // Snapshot unit positions & factions for fast targeting.
    let unit_snapshot: Vec<(Entity, Vec3, Faction, f32)> = units
        .iter()
        .map(|(e, tf, u)| (e, tf.translation, u.faction, u.hp))
        .collect();

    let building_snapshot: Vec<(Entity, Vec3, BuildingKind, f32)> = buildings
        .iter()
        .map(|(e, tf, b)| (e, tf.translation, b.kind, b.hp))
        .collect();

    let mut melee_hits: Vec<(Entity, f32)> = Vec::new();
    let mut building_hits: Vec<(Entity, f32, bool)> = Vec::new();
    let mut projectiles_to_spawn: Vec<Projectile> = Vec::new();

    for (entity, tf, mut unit) in &mut units {
        if unit.hp <= 0.0 {
            continue;
        }
        unit.attack_timer = (unit.attack_timer - dt).max(0.0);
        if unit.attack_timer > 0.0 {
            continue;
        }

        let range = unit.kind.attack_range();
        let dmg = unit.kind.attack_damage();

        // Find nearest hostile unit in range.
        let mut target_unit: Option<(Entity, Vec3, f32)> = None;
        for &(other_e, other_pos, other_fac, other_hp) in &unit_snapshot {
            if other_e == entity || other_hp <= 0.0 || !unit.faction.is_hostile_to(other_fac) {
                continue;
            }
            let d = tf.translation.distance(other_pos);
            if d <= range && target_unit.is_none_or(|(_, _, best)| d < best) {
                target_unit = Some((other_e, other_pos, d));
            }
        }

        if let Some((_, target_pos, dist)) = target_unit {
            unit.attack_timer = unit.kind.attack_cooldown();
            if unit.kind.is_ranged() {
                let is_boulder = unit.kind.is_siege();
                projectiles_to_spawn.push(Projectile {
                    start: tf.translation + Vec3::Y * if is_boulder { 3.5 } else { 1.4 },
                    end: target_pos + Vec3::Y * 0.8,
                    elapsed: 0.0,
                    duration: (dist / if is_boulder { 14.0 } else { 26.0 }).clamp(0.35, 2.2),
                    arc_height: if is_boulder { 12.5 } else { 3.8 },
                    damage: dmg,
                    faction: unit.faction,
                    is_boulder,
                });
            } else if let Some((target_e, _, _)) = target_unit {
                melee_hits.push((target_e, dmg));
            }
            continue;
        }

        // Enemies and Rebels also attack Loyalist structures.
        if unit.faction != Faction::Loyalist {
            let mut target_b: Option<(Entity, Vec3, f32)> = None;
            for &(b_e, b_pos, _, b_hp) in &building_snapshot {
                if b_hp <= 0.0 {
                    continue;
                }
                let d = tf.translation.distance(b_pos);
                if d <= range + 3.5 && target_b.is_none_or(|(_, _, best)| d < best) {
                    target_b = Some((b_e, b_pos, d));
                }
            }
            if let Some((b_e, b_pos, dist)) = target_b {
                unit.attack_timer = unit.kind.attack_cooldown();
                if unit.kind.is_siege() {
                    projectiles_to_spawn.push(Projectile {
                        start: tf.translation + Vec3::Y * 3.5,
                        end: b_pos + Vec3::Y * 2.0,
                        elapsed: 0.0,
                        duration: (dist / 13.0).clamp(0.5, 2.5),
                        arc_height: 14.0,
                        damage: dmg,
                        faction: unit.faction,
                        is_boulder: true,
                    });
                } else {
                    building_hits.push((b_e, dmg, false));
                }
            }
        }
    }

    // Watchtowers and the Keep automatically fire arrows at encroaching enemies.
    for (_, b_tf, mut b) in &mut buildings {
        if b.hp <= 0.0 || !matches!(b.kind, BuildingKind::Watchtower | BuildingKind::Keep) {
            continue;
        }
        b.attack_timer = (b.attack_timer - dt).max(0.0);
        if b.attack_timer > 0.0 {
            continue;
        }
        let range = if b.kind == BuildingKind::Keep {
            24.0
        } else {
            22.0
        };
        if let Some(&(_, enemy_pos, _, _)) = unit_snapshot.iter().find(|(_, p, f, hp)| {
            *hp > 0.0 && *f != Faction::Loyalist && b_tf.translation.distance(*p) <= range
        }) {
            b.attack_timer = 1.65;
            projectiles_to_spawn.push(Projectile {
                start: b_tf.translation + Vec3::Y * 8.5,
                end: enemy_pos + Vec3::Y * 1.0,
                elapsed: 0.0,
                duration: 0.65,
                arc_height: 3.4,
                damage: 18.0,
                faction: Faction::Loyalist,
                is_boulder: false,
            });
        }
    }

    // Apply melee hits.
    for (target_e, dmg) in melee_hits {
        if let Ok((_, _, mut u)) = units.get_mut(target_e) {
            u.hp = resolve_damage(u.hp, dmg);
        }
    }

    // Apply building hits.
    for (b_e, dmg, ignite) in building_hits {
        if let Ok((_, _, mut b)) = buildings.get_mut(b_e) {
            b.hp = resolve_damage(b.hp, dmg);
            if ignite || b.hp < b.max_hp * 0.65 {
                b.burning = true;
            }
        }
    }

    // Spawn projectiles.
    let arrow_mesh = meshes.add(Cuboid::new(0.08, 0.08, 0.95));
    let boulder_mesh = meshes.add(Sphere::new(0.55).mesh().uv(8, 6));
    let arrow_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.9, 0.85, 0.65),
        unlit: true,
        ..default()
    });
    let boulder_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.42, 0.08),
        emissive: LinearRgba::rgb(6.5, 2.2, 0.25),
        unlit: true,
        ..default()
    });

    for p in projectiles_to_spawn {
        let is_boulder = p.is_boulder;
        let start = p.start;
        commands.spawn((
            Mesh3d(if is_boulder {
                boulder_mesh.clone()
            } else {
                arrow_mesh.clone()
            }),
            MeshMaterial3d(if is_boulder {
                boulder_mat.clone()
            } else {
                arrow_mat.clone()
            }),
            Transform::from_translation(start),
            p,
        ));
    }
}

type BuildingTargetQuery<'w, 's> = Query<
    'w,
    's,
    (&'static Transform, &'static mut Building),
    (Without<Projectile>, Without<Unit>),
>;

/// Updates parabolic arrow/boulder trajectories and applies splash damage on impact.
pub fn update_projectiles_system(
    time: Res<Time>,
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut proj_query: Query<(Entity, &mut Transform, &mut Projectile)>,
    mut units: Query<(&Transform, &mut Unit), Without<Projectile>>,
    mut buildings: BuildingTargetQuery,
) {
    let dt = time.delta_secs();
    for (entity, mut tf, mut p) in &mut proj_query {
        p.elapsed += dt;
        let t = (p.elapsed / p.duration.max(0.05)).clamp(0.0, 1.0);
        let linear = p.start.lerp(p.end, t);
        let arc = 4.0 * p.arc_height * t * (1.0 - t);
        let next_pos = linear + Vec3::Y * arc;
        let dir = next_pos - tf.translation;
        if dir.length_squared() > 0.0001 {
            tf.look_at(next_pos + dir, Vec3::Y);
        }
        tf.translation = next_pos;

        if t >= 1.0 {
            let splash = if p.is_boulder { 6.2 } else { 2.4 };
            for (u_tf, mut u) in &mut units {
                if p.faction.is_hostile_to(u.faction) && u_tf.translation.distance(p.end) <= splash
                {
                    u.hp = resolve_damage(u.hp, p.damage);
                }
            }
            if p.faction != Faction::Loyalist {
                for (b_tf, mut b) in &mut buildings {
                    if b_tf.translation.distance(p.end) <= splash + 3.0 {
                        b.hp =
                            resolve_damage(b.hp, p.damage * if p.is_boulder { 1.35 } else { 0.5 });
                        if p.is_boulder {
                            b.burning = true;
                        }
                    }
                }
            }
            if p.is_boulder {
                spawn_fire_smoke_burst(&mut commands, &mut meshes, &mut materials, p.end, 8);
            }
            commands.entity(entity).despawn();
        }
    }
}

/// Emits fire/smoke on damaged buildings, despawns dead entities, and triggers Defeat if the Keep falls.
#[allow(clippy::too_many_arguments)]
pub fn cleanup_and_burning_system(
    time: Res<Time>,
    mut smoke_timer: Local<f32>,
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut next_state: ResMut<NextState<GameState>>,
    mut chronicle: ResMut<ChronicleLog>,
    units: Query<(Entity, &Unit)>,
    buildings: Query<(Entity, &Transform, &Building)>,
) {
    for (entity, unit) in &units {
        if unit.hp <= 0.0 {
            commands.entity(entity).despawn();
        }
    }

    *smoke_timer += time.delta_secs();
    let emit_smoke = *smoke_timer >= 0.9;
    if emit_smoke {
        *smoke_timer = 0.0;
    }

    for (entity, tf, b) in &buildings {
        if b.hp <= 0.0 {
            commands.entity(entity).despawn();
            if b.kind == BuildingKind::Keep {
                chronicle.push("The Town Keep has fallen! Darkness claims the hill.");
                next_state.set(GameState::Defeat);
            } else {
                chronicle.push(format!("Your {} was destroyed!", b.kind.label()));
            }
        } else if b.burning && emit_smoke {
            spawn_fire_smoke_burst(
                &mut commands,
                &mut meshes,
                &mut materials,
                tf.translation + Vec3::Y * 2.5,
                2,
            );
        }
    }
}
