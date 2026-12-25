use bevy::prelude::*;
use rand::Rng;

use crate::assets_gen::glb_loader::GlbOverrideCache;
use crate::god_sim::agent::{
    AnimatedLimb, CitizenMind, CitizenTrait, Faction, PendingCitizenSpawn, Unit, UnitKind,
};
use crate::god_sim::memory::MemoryBank;
use crate::rts::economy::{Building, BuildingKind, ResourceKind, ResourceNode};
use crate::world::terrain::TerrainMap;

/// Spawns a building entity, using a `.glb` override if present in `assets/models/`.
pub fn spawn_building_visual(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    glb_cache: &GlbOverrideCache,
    kind: BuildingKind,
    pos: Vec3,
    yaw: f32,
) -> Entity {
    let entity = commands
        .spawn((
            Name::new(kind.label()),
            Building::new(kind),
            Transform::from_translation(pos).with_rotation(Quat::from_rotation_y(yaw)),
            Visibility::default(),
        ))
        .id();

    if let Some(scene) = glb_cache.get(kind.model_name()) {
        commands.entity(entity).with_children(|parent| {
            parent.spawn(WorldAssetRoot(scene));
        });
        return entity;
    }

    let stone = materials.add(StandardMaterial {
        base_color: Color::srgb(0.62, 0.59, 0.53),
        perceptual_roughness: 0.88,
        ..default()
    });
    let dark_stone = materials.add(StandardMaterial {
        base_color: Color::srgb(0.42, 0.40, 0.37),
        perceptual_roughness: 0.92,
        ..default()
    });
    let timber = materials.add(StandardMaterial {
        base_color: Color::srgb(0.36, 0.24, 0.14),
        perceptual_roughness: 0.85,
        ..default()
    });
    let plaster = materials.add(StandardMaterial {
        base_color: Color::srgb(0.84, 0.78, 0.66),
        perceptual_roughness: 0.86,
        ..default()
    });
    let thatch = materials.add(StandardMaterial {
        base_color: Color::srgb(0.66, 0.52, 0.26),
        perceptual_roughness: 0.94,
        ..default()
    });
    let slate_roof = materials.add(StandardMaterial {
        base_color: Color::srgb(0.24, 0.30, 0.39),
        perceptual_roughness: 0.62,
        ..default()
    });
    let gold_banner = materials.add(StandardMaterial {
        base_color: Color::srgb(0.88, 0.68, 0.16),
        metallic: 0.35,
        perceptual_roughness: 0.45,
        ..default()
    });
    let royal_blue = materials.add(StandardMaterial {
        base_color: Color::srgb(0.16, 0.32, 0.62),
        perceptual_roughness: 0.72,
        ..default()
    });
    let warm_window = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.78, 0.35),
        emissive: LinearRgba::rgb(2.6, 1.6, 0.45),
        unlit: true,
        ..default()
    });

    commands.entity(entity).with_children(|parent| match kind {
        BuildingKind::Keep => {
            // Main stone bastion.
            parent.spawn((
                Mesh3d(meshes.add(Cuboid::new(8.5, 9.5, 8.5))),
                MeshMaterial3d(stone.clone()),
                Transform::from_xyz(0.0, 4.75, 0.0),
            ));
            // Stepped plinth base.
            parent.spawn((
                Mesh3d(meshes.add(Cuboid::new(10.0, 1.4, 10.0))),
                MeshMaterial3d(dark_stone.clone()),
                Transform::from_xyz(0.0, 0.7, 0.0),
            ));
            // Central tall tower.
            parent.spawn((
                Mesh3d(meshes.add(Cuboid::new(4.4, 13.8, 4.4))),
                MeshMaterial3d(stone.clone()),
                Transform::from_xyz(0.0, 6.9, 0.0),
            ));
            parent.spawn((
                Mesh3d(meshes.add(Cone::new(3.5, 3.8))),
                MeshMaterial3d(slate_roof.clone()),
                Transform::from_xyz(0.0, 15.6, 0.0),
            ));
            // Four corner turrets + crenellation caps.
            for (cx, cz) in [(-4.1, -4.1), (4.1, -4.1), (-4.1, 4.1), (4.1, 4.1)] {
                parent.spawn((
                    Mesh3d(meshes.add(Cylinder::new(1.35, 11.2))),
                    MeshMaterial3d(stone.clone()),
                    Transform::from_xyz(cx, 5.6, cz),
                ));
                parent.spawn((
                    Mesh3d(meshes.add(Cone::new(1.65, 2.4))),
                    MeshMaterial3d(slate_roof.clone()),
                    Transform::from_xyz(cx, 12.4, cz),
                ));
            }
            // Banners & warm lit windows.
            parent.spawn((
                Mesh3d(meshes.add(Cuboid::new(0.18, 2.8, 1.4))),
                MeshMaterial3d(royal_blue),
                Transform::from_xyz(0.0, 17.5, 0.8),
            ));
            parent.spawn((
                Mesh3d(meshes.add(Cylinder::new(0.08, 4.0))),
                MeshMaterial3d(gold_banner),
                Transform::from_xyz(0.0, 17.4, 0.0),
            ));
            for (wx, wy, wz) in [(-1.8, 7.2, 4.28), (1.8, 7.2, 4.28), (0.0, 11.2, 2.23)] {
                parent.spawn((
                    Mesh3d(meshes.add(Cuboid::new(0.75, 1.1, 0.14))),
                    MeshMaterial3d(warm_window.clone()),
                    Transform::from_xyz(wx, wy, wz),
                ));
            }
        }
        BuildingKind::Wall => {
            parent.spawn((
                Mesh3d(meshes.add(Cuboid::new(6.2, 4.6, 1.9))),
                MeshMaterial3d(stone.clone()),
                Transform::from_xyz(0.0, 2.3, 0.0),
            ));
            for bx in [-2.2, -0.75, 0.75, 2.2] {
                parent.spawn((
                    Mesh3d(meshes.add(Cuboid::new(0.95, 0.9, 2.0))),
                    MeshMaterial3d(dark_stone.clone()),
                    Transform::from_xyz(bx, 5.0, 0.0),
                ));
            }
        }
        BuildingKind::Gatehouse => {
            for gx in [-3.1, 3.1] {
                parent.spawn((
                    Mesh3d(meshes.add(Cuboid::new(2.6, 7.4, 3.4))),
                    MeshMaterial3d(stone.clone()),
                    Transform::from_xyz(gx, 3.7, 0.0),
                ));
                parent.spawn((
                    Mesh3d(meshes.add(Cuboid::new(3.0, 0.8, 3.8))),
                    MeshMaterial3d(dark_stone.clone()),
                    Transform::from_xyz(gx, 7.6, 0.0),
                ));
            }
            parent.spawn((
                Mesh3d(meshes.add(Cuboid::new(4.2, 2.6, 2.8))),
                MeshMaterial3d(stone.clone()),
                Transform::from_xyz(0.0, 6.0, 0.0),
            ));
            parent.spawn((
                Mesh3d(meshes.add(Cuboid::new(3.4, 4.4, 0.5))),
                MeshMaterial3d(timber),
                Transform::from_xyz(0.0, 2.2, 0.0),
            ));
        }
        BuildingKind::Watchtower => {
            parent.spawn((
                Mesh3d(meshes.add(Cuboid::new(3.4, 8.2, 3.4))),
                MeshMaterial3d(stone),
                Transform::from_xyz(0.0, 4.1, 0.0),
            ));
            parent.spawn((
                Mesh3d(meshes.add(Cuboid::new(4.2, 1.3, 4.2))),
                MeshMaterial3d(timber),
                Transform::from_xyz(0.0, 8.6, 0.0),
            ));
            parent.spawn((
                Mesh3d(meshes.add(Cone::new(3.1, 2.5))),
                MeshMaterial3d(slate_roof),
                Transform::from_xyz(0.0, 10.4, 0.0),
            ));
        }
        BuildingKind::House => {
            parent.spawn((
                Mesh3d(meshes.add(Cuboid::new(3.8, 2.6, 3.4))),
                MeshMaterial3d(plaster),
                Transform::from_xyz(0.0, 1.3, 0.0),
            ));
            parent.spawn((
                Mesh3d(meshes.add(Cuboid::new(4.0, 0.5, 3.6))),
                MeshMaterial3d(timber),
                Transform::from_xyz(0.0, 2.6, 0.0),
            ));
            parent.spawn((
                Mesh3d(meshes.add(Cone::new(3.0, 2.2))),
                MeshMaterial3d(thatch),
                Transform::from_xyz(0.0, 3.8, 0.0),
            ));
            parent.spawn((
                Mesh3d(meshes.add(Cuboid::new(0.65, 0.7, 0.14))),
                MeshMaterial3d(warm_window),
                Transform::from_xyz(0.0, 1.3, 1.72),
            ));
        }
        BuildingKind::Barracks => {
            parent.spawn((
                Mesh3d(meshes.add(Cuboid::new(6.2, 3.4, 4.8))),
                MeshMaterial3d(stone),
                Transform::from_xyz(0.0, 1.7, 0.0),
            ));
            parent.spawn((
                Mesh3d(meshes.add(Cuboid::new(6.6, 1.1, 5.2))),
                MeshMaterial3d(slate_roof),
                Transform::from_xyz(0.0, 3.9, 0.0),
            ));
            parent.spawn((
                Mesh3d(meshes.add(Cuboid::new(0.2, 2.5, 1.1))),
                MeshMaterial3d(royal_blue),
                Transform::from_xyz(2.8, 3.2, 2.6),
            ));
        }
        BuildingKind::ArcheryRange => {
            parent.spawn((
                Mesh3d(meshes.add(Cuboid::new(6.4, 2.4, 4.0))),
                MeshMaterial3d(timber),
                Transform::from_xyz(0.0, 1.2, 0.0),
            ));
            parent.spawn((
                Mesh3d(meshes.add(Cuboid::new(6.8, 0.5, 4.4))),
                MeshMaterial3d(thatch),
                Transform::from_xyz(0.0, 2.6, 0.0),
            ));
            // Practice target ring.
            parent.spawn((
                Mesh3d(meshes.add(Cylinder::new(0.7, 0.2))),
                MeshMaterial3d(gold_banner),
                Transform::from_xyz(2.2, 1.4, 2.8)
                    .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
            ));
        }
        BuildingKind::Farm => {
            let soil = materials.add(StandardMaterial {
                base_color: Color::srgb(0.35, 0.25, 0.14),
                perceptual_roughness: 0.96,
                ..default()
            });
            let wheat = materials.add(StandardMaterial {
                base_color: Color::srgb(0.84, 0.72, 0.25),
                perceptual_roughness: 0.9,
                ..default()
            });
            parent.spawn((
                Mesh3d(meshes.add(Cuboid::new(6.6, 0.25, 6.6))),
                MeshMaterial3d(soil),
                Transform::from_xyz(0.0, 0.12, 0.0),
            ));
            for row in -2..=2 {
                parent.spawn((
                    Mesh3d(meshes.add(Cuboid::new(5.8, 0.72, 0.55))),
                    MeshMaterial3d(wheat.clone()),
                    Transform::from_xyz(0.0, 0.48, row as f32 * 1.15),
                ));
            }
        }
        BuildingKind::Shrine => {
            parent.spawn((
                Mesh3d(meshes.add(Cylinder::new(2.5, 0.65))),
                MeshMaterial3d(stone.clone()),
                Transform::from_xyz(0.0, 0.32, 0.0),
            ));
            for i in 0..6 {
                let a = i as f32 * std::f32::consts::TAU / 6.0;
                parent.spawn((
                    Mesh3d(meshes.add(Cylinder::new(0.24, 3.8))),
                    MeshMaterial3d(plaster.clone()),
                    Transform::from_xyz(a.cos() * 1.75, 2.2, a.sin() * 1.75),
                ));
            }
            parent.spawn((
                Mesh3d(meshes.add(Cone::new(2.5, 2.0))),
                MeshMaterial3d(gold_banner.clone()),
                Transform::from_xyz(0.0, 5.1, 0.0),
            ));
            parent.spawn((
                Mesh3d(meshes.add(Sphere::new(0.45).mesh().uv(10, 8))),
                MeshMaterial3d(warm_window),
                Transform::from_xyz(0.0, 2.4, 0.0),
            ));
        }
    });

    entity
}

