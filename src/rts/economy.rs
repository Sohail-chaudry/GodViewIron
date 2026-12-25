use bevy::prelude::*;
use rand::Rng;

use crate::assets_gen::glb_loader::GlbOverrideCache;
use crate::assets_gen::procedural_meshes::{spawn_building_visual, spawn_unit_visual};
use crate::config::BalanceConfig;
use crate::god_sim::agent::{
    ActiveEdict, ChronicleLog, CitizenMind, CitizenTrait, Faction, RallyBanner, SelectedEntity,
    Unit, UnitKind, WorldChronology,
};
use crate::god_sim::memory::MemoryBank;
use crate::rts::camera::{RtsCamera, cursor_ground_pos};
use crate::world::terrain::TerrainMap;

/// Resource stockpile types.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ResourceKind {
    Food,
    Wood,
    Stone,
    Gold,
    Faith,
}

/// Player kingdom resource stockpile.
#[derive(Resource, Debug, Clone)]
pub struct KingdomResources {
    pub food: i32,
    pub wood: i32,
    pub stone: i32,
    pub gold: i32,
    pub faith: f32,
    pub max_faith: f32,
}

impl From<&BalanceConfig> for KingdomResources {
    fn from(cfg: &BalanceConfig) -> Self {
        Self {
            food: cfg.starting_food,
            wood: cfg.starting_wood,
            stone: cfg.starting_stone,
            gold: cfg.starting_gold,
            faith: cfg.starting_faith as f32,
            max_faith: cfg.max_faith as f32,
        }
    }
}

/// Natural resource deposit placed in the valley.
#[derive(Component, Debug, Clone)]
pub struct ResourceNode {
    pub kind: ResourceKind,
    pub remaining: i32,
}

/// Medieval structure archetypes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BuildingKind {
    Keep,
    Wall,
    Gatehouse,
    Watchtower,
    House,
    Barracks,
    ArcheryRange,
    Farm,
    Shrine,
}

impl BuildingKind {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Keep => "Town Keep",
            Self::Wall => "Stone Wall",
            Self::Gatehouse => "Gatehouse",
            Self::Watchtower => "Watchtower",
            Self::House => "House",
            Self::Barracks => "Barracks",
            Self::ArcheryRange => "Archery Range",
            Self::Farm => "Farm",
            Self::Shrine => "Shrine",
        }
    }

    #[must_use]
    pub const fn model_name(self) -> &'static str {
        match self {
            Self::Keep => "keep",
            Self::Wall => "wall",
            Self::Gatehouse => "gatehouse",
            Self::Watchtower => "watchtower",
            Self::House => "house",
            Self::Barracks => "barracks",
            Self::ArcheryRange => "archery_range",
            Self::Farm => "farm",
            Self::Shrine => "shrine",
        }
    }

    #[must_use]
    pub const fn max_hp(self) -> f32 {
        match self {
            Self::Keep => 1400.0,
            Self::Gatehouse => 680.0,
            Self::Wall => 520.0,
            Self::Watchtower => 420.0,
            Self::Barracks | Self::ArcheryRange => 380.0,
            Self::Shrine => 320.0,
            Self::House => 240.0,
            Self::Farm => 180.0,
        }
    }

    /// Returns `(wood, stone, gold)` construction cost.
    #[must_use]
    pub const fn cost(self) -> (i32, i32, i32) {
        match self {
            Self::Keep => (0, 0, 0),
            Self::Wall => (10, 35, 0),
            Self::Gatehouse => (30, 65, 10),
            Self::Watchtower => (35, 45, 10),
            Self::House => (40, 10, 0),
            Self::Barracks => (65, 30, 20),
            Self::ArcheryRange => (70, 20, 25),
            Self::Farm => (45, 0, 0),
            Self::Shrine => (45, 35, 30),
        }
    }
}

