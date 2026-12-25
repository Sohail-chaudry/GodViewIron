use bevy::prelude::*;
use rand::Rng;

/// Lightweight billboard/mesh particle for arrow trails, flaming boulders, smoke, miracles, and heresy wisps.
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

/// Spawns a rising burst of dark violet corruption wisps for The Whisperer.
pub fn spawn_whisper_wisp(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    origin: Vec3,
) {
    let mesh = meshes.add(Sphere::new(0.28).mesh().uv(8, 6));
    let mat = materials.add(StandardMaterial {
        base_color: Color::srgba(0.58, 0.14, 0.85, 0.82),
        emissive: LinearRgba::rgb(2.2, 0.4, 3.8),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        ..default()
    });
    let mut rng = rand::rng();
    for _ in 0..5 {
        let vx = rng.random_range(-0.9..0.9);
        let vz = rng.random_range(-0.9..0.9);
        let vy = rng.random_range(1.6..3.2);
        commands.spawn((
            Mesh3d(mesh.clone()),
            MeshMaterial3d(mat.clone()),
            Transform::from_translation(origin + Vec3::new(vx * 0.4, 0.0, vz * 0.4)),
            Particle {
                velocity: Vec3::new(vx, vy, vz),
                lifetime: 1.6,
                max_lifetime: 1.6,
                gravity: -0.4,
                grow_rate: 0.2,
            },
        ));
    }
}

/// Spawns a tall radiant golden light beam for Blessings and Prophet's Vision.
pub fn spawn_golden_beam(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    origin: Vec3,
) {
    let pillar_mesh = meshes.add(Cylinder::new(2.8, 36.0));
    let pillar_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(1.0, 0.86, 0.34, 0.42),
        emissive: LinearRgba::rgb(5.0, 3.8, 1.1),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        ..default()
    });
    commands.spawn((
        Mesh3d(pillar_mesh),
        MeshMaterial3d(pillar_mat),
        Transform::from_translation(origin + Vec3::Y * 18.0),
        Particle {
            velocity: Vec3::ZERO,
            lifetime: 2.2,
            max_lifetime: 2.2,
            gravity: 0.0,
            grow_rate: 0.35,
        },
    ));
}

/// Spawns a dramatic Pillar of Fire smite column with flying embers.
pub fn spawn_smite_pillar(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    origin: Vec3,
) {
    let pillar_mesh = meshes.add(Cylinder::new(3.2, 40.0));
    let pillar_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(1.0, 0.42, 0.08, 0.72),
        emissive: LinearRgba::rgb(8.0, 2.5, 0.4),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        ..default()
    });
    commands.spawn((
        Mesh3d(pillar_mesh),
        MeshMaterial3d(pillar_mat),
        Transform::from_translation(origin + Vec3::Y * 20.0),
        Particle {
            velocity: Vec3::ZERO,
            lifetime: 1.4,
            max_lifetime: 1.4,
            gravity: 0.0,
            grow_rate: 0.6,
        },
    ));

    spawn_fire_smoke_burst(commands, meshes, materials, origin + Vec3::Y * 1.0, 10);
}

/// Spawns a swirling silver-blue Tempest fog omen ring.
pub fn spawn_tempest_ring(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    origin: Vec3,
) {
    let ring_mesh = meshes.add(Torus::new(14.0, 16.0));
    let ring_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(0.62, 0.74, 0.88, 0.38),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        ..default()
    });
    commands.spawn((
        Mesh3d(ring_mesh),
        MeshMaterial3d(ring_mat),
        Transform::from_translation(origin + Vec3::Y * 2.5),
        Particle {
            velocity: Vec3::Y * 0.6,
            lifetime: 3.5,
            max_lifetime: 3.5,
            gravity: 0.0,
            grow_rate: 0.45,
        },
    ));
}

/// Spawns rising flame and dark smoke particles (used for trebuchet impacts and burning buildings).
pub fn spawn_fire_smoke_burst(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    origin: Vec3,
    count: usize,
) {
    let ember_mesh = meshes.add(Sphere::new(0.42).mesh().uv(8, 6));
    let fire_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.45, 0.1),
        emissive: LinearRgba::rgb(6.5, 2.0, 0.3),
        unlit: true,
        ..default()
    });
    let smoke_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(0.18, 0.16, 0.15, 0.72),
        alpha_mode: AlphaMode::Blend,
        ..default()
    });

    let mut rng = rand::rng();
    for i in 0..count {
        let is_smoke = i % 2 == 1;
        let vx = rng.random_range(-2.8..2.8);
        let vz = rng.random_range(-2.8..2.8);
        let vy = rng.random_range(2.2..6.0);
        commands.spawn((
            Mesh3d(ember_mesh.clone()),
            MeshMaterial3d(if is_smoke {
                smoke_mat.clone()
            } else {
                fire_mat.clone()
            }),
            Transform::from_translation(origin + Vec3::new(vx * 0.25, 0.3, vz * 0.25)),
            Particle {
                velocity: Vec3::new(vx, vy, vz),
                lifetime: if is_smoke { 1.8 } else { 0.9 },
                max_lifetime: if is_smoke { 1.8 } else { 0.9 },
                gravity: if is_smoke { -0.6 } else { 2.5 },
                grow_rate: if is_smoke { 0.75 } else { 0.1 },
            },
        ));
    }
}