/// Spawns an articulated medieval unit (or trebuchet), using a `.glb` override if present.
#[allow(clippy::too_many_arguments)]
pub fn spawn_unit_visual(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    glb_cache: &GlbOverrideCache,
    name: impl Into<String>,
    kind: UnitKind,
    faction: Faction,
    pos: Vec3,
    mind: Option<CitizenMind>,
    memories: Option<MemoryBank>,
) -> Entity {
    let mut entity_cmds = commands.spawn((
        Name::new(kind.label()),
        Unit::new(name, kind, faction),
        Transform::from_translation(pos),
        Visibility::default(),
    ));
    if let Some(m) = mind {
        entity_cmds.insert(m);
    }
    if let Some(mem) = memories {
        entity_cmds.insert(mem);
    }
    let entity = entity_cmds.id();

    if let Some(scene) = glb_cache.get(kind.model_name()) {
        commands.entity(entity).with_children(|parent| {
            parent.spawn(WorldAssetRoot(scene));
        });
        return entity;
    }

    let tunic_color = match (faction, kind) {
        (Faction::Loyalist, UnitKind::Villager) => Color::srgb(0.44, 0.54, 0.34),
        (Faction::Loyalist, UnitKind::Knight) => Color::srgb(0.18, 0.34, 0.68),
        (Faction::Loyalist, UnitKind::Archer) => Color::srgb(0.22, 0.46, 0.36),
        (Faction::Loyalist, UnitKind::Trebuchet) => Color::srgb(0.44, 0.28, 0.14),
        (Faction::Rebel, _) => Color::srgb(0.56, 0.14, 0.72),
        (Faction::Enemy, _) | (Faction::Loyalist, _) => Color::srgb(0.62, 0.14, 0.14),
    };

    let tunic = materials.add(StandardMaterial {
        base_color: tunic_color,
        perceptual_roughness: 0.72,
        ..default()
    });
    let steel = materials.add(StandardMaterial {
        base_color: Color::srgb(0.72, 0.74, 0.78),
        metallic: 0.85,
        perceptual_roughness: 0.28,
        ..default()
    });
    let wood = materials.add(StandardMaterial {
        base_color: Color::srgb(0.40, 0.26, 0.13),
        perceptual_roughness: 0.86,
        ..default()
    });
    let skin = materials.add(StandardMaterial {
        base_color: Color::srgb(0.86, 0.72, 0.58),
        perceptual_roughness: 0.8,
        ..default()
    });

    commands.entity(entity).with_children(|parent| {
        if kind.is_siege() {
            // Timber trebuchet frame + swinging arm + counterweight.
            parent.spawn((
                Mesh3d(meshes.add(Cuboid::new(2.8, 0.45, 4.6))),
                MeshMaterial3d(wood.clone()),
                Transform::from_xyz(0.0, 0.4, 0.0),
            ));
            for sx in [-1.05, 1.05] {
                parent.spawn((
                    Mesh3d(meshes.add(Cuboid::new(0.32, 3.6, 0.36))),
                    MeshMaterial3d(wood.clone()),
                    Transform::from_xyz(sx, 2.0, 0.0),
                ));
            }
            parent.spawn((
                Mesh3d(meshes.add(Cuboid::new(0.28, 0.32, 5.4))),
                MeshMaterial3d(wood.clone()),
                Transform::from_xyz(0.0, 3.4, 0.4).with_rotation(Quat::from_rotation_x(-0.42)),
                AnimatedLimb {
                    side: 1.0,
                    is_weapon: true,
                },
            ));
            parent.spawn((
                Mesh3d(meshes.add(Cuboid::new(1.1, 1.0, 1.1))),
                MeshMaterial3d(steel.clone()),
                Transform::from_xyz(0.0, 2.0, -1.6),
            ));
        } else {
            // Articulated medieval soldier / villager.
            parent.spawn((
                Mesh3d(meshes.add(Cylinder::new(0.32, 0.95))),
                MeshMaterial3d(tunic.clone()),
                Transform::from_xyz(0.0, 0.95, 0.0),
            ));
            parent.spawn((
                Mesh3d(meshes.add(Sphere::new(0.25).mesh().uv(10, 8))),
                MeshMaterial3d(
                    if kind == UnitKind::Knight || kind == UnitKind::EnemyRaider {
                        steel.clone()
                    } else {
                        skin
                    },
                ),
                Transform::from_xyz(0.0, 1.65, 0.0),
            ));
            // Legs.
            for side in [-1.0_f32, 1.0_f32] {
                parent.spawn((
                    Mesh3d(meshes.add(Cuboid::new(0.18, 0.55, 0.18))),
                    MeshMaterial3d(wood.clone()),
                    Transform::from_xyz(side * 0.16, 0.28, 0.0),
                    AnimatedLimb {
                        side,
                        is_weapon: false,
                    },
                ));
            }
            // Weapon / shield.
            if matches!(kind, UnitKind::Knight | UnitKind::EnemyRaider) {
                parent.spawn((
                    Mesh3d(meshes.add(Cuboid::new(0.08, 1.1, 0.12))),
                    MeshMaterial3d(steel),
                    Transform::from_xyz(0.42, 1.15, -0.25),
                    AnimatedLimb {
                        side: 1.0,
                        is_weapon: true,
                    },
                ));
                parent.spawn((
                    Mesh3d(meshes.add(Cuboid::new(0.55, 0.72, 0.10))),
                    MeshMaterial3d(tunic),
                    Transform::from_xyz(-0.38, 1.05, -0.18),
                ));
            } else if matches!(kind, UnitKind::Archer | UnitKind::EnemyArcher) {
                parent.spawn((
                    Mesh3d(meshes.add(Torus::new(0.32, 0.37))),
                    MeshMaterial3d(wood),
                    Transform::from_xyz(0.34, 1.15, -0.3)
                        .with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_2)),
                    AnimatedLimb {
                        side: 1.0,
                        is_weapon: true,
                    },
                ));
            }
        }
    });

    entity
}

