use bevy::prelude::*;
use rand::Rng;

use crate::GameState;
use crate::assets_gen::glb_loader::GlbOverrideCache;
use crate::assets_gen::procedural_meshes::spawn_unit_visual;
use crate::config::BalanceConfig;
use crate::god_sim::agent::{ChronicleLog, Faction, Unit, UnitKind, WorldChronology};
use crate::world::terrain::TerrainMap;

/// Escalating hill-siege wave director.
#[derive(Resource, Debug, Clone)]
pub struct SiegeWaveDirector {
    pub current_wave: u32,
    pub waves_to_win: u32,
    pub countdown: f32,
    pub active_enemies: usize,
}

impl SiegeWaveDirector {
    #[must_use]
    pub fn from_balance(balance: &BalanceConfig) -> Self {
        Self {
            current_wave: 0,
            waves_to_win: balance.waves_to_win,
            countdown: balance.wave_base_interval * 0.72,
            active_enemies: 0,
        }
    }
}

/// Counts live enemies, spawns escalating medieval siege waves on the hill chokepoints, and checks Victory.
#[allow(clippy::too_many_arguments)]
pub fn siege_wave_system(
    time: Res<Time>,
    balance: Res<BalanceConfig>,
    terrain: Res<TerrainMap>,
    glb_cache: Res<GlbOverrideCache>,
    chronology: Res<WorldChronology>,
    mut director: ResMut<SiegeWaveDirector>,
    mut chronicle: ResMut<ChronicleLog>,
    mut next_state: ResMut<NextState<GameState>>,
    units: Query<&Unit>,
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let enemy_count = units.iter().filter(|u| u.faction == Faction::Enemy).count();
    director.active_enemies = enemy_count;

    if director.current_wave >= director.waves_to_win && enemy_count == 0 {
        chronicle.push("All siege armies broken! The Keep endures in faith and iron.");
        next_state.set(GameState::Victory);
        return;
    }

    if director.current_wave >= director.waves_to_win {
        return;
    }

    director.countdown -= time.delta_secs();
    if director.countdown > 0.0 {
        return;
    }

    director.current_wave += 1;
    let wave = director.current_wave;
    let next_interval =
        (balance.wave_base_interval - wave as f32 * 3.0).max(balance.wave_min_interval);
    director.countdown = next_interval;

    let raiders = 3 + wave * 2;
    let archers = 1 + wave;
    let trebuchets = if wave >= 2 { (wave - 1).min(3) } else { 0 };

    let mut rng = rand::rng();
    let spawn_side_west = wave.is_multiple_of(2);
    let base_center = if spawn_side_west {
        Vec2::new(-56.0, 2.0)
    } else {
        Vec2::new(0.0, 62.0)
    };

    for i in 0..raiders {
        let x = base_center.x + rng.random_range(-7.0..7.0);
        let z = base_center.y + rng.random_range(-6.0..6.0);
        let pos = Vec3::new(x, terrain.height_at(x, z), z);
        spawn_unit_visual(
            &mut commands,
            &mut meshes,
            &mut materials,
            &glb_cache,
            format!("Raider W{wave}-{}", i + 1),
            UnitKind::EnemyRaider,
            Faction::Enemy,
            pos,
            None,
            None,
        );
    }

    for i in 0..archers {
        let x = base_center.x + rng.random_range(-8.0..8.0);
        let z = base_center.y + rng.random_range(4.0..10.0);
        let pos = Vec3::new(x, terrain.height_at(x, z), z);
        spawn_unit_visual(
            &mut commands,
            &mut meshes,
            &mut materials,
            &glb_cache,
            format!("Warlord Archer W{wave}-{}", i + 1),
            UnitKind::EnemyArcher,
            Faction::Enemy,
            pos,
            None,
            None,
        );
    }

    for i in 0..trebuchets {
        let x = base_center.x + rng.random_range(-9.0..9.0);
        let z = base_center.y + rng.random_range(7.0..12.0);
        let pos = Vec3::new(x, terrain.height_at(x, z), z);
        spawn_unit_visual(
            &mut commands,
            &mut meshes,
            &mut materials,
            &glb_cache,
            format!("Siege Engine W{wave}-{}", i + 1),
            UnitKind::EnemyTrebuchet,
            Faction::Enemy,
            pos,
            None,
            None,
        );
    }

    let direction = if spawn_side_west {
        "Western Ridge"
    } else {
        "Southern Ford"
    };
    chronicle.push(format!(
        "Yr {:.0}: Siege Wave {wave}/{} marches from the {direction}!",
        chronology.year, director.waves_to_win
    ));
}