/// Structure component tracking hit points and burning status from siege fire.
#[derive(Component, Debug, Clone)]
pub struct Building {
    pub kind: BuildingKind,
    pub hp: f32,
    pub max_hp: f32,
    pub burning: bool,
    pub attack_timer: f32,
}

impl Building {
    #[must_use]
    pub fn new(kind: BuildingKind) -> Self {
        let max_hp = kind.max_hp();
        Self {
            kind,
            hp: max_hp,
            max_hp,
            burning: false,
            attack_timer: 0.0,
        }
    }

    #[must_use]
    pub fn hp_ratio(&self) -> f32 {
        (self.hp / self.max_hp.max(1.0)).clamp(0.0, 1.0)
    }
}

/// Tracks optional build mode and drag-box rally placement.
#[derive(Resource, Debug, Default)]
pub struct BuildPlacementState {
    pub pending_building: Option<BuildingKind>,
    pub drag_start_xz: Option<Vec2>,
}

/// Safe Bevy system that ticks resource income from villagers, farms, and shrines.
pub fn economy_tick_system(
    time: Res<Time>,
    mut accum: Local<f32>,
    mut resources: ResMut<KingdomResources>,
    buildings: Query<&Building>,
    units: Query<(&Unit, Option<&CitizenMind>)>,
) {
    *accum += time.delta_secs();
    if *accum < 1.0 {
        return;
    }
    let ticks = accum.floor();
    *accum -= ticks;

    let mut farms = 0;
    let mut shrines = 0;
    for b in &buildings {
        if b.hp > 0.0 {
            match b.kind {
                BuildingKind::Farm => farms += 1,
                BuildingKind::Shrine => shrines += 1,
                _ => {}
            }
        }
    }

    let mut villagers = 0;
    let mut faith_sum = 0.0;
    let mut citizen_count = 0;
    for (u, mind_opt) in &units {
        if u.faction == Faction::Loyalist {
            if u.kind == UnitKind::Villager {
                villagers += 1;
            }
            if let Some(m) = mind_opt {
                faith_sum += m.faith;
                citizen_count += 1;
            }
        }
    }

    let devotion_factor = if citizen_count > 0 {
        (faith_sum / (citizen_count as f32 * 100.0)).clamp(0.2, 1.1)
    } else {
        0.5
    };

    let t = ticks as i32;
    resources.food += (villagers + farms * 3) * t;
    resources.wood += (villagers.max(1) * 2) * t;
    resources.stone += (villagers / 2 + 1) * t;
    resources.gold += (villagers / 3 + 1) * t;
    resources.faith = (resources.faith + (1.2 + shrines as f32 * 2.2) * devotion_factor * ticks)
        .min(resources.max_faith);
}

use bevy::ecs::system::SystemParam;

/// Grouped world-picking and asset resources for [`player_orders_system`].
#[derive(SystemParam)]
pub struct OrderAssets<'w, 's> {
    pub windows: Query<'w, 's, &'static Window>,
    pub camera_query: Query<'w, 's, (&'static Camera, &'static GlobalTransform), With<RtsCamera>>,
    pub terrain: Res<'w, TerrainMap>,
    pub glb_cache: Res<'w, GlbOverrideCache>,
    pub meshes: ResMut<'w, Assets<Mesh>>,
    pub materials: ResMut<'w, Assets<StandardMaterial>>,
}

/// Grouped mutable order state for [`player_orders_system`].
#[derive(SystemParam)]
pub struct OrderState<'w> {
    pub resources: ResMut<'w, KingdomResources>,
    pub build_state: ResMut<'w, BuildPlacementState>,
    pub active_edict: ResMut<'w, ActiveEdict>,
    pub selected: ResMut<'w, SelectedEntity>,
    pub chronicle: ResMut<'w, ChronicleLog>,
}