/// Processes deferred generational births spawned by `god_sim::agent`.
pub fn process_pending_citizen_spawns(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    glb_cache: Res<GlbOverrideCache>,
    terrain: Res<TerrainMap>,
    pending_query: Query<(Entity, &PendingCitizenSpawn)>,
) {
    let mut rng = rand::rng();
    let names = [
        "Aldric", "Bram", "Cedric", "Elara", "Freya", "Gideon", "Helena", "Isolde", "Joran",
        "Kael", "Lyra", "Maren", "Nolan", "Oswin", "Rowan", "Soren", "Tamsin", "Varek",
    ];
    for (entity, req) in &pending_query {
        let pos = Vec3::new(
            req.offset.x,
            terrain.height_at(req.offset.x, req.offset.z),
            req.offset.z,
        );
        let name = format!(
            "{} {}",
            names[rng.random_range(0..names.len())],
            req.generation
        );
        let mind = CitizenMind::new(req.trait_kind, req.faith, 18.0, req.generation);
        spawn_unit_visual(
            &mut commands,
            &mut meshes,
            &mut materials,
            &glb_cache,
            name,
            req.kind,
            Faction::Loyalist,
            pos,
            Some(mind),
            Some(req.memories.clone()),
        );
        commands.entity(entity).despawn();
    }
}

