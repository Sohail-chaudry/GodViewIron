use bevy::prelude::*;
use rand::Rng;
use serde::{Deserialize, Serialize};

use crate::config::BalanceConfig;
use crate::god_sim::memory::MemoryBank;
use crate::rts::pathfinding::slope_adjusted_speed;
use crate::world::terrain::{PLATEAU_RADIUS, TerrainMap, WORLD_HALF_SIZE};

/// Faction alignment of a unit or structure.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Faction {
    Loyalist,
    /// Citizens turned by The Whisperer during a Schism.
    Rebel,
    /// Rival warlord armies marching up the valley chokepoints.
    Enemy,
}

impl Faction {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Loyalist => "Loyalist",
            Self::Rebel => "Heretic Rebel",
            Self::Enemy => "Siege Warlord",
        }
    }

    #[must_use]
    pub const fn is_hostile_to(self, other: Self) -> bool {
        matches!(
            (self, other),
            (Self::Loyalist, Self::Enemy | Self::Rebel)
                | (Self::Enemy | Self::Rebel, Self::Loyalist)
        )
    }
}

/// Unit archetype for both RTS roles and visual mesh selection.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum UnitKind {
    Villager,
    Knight,
    Archer,
    Trebuchet,
    EnemyRaider,
    EnemyArcher,
    EnemyTrebuchet,
}

impl UnitKind {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Villager => "Villager",
            Self::Knight => "Knight",
            Self::Archer => "Archer",
            Self::Trebuchet => "Trebuchet",
            Self::EnemyRaider => "Raider",
            Self::EnemyArcher => "Enemy Archer",
            Self::EnemyTrebuchet => "Siege Trebuchet",
        }
    }

    #[must_use]
    pub const fn model_name(self) -> &'static str {
        match self {
            Self::Villager => "villager",
            Self::Knight => "knight",
            Self::Archer => "archer",
            Self::Trebuchet | Self::EnemyTrebuchet => "trebuchet",
            Self::EnemyRaider => "enemy_raider",
            Self::EnemyArcher => "archer",
        }
    }

    #[must_use]
    pub const fn is_siege(self) -> bool {
        matches!(self, Self::Trebuchet | Self::EnemyTrebuchet)
    }

    #[must_use]
    pub const fn is_ranged(self) -> bool {
        matches!(
            self,
            Self::Archer | Self::EnemyArcher | Self::Trebuchet | Self::EnemyTrebuchet
        )
    }

    #[must_use]
    pub const fn max_hp(self) -> f32 {
        match self {
            Self::Villager => 60.0,
            Self::Knight => 150.0,
            Self::Archer => 85.0,
            Self::Trebuchet => 190.0,
            Self::EnemyRaider => 120.0,
            Self::EnemyArcher => 75.0,
            Self::EnemyTrebuchet => 210.0,
        }
    }

    #[must_use]
    pub const fn attack_damage(self) -> f32 {
        match self {
            Self::Villager => 6.0,
            Self::Knight => 22.0,
            Self::Archer => 14.0,
            Self::Trebuchet => 55.0,
            Self::EnemyRaider => 16.0,
            Self::EnemyArcher => 11.0,
            Self::EnemyTrebuchet => 42.0,
        }
    }

    #[must_use]
    pub const fn attack_range(self) -> f32 {
        match self {
            Self::Villager => 2.2,
            Self::Knight | Self::EnemyRaider => 2.6,
            Self::Archer | Self::EnemyArcher => 17.5,
            Self::Trebuchet | Self::EnemyTrebuchet => 30.0,
        }
    }

    #[must_use]
    pub const fn attack_cooldown(self) -> f32 {
        match self {
            Self::Villager => 1.4,
            Self::Knight | Self::EnemyRaider => 1.15,
            Self::Archer | Self::EnemyArcher => 1.55,
            Self::Trebuchet | Self::EnemyTrebuchet => 4.2,
        }
    }

    #[must_use]
    pub const fn move_speed(self) -> f32 {
        match self {
            Self::Villager => 4.6,
            Self::Knight => 5.2,
            Self::Archer => 4.9,
            Self::Trebuchet => 2.4,
            Self::EnemyRaider => 4.3,
            Self::EnemyArcher => 4.1,
            Self::EnemyTrebuchet => 2.2,
        }
    }
}

