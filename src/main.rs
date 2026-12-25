use bevy::prelude::*;
use god_view_iron_and_faith::GameState;
use god_view_iron_and_faith::assets_gen::glb_loader::scan_glb_overrides_system;
use god_view_iron_and_faith::assets_gen::particles::update_particles_system;
use god_view_iron_and_faith::assets_gen::procedural_meshes::{
    process_pending_citizen_spawns, spawn_environment_props, spawn_initial_settlement,
};
use god_view_iron_and_faith::config::BalanceConfig;
use god_view_iron_and_faith::god_sim::agent::{
    ActiveEdict, ChronicleLog, SelectedEntity, WorldChronology, advance_generations_system,
    animate_unit_limbs_system, autonomous_movement_system,
};
use god_view_iron_and_faith::god_sim::miracles::{
    PendingMiracleCast, PowerCooldowns, miracles_system, prophet_aura_system,
};
use god_view_iron_and_faith::god_sim::whisperer::{WhispererDirector, whisperer_director_system};
use god_view_iron_and_faith::rts::camera::{spawn_rts_camera, update_rts_camera};
use god_view_iron_and_faith::rts::combat::{
    cleanup_and_burning_system, combat_system, update_projectiles_system,
};
use god_view_iron_and_faith::rts::economy::{
    BuildPlacementState, KingdomResources, economy_tick_system, player_orders_system,
};
use god_view_iron_and_faith::rts::pathfinding::NavGrid;
use god_view_iron_and_faith::rts::waves::{SiegeWaveDirector, siege_wave_system};
use god_view_iron_and_faith::ui::hud::{
    despawn_state_overlay, handle_state_transitions, spawn_hud, spawn_state_overlay,
    update_hud_system,
};
use god_view_iron_and_faith::world::lighting::{spawn_lighting, update_day_night_cycle};
use god_view_iron_and_faith::world::terrain::{TerrainMap, spawn_terrain};

fn main() {
    let balance = BalanceConfig::load_or_default("config/balance.ron");
    let terrain = TerrainMap::default();
    let nav_grid = NavGrid::from_terrain(&terrain);
    let resources = KingdomResources::from(&balance);
    let wave_director = SiegeWaveDirector::from_balance(&balance);

    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "GOD VIEW: IRON & FAITH".to_string(),
                resolution: (1280, 720).into(),
                ..default()
            }),
            ..default()
        }))
        .insert_resource(balance)
        .insert_resource(terrain)
        .insert_resource(nav_grid)
        .insert_resource(resources)
        .insert_resource(wave_director)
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
                scan_glb_overrides_system,
                spawn_lighting,
                spawn_rts_camera,
                spawn_terrain,
                spawn_environment_props,
                spawn_initial_settlement,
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