/// Spawns pine forests, stone quarries, gold veins, and berry patches around the hill valley.
pub fn spawn_environment_props(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    glb_cache: Res<GlbOverrideCache>,
    terrain: Res<TerrainMap>,
) {
    let trunk_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.32, 0.20, 0.11),
        perceptual_roughness: 0.92,
        ..default()
    });
    let foliage_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.14, 0.30, 0.14),
        perceptual_roughness: 0.88,
        ..default()
    });
    let stone_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.55, 0.54, 0.52),
        perceptual_roughness: 0.88,
        ..default()
    });
    let gold_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.92, 0.74, 0.20),
        metallic: 0.85,
        perceptual_roughness: 0.28,
        ..default()
    });
    let berry_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.76, 0.14, 0.20),
        perceptual_roughness: 0.65,
        ..default()
    });

    let trunk_mesh = meshes.add(Cylinder::new(0.28, 2.8));
    let pine_lower = meshes.add(Cone::new(1.8, 3.6));
    let pine_upper = meshes.add(Cone::new(1.25, 2.8));

    let mut rng = rand::rng();
    // Pine forests around valley slopes and ridges.
    for _ in 0..95 {
        let angle = rng.random_range(0.0..std::f32::consts::TAU);
        let dist = rng.random_range(29.0..78.0);
        let x = angle.cos() * dist;
        let z = angle.sin() * dist;
        if terrain.is_water(x, z) || terrain.is_road(x, z) {
            continue;
        }
        let y = terrain.height_at(x, z);
        let scale = rng.random_range(0.85..1.45);

        let tree_entity = commands
            .spawn((
                Name::new("PineTree"),
                Transform::from_xyz(x, y, z).with_scale(Vec3::splat(scale)),
                Visibility::default(),
            ))
            .id();

        if let Some(scene) = glb_cache.get("tree") {
            commands.entity(tree_entity).with_children(|p| {
                p.spawn(WorldAssetRoot(scene));
            });
        } else {
            commands.entity(tree_entity).with_children(|p| {
                p.spawn((
                    Mesh3d(trunk_mesh.clone()),
                    MeshMaterial3d(trunk_mat.clone()),
                    Transform::from_xyz(0.0, 1.4, 0.0),
                ));
                p.spawn((
                    Mesh3d(pine_lower.clone()),
                    MeshMaterial3d(foliage_mat.clone()),
                    Transform::from_xyz(0.0, 3.6, 0.0),
                ));
                p.spawn((
                    Mesh3d(pine_upper.clone()),
                    MeshMaterial3d(foliage_mat.clone()),
                    Transform::from_xyz(0.0, 5.5, 0.0),
                ));
            });
        }
    }

    // Resource nodes: Stone quarries, Gold veins, Berry patches.
    type NodeSpawnDef<'a> = (ResourceKind, &'a [(f32, f32)], &'a str);
    let node_defs: &[NodeSpawnDef<'_>] = &[
        (
            ResourceKind::Stone,
            &[(24.0, -14.0), (-26.0, -16.0), (18.0, 26.0)],
            "stone_node",
        ),
        (
            ResourceKind::Gold,
            &[(28.0, 6.0), (-28.0, 12.0), (8.0, -28.0)],
            "gold_node",
        ),
        (
            ResourceKind::Food,
            &[(-16.0, 18.0), (15.0, -15.0), (-22.0, 2.0)],
            "berry_node",
        ),
    ];

    for (kind, coords, model_name) in node_defs {
        for &(x, z) in *coords {
            let y = terrain.height_at(x, z);
            let node = commands
                .spawn((
                    Name::new(format!("{kind:?}Node")),
                    ResourceNode {
                        kind: *kind,
                        remaining: 600,
                    },
                    Transform::from_xyz(x, y, z),
                    Visibility::default(),
                ))
                .id();
            if let Some(scene) = glb_cache.get(model_name) {
                commands.entity(node).with_children(|p| {
                    p.spawn(WorldAssetRoot(scene));
                });
            } else {
                let mat = match kind {
                    ResourceKind::Stone => stone_mat.clone(),
                    ResourceKind::Gold => gold_mat.clone(),
                    ResourceKind::Food => berry_mat.clone(),
                    _ => foliage_mat.clone(),
                };
                commands.entity(node).with_children(|p| {
                    p.spawn((
                        Mesh3d(meshes.add(Sphere::new(1.3).mesh().uv(10, 8))),
                        MeshMaterial3d(mat),
                        Transform::from_xyz(0.0, 0.7, 0.0).with_scale(Vec3::new(1.2, 0.75, 1.0)),
                    ));
                });
            }
        }
    }
}