/// Core personality trait influencing obedience, courage, and resistance to The Whisperer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CitizenTrait {
    Devout,
    Skeptical,
    Ambitious,
    Brave,
}

impl CitizenTrait {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Devout => "Devout",
            Self::Skeptical => "Skeptical",
            Self::Ambitious => "Ambitious",
            Self::Brave => "Brave",
        }
    }

    /// Baseline modifier added to obedience checks.
    #[must_use]
    pub const fn obedience_bias(self) -> f32 {
        match self {
            Self::Devout => 0.25,
            Self::Skeptical => -0.22,
            Self::Ambitious => -0.10,
            Self::Brave => 0.10,
        }
    }

    /// Baseline multiplier applied to Whisperer doubt gain.
    #[must_use]
    pub const fn doubt_susceptibility(self) -> f32 {
        match self {
            Self::Devout => 0.55,
            Self::Skeptical => 1.55,
            Self::Ambitious => 1.25,
            Self::Brave => 0.85,
        }
    }
}

/// Autonomous intent chosen by a citizen's free-will utility AI.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AgentIntent {
    #[default]
    Idle,
    FollowEdict,
    GatherResource,
    DefendHill,
    SeekSafety,
    Wander,
    Preach,
    Sabotage,
}

impl AgentIntent {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Idle => "Resting",
            Self::FollowEdict => "Heeding Divine Edict",
            Self::GatherResource => "Gathering Supplies",
            Self::DefendHill => "Defending the Hill",
            Self::SeekSafety => "Seeking Shelter",
            Self::Wander => "Following Free Will",
            Self::Preach => "Spreading Living Memory",
            Self::Sabotage => "Whispering Heresy",
        }
    }
}

/// Core unit component combining RTS identity and God View psychological state.
#[derive(Component, Debug, Clone)]
pub struct Unit {
    pub name: String,
    pub kind: UnitKind,
    pub faction: Faction,
    pub hp: f32,
    pub max_hp: f32,
    pub attack_timer: f32,
    pub move_target: Option<Vec2>,
    pub path: Vec<Vec2>,
    pub anim_phase: f32,
    pub slowed_timer: f32,
}

impl Unit {
    #[must_use]
    pub fn new(name: impl Into<String>, kind: UnitKind, faction: Faction) -> Self {
        let max_hp = kind.max_hp();
        Self {
            name: name.into(),
            kind,
            faction,
            hp: max_hp,
            max_hp,
            attack_timer: 0.0,
            move_target: None,
            path: Vec::new(),
            anim_phase: 0.0,
            slowed_timer: 0.0,
        }
    }

    #[must_use]
    pub fn hp_ratio(&self) -> f32 {
        (self.hp / self.max_hp.max(1.0)).clamp(0.0, 1.0)
    }
}

/// Autonomous citizen mind: needs, traits, faith vs. doubt, generation, and age.
#[derive(Component, Debug, Clone)]
pub struct CitizenMind {
    pub trait_kind: CitizenTrait,
    /// `0.0` = completely faithful, `100.0` = fully corrupted by The Whisperer.
    pub faith: f32,
    pub doubt: f32,
    /// Needs in `[0.0, 100.0]` where higher means more urgent need.
    pub hunger: f32,
    pub safety_need: f32,
    pub purpose_need: f32,
    pub age_years: f32,
    pub generation: u32,
    pub is_prophet: bool,
    pub intent: AgentIntent,
    pub obeys_current_edict: bool,
    pub wander_timer: f32,
    pub has_reproduced: bool,
    pub carry_amount: f32,
}

