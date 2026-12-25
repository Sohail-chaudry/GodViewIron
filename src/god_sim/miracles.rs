use bevy::prelude::*;

use crate::assets_gen::particles::{spawn_golden_beam, spawn_smite_pillar, spawn_tempest_ring};
use crate::config::BalanceConfig;
use crate::god_sim::agent::{ChronicleLog, CitizenMind, Faction, Unit, WorldChronology};
use crate::god_sim::memory::MemoryBank;
use crate::rts::camera::{RtsCamera, cursor_ground_pos};
use crate::rts::economy::KingdomResources;
use crate::world::terrain::TerrainMap;

/// The four Divine Powers cast with Faith and cooldowns.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DivinePower {
    BlessingOfPlenty,
    PillarOfFire,
    ProphetsVision,
    TempestOmen,
}

impl DivinePower {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::BlessingOfPlenty => "Blessing of Plenty",
            Self::PillarOfFire => "Pillar of Fire",
            Self::ProphetsVision => "Prophet's Vision",
            Self::TempestOmen => "Tempest Omen",
        }
    }

    #[must_use]
    pub const fn memory_title(self) -> &'static str {
        match self {
            Self::BlessingOfPlenty => "Golden Harvest",
            Self::PillarOfFire => "Skyfire Judgment",
            Self::ProphetsVision => "Voice of the Prophet",
            Self::TempestOmen => "Shroud of Tempest",
        }
    }

    #[must_use]
    pub fn cost(self, balance: &BalanceConfig) -> f32 {
        match self {
            Self::BlessingOfPlenty => balance.blessing_cost,
            Self::PillarOfFire => balance.smite_cost,
            Self::ProphetsVision => balance.prophet_cost,
            Self::TempestOmen => balance.tempest_cost,
        }
    }

    #[must_use]
    pub fn cooldown(self, balance: &BalanceConfig) -> f32 {
        match self {
            Self::BlessingOfPlenty => balance.blessing_cooldown,
            Self::PillarOfFire => balance.smite_cooldown,
            Self::ProphetsVision => balance.prophet_cooldown,
            Self::TempestOmen => balance.tempest_cooldown,
        }
    }
}

/// Tracks remaining cooldown timers for each Divine Power.
#[derive(Resource, Debug, Clone, Default)]
pub struct PowerCooldowns {
    pub blessing: f32,
    pub smite: f32,
    pub prophet: f32,
    pub tempest: f32,
}

impl PowerCooldowns {
    #[must_use]
    pub fn remaining(&self, power: DivinePower) -> f32 {
        match power {
            DivinePower::BlessingOfPlenty => self.blessing,
            DivinePower::PillarOfFire => self.smite,
            DivinePower::ProphetsVision => self.prophet,
            DivinePower::TempestOmen => self.tempest,
        }
    }

    pub fn set(&mut self, power: DivinePower, seconds: f32) {
        match power {
            DivinePower::BlessingOfPlenty => self.blessing = seconds,
            DivinePower::PillarOfFire => self.smite = seconds,
            DivinePower::ProphetsVision => self.prophet = seconds,
            DivinePower::TempestOmen => self.tempest = seconds,
        }
    }

    pub fn tick(&mut self, dt: f32) {
        self.blessing = (self.blessing - dt).max(0.0);
        self.smite = (self.smite - dt).max(0.0);
        self.prophet = (self.prophet - dt).max(0.0);
        self.tempest = (self.tempest - dt).max(0.0);
    }
}

/// Message/request resource to trigger a divine power from HUD buttons or hotkeys.
#[derive(Resource, Debug, Clone, Default)]
pub struct PendingMiracleCast(pub Option<DivinePower>);

