use bevy::prelude::*;
use rand::Rng;

use crate::assets_gen::particles::spawn_whisper_wisp;
use crate::config::BalanceConfig;
use crate::god_sim::agent::{ChronicleLog, CitizenMind, Faction, Unit, WorldChronology};
use crate::rts::economy::{Building, BuildingKind};

/// Tracks the unseen antagonist AI director ("The Whisperer").
#[derive(Resource, Debug, Clone)]
pub struct WhispererDirector {
    pub timer: f32,
    pub total_whispers: u32,
    pub schism_events: u32,
    /// Aggregate realm doubt pressure in `[0.0, 100.0]`.
    pub influence: f32,
    pub tension: f32,
}

impl Default for WhispererDirector {
    fn default() -> Self {
        Self {
            timer: 8.5,
            total_whispers: 0,
            schism_events: 0,
            influence: 14.0,
            tension: 0.25,
        }
    }
}

/// Computes how vulnerable a citizen is to a Whisperer temptation.
#[must_use]
pub fn corruption_vulnerability(mind: &CitizenMind, isolated: bool, silence_years: f32) -> f32 {
    let isolation_bonus = if isolated { 20.0 } else { 0.0 };
    let hunger_bonus = mind.hunger * 0.35;
    let silence_bonus = (silence_years * 0.45).min(24.0);
    let faith_shield = mind.faith * 0.52;
    let prophet_shield = if mind.is_prophet { 55.0 } else { 0.0 };
    (mind.doubt * 0.65 + isolation_bonus + hunger_bonus + silence_bonus
        - faith_shield
        - prophet_shield)
        * mind.trait_kind.doubt_susceptibility()
}

/// Runs The Whisperer's hidden influence, spreading heresy and sparking Schisms.
#[allow(clippy::too_many_arguments)]
pub fn whisperer_director_system(
    time: Res<Time>,
    balance: Res<BalanceConfig>,
    chronology: Res<WorldChronology>,
    mut director: ResMut<WhispererDirector>,
    mut chronicle: ResMut<ChronicleLog>,
    mut citizens: Query<(Entity, &Transform, &mut Unit, &mut CitizenMind)>,
    mut buildings: Query<(&Transform, &mut Building), Without<Unit>>,
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let dt = time.delta_secs();
    let silence_years = (chronology.year - chronology.last_miracle_year).max(0.0);

    // Compute realm-wide Whisperer influence from average citizen doubt.
    let mut doubt_sum = 0.0;
    let mut count = 0u32;
    let mut positions: Vec<(Entity, Vec3, Faction, f32)> = Vec::new();
    for (entity, tf, unit, mind) in &citizens {
        if unit.faction != Faction::Enemy {
            doubt_sum += mind.doubt;
            count += 1;
            positions.push((entity, tf.translation, unit.faction, mind.doubt));
        }
    }
    if count > 0 {
        director.influence = (doubt_sum / f32::from(count as u16)).clamp(0.0, 100.0);
    }

    // Whisperer acts faster when the realm has not seen a miracle in a long time.
    let interval = (balance.whisperer_base_interval - (silence_years * 0.08).min(3.5)).max(3.8);
    director.timer -= dt;
    if director.timer > 0.0 {
        return;
    }
    director.timer = interval;

    // Select the most vulnerable Loyalist citizen.
    let mut best_target: Option<(Entity, Vec3, f32)> = None;
    for (entity, tf, unit, mind) in &citizens {
        if unit.faction != Faction::Loyalist {
            continue;
        }
        let nearby_allies = positions
            .iter()
            .filter(|(other, p, f, _)| {
                *other != entity && *f == Faction::Loyalist && p.distance(tf.translation) < 6.5
            })
            .count();
        let isolated = nearby_allies == 0;
        let score = corruption_vulnerability(mind, isolated, silence_years);
        if best_target.is_none_or(|(_, _, best)| score > best) {
            best_target = Some((entity, tf.translation, score));
        }
    }

    let Some((target_entity, target_pos, _)) = best_target else {
        return;
    };

    if let Ok((_, tf, mut unit, mut mind)) = citizens.get_mut(target_entity) {
        let mut rng = rand::rng();
        let whisper_strength = rng.random_range(12.0..22.0) + (silence_years * 0.22).min(10.0);
        mind.sow_doubt(whisper_strength);
        director.total_whispers += 1;
        spawn_whisper_wisp(
            &mut commands,
            &mut meshes,
            &mut materials,
            tf.translation + Vec3::Y * 1.8,
        );

        if mind.doubt >= 82.0 && !mind.is_prophet {
            unit.faction = Faction::Rebel;
            director.schism_events += 1;
            chronicle.push(format!(
                "Yr {:.0}: SCHISM! {} succumbed to The Whisperer's heresy!",
                chronology.year, unit.name
            ));
        } else if mind.doubt >= 55.0 {
            chronicle.push(format!(
                "Yr {:.0}: Whispers of doubt trouble {}.",
                chronology.year, unit.name
            ));
        }
    }

    // Corrupted citizens spread doubt to nearby loyalists and chip away at shrines.
    let rebel_positions: Vec<Vec3> = positions
        .iter()
        .filter(|(_, _, f, doubt)| *f == Faction::Rebel || *doubt > 65.0)
        .map(|(_, p, _, _)| *p)
        .collect();

    for rebel_pos in &rebel_positions {
        for (_, tf, unit, mut mind) in &mut citizens {
            if unit.faction == Faction::Loyalist && tf.translation.distance(*rebel_pos) < 5.5 {
                mind.sow_doubt(5.0);
            }
        }
        for (b_tf, mut building) in &mut buildings {
            if building.kind == BuildingKind::Shrine && b_tf.translation.distance(*rebel_pos) < 7.0
            {
                building.hp = (building.hp - 12.0).max(1.0);
                building.burning = true;
            }
        }
    }

    // Ambient violet shimmer near the target.
    spawn_whisper_wisp(
        &mut commands,
        &mut meshes,
        &mut materials,
        target_pos + Vec3::Y * 2.4,
    );
}