impl CitizenMind {
    #[must_use]
    pub fn new(trait_kind: CitizenTrait, faith: f32, age_years: f32, generation: u32) -> Self {
        Self {
            trait_kind,
            faith: faith.clamp(0.0, 100.0),
            doubt: (100.0 - faith).clamp(0.0, 100.0) * 0.35,
            hunger: 18.0,
            safety_need: 12.0,
            purpose_need: 30.0,
            age_years,
            generation,
            is_prophet: false,
            intent: AgentIntent::Idle,
            obeys_current_edict: true,
            wander_timer: 1.5,
            has_reproduced: false,
            carry_amount: 0.0,
        }
    }

    /// Computes normalized probability `[0.0, 1.0]` that this citizen obeys a Divine Rally Banner.
    #[must_use]
    pub fn obedience_score(&self, memory_strength: f32) -> f32 {
        let faith_term = self.faith / 100.0;
        let doubt_penalty = (self.doubt / 100.0) * 0.65;
        let memory_bonus = memory_strength.clamp(0.0, 1.0) * 0.20;
        let hunger_penalty = if self.hunger > 70.0 { 0.18 } else { 0.0 };
        let prophet_bonus = if self.is_prophet { 0.35 } else { 0.0 };
        (faith_term - doubt_penalty + memory_bonus + self.trait_kind.obedience_bias()
            - hunger_penalty
            + prophet_bonus)
            .clamp(0.05, 1.0)
    }

    /// Returns true if the citizen obeys a divine edict given their current Faith, Doubt, and memories.
    #[must_use]
    pub fn evaluate_obedience(&self, memory_strength: f32) -> bool {
        self.obedience_score(memory_strength) >= 0.42
    }

    /// Shifts faith upward and dampens doubt.
    pub fn inspire(&mut self, faith_gain: f32, doubt_reduction: f32) {
        self.faith = (self.faith + faith_gain.max(0.0)).clamp(0.0, 100.0);
        self.doubt = (self.doubt - doubt_reduction.max(0.0)).clamp(0.0, 100.0);
    }

    /// Applies doubt from The Whisperer or neglect.
    pub fn sow_doubt(&mut self, amount: f32) {
        let effective = amount.max(0.0) * self.trait_kind.doubt_susceptibility();
        self.doubt = (self.doubt + effective).clamp(0.0, 100.0);
        self.faith = (self.faith - effective * 0.55).clamp(0.0, 100.0);
    }
}

/// Player-placed Divine Rally Banner / Edict attracting faithful citizens.
#[derive(Component, Debug, Clone)]
pub struct RallyBanner {
    pub position: Vec2,
    pub radius: f32,
    pub remaining_seconds: f32,
}

/// Resource holding the latest active Divine Rally Banner, if any.
#[derive(Resource, Debug, Clone, Default)]
pub struct ActiveEdict {
    pub position: Option<Vec2>,
    pub radius: f32,
    pub timer: f32,
}

/// Event-like live Chronicle feed rendered in the HUD.
#[derive(Resource, Debug, Clone)]
pub struct ChronicleLog {
    pub entries: Vec<String>,
    pub max_entries: usize,
}

impl Default for ChronicleLog {
    fn default() -> Self {
        Self {
            entries: vec![
                "Year 1: The Keep stands above the golden valley. Guide your flock.".to_string(),
            ],
            max_entries: 9,
        }
    }
}

impl ChronicleLog {
    pub fn push(&mut self, entry: impl Into<String>) {
        self.entries.push(entry.into());
        if self.entries.len() > self.max_entries {
            let overflow = self.entries.len() - self.max_entries;
            self.entries.drain(0..overflow);
        }
    }
}

/// Global world clock and generational counter.
#[derive(Resource, Debug, Clone)]
pub struct WorldChronology {
    pub year: f32,
    pub highest_generation: u32,
    pub day_phase: f32,
    pub births: u32,
    pub deaths: u32,
    pub last_miracle_year: f32,
}

