use bevy::ecs::system::SystemParam;
use bevy::input::touch::Touches;
use bevy::prelude::*;
use rand::Rng;

use crate::assets_gen::glb_loader::GlbOverrideCache;
use crate::assets_gen::procedural_meshes::{spawn_building_visual, spawn_unit_visual};
use crate::assets_gen::shared_assets::SharedAssets;
use crate::config::BalanceConfig;
use crate::god_sim::agent::{
    ActiveEdict, ChronicleLog, CitizenMind, CitizenTrait, Faction, RallyBanner, SelectedEntity,
    Unit, UnitKind, WorldChronology,
};
use crate::god_sim::memory::MemoryBank;
use crate::rts::camera::{RtsCamera, cursor_ground_pos, screen_to_ground_pos};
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

/// Tracks optional build mode, touch rally mode, and drag-box rally placement.
#[derive(Resource, Debug, Default)]
pub struct BuildPlacementState {
    pub pending_building: Option<BuildingKind>,
    pub rally_mode: bool,
    pub drag_start_xz: Option<Vec2>,
    pub pending_train: Option<UnitKind>,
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

/// Grouped world-picking and asset resources for [`player_orders_system`].
#[derive(SystemParam)]
pub struct OrderAssets<'w, 's> {
    pub windows: Query<'w, 's, &'static Window>,
    pub camera_query: Query<'w, 's, (&'static Camera, &'static GlobalTransform), With<RtsCamera>>,
    pub terrain: Res<'w, TerrainMap>,
    pub glb_cache: Res<'w, GlbOverrideCache>,
    pub shared: Res<'w, SharedAssets>,
    pub meshes: ResMut<'w, Assets<Mesh>>,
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

/// Handles desktop mouse/keyboard AND Android touch taps for inspection,
/// building placement, unit training, and Divine Rally Banners.
#[allow(clippy::too_many_arguments)]
pub fn player_orders_system(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    touches: Res<Touches>,
    chronology: Res<WorldChronology>,
    mut touch_start: Local<Option<(u64, Vec2)>>,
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
    let shared = &assets.shared;
    let resources = &mut state.resources;
    let build_state = &mut state.build_state;
    let active_edict = &mut state.active_edict;
    let selected = &mut state.selected;
    let chronicle = &mut state.chronicle;

    // Quick build selection hotkeys.
    if keys.just_pressed(KeyCode::Digit5) {
        build_state.pending_building = Some(BuildingKind::House);
        build_state.rally_mode = false;
        chronicle.push("Placement mode: House (tap/click terrain).");
    } else if keys.just_pressed(KeyCode::Digit6) {
        build_state.pending_building = Some(BuildingKind::Farm);
        build_state.rally_mode = false;
        chronicle.push("Placement mode: Farm (tap/click terrain).");
    } else if keys.just_pressed(KeyCode::Digit7) {
        build_state.pending_building = Some(BuildingKind::Watchtower);
        build_state.rally_mode = false;
        chronicle.push("Placement mode: Watchtower (tap/click terrain).");
    } else if keys.just_pressed(KeyCode::Digit8) {
        build_state.pending_building = Some(BuildingKind::Barracks);
        build_state.rally_mode = false;
        chronicle.push("Placement mode: Barracks (tap/click terrain).");
    } else if keys.just_pressed(KeyCode::Digit9) {
        build_state.pending_building = Some(BuildingKind::Shrine);
        build_state.rally_mode = false;
        chronicle.push("Placement mode: Shrine (tap/click terrain).");
    }

    // Unit training from hotkeys or touch HUD buttons.
    if keys.just_pressed(KeyCode::KeyV) {
        build_state.pending_train = Some(UnitKind::Villager);
    } else if keys.just_pressed(KeyCode::KeyK) {
        build_state.pending_train = Some(UnitKind::Knight);
    } else if keys.just_pressed(KeyCode::KeyX) {
        build_state.pending_train = Some(UnitKind::Archer);
    }

    if let Some(kind) = build_state.pending_train.take() {
        let (food_cost, wood_cost, gold_cost) = match kind {
            UnitKind::Villager => (40, 0, 0),
            UnitKind::Knight => (50, 0, 25),
            UnitKind::Archer => (35, 35, 15),
            _ => (0, 0, 0),
        };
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
                shared,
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
            chronicle.push(format!("Not enough resources for {}.", kind.label()));
        }
    }

    // Track short touch taps (distinct from camera pan drags).
    let mut tap_ground: Option<Vec2> = None;
    for t in touches.iter_just_pressed() {
        if touch_start.is_none() {
            *touch_start = Some((t.id(), t.position()));
        }
    }
    for t in touches.iter_just_released() {
        if let Some((id, start_pos)) = *touch_start
            && id == t.id()
        {
            *touch_start = None;
            if start_pos.distance(t.position()) < 22.0 {
                tap_ground = screen_to_ground_pos(t.position(), camera_query, terrain);
            }
        }
    }

