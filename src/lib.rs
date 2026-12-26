pub mod assets_gen;
pub mod config;
pub mod god_sim;
pub mod rts;
pub mod ui;
pub mod world;

use bevy::prelude::*;
use bevy::render::RenderPlugin;
use bevy::render::settings::{Backends, RenderCreation, WgpuSettings};
use bevy::window::WindowMode;

use crate::assets_gen::glb_loader::{GlbOverrideCache, scan_glb_overrides_system};
use crate::assets_gen::particles::update_particles_system;
use crate::assets_gen::procedural_meshes::{
    process_pending_citizen_spawns, spawn_environment_props, spawn_initial_settlement,
    spawn_selection_ring, update_selection_ring_system, update_unit_health_bars_system,
};
use crate::assets_gen::shared_assets::init_shared_assets;
use crate::config::BalanceConfig;
use crate::god_sim::agent::{
    ActiveEdict, ChronicleLog, SelectedEntity, WorldChronology, advance_generations_system,
    animate_unit_limbs_system, autonomous_movement_system,
};
use crate::god_sim::miracles::{
    PendingMiracleCast, PowerCooldowns, miracles_system, prophet_aura_system,
};
use crate::god_sim::whisperer::{WhispererDirector, whisperer_director_system};
use crate::rts::camera::{spawn_rts_camera, update_rts_camera};
use crate::rts::combat::{cleanup_and_burning_system, combat_system, update_projectiles_system};
use crate::rts::economy::{
    BuildPlacementState, KingdomResources, economy_tick_system, player_orders_system,
};
use crate::rts::pathfinding::NavGrid;
use crate::rts::waves::{SiegeWaveDirector, siege_wave_system};
use crate::ui::hud::{
    despawn_state_overlay, handle_state_transitions, spawn_hud, spawn_state_overlay,
    update_hud_system,
};
use crate::world::lighting::{spawn_lighting, update_day_night_cycle};
use crate::world::terrain::{TerrainMap, spawn_terrain};

/// High-level game lifecycle states.
#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum GameState {
    #[default]
    MainMenu,
    Playing,
    Paused,
    Victory,
    Defeat,
}

/// Shared application entry point for desktop (`main.rs`) and Android (`#[bevy_main]`).
#[bevy_main]
pub fn main() {
    let balance = if cfg!(target_os = "android") {
        BalanceConfig::default()
    } else {
        BalanceConfig::load_or_default("config/balance.ron")
    };
    let terrain = TerrainMap::default();
    let nav_grid = NavGrid::from_terrain(&terrain);
    let resources = KingdomResources::from(&balance);
    let wave_director = SiegeWaveDirector::from_balance(&balance);

    // Prefer DX12 on Windows for better stability/performance on Intel UHD integrated GPUs;
    // allow Vulkan with GLES fallback on Android Pixel devices.
    let wgpu_settings = WgpuSettings {
        backends: if cfg!(target_os = "windows") {
            Some(Backends::DX12)
        } else if cfg!(target_os = "android") {
            Some(Backends::VULKAN | Backends::GL)
        } else {
            None
        },
        ..default()
    };

    let primary_window = Window {
        title: "GOD VIEW: IRON & FAITH".to_string(),
        resolution: (1280, 720).into(),
        mode: if cfg!(target_os = "android") {
            WindowMode::BorderlessFullscreen(MonitorSelection::Primary)
        } else {
            WindowMode::Windowed
        },
        resizable: !cfg!(target_os = "android"),
        ..default()
    };

    App::new()
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(primary_window),
                    ..default()
                })
                .set(RenderPlugin {
                    render_creation: RenderCreation::Automatic(Box::new(wgpu_settings)),
                    ..default()
                }),
        )
        .insert_resource(balance)
        .insert_resource(terrain)
        .insert_resource(nav_grid)
        .insert_resource(resources)
        .insert_resource(wave_director)
        .init_resource::<GlbOverrideCache>()
        .init_resource::<WorldChronology>()
        .init_resource::<ChronicleLog>()
        .init_resource::<ActiveEdict>()
        .init_resource::<SelectedEntity>()
        .init_resource::<WhispererDirector>()
        .init_resource::<PowerCooldowns>()
        .init_resource::<PendingMiracleCast>()
        .init_resource::<BuildPlacementState>()
        .init_state::<GameState>()
        .add_systems(
            Startup,
            (
                init_shared_assets,
                scan_glb_overrides_system,
                spawn_lighting,
                spawn_rts_camera,
                spawn_terrain,
                spawn_environment_props,
                spawn_initial_settlement,
                spawn_selection_ring,
                spawn_hud,
            )
                .chain(),
        )
        .add_systems(OnEnter(GameState::MainMenu), spawn_state_overlay)
        .add_systems(OnEnter(GameState::Paused), spawn_state_overlay)
        .add_systems(OnEnter(GameState::Victory), spawn_state_overlay)
        .add_systems(OnEnter(GameState::Defeat), spawn_state_overlay)
        .add_systems(OnEnter(GameState::Playing), despawn_state_overlay)
        .add_systems(
            Update,
            (
                handle_state_transitions,
                update_rts_camera,
                update_day_night_cycle,
                update_selection_ring_system,
                update_unit_health_bars_system,
            ),
        )
        .add_systems(
            Update,
            (
                advance_generations_system,
                process_pending_citizen_spawns,
                autonomous_movement_system,
                animate_unit_limbs_system,
                whisperer_director_system,
                miracles_system,
                prophet_aura_system,
            )
                .run_if(in_state(GameState::Playing)),
        )
        .add_systems(
            Update,
            (
                economy_tick_system,
                player_orders_system,
                combat_system,
                update_projectiles_system,
                cleanup_and_burning_system,
                siege_wave_system,
                update_particles_system,
                update_hud_system,
            )
                .run_if(in_state(GameState::Playing)),
        )
        .run();
}
