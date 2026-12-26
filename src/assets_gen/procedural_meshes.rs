use bevy::prelude::*;
use bevy::world_serialization::WorldAssetRoot;
use rand::Rng;

use crate::assets_gen::glb_loader::GlbOverrideCache;
use crate::assets_gen::shared_assets::SharedAssets;
use crate::god_sim::agent::{
    AnimatedLimb, CitizenMind, CitizenTrait, Faction, PendingCitizenSpawn, SelectedEntity, Unit,
    UnitKind,
};
use crate::god_sim::memory::MemoryBank;
use crate::rts::camera::RtsCamera;
use crate::rts::economy::{Building, BuildingKind, ResourceKind, ResourceNode};
use crate::world::terrain::TerrainMap;

/// Marker for the glowing golden selection ring beneath the inspected unit/building.
#[derive(Component)]
pub struct SelectionRing;

/// Marker for a floating diegetic health bar root attached to a unit.
#[derive(Component)]
pub struct UnitHealthBar;

/// Marker for the scaled inner fill of a unit's floating health bar.
#[derive(Component)]
pub struct UnitHealthBarFill;

/// Spawns the reusable selection ring entity (hidden until an entity is selected).
pub fn spawn_selection_ring(mut commands: Commands, assets: Res<SharedAssets>) {
    commands.spawn((
        Name::new("SelectionRing"),
        SelectionRing,
        Mesh3d(assets.selection_ring.clone()),
        MeshMaterial3d(assets.selection_ring_mat.clone()),
        Transform::from_xyz(0.0, -50.0, 0.0),
        Visibility::Hidden,
    ));
}

type SelectionTargetQuery<'w, 's> = Query<
    'w,
    's,
    (
        &'static Transform,
        Option<&'static Building>,
        Option<&'static Unit>,
    ),
    Without<SelectionRing>,
>;

type HealthBarFillQuery<'w, 's> = Query<
    'w,
    's,
    (&'static mut Transform, &'static mut Visibility),
    (With<UnitHealthBarFill>, Without<UnitHealthBar>),
>;

/// Moves and scales the golden selection ring to hug the currently inspected unit or building.
pub fn update_selection_ring_system(
    time: Res<Time>,
    selected: Res<SelectedEntity>,
    targets: SelectionTargetQuery,
    mut ring_query: Query<(&mut Transform, &mut Visibility), With<SelectionRing>>,
) {
    let Ok((mut ring_tf, mut vis)) = ring_query.single_mut() else {
        return;
    };
    let Some(entity) = selected.0 else {
        *vis = Visibility::Hidden;
        return;
    };
    let Ok((target_tf, building_opt, unit_opt)) = targets.get(entity) else {
        *vis = Visibility::Hidden;
        return;
    };

    *vis = Visibility::Visible;
    let base_radius = if let Some(b) = building_opt {
        match b.kind {
            BuildingKind::Keep => 4.8,
            BuildingKind::Gatehouse | BuildingKind::Barracks | BuildingKind::ArcheryRange => 3.1,
            BuildingKind::Farm => 3.4,
            _ => 2.2,
        }
    } else if let Some(u) = unit_opt {
        if u.kind.is_siege() { 2.2 } else { 0.9 }
    } else {
        1.0
    };

    let pulse = 1.0 + (time.elapsed_secs() * 3.5).sin() * 0.06;
    ring_tf.translation = target_tf.translation + Vec3::Y * 0.25;
    ring_tf.scale = Vec3::new(base_radius * pulse, 1.0, base_radius * pulse);
}

/// Keeps floating unit health bars facing the camera and hides them when at full HP.
pub fn update_unit_health_bars_system(
    camera_query: Query<&Transform, (With<RtsCamera>, Without<UnitHealthBar>)>,
    units: Query<(&Unit, &Children)>,
    mut bars: Query<(&mut Transform, &mut Visibility, &Children), With<UnitHealthBar>>,
    mut fills: HealthBarFillQuery,
) {
    let cam_rot = camera_query
        .single()
        .map_or(Quat::IDENTITY, |tf| tf.rotation);

    for (unit, children) in &units {
        let ratio = unit.hp_ratio();
        let show = ratio < 0.99;
        for child in children.iter() {
            if let Ok((mut bar_tf, mut bar_vis, bar_children)) = bars.get_mut(child) {
                *bar_vis = if show {
                    Visibility::Visible
                } else {
                    Visibility::Hidden
                };
                if show {
                    // Counter-rotate parent yaw by keeping the bar oriented toward the camera.
                    bar_tf.rotation = cam_rot;
                    for inner in bar_children.iter() {
                        if let Ok((mut fill_tf, mut fill_vis)) = fills.get_mut(inner) {
                            *fill_vis = Visibility::Visible;
                            fill_tf.scale.x = ratio.max(0.05);
                            fill_tf.translation.x = -(1.0 - ratio) * 0.91;
                        }
                    }
                }
            }
        }
    }
}