    if let Some(xz) = tap_ground {
        handle_world_action(
            xz,
            &mut commands,
            &mut assets.meshes,
            shared,
            glb_cache,
            terrain,
            &chronology,
            resources,
            build_state,
            active_edict,
            selected,
            chronicle,
            &units,
            &buildings,
        );
        return;
    }

    let ground_opt = cursor_ground_pos(windows, camera_query, terrain);

    // Desktop right-click places a Divine Rally Banner / Edict.
    if mouse.just_pressed(MouseButton::Right)
        && let Some(xz) = ground_opt
    {
        place_rally_banner(
            &mut commands,
            shared,
            terrain,
            active_edict,
            chronicle,
            xz,
            12.0,
        );
    }

    if mouse.just_pressed(MouseButton::Left) {
        if let Some(xz) = ground_opt
            && (build_state.pending_building.is_some() || build_state.rally_mode)
        {
            handle_world_action(
                xz,
                &mut commands,
                &mut assets.meshes,
                shared,
                glb_cache,
                terrain,
                &chronology,
                resources,
                build_state,
                active_edict,
                selected,
                chronicle,
                &units,
                &buildings,
            );
            return;
        }
        build_state.drag_start_xz = ground_opt;
    }

    if mouse.just_released(MouseButton::Left)
        && let (Some(start), Some(end)) = (build_state.drag_start_xz.take(), ground_opt)
    {
        if start.distance(end) > 4.5 {
            let center = (start + end) * 0.5;
            let radius = (start.distance(end) * 0.5).clamp(8.0, 26.0);
            place_rally_banner(
                &mut commands,
                shared,
                terrain,
                active_edict,
                chronicle,
                center,
                radius,
            );
        } else {
            inspect_nearest(end, selected, &units, &buildings);
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn handle_world_action(
    xz: Vec2,
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    shared: &SharedAssets,
    glb_cache: &GlbOverrideCache,
    terrain: &TerrainMap,
    chronology: &WorldChronology,
    resources: &mut KingdomResources,
    build_state: &mut BuildPlacementState,
    active_edict: &mut ActiveEdict,
    selected: &mut SelectedEntity,
    chronicle: &mut ChronicleLog,
    units: &Query<(Entity, &Transform), With<Unit>>,
    buildings: &Query<(Entity, &Transform), With<Building>>,
) {
    if let Some(kind) = build_state.pending_building.take() {
        let (wood, stone, gold) = kind.cost();
        if resources.wood >= wood && resources.stone >= stone && resources.gold >= gold {
            resources.wood -= wood;
            resources.stone -= stone;
            resources.gold -= gold;
            let pos = Vec3::new(xz.x, terrain.height_at(xz.x, xz.y), xz.y);
            spawn_building_visual(commands, meshes, shared, glb_cache, kind, pos, 0.0);
            chronicle.push(format!(
                "Yr {:.0}: Constructed {}.",
                chronology.year,
                kind.label()
            ));
        } else {
            chronicle.push(format!("Not enough resources for {}.", kind.label()));
        }
        return;
    }

    if build_state.rally_mode {
        build_state.rally_mode = false;
        place_rally_banner(commands, shared, terrain, active_edict, chronicle, xz, 14.0);
        return;
    }

    inspect_nearest(xz, selected, units, buildings);
}

fn inspect_nearest(
    xz: Vec2,
    selected: &mut SelectedEntity,
    units: &Query<(Entity, &Transform), With<Unit>>,
    buildings: &Query<(Entity, &Transform), With<Building>>,
) {
    let mut closest: Option<(Entity, f32)> = None;
    for (entity, tf) in units {
        let d = Vec2::new(tf.translation.x, tf.translation.z).distance(xz);
        if d < 4.0 && closest.is_none_or(|(_, best)| d < best) {
            closest = Some((entity, d));
        }
    }
    if closest.is_none() {
        for (entity, tf) in buildings {
            let d = Vec2::new(tf.translation.x, tf.translation.z).distance(xz);
            if d < 6.5 && closest.is_none_or(|(_, best)| d < best) {
                closest = Some((entity, d));
            }
        }
    }
    selected.0 = closest.map(|(e, _)| e);
}

fn place_rally_banner(
    commands: &mut Commands,
    shared: &SharedAssets,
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
                Mesh3d(shared.banner_pole.clone()),
                MeshMaterial3d(shared.banner_pole_mat.clone()),
                Transform::from_xyz(0.0, 2.6, 0.0),
            ));
            p.spawn((
                Mesh3d(shared.banner_flag.clone()),
                MeshMaterial3d(shared.banner_flag_mat.clone()),
                Transform::from_xyz(0.0, 4.2, 1.05),
            ));
            p.spawn((
                Mesh3d(shared.banner_ring.clone()),
                MeshMaterial3d(shared.selection_ring_mat.clone()),
                Transform::from_xyz(0.0, 0.25, 0.0),
            ));
        });

    chronicle.push("Divine Rally Banner raised — faithful citizens heed your call.");
}