/// Ticks power cooldowns, listens for `1`/`2`/`3`/`4` hotkeys, and executes Divine Powers.
#[allow(clippy::too_many_arguments)]
pub fn miracles_system(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    balance: Res<BalanceConfig>,
    terrain: Res<TerrainMap>,
    windows: Query<&Window>,
    camera_query: Query<(&Camera, &GlobalTransform), With<RtsCamera>>,
    mut cooldowns: ResMut<PowerCooldowns>,
    mut pending: ResMut<PendingMiracleCast>,
    mut resources: ResMut<KingdomResources>,
    mut chronology: ResMut<WorldChronology>,
    mut chronicle: ResMut<ChronicleLog>,
    mut units: Query<(
        &Transform,
        &mut Unit,
        Option<&mut CitizenMind>,
        Option<&mut MemoryBank>,
    )>,
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    cooldowns.tick(time.delta_secs());

    // Keyboard hotkeys for Divine Powers.
    if keys.just_pressed(KeyCode::Digit1) {
        pending.0 = Some(DivinePower::BlessingOfPlenty);
    } else if keys.just_pressed(KeyCode::Digit2) {
        pending.0 = Some(DivinePower::PillarOfFire);
    } else if keys.just_pressed(KeyCode::Digit3) {
        pending.0 = Some(DivinePower::ProphetsVision);
    } else if keys.just_pressed(KeyCode::Digit4) {
        pending.0 = Some(DivinePower::TempestOmen);
    }

    let Some(power) = pending.0.take() else {
        return;
    };

    let cost = power.cost(&balance);
    if cooldowns.remaining(power) > 0.0 {
        chronicle.push(format!("{} is still recharging.", power.label()));
        return;
    }
    if resources.faith < cost {
        chronicle.push(format!(
            "Not enough Faith for {} ({:.0} needed).",
            power.label(),
            cost
        ));
        return;
    }

    let target_xz = cursor_ground_pos(&windows, &camera_query, &terrain).unwrap_or(Vec2::ZERO);
    let target_pos = Vec3::new(
        target_xz.x,
        terrain.height_at(target_xz.x, target_xz.y),
        target_xz.y,
    );

    resources.faith = (resources.faith - cost).max(0.0);
    cooldowns.set(power, power.cooldown(&balance));
    chronology.last_miracle_year = chronology.year;

    match power {
        DivinePower::BlessingOfPlenty => {
            resources.food += 95;
            resources.wood += 65;
            resources.gold += 35;
            spawn_golden_beam(&mut commands, &mut meshes, &mut materials, target_pos);
            for (tf, unit, mind_opt, mem_opt) in &mut units {
                if unit.faction == Faction::Loyalist && tf.translation.distance(target_pos) < 34.0 {
                    if let Some(mut mind) = mind_opt {
                        mind.hunger = (mind.hunger - 45.0).max(0.0);
                        mind.inspire(18.0, 22.0);
                    }
                    if let Some(mut mem) = mem_opt {
                        mem.record_witness(power.memory_title());
                    }
                }
            }
            chronicle.push(format!(
                "Yr {:.0}: Blessing of Plenty! Harvests surge (+95 Food, +65 Wood, +35 Gold).",
                chronology.year
            ));
        }
        DivinePower::PillarOfFire => {
            spawn_smite_pillar(&mut commands, &mut meshes, &mut materials, target_pos);
            let mut smited = 0u32;
            for (tf, mut unit, mind_opt, mem_opt) in &mut units {
                let d = tf.translation.distance(target_pos);
                if d < 12.0 && unit.faction != Faction::Loyalist {
                    unit.hp -= 125.0;
                    smited += 1;
                } else if d < 32.0 && unit.faction == Faction::Loyalist {
                    if let Some(mut mind) = mind_opt {
                        mind.inspire(24.0, 28.0);
                    }
                    if let Some(mut mem) = mem_opt {
                        mem.record_witness(power.memory_title());
                    }
                }
            }
            chronicle.push(format!(
                "Yr {:.0}: Pillar of Fire struck the valley ({smited} foes burned)!",
                chronology.year
            ));
        }
        DivinePower::ProphetsVision => {
            spawn_golden_beam(&mut commands, &mut meshes, &mut materials, target_pos);
            let mut anointed = false;
            for (tf, unit, mind_opt, mem_opt) in &mut units {
                if unit.faction != Faction::Loyalist {
                    continue;
                }
                if let Some(mut mind) = mind_opt {
                    if !anointed && tf.translation.distance(target_pos) < 30.0 {
                        mind.is_prophet = true;
                        mind.inspire(35.0, 50.0);
                        anointed = true;
                        chronicle.push(format!(
                            "Yr {:.0}: {} was anointed as a Prophet of the Keep!",
                            chronology.year, unit.name
                        ));
                    }
                    if let Some(mut mem) = mem_opt {
                        mem.revive_all(0.42);
                        mem.record_witness(power.memory_title());
                    }
                }
            }
        }
        DivinePower::TempestOmen => {
            spawn_tempest_ring(&mut commands, &mut meshes, &mut materials, target_pos);
            let mut slowed = 0u32;
            for (tf, mut unit, _, mem_opt) in &mut units {
                let d = tf.translation.distance(target_pos);
                if unit.faction == Faction::Enemy && d < 28.0 {
                    unit.slowed_timer = 11.0;
                    slowed += 1;
                } else if unit.faction == Faction::Loyalist
                    && d < 32.0
                    && let Some(mut mem) = mem_opt
                {
                    mem.record_witness(power.memory_title());
                }
            }
            chronicle.push(format!(
                "Yr {:.0}: Tempest Omen engulfs the slopes ({slowed} invaders slowed).",
                chronology.year
            ));
        }
    }
}

/// Prophets passively restore fading miracle memories and strengthen Faith in an aura.
pub fn prophet_aura_system(
    time: Res<Time>,
    mut citizens: Query<(&Transform, &Unit, &mut CitizenMind, &mut MemoryBank)>,
) {
    let dt = time.delta_secs();
    let prophet_positions: Vec<Vec3> = citizens
        .iter()
        .filter_map(|(tf, unit, mind, _)| {
            if unit.faction == Faction::Loyalist && mind.is_prophet {
                Some(tf.translation)
            } else {
                None
            }
        })
        .collect();

    if prophet_positions.is_empty() {
        return;
    }

    for (tf, unit, mut mind, mut mem) in &mut citizens {
        if unit.faction != Faction::Loyalist {
            continue;
        }
        let near_prophet = prophet_positions
            .iter()
            .any(|p| p.distance(tf.translation) < 12.5);
        if near_prophet {
            mem.revive_all(dt * 0.04);
            mind.inspire(dt * 2.2, dt * 1.8);
        }
    }
}