/// Handles left-click inspection, building placement (`5`-`9`), right-click/drag-box rally banners, and training (`V`/`K`/`X`).
#[allow(clippy::too_many_arguments)]
pub fn player_orders_system(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    chronology: Res<WorldChronology>,
    mut assets: OrderAssets,
    mut state: OrderState,
    units: Query<(Entity, &Transform), With<Unit>>,
    buildings: Query<(Entity, &Transform), With<Building>>,
    mut commands: Commands,
) {
    let windows = &assets.windows;
    let camera_query = &assets.camera_query;
    let terrain = &assets.terrain;
    let glb_cache = &assets.glb_cache;
    let resources = &mut state.resources;
    let build_state = &mut state.build_state;
    let active_edict = &mut state.active_edict;
    let selected = &mut state.selected;
    let chronicle = &mut state.chronicle;

    // Quick build selection hotkeys.
    if keys.just_pressed(KeyCode::Digit5) {
        build_state.pending_building = Some(BuildingKind::House);
        chronicle.push("Placement mode: House (left-click terrain).");
    } else if keys.just_pressed(KeyCode::Digit6) {
        build_state.pending_building = Some(BuildingKind::Farm);
        chronicle.push("Placement mode: Farm (left-click terrain).");
    } else if keys.just_pressed(KeyCode::Digit7) {
        build_state.pending_building = Some(BuildingKind::Watchtower);
        chronicle.push("Placement mode: Watchtower (left-click terrain).");
    } else if keys.just_pressed(KeyCode::Digit8) {
        build_state.pending_building = Some(BuildingKind::Barracks);
        chronicle.push("Placement mode: Barracks (left-click terrain).");
    } else if keys.just_pressed(KeyCode::Digit9) {
        build_state.pending_building = Some(BuildingKind::Shrine);
        chronicle.push("Placement mode: Shrine (left-click terrain).");
    }

    // Unit training hotkeys.
    let mut train_kind = None;
    if keys.just_pressed(KeyCode::KeyV) {
        train_kind = Some((UnitKind::Villager, 40, 0, 0));
    } else if keys.just_pressed(KeyCode::KeyK) {
        train_kind = Some((UnitKind::Knight, 50, 0, 25));
    } else if keys.just_pressed(KeyCode::KeyX) {
        train_kind = Some((UnitKind::Archer, 35, 35, 15));
    }
    if let Some((kind, food_cost, wood_cost, gold_cost)) = train_kind {
        if resources.food >= food_cost && resources.wood >= wood_cost && resources.gold >= gold_cost
        {
            resources.food -= food_cost;
            resources.wood -= wood_cost;
            resources.gold -= gold_cost;
            let mut rng = rand::rng();
            let x = rng.random_range(-5.5..5.5);
            let z = rng.random_range(6.0..12.0);
            let pos = Vec3::new(x, terrain.height_at(x, z), z);
            let mind = CitizenMind::new(
                CitizenTrait::Devout,
                66.0,
                20.0,
                chronology.highest_generation,
            );
            let mut mem = MemoryBank::default();
            mem.record_witness("Call to the Keep");
            spawn_unit_visual(
                &mut commands,
                &mut assets.meshes,
                &mut assets.materials,
                glb_cache,
                format!("{} Recruit", kind.label()),
                kind,
                Faction::Loyalist,
                pos,
                Some(mind),
                Some(mem),
            );
            chronicle.push(format!(
                "Yr {:.0}: Trained a new {}.",
                chronology.year,
                kind.label()
            ));
        } else {
            chronicle.push(format!("Insufficient resources to train {}.", kind.label()));
        }
    }

    let ground_opt = cursor_ground_pos(windows, camera_query, terrain);

    // Right-click places a Divine Rally Banner / Edict.
    if mouse.just_pressed(MouseButton::Right)
        && let Some(xz) = ground_opt
    {
        place_rally_banner(
            &mut commands,
            &mut assets.meshes,
            &mut assets.materials,
            terrain,
            active_edict,
            chronicle,
            xz,
            12.0,
        );
    }

    // Left-click places a pending building or inspects a unit/building; drag-box rallies an area edict.
    if mouse.just_pressed(MouseButton::Left) {
        if let (Some(kind), Some(xz)) = (build_state.pending_building, ground_opt) {
            let (wood, stone, gold) = kind.cost();
            if resources.wood >= wood && resources.stone >= stone && resources.gold >= gold {
                resources.wood -= wood;
                resources.stone -= stone;
                resources.gold -= gold;
                let pos = Vec3::new(xz.x, terrain.height_at(xz.x, xz.y), xz.y);
                spawn_building_visual(
                    &mut commands,
                    &mut assets.meshes,
                    &mut assets.materials,
                    glb_cache,
                    kind,
                    pos,
                    0.0,
                );
                chronicle.push(format!(
                    "Yr {:.0}: Constructed {}.",
                    chronology.year,
                    kind.label()
                ));
                build_state.pending_building = None;
            } else {
                chronicle.push(format!("Not enough resources for {}.", kind.label()));
                build_state.pending_building = None;
            }
            return;
        }
        build_state.drag_start_xz = ground_opt;
    }

    if mouse.just_released(MouseButton::Left)
        && let (Some(start), Some(end)) = (build_state.drag_start_xz.take(), ground_opt)
    {
        if start.distance(end) > 4.5 {
            // Drag-box creates a wide Divine Rally Edict centered in the box.
            let center = (start + end) * 0.5;
            let radius = (start.distance(end) * 0.5).clamp(8.0, 26.0);
            place_rally_banner(
                &mut commands,
                &mut assets.meshes,
                &mut assets.materials,
                terrain,
                active_edict,
                chronicle,
                center,
                radius,
            );
        } else {
            // Click to inspect nearest unit or building.
            let mut closest: Option<(Entity, f32)> = None;
            for (entity, tf) in &units {
                let d = Vec2::new(tf.translation.x, tf.translation.z).distance(end);
                if d < 3.6 && closest.is_none_or(|(_, best)| d < best) {
                    closest = Some((entity, d));
                }
            }
            if closest.is_none() {
                for (entity, tf) in &buildings {
                    let d = Vec2::new(tf.translation.x, tf.translation.z).distance(end);
                    if d < 6.0 && closest.is_none_or(|(_, best)| d < best) {
                        closest = Some((entity, d));
                    }
                }
            }
            selected.0 = closest.map(|(e, _)| e);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn place_rally_banner(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    terrain: &TerrainMap,
    active_edict: &mut ActiveEdict,
    chronicle: &mut ChronicleLog,
    xz: Vec2,
    radius: f32,
) {
    active_edict.position = Some(xz);
    active_edict.radius = radius;
    active_edict.timer = 18.0;

    let y = terrain.height_at(xz.x, xz.y);
    let pole_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.92, 0.76, 0.28),
        metallic: 0.6,
        emissive: LinearRgba::rgb(0.8, 0.6, 0.15),
        ..default()
    });
    let flag_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.18, 0.42, 0.88),
        emissive: LinearRgba::rgb(0.25, 0.55, 1.4),
        ..default()
    });

    commands
        .spawn((
            Name::new("DivineRallyBanner"),
            RallyBanner {
                position: xz,
                radius,
                remaining_seconds: 18.0,
            },
            Transform::from_xyz(xz.x, y, xz.y),
            Visibility::default(),
        ))
        .with_children(|p| {
            p.spawn((
                Mesh3d(meshes.add(Cylinder::new(0.1, 4.8))),
                MeshMaterial3d(pole_mat),
                Transform::from_xyz(0.0, 2.4, 0.0),
            ));
            p.spawn((
                Mesh3d(meshes.add(Cuboid::new(0.14, 1.4, 2.0))),
                MeshMaterial3d(flag_mat),
                Transform::from_xyz(0.0, 3.9, 1.0),
            ));
        });

    chronicle.push("Divine Rally Banner raised — faithful citizens heed your call.");
}