impl Default for WorldChronology {
    fn default() -> Self {
        Self {
            year: 1.0,
            highest_generation: 1,
            day_phase: 0.22, // Warm golden morning
            births: 0,
            deaths: 0,
            last_miracle_year: 1.0,
        }
    }
}

/// Marker for the currently selected unit/building entity in the inspector.
#[derive(Resource, Debug, Clone, Default)]
pub struct SelectedEntity(pub Option<Entity>);

/// Marker for visual articulated limbs so simple walk/attack animations can swing them.
#[derive(Component, Debug, Clone, Copy)]
pub struct AnimatedLimb {
    pub side: f32,
    pub is_weapon: bool,
}

/// Advances world clock, ages citizens, erodes memories, and handles generational births & deaths.
pub fn advance_generations_system(
    time: Res<Time>,
    balance: Res<BalanceConfig>,
    mut chronology: ResMut<WorldChronology>,
    mut chronicle: ResMut<ChronicleLog>,
    mut query: Query<(Entity, &mut Unit, &mut CitizenMind, &mut MemoryBank)>,
    mut commands: Commands,
) {
    let dt = time.delta_secs();
    let delta_years = dt * balance.years_per_second;
    chronology.year += delta_years;
    chronology.day_phase = (chronology.day_phase + dt * 0.012) % 1.0;

    let mut population_count = 0usize;
    for (_, unit, _, _) in &query {
        if unit.faction != Faction::Enemy {
            population_count += 1;
        }
    }

    let silence_years = (chronology.year - chronology.last_miracle_year).max(0.0);
    let mut spawn_queue: Vec<(Vec3, CitizenTrait, f32, u32, MemoryBank, UnitKind)> = Vec::new();
    let mut dead_entities: Vec<(Entity, String)> = Vec::new();

    for (entity, unit, mut mind, mut memories) in &mut query {
        if unit.faction == Faction::Enemy {
            continue;
        }

        mind.age_years += delta_years;
        mind.hunger = (mind.hunger + dt * 0.7).clamp(0.0, 100.0);
        mind.purpose_need = (mind.purpose_need + dt * 0.45).clamp(0.0, 100.0);

        // Passive memory erosion accelerates slightly during long divine silence.
        let erosion_rate = if silence_years > 22.0 { 0.012 } else { 0.0045 };
        memories.erode_all(delta_years, erosion_rate);

        // Faith slowly drifts toward remembered miracle strength when no miracles occur.
        let avg_mem = memories.average_strength();
        if silence_years > 18.0 && avg_mem < 0.35 && !mind.is_prophet {
            mind.faith = (mind.faith - dt * 0.45).clamp(0.0, 100.0);
            mind.doubt = (mind.doubt + dt * 0.25).clamp(0.0, 100.0);
        }

        // Birth a new generation member when reaching generational maturity.
        if !mind.has_reproduced
            && mind.age_years >= balance.generation_years
            && population_count + spawn_queue.len() < balance.max_population
            && unit.faction == Faction::Loyalist
            && matches!(
                unit.kind,
                UnitKind::Villager | UnitKind::Knight | UnitKind::Archer
            )
        {
            mind.has_reproduced = true;
            let child_mem = MemoryBank::inherit_from(&memories, balance.memory_decay_factor);
            let child_faith =
                (mind.faith * 0.78 + child_mem.average_strength() * 22.0).clamp(15.0, 95.0);
            let mut rng = rand::rng();
            let traits = [
                CitizenTrait::Devout,
                CitizenTrait::Skeptical,
                CitizenTrait::Ambitious,
                CitizenTrait::Brave,
            ];
            let child_trait = if rng.random_bool(0.45) {
                mind.trait_kind
            } else {
                traits[rng.random_range(0..traits.len())]
            };
            let child_gen = mind.generation + 1;
            let child_kind = if rng.random_bool(0.55) {
                UnitKind::Villager
            } else {
                unit.kind
            };
            spawn_queue.push((
                Vec3::new(
                    rng.random_range(-6.0..6.0),
                    0.0,
                    rng.random_range(-6.0..6.0),
                ),
                child_trait,
                child_faith,
                child_gen,
                child_mem,
                child_kind,
            ));
        }

        // Natural death of elders.
        if mind.age_years >= balance.max_age_years {
            dead_entities.push((entity, format!("{} (Gen {})", unit.name, mind.generation)));
        }
    }

    for (entity, label) in dead_entities {
        commands.entity(entity).despawn();
        chronology.deaths += 1;
        chronicle.push(format!(
            "Yr {:.0}: Elder {} passed into legend.",
            chronology.year, label
        ));
    }

    for (offset, trait_kind, faith, generation, child_mem, kind) in spawn_queue {
        chronology.births += 1;
        if generation > chronology.highest_generation {
            chronology.highest_generation = generation;
            chronicle.push(format!(
                "Yr {:.0}: Generation {} rises — old miracles begin to fade.",
                chronology.year, generation
            ));
        }
        commands.spawn(PendingCitizenSpawn {
            offset,
            trait_kind,
            faith,
            generation,
            memories: child_mem,
            kind,
        });
    }
}

