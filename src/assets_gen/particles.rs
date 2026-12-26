use bevy::prelude::*;
use rand::Rng;

use crate::assets_gen::shared_assets::SharedAssets;

/// Lightweight mesh particle for arrow trails, flaming boulders, smoke, miracles, and heresy wisps.
#[derive(Component, Debug, Clone)]
pub struct Particle {
    pub velocity: Vec3,
    pub lifetime: f32,
    pub max_lifetime: f32,
    pub gravity: f32,
    pub grow_rate: f32,
}

/// Updates particle movement, gravity, scale fade, and despawning.
pub fn update_particles_system(
    time: Res<Time>,
    mut commands: Commands,
    mut query: Query<(Entity, &mut Transform, &mut Particle)>,
) {
    let dt = time.delta_secs();
    for (entity, mut tf, mut p) in &mut query {
        p.lifetime -= dt;
        if p.lifetime <= 0.0 {
            commands.entity(entity).despawn();
            continue;
        }
        p.velocity.y -= p.gravity * dt;
        tf.translation += p.velocity * dt;
        let life_t = (p.lifetime / p.max_lifetime.max(0.01)).clamp(0.0, 1.0);
        let scale = (tf.scale.x + p.grow_rate * dt).max(0.05) * (0.35 + life_t * 0.65);
        tf.scale = Vec3::splat(scale);
    }
}

/// Spawns a rising burst of dark violet corruption wisps for The Whisperer using cached assets.
pub fn spawn_whisper_wisp(commands: &mut Commands, assets: &SharedAssets, origin: Vec3) {
    let mut rng = rand::rng();
    for _ in 0..4 {
        let vx = rng.random_range(-0.9..0.9);
        let vz = rng.random_range(-0.9..0.9);
        let vy = rng.random_range(1.6..3.0);
        commands.spawn((
            Mesh3d(assets.particle_sphere.clone()),
            MeshMaterial3d(assets.whisper_mat.clone()),
            Transform::from_translation(origin + Vec3::new(vx * 0.4, 0.0, vz * 0.4))
                .with_scale(Vec3::splat(0.75)),
            Particle {
                velocity: Vec3::new(vx, vy, vz),
                lifetime: 1.4,
                max_lifetime: 1.4,
                gravity: -0.4,
                grow_rate: 0.2,
            },
        ));
    }
}

/// Spawns a tall radiant golden light beam for Blessings and Prophet's Vision.
pub fn spawn_golden_beam(commands: &mut Commands, assets: &SharedAssets, origin: Vec3) {
    commands.spawn((
        Mesh3d(assets.golden_pillar.clone()),
        MeshMaterial3d(assets.golden_beam_mat.clone()),
        Transform::from_translation(origin + Vec3::Y * 18.0),
        Particle {
            velocity: Vec3::ZERO,
            lifetime: 2.0,
            max_lifetime: 2.0,
            gravity: 0.0,
            grow_rate: 0.35,
        },
    ));
}

/// Spawns a dramatic Pillar of Fire smite column with flying embers.
pub fn spawn_smite_pillar(commands: &mut Commands, assets: &SharedAssets, origin: Vec3) {
    commands.spawn((
        Mesh3d(assets.smite_pillar.clone()),
        MeshMaterial3d(assets.smite_mat.clone()),
        Transform::from_translation(origin + Vec3::Y * 20.0),
        Particle {
            velocity: Vec3::ZERO,
            lifetime: 1.3,
            max_lifetime: 1.3,
            gravity: 0.0,
            grow_rate: 0.55,
        },
    ));

    spawn_fire_smoke_burst(commands, assets, origin + Vec3::Y * 1.0, 8);
}

/// Spawns a swirling silver-blue Tempest fog omen ring.
pub fn spawn_tempest_ring(commands: &mut Commands, assets: &SharedAssets, origin: Vec3) {
    commands.spawn((
        Mesh3d(assets.tempest_ring.clone()),
        MeshMaterial3d(assets.tempest_mat.clone()),
        Transform::from_translation(origin + Vec3::Y * 2.5),
        Particle {
            velocity: Vec3::Y * 0.6,
            lifetime: 3.2,
            max_lifetime: 3.2,
            gravity: 0.0,
            grow_rate: 0.45,
        },
    ));
}

/// Spawns rising flame and dark smoke particles (used for trebuchet impacts and burning buildings).
pub fn spawn_fire_smoke_burst(
    commands: &mut Commands,
    assets: &SharedAssets,
    origin: Vec3,
    count: usize,
) {
    let mut rng = rand::rng();
    for i in 0..count {
        let is_smoke = i % 2 == 1;
        let vx = rng.random_range(-2.6..2.6);
        let vz = rng.random_range(-2.6..2.6);
        let vy = rng.random_range(2.2..5.5);
        commands.spawn((
            Mesh3d(assets.particle_sphere.clone()),
            MeshMaterial3d(if is_smoke {
                assets.smoke_mat.clone()
            } else {
                assets.fire_mat.clone()
            }),
            Transform::from_translation(origin + Vec3::new(vx * 0.25, 0.3, vz * 0.25)),
            Particle {
                velocity: Vec3::new(vx, vy, vz),
                lifetime: if is_smoke { 1.6 } else { 0.85 },
                max_lifetime: if is_smoke { 1.6 } else { 0.85 },
                gravity: if is_smoke { -0.5 } else { 2.4 },
                grow_rate: if is_smoke { 0.65 } else { 0.08 },
            },
        ));
    }
}