/// Spawns a building entity, using a `.glb` override if present in `assets/models/`.
pub fn spawn_building_visual(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    assets: &SharedAssets,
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

    let stone = assets.stone.clone();
    let dark_stone = assets.dark_stone.clone();
    let timber = assets.timber.clone();
    let plaster = assets.plaster.clone();
    let thatch = assets.thatch.clone();
    let slate_roof = assets.slate_roof.clone();
    let gold_banner = assets.gold_banner.clone();
    let royal_blue = assets.royal_blue.clone();
    let warm_window = assets.warm_window.clone();

    commands.entity(entity).with_children(|parent| match kind {
        BuildingKind::Keep => {
            // Stepped plinth base.
            parent.spawn((
                Mesh3d(meshes.add(Cuboid::new(10.6, 1.8, 10.6))),
                MeshMaterial3d(dark_stone.clone()),
                Transform::from_xyz(0.0, 0.9, 0.0),
            ));
            // Main stone bastion.
            parent.spawn((
                Mesh3d(meshes.add(Cuboid::new(8.8, 9.6, 8.8))),
                MeshMaterial3d(stone.clone()),
                Transform::from_xyz(0.0, 5.2, 0.0),
            ));
            // Battlement merlons ringing the bastion roof.
            for m in [-3.6, -1.8, 0.0, 1.8, 3.6] {
                for side in [-4.2, 4.2] {
                    parent.spawn((
                        Mesh3d(meshes.add(Cuboid::new(0.85, 0.95, 0.65))),
                        MeshMaterial3d(dark_stone.clone()),
                        Transform::from_xyz(m, 10.4, side),
                    ));
                    parent.spawn((
                        Mesh3d(meshes.add(Cuboid::new(0.65, 0.95, 0.85))),
                        MeshMaterial3d(dark_stone.clone()),
                        Transform::from_xyz(side, 10.4, m),
                    ));
                }
            }
            // Central tall donjon tower + spire.
            parent.spawn((
                Mesh3d(meshes.add(Cuboid::new(4.5, 14.2, 4.5))),
                MeshMaterial3d(stone.clone()),
                Transform::from_xyz(0.0, 7.1, 0.0),
            ));
            parent.spawn((
                Mesh3d(meshes.add(Cone::new(3.7, 4.2))),
                MeshMaterial3d(slate_roof.clone()),
                Transform::from_xyz(0.0, 16.2, 0.0),
            ));
            // Four corner turrets + slate cones.
            for (cx, cz) in [(-4.2, -4.2), (4.2, -4.2), (-4.2, 4.2), (4.2, 4.2)] {
                parent.spawn((
                    Mesh3d(meshes.add(Cylinder::new(1.4, 11.4))),
                    MeshMaterial3d(stone.clone()),
                    Transform::from_xyz(cx, 5.7, cz),
                ));
                parent.spawn((
                    Mesh3d(meshes.add(Cone::new(1.75, 2.7))),
                    MeshMaterial3d(slate_roof.clone()),
                    Transform::from_xyz(cx, 12.6, cz),
                ));
            }
            // Arched front timber door.
            parent.spawn((
                Mesh3d(meshes.add(Cuboid::new(2.2, 3.0, 0.5))),
                MeshMaterial3d(timber),
                Transform::from_xyz(0.0, 2.1, 4.4),
            ));
            // Royal banners & glowing windows.
            parent.spawn((
                Mesh3d(meshes.add(Cuboid::new(0.2, 3.0, 1.6))),
                MeshMaterial3d(royal_blue),
                Transform::from_xyz(0.0, 18.2, 0.85),
            ));
            parent.spawn((
                Mesh3d(meshes.add(Cylinder::new(0.09, 4.4))),
                MeshMaterial3d(gold_banner),
                Transform::from_xyz(0.0, 18.0, 0.0),
            ));
            for (wx, wy, wz) in [(-2.1, 7.4, 4.44), (2.1, 7.4, 4.44), (0.0, 11.4, 2.28)] {
                parent.spawn((
                    Mesh3d(meshes.add(Cuboid::new(0.8, 1.2, 0.14))),
                    MeshMaterial3d(warm_window.clone()),
                    Transform::from_xyz(wx, wy, wz),
                ));
            }
        }
        BuildingKind::Wall => {
            parent.spawn((
                Mesh3d(meshes.add(Cuboid::new(6.2, 4.8, 2.0))),
                MeshMaterial3d(stone.clone()),
                Transform::from_xyz(0.0, 2.4, 0.0),
            ));
            for bx in [-2.2, -0.75, 0.75, 2.2] {
                parent.spawn((
                    Mesh3d(meshes.add(Cuboid::new(0.95, 0.95, 2.1))),
                    MeshMaterial3d(dark_stone.clone()),
                    Transform::from_xyz(bx, 5.2, 0.0),
                ));
            }
        }
        BuildingKind::Gatehouse => {
            for gx in [-3.1, 3.1] {
                parent.spawn((
                    Mesh3d(meshes.add(Cuboid::new(2.7, 7.6, 3.5))),
                    MeshMaterial3d(stone.clone()),
                    Transform::from_xyz(gx, 3.8, 0.0),
                ));
                parent.spawn((
                    Mesh3d(meshes.add(Cuboid::new(3.1, 0.9, 3.9))),
                    MeshMaterial3d(dark_stone.clone()),
                    Transform::from_xyz(gx, 7.8, 0.0),
                ));
            }
            parent.spawn((
                Mesh3d(meshes.add(Cuboid::new(4.3, 2.8, 2.9))),
                MeshMaterial3d(stone.clone()),
                Transform::from_xyz(0.0, 6.1, 0.0),
            ));
            parent.spawn((
                Mesh3d(meshes.add(Cuboid::new(3.5, 4.5, 0.55))),
                MeshMaterial3d(timber),
                Transform::from_xyz(0.0, 2.25, 0.0),
            ));
        }
        BuildingKind::Watchtower => {
            parent.spawn((
                Mesh3d(meshes.add(Cuboid::new(3.4, 8.4, 3.4))),
                MeshMaterial3d(stone),
                Transform::from_xyz(0.0, 4.2, 0.0),
            ));
            parent.spawn((
                Mesh3d(meshes.add(Cuboid::new(4.3, 1.35, 4.3))),
                MeshMaterial3d(timber),
                Transform::from_xyz(0.0, 8.8, 0.0),
            ));
            parent.spawn((
                Mesh3d(meshes.add(Cone::new(3.2, 2.6))),
                MeshMaterial3d(slate_roof),
                Transform::from_xyz(0.0, 10.6, 0.0),
            ));
        }
        BuildingKind::House => {
            parent.spawn((
                Mesh3d(meshes.add(Cuboid::new(3.9, 2.7, 3.5))),
                MeshMaterial3d(plaster),
                Transform::from_xyz(0.0, 1.35, 0.0),
            ));
            parent.spawn((
                Mesh3d(meshes.add(Cuboid::new(4.1, 0.5, 3.7))),
                MeshMaterial3d(timber),
                Transform::from_xyz(0.0, 2.7, 0.0),
            ));
            parent.spawn((
                Mesh3d(meshes.add(Cone::new(3.1, 2.3))),
                MeshMaterial3d(thatch),
                Transform::from_xyz(0.0, 3.9, 0.0),
            ));
            parent.spawn((
                Mesh3d(meshes.add(Cuboid::new(0.68, 0.72, 0.14))),
                MeshMaterial3d(warm_window),
                Transform::from_xyz(0.0, 1.35, 1.78),
            ));
        }
        BuildingKind::Barracks => {
            parent.spawn((
                Mesh3d(meshes.add(Cuboid::new(6.3, 3.5, 4.9))),
                MeshMaterial3d(stone),
                Transform::from_xyz(0.0, 1.75, 0.0),
            ));
            parent.spawn((
                Mesh3d(meshes.add(Cuboid::new(6.7, 1.2, 5.3))),
                MeshMaterial3d(slate_roof),
                Transform::from_xyz(0.0, 4.0, 0.0),
            ));
            parent.spawn((
                Mesh3d(meshes.add(Cuboid::new(0.22, 2.6, 1.2))),
                MeshMaterial3d(royal_blue),
                Transform::from_xyz(2.8, 3.3, 2.65),
            ));
        }
        BuildingKind::ArcheryRange => {
            parent.spawn((
                Mesh3d(meshes.add(Cuboid::new(6.4, 2.5, 4.0))),
                MeshMaterial3d(timber),
                Transform::from_xyz(0.0, 1.25, 0.0),
            ));
            parent.spawn((
                Mesh3d(meshes.add(Cuboid::new(6.8, 0.55, 4.4))),
                MeshMaterial3d(thatch),
                Transform::from_xyz(0.0, 2.7, 0.0),
            ));
            parent.spawn((
                Mesh3d(meshes.add(Cylinder::new(0.72, 0.2))),
                MeshMaterial3d(gold_banner),
                Transform::from_xyz(2.2, 1.4, 2.8)
                    .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
            ));
        }
        BuildingKind::Farm => {
            parent.spawn((
                Mesh3d(meshes.add(Cuboid::new(6.6, 0.28, 6.6))),
                MeshMaterial3d(assets.soil.clone()),
                Transform::from_xyz(0.0, 0.14, 0.0),
            ));
            for row in -2..=2 {
                parent.spawn((
                    Mesh3d(meshes.add(Cuboid::new(5.8, 0.78, 0.58))),
                    MeshMaterial3d(assets.wheat.clone()),
                    Transform::from_xyz(0.0, 0.52, row as f32 * 1.15),
                ));
            }
        }
        BuildingKind::Shrine => {
            parent.spawn((
                Mesh3d(meshes.add(Cylinder::new(2.6, 0.68))),
                MeshMaterial3d(stone),
                Transform::from_xyz(0.0, 0.34, 0.0),
            ));
            for i in 0..6 {
                let a = i as f32 * std::f32::consts::TAU / 6.0;
                parent.spawn((
                    Mesh3d(meshes.add(Cylinder::new(0.24, 3.9))),
                    MeshMaterial3d(plaster.clone()),
                    Transform::from_xyz(a.cos() * 1.75, 2.25, a.sin() * 1.75),
                ));
            }
            parent.spawn((
                Mesh3d(meshes.add(Cone::new(2.6, 2.1))),
                MeshMaterial3d(gold_banner),
                Transform::from_xyz(0.0, 5.2, 0.0),
            ));
            parent.spawn((
                Mesh3d(meshes.add(Sphere::new(0.48).mesh().uv(8, 6))),
                MeshMaterial3d(warm_window),
                Transform::from_xyz(0.0, 2.45, 0.0),
            ));
        }
    });

    entity
}