/// Deferred spawn marker resolved by the asset generator so `god_sim` stays decoupled from mesh handles.
#[derive(Component, Debug, Clone)]
pub struct PendingCitizenSpawn {
    pub offset: Vec3,
    pub trait_kind: CitizenTrait,
    pub faith: f32,
    pub generation: u32,
    pub memories: MemoryBank,
    pub kind: UnitKind,
}

/// Updates autonomous free-will intent and moves units smoothly across the terraced terrain.
pub fn autonomous_movement_system(
    time: Res<Time>,
    terrain: Res<TerrainMap>,
    mut edict: ResMut<ActiveEdict>,
    mut units: Query<(
        &mut Transform,
        &mut Unit,
        Option<&mut CitizenMind>,
        Option<&MemoryBank>,
    )>,
    mut banner_query: Query<(Entity, &mut RallyBanner, &mut Transform), Without<Unit>>,
    mut commands: Commands,
) {
    let dt = time.delta_secs();
    if edict.timer > 0.0 {
        edict.timer = (edict.timer - dt).max(0.0);
        if edict.timer <= 0.0 {
            edict.position = None;
        }
    }

    for (entity, mut banner, mut tf) in &mut banner_query {
        banner.remaining_seconds -= dt;
        tf.rotation = Quat::from_rotation_y((banner.remaining_seconds * 1.4).sin() * 0.08);
        if banner.remaining_seconds <= 0.0 {
            commands.entity(entity).despawn();
        }
    }

    let mut rng = rand::rng();

    for (mut tf, mut unit, mind_opt, mem_opt) in &mut units {
        if unit.slowed_timer > 0.0 {
            unit.slowed_timer = (unit.slowed_timer - dt).max(0.0);
        }

        // Autonomous decision-making for citizens with free will.
        if let Some(mut mind) = mind_opt {
            mind.wander_timer -= dt;
            let mem_strength = mem_opt.map_or(0.0, MemoryBank::average_strength);
            mind.obeys_current_edict = mind.evaluate_obedience(mem_strength);

            if unit.faction == Faction::Rebel {
                mind.intent = AgentIntent::Sabotage;
                if unit.move_target.is_none() || mind.wander_timer <= 0.0 {
                    mind.wander_timer = rng.random_range(3.0..6.0);
                    unit.move_target = Some(Vec2::new(
                        rng.random_range(-5.0..5.0),
                        rng.random_range(-5.0..5.0),
                    ));
                }
            } else if let Some(edict_pos) = edict.position
                && mind.obeys_current_edict
            {
                mind.intent = AgentIntent::FollowEdict;
                if mind.wander_timer <= 0.0 {
                    mind.wander_timer = rng.random_range(2.0..4.0);
                    let jitter =
                        Vec2::new(rng.random_range(-4.5..4.5), rng.random_range(-4.5..4.5));
                    let target = (edict_pos + jitter).clamp(
                        Vec2::splat(-WORLD_HALF_SIZE + 8.0),
                        Vec2::splat(WORLD_HALF_SIZE - 8.0),
                    );
                    unit.move_target = Some(target);
                }
            } else if mind.is_prophet {
                mind.intent = AgentIntent::Preach;
                if mind.wander_timer <= 0.0 {
                    mind.wander_timer = rng.random_range(3.0..5.0);
                    unit.move_target = Some(Vec2::new(
                        rng.random_range(-14.0..14.0),
                        rng.random_range(-14.0..14.0),
                    ));
                }
            } else if mind.wander_timer <= 0.0 {
                mind.wander_timer = rng.random_range(3.0..6.5);
                if unit.kind == UnitKind::Villager {
                    mind.intent = AgentIntent::GatherResource;
                    // Move around the inner plateau and outer farms/forest edge.
                    let angle = rng.random_range(0.0..std::f32::consts::TAU);
                    let radius = rng.random_range(8.0..PLATEAU_RADIUS + 8.0);
                    unit.move_target = Some(Vec2::new(angle.cos() * radius, angle.sin() * radius));
                } else {
                    mind.intent = if mind.obeys_current_edict {
                        AgentIntent::DefendHill
                    } else {
                        AgentIntent::Wander
                    };
                    let angle = rng.random_range(0.0..std::f32::consts::TAU);
                    let radius = rng.random_range(10.0..PLATEAU_RADIUS - 1.0);
                    unit.move_target = Some(Vec2::new(angle.cos() * radius, angle.sin() * radius));
                }
            }
        } else if unit.faction == Faction::Enemy && unit.move_target.is_none() {
            // Warlord units push up the hill toward the Keep at (0, 0).
            unit.move_target = Some(Vec2::ZERO);
        }

        // Move toward active waypoint or move target.
        let current_xz = Vec2::new(tf.translation.x, tf.translation.z);
        let target_opt = unit.path.first().copied().or(unit.move_target);
        if let Some(target_xz) = target_opt {
            let delta = target_xz - current_xz;
            let dist = delta.length();
            if dist > 0.75 {
                let tempest_slow = if unit.slowed_timer > 0.0 { 0.42 } else { 1.0 };
                let speed = slope_adjusted_speed(
                    unit.kind.move_speed(),
                    &terrain,
                    current_xz.x,
                    current_xz.y,
                    tempest_slow,
                );
                let step = delta / dist * (speed * dt).min(dist);
                let next_x = (tf.translation.x + step.x)
                    .clamp(-WORLD_HALF_SIZE + 5.0, WORLD_HALF_SIZE - 5.0);
                let next_z = (tf.translation.z + step.y)
                    .clamp(-WORLD_HALF_SIZE + 5.0, WORLD_HALF_SIZE - 5.0);
                let next_y = terrain.height_at(next_x, next_z);
                tf.translation = Vec3::new(next_x, next_y, next_z);

                let yaw = (-delta.x).atan2(-delta.y);
                tf.rotation = Quat::from_rotation_y(yaw);
                unit.anim_phase += dt * speed * 2.2;
            } else if !unit.path.is_empty() {
                unit.path.remove(0);
            } else {
                unit.move_target = None;
            }
        } else {
            tf.translation.y = terrain.height_at(tf.translation.x, tf.translation.z);
        }
    }
}

/// Simple procedural animation for articulated unit limbs.
pub fn animate_unit_limbs_system(
    units: Query<(&Unit, &Children)>,
    mut limbs: Query<(&AnimatedLimb, &mut Transform)>,
) {
    for (unit, children) in &units {
        let swing = (unit.anim_phase).sin() * 0.48;
        for child in children.iter() {
            if let Ok((limb, mut tf)) = limbs.get_mut(child) {
                let angle = if limb.is_weapon {
                    swing * 0.8 + (unit.attack_timer * 6.0).sin().max(0.0) * 0.35
                } else {
                    swing * limb.side
                };
                tf.rotation = Quat::from_rotation_x(angle);
            }
        }
    }
}