/// Spawns the initial fortified hilltop settlement and starting citizens.
pub fn spawn_initial_settlement(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    glb_cache: Res<GlbOverrideCache>,
    terrain: Res<TerrainMap>,
) {
    let h = |x: f32, z: f32| terrain.height_at(x, z);

    // Centerpiece Keep on the hill plateau.
    spawn_building_visual(
        &mut commands,
        &mut meshes,
        &mut materials,
        &glb_cache,
        BuildingKind::Keep,
        Vec3::new(0.0, h(0.0, 0.0), 0.0),
        0.0,
    );

    // Fortification ring: Gatehouse (south), Watchtowers, and Stone Walls.
    spawn_building_visual(
        &mut commands,
        &mut meshes,
        &mut materials,
        &glb_cache,
        BuildingKind::Gatehouse,
        Vec3::new(0.0, h(0.0, 17.5), 17.5),
        0.0,
    );
    for &(wx, wz, yaw) in &[
        (-8.5, 17.5, 0.0),
        (8.5, 17.5, 0.0),
        (-16.0, 10.5, 0.78),
        (16.0, 10.5, -0.78),
        (-17.5, 0.0, 1.57),
        (17.5, 0.0, 1.57),
        (-10.0, -16.5, 0.0),
        (10.0, -16.5, 0.0),
    ] {
        spawn_building_visual(
            &mut commands,
            &mut meshes,
            &mut materials,
            &glb_cache,
            BuildingKind::Wall,
            Vec3::new(wx, h(wx, wz), wz),
            yaw,
        );
    }

    for &(tx, tz) in &[(-14.5, 15.0), (14.5, 15.0), (-15.0, -14.0), (15.0, -14.0)] {
        spawn_building_visual(
            &mut commands,
            &mut meshes,
            &mut materials,
            &glb_cache,
            BuildingKind::Watchtower,
            Vec3::new(tx, h(tx, tz), tz),
            0.0,
        );
    }

    // Inner settlement buildings.
    spawn_building_visual(
        &mut commands,
        &mut meshes,
        &mut materials,
        &glb_cache,
        BuildingKind::Shrine,
        Vec3::new(8.5, h(8.5, -4.5), -4.5),
        0.0,
    );
    spawn_building_visual(
        &mut commands,
        &mut meshes,
        &mut materials,
        &glb_cache,
        BuildingKind::House,
        Vec3::new(-9.0, h(-9.0, -4.0), -4.0),
        0.3,
    );
    spawn_building_visual(
        &mut commands,
        &mut meshes,
        &mut materials,
        &glb_cache,
        BuildingKind::House,
        Vec3::new(-10.5, h(-10.5, 3.5), 3.5),
        -0.2,
    );
    spawn_building_visual(
        &mut commands,
        &mut meshes,
        &mut materials,
        &glb_cache,
        BuildingKind::Barracks,
        Vec3::new(9.5, h(9.5, 6.0), 6.0),
        0.0,
    );
    spawn_building_visual(
        &mut commands,
        &mut meshes,
        &mut materials,
        &glb_cache,
        BuildingKind::ArcheryRange,
        Vec3::new(-2.0, h(-2.0, -11.5), -11.5),
        0.0,
    );
    spawn_building_visual(
        &mut commands,
        &mut meshes,
        &mut materials,
        &glb_cache,
        BuildingKind::Farm,
        Vec3::new(-6.0, h(-6.0, 26.0), 26.0),
        0.0,
    );
    spawn_building_visual(
        &mut commands,
        &mut meshes,
        &mut materials,
        &glb_cache,
        BuildingKind::Farm,
        Vec3::new(7.5, h(7.5, 25.0), 25.0),
        0.0,
    );

    // Starting autonomous citizens (Gen 1).
    let starting_roster: &[(&str, UnitKind, CitizenTrait, f32, f32, f32)] = &[
        (
            "Aldric",
            UnitKind::Villager,
            CitizenTrait::Devout,
            78.0,
            -4.0,
            8.5,
        ),
        (
            "Bram",
            UnitKind::Villager,
            CitizenTrait::Skeptical,
            44.0,
            4.5,
            9.0,
        ),
        (
            "Elara",
            UnitKind::Villager,
            CitizenTrait::Devout,
            82.0,
            -6.5,
            11.5,
        ),
        (
            "Gideon",
            UnitKind::Villager,
            CitizenTrait::Ambitious,
            56.0,
            7.0,
            10.5,
        ),
        (
            "Helena",
            UnitKind::Villager,
            CitizenTrait::Brave,
            68.0,
            -3.5,
            24.0,
        ),
        (
            "Soren",
            UnitKind::Knight,
            CitizenTrait::Brave,
            74.0,
            -2.5,
            14.0,
        ),
        (
            "Cedric",
            UnitKind::Knight,
            CitizenTrait::Devout,
            80.0,
            2.5,
            14.0,
        ),
        (
            "Kael",
            UnitKind::Knight,
            CitizenTrait::Ambitious,
            58.0,
            0.0,
            13.0,
        ),
        (
            "Lyra",
            UnitKind::Archer,
            CitizenTrait::Devout,
            76.0,
            -11.0,
            12.0,
        ),
        (
            "Rowan",
            UnitKind::Archer,
            CitizenTrait::Skeptical,
            48.0,
            11.0,
            12.0,
        ),
        (
            "Ironclad",
            UnitKind::Trebuchet,
            CitizenTrait::Brave,
            70.0,
            10.5,
            -9.5,
        ),
    ];

    for &(name, kind, trait_kind, faith, x, z) in starting_roster {
        let mut mem = MemoryBank::default();
        mem.record_witness("Founding of the Keep");
        let mind = CitizenMind::new(trait_kind, faith, 20.0, 1);
        spawn_unit_visual(
            &mut commands,
            &mut meshes,
            &mut materials,
            &glb_cache,
            name,
            kind,
            Faction::Loyalist,
            Vec3::new(x, h(x, z), z),
            Some(mind),
            Some(mem),
        );
    }
}