/// Spawns an articulated medieval unit (or trebuchet) strictly reusing [`SharedAssets`].
#[allow(clippy::too_many_arguments)]
pub fn spawn_unit_visual(
    commands: &mut Commands,
    assets: &SharedAssets,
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

    let tunic = match (faction, kind) {
        (Faction::Loyalist, UnitKind::Villager) => assets.tunic_villager.clone(),
        (Faction::Loyalist, UnitKind::Knight) => assets.tunic_knight.clone(),
        (Faction::Loyalist, UnitKind::Archer) => assets.tunic_archer.clone(),
        (Faction::Loyalist, UnitKind::Trebuchet) => assets.tunic_treb.clone(),
        (Faction::Rebel, _) => assets.tunic_rebel.clone(),
        (Faction::Enemy, _) | (Faction::Loyalist, _) => assets.tunic_enemy.clone(),
    };
    let bar_fg_mat = if faction == Faction::Loyalist {
        assets.health_loyal_mat.clone()
    } else {
        assets.health_enemy_mat.clone()
    };

    commands.entity(entity).with_children(|parent| {
        if kind.is_siege() {
            parent.spawn((
                Mesh3d(assets.treb_base.clone()),
                MeshMaterial3d(assets.timber.clone()),
                Transform::from_xyz(0.0, 0.4, 0.0),
            ));
            for sx in [-1.05, 1.05] {
                parent.spawn((
                    Mesh3d(assets.treb_post.clone()),
                    MeshMaterial3d(assets.timber.clone()),
                    Transform::from_xyz(sx, 2.0, 0.0),
                ));
            }
            parent.spawn((
                Mesh3d(assets.treb_arm.clone()),
                MeshMaterial3d(assets.timber.clone()),
                Transform::from_xyz(0.0, 3.4, 0.4).with_rotation(Quat::from_rotation_x(-0.42)),
                AnimatedLimb {
                    side: 1.0,
                    is_weapon: true,
                },
            ));
            parent.spawn((
                Mesh3d(assets.treb_weight.clone()),
                MeshMaterial3d(assets.steel.clone()),
                Transform::from_xyz(0.0, 2.0, -1.6),
            ));
        } else {
            parent.spawn((
                Mesh3d(assets.unit_body.clone()),
                MeshMaterial3d(tunic.clone()),
                Transform::from_xyz(0.0, 0.95, 0.0),
            ));
            parent.spawn((
                Mesh3d(assets.unit_head.clone()),
                MeshMaterial3d(
                    if kind == UnitKind::Knight || kind == UnitKind::EnemyRaider {
                        assets.steel.clone()
                    } else {
                        assets.skin.clone()
                    },
                ),
                Transform::from_xyz(0.0, 1.66, 0.0),
            ));
            for side in [-1.0_f32, 1.0_f32] {
                parent.spawn((
                    Mesh3d(assets.unit_leg.clone()),
                    MeshMaterial3d(assets.timber.clone()),
                    Transform::from_xyz(side * 0.16, 0.28, 0.0),
                    AnimatedLimb {
                        side,
                        is_weapon: false,
                    },
                ));
            }
            if matches!(kind, UnitKind::Knight | UnitKind::EnemyRaider) {
                parent.spawn((
                    Mesh3d(assets.sword_mesh.clone()),
                    MeshMaterial3d(assets.steel.clone()),
                    Transform::from_xyz(0.42, 1.15, -0.25),
                    AnimatedLimb {
                        side: 1.0,
                        is_weapon: true,
                    },
                ));
                parent.spawn((
                    Mesh3d(assets.shield_mesh.clone()),
                    MeshMaterial3d(tunic),
                    Transform::from_xyz(-0.38, 1.05, -0.18),
                ));
            } else if matches!(kind, UnitKind::Archer | UnitKind::EnemyArcher) {
                parent.spawn((
                    Mesh3d(assets.bow_mesh.clone()),
                    MeshMaterial3d(assets.timber.clone()),
                    Transform::from_xyz(0.34, 1.15, -0.3)
                        .with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_2)),
                    AnimatedLimb {
                        side: 1.0,
                        is_weapon: true,
                    },
                ));
            }
        }

        // Diegetic floating health bar (shown automatically when damaged).
        let bar_y = if kind.is_siege() { 4.8 } else { 2.45 };
        parent
            .spawn((
                UnitHealthBar,
                Mesh3d(assets.health_bar_bg.clone()),
                MeshMaterial3d(assets.health_bg_mat.clone()),
                Transform::from_xyz(0.0, bar_y, 0.0),
                Visibility::Hidden,
            ))
            .with_children(|bar| {
                bar.spawn((
                    UnitHealthBarFill,
                    Mesh3d(assets.health_bar_fg.clone()),
                    MeshMaterial3d(bar_fg_mat),
                    Transform::from_xyz(0.0, 0.0, 0.04),
                ));
            });
    });

    entity
}

