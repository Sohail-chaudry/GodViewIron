use bevy::prelude::Vec2;
use god_view_iron_and_faith::config::BalanceConfig;
use god_view_iron_and_faith::god_sim::agent::{CitizenMind, CitizenTrait, Faction, UnitKind};
use god_view_iron_and_faith::god_sim::memory::{
    MemoryBank, MemoryTier, MiracleMemory, decay_over_generations,
};
use god_view_iron_and_faith::god_sim::whisperer::corruption_vulnerability;
use god_view_iron_and_faith::rts::combat::resolve_damage;
use god_view_iron_and_faith::rts::pathfinding::NavGrid;
use god_view_iron_and_faith::world::terrain::{PLATEAU_HEIGHT, TerrainMap, WATER_LEVEL};

#[test]
fn terrain_plateau_should_be_higher_than_valley_floor() {
    let terrain = TerrainMap::default();
    let keep_height = terrain.height_at(0.0, 0.0);
    let valley_height = terrain.height_at(0.0, 68.0);
    assert!(
        keep_height > valley_height + 6.0 && keep_height >= PLATEAU_HEIGHT - 1.5,
        "Expected hilltop ({keep_height}) well above valley ({valley_height})"
    );
}

#[test]
fn terrain_ford_crossing_should_remain_walkable() {
    let terrain = TerrainMap::default();
    let road_x = (44.0_f32 * 0.085).sin() * 9.0;
    assert!(!terrain.is_water(road_x, 44.0));
    assert!(
        terrain.height_at(road_x, 44.0) >= WATER_LEVEL - 0.1 || !terrain.is_water(road_x, 44.0)
    );
}

#[test]
fn generational_memory_should_decay_across_hand_offs() {
    let witness = MiracleMemory::witness("Golden Harvest");
    assert_eq!(witness.tier(), MemoryTier::Vivid);

    let gen1 = witness.inherit(0.58);
    assert_eq!(gen1.generation_distance, 1);
    assert_eq!(gen1.tier(), MemoryTier::OralTradition);

    let gen2 = gen1.inherit(0.58);
    assert_eq!(gen2.tier(), MemoryTier::Legend);

    let gen4_strength = decay_over_generations(1.0, 0.58, 4);
    assert!(gen4_strength < 0.15 && gen4_strength > 0.05);
}

#[test]
fn memory_bank_inheritance_should_prune_forgotten_memories() {
    let mut bank = MemoryBank::default();
    bank.record_witness("Skyfire Judgment");
    let mut inherited = bank;
    for _ in 0..8 {
        inherited = MemoryBank::inherit_from(&inherited, 0.58);
    }
    assert!(inherited.memories.is_empty());
}

#[test]
fn skeptical_isolated_citizen_should_be_more_vulnerable_to_whisperer() {
    let devout = CitizenMind::new(CitizenTrait::Devout, 85.0, 22.0, 1);
    let skeptical = CitizenMind::new(CitizenTrait::Skeptical, 35.0, 22.0, 1);

    let v_devout = corruption_vulnerability(&devout, false, 2.0);
    let v_skeptical = corruption_vulnerability(&skeptical, true, 25.0);
    assert!(v_skeptical > v_devout + 20.0);
}

#[test]
fn devout_citizen_should_obey_edict_while_corrupted_defies() {
    let devout = CitizenMind::new(CitizenTrait::Devout, 82.0, 20.0, 1);
    let mut corrupted = CitizenMind::new(CitizenTrait::Skeptical, 18.0, 20.0, 1);
    corrupted.sow_doubt(50.0);

    assert!(devout.evaluate_obedience(0.8));
    assert!(!corrupted.evaluate_obedience(0.1));
}

#[test]
fn faction_hostility_should_treat_rebels_and_enemies_as_foes_of_loyalists() {
    assert!(Faction::Loyalist.is_hostile_to(Faction::Enemy));
    assert!(Faction::Loyalist.is_hostile_to(Faction::Rebel));
    assert!(Faction::Rebel.is_hostile_to(Faction::Loyalist));
    assert!(!Faction::Loyalist.is_hostile_to(Faction::Loyalist));
}

#[test]
fn combat_damage_should_clamp_hp_at_zero() {
    let unit_hp = UnitKind::Knight.max_hp();
    assert_eq!(resolve_damage(unit_hp, 40.0), unit_hp - 40.0);
    assert_eq!(resolve_damage(unit_hp, 9999.0), 0.0);
}

#[test]
fn nav_grid_should_find_path_up_southern_approach() {
    let terrain = TerrainMap::default();
    let grid = NavGrid::from_terrain(&terrain);
    let path = grid.find_path(Vec2::new(0.0, 56.0), Vec2::new(0.0, 4.0));
    assert!(!path.is_empty());
    assert_eq!(path.last().copied(), Some(Vec2::new(0.0, 4.0)));
}

#[test]
fn balance_config_should_load_from_ron_file() {
    let cfg = BalanceConfig::load_or_default("config/balance.ron");
    assert_eq!(cfg.waves_to_win, 6);
    assert!(cfg.memory_decay_factor > 0.4 && cfg.memory_decay_factor < 0.8);
}