/// Processes deferred generational births spawned by `god_sim::agent`.
pub fn process_pending_citizen_spawns(
    mut commands: Commands,
    assets: Res<SharedAssets>,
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
            &assets,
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

/// Spawns pine forests, mossy valley boulders, stone quarries, gold veins, and berry patches.
pub fn spawn_environment_props(
    mut commands: Commands,
    assets: Res<SharedAssets>,
    glb_cache: Res<GlbOverrideCache>,
    terrain: Res<TerrainMap>,
) {
    let mut rng = rand::rng();
    for i in 0..85 {
        let angle = rng.random_range(0.0..std::f32::consts::TAU);
        let dist = rng.random_range(28.0..78.0);
        let x = angle.cos() * dist;
        let z = angle.sin() * dist;
        if terrain.is_water(x, z) || terrain.is_road(x, z) {
            continue;
        }
        let y = terrain.height_at(x, z);
        let scale = rng.random_range(0.85..1.48);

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
            let foliage = if i % 2 == 0 {
                assets.foliage_dark.clone()
            } else {
                assets.foliage_mid.clone()
            };
            commands.entity(tree_entity).with_children(|p| {
                p.spawn((
                    Mesh3d(assets.tree_trunk.clone()),
                    MeshMaterial3d(assets.trunk_mat.clone()),
                    Transform::from_xyz(0.0, 1.4, 0.0),
                ));
                p.spawn((
                    Mesh3d(assets.pine_lower.clone()),
                    MeshMaterial3d(foliage.clone()),
                    Transform::from_xyz(0.0, 3.6, 0.0),
                ));
                p.spawn((
                    Mesh3d(assets.pine_upper.clone()),
                    MeshMaterial3d(foliage),
                    Transform::from_xyz(0.0, 5.5, 0.0),
                ));
            });
        }
    }

    // Scattered mossy boulders along cliffs & riverbanks for richer silhouette.
    for _ in 0..26 {
        let angle = rng.random_range(0.0..std::f32::consts::TAU);
        let dist = rng.random_range(24.0..70.0);
        let x = angle.cos() * dist;
        let z = angle.sin() * dist;
        if terrain.is_road(x, z) {
            continue;
        }
        let y = terrain.height_at(x, z);
        let sx = rng.random_range(0.9..2.1);
        let sy = rng.random_range(0.55..1.1);
        let sz = rng.random_range(0.9..1.9);
        commands.spawn((
            Name::new("ValleyBoulder"),
            Mesh3d(assets.boulder_rock.clone()),
            MeshMaterial3d(assets.moss_stone.clone()),
            Transform::from_xyz(x, y + sy * 0.25, z).with_scale(Vec3::new(sx, sy, sz)),
        ));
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
                    ResourceKind::Stone => assets.stone.clone(),
                    ResourceKind::Gold => assets.gold_ore.clone(),
                    ResourceKind::Food => assets.berry_mat.clone(),
                    _ => assets.foliage_mid.clone(),
                };
                commands.entity(node).with_children(|p| {
                    p.spawn((
                        Mesh3d(assets.node_sphere.clone()),
                        MeshMaterial3d(mat),
                        Transform::from_xyz(0.0, 0.7, 0.0).with_scale(Vec3::new(1.25, 0.75, 1.0)),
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
    assets: Res<SharedAssets>,
    glb_cache: Res<GlbOverrideCache>,
    terrain: Res<TerrainMap>,
) {
    let h = |x: f32, z: f32| terrain.height_at(x, z);

    spawn_building_visual(
        &mut commands,
        &mut meshes,
        &assets,
        &glb_cache,
        BuildingKind::Keep,
        Vec3::new(0.0, h(0.0, 0.0), 0.0),
        0.0,
    );

    spawn_building_visual(
        &mut commands,
        &mut meshes,
        &assets,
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
            &assets,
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
            &assets,
            &glb_cache,
            BuildingKind::Watchtower,
            Vec3::new(tx, h(tx, tz), tz),
            0.0,
        );
    }

    spawn_building_visual(
        &mut commands,
        &mut meshes,
        &assets,
        &glb_cache,
        BuildingKind::Shrine,
        Vec3::new(8.5, h(8.5, -4.5), -4.5),
        0.0,
    );
    spawn_building_visual(
        &mut commands,
        &mut meshes,
        &assets,
        &glb_cache,
        BuildingKind::House,
        Vec3::new(-9.0, h(-9.0, -4.0), -4.0),
        0.3,
    );
    spawn_building_visual(
        &mut commands,
        &mut meshes,
        &assets,
        &glb_cache,
        BuildingKind::House,
        Vec3::new(-10.5, h(-10.5, 3.5), 3.5),
        -0.2,
    );
    spawn_building_visual(
        &mut commands,
        &mut meshes,
        &assets,
        &glb_cache,
        BuildingKind::Barracks,
        Vec3::new(9.5, h(9.5, 6.0), 6.0),
        0.0,
    );
    spawn_building_visual(
        &mut commands,
        &mut meshes,
        &assets,
        &glb_cache,
        BuildingKind::ArcheryRange,
        Vec3::new(-2.0, h(-2.0, -11.5), -11.5),
        0.0,
    );
    spawn_building_visual(
        &mut commands,
        &mut meshes,
        &assets,
        &glb_cache,
        BuildingKind::Farm,
        Vec3::new(-6.0, h(-6.0, 26.0), 26.0),
        0.0,
    );
    spawn_building_visual(
        &mut commands,
        &mut meshes,
        &assets,
        &glb_cache,
        BuildingKind::Farm,
        Vec3::new(7.5, h(7.5, 25.0), 25.0),
        0.0,
    );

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
            &assets,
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
