use bevy::prelude::*;
use serde::{Deserialize, Serialize};

/// Clarity tier of a generational miracle memory.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MemoryTier {
    /// First-hand witness (85% - 100%).
    Vivid,
    /// Passed to immediate children (50% - 84%).
    OralTradition,
    /// Grandchildren recounting tales (25% - 49%).
    Legend,
    /// Distant rumor (5% - 24%).
    Myth,
    /// Nearly erased from collective consciousness (< 5%).
    Forgotten,
}

impl MemoryTier {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Vivid => "Vivid Witness",
            Self::OralTradition => "Oral Tradition",
            Self::Legend => "Legend",
            Self::Myth => "Fading Myth",
            Self::Forgotten => "Forgotten",
        }
    }
}

/// A remembered divine event carried by a citizen across generations.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MiracleMemory {
    pub title: String,
    /// Normalized strength in `[0.0, 1.0]`.
    pub strength: f32,
    /// Number of generational hand-offs since the miracle occurred (`0` = eyewitness).
    pub generation_distance: u32,
}

impl MiracleMemory {
    #[must_use]
    pub fn witness(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            strength: 1.0,
            generation_distance: 0,
        }
    }

    #[must_use]
    pub fn tier(&self) -> MemoryTier {
        match self.strength {
            s if s >= 0.85 => MemoryTier::Vivid,
            s if s >= 0.50 => MemoryTier::OralTradition,
            s if s >= 0.25 => MemoryTier::Legend,
            s if s >= 0.05 => MemoryTier::Myth,
            _ => MemoryTier::Forgotten,
        }
    }

    /// Passes this memory down to the next generation, multiplying strength by `decay_factor`.
    #[must_use]
    pub fn inherit(&self, decay_factor: f32) -> Self {
        let clamped_factor = decay_factor.clamp(0.1, 0.99);
        Self {
            title: self.title.clone(),
            strength: (self.strength * clamped_factor).clamp(0.0, 1.0),
            generation_distance: self.generation_distance.saturating_add(1),
        }
    }

    /// Restores memory clarity (e.g., via a Prophet's Vision aura).
    pub fn revive(&mut self, amount: f32) {
        self.strength = (self.strength + amount.max(0.0)).clamp(0.0, 1.0);
    }

    /// Applies gradual passive forgetting over time (in years).
    pub fn erode(&mut self, delta_years: f32, rate_per_year: f32) {
        let loss = (delta_years.max(0.0) * rate_per_year.max(0.0)).clamp(0.0, 1.0);
        self.strength = (self.strength - loss).max(0.0);
    }
}

/// Component storing the strongest miracle memories carried by an individual citizen.
#[derive(Component, Debug, Clone, Default)]
pub struct MemoryBank {
    pub memories: Vec<MiracleMemory>,
}

impl MemoryBank {
    /// Records a newly witnessed miracle, keeping up to the 4 strongest memories.
    pub fn record_witness(&mut self, title: impl Into<String>) {
        let title_str = title.into();
        if let Some(existing) = self.memories.iter_mut().find(|m| m.title == title_str) {
            existing.strength = 1.0;
            existing.generation_distance = 0;
            return;
        }
        self.memories.push(MiracleMemory::witness(title_str));
        self.trim_weakest();
    }

    /// Builds an inherited memory bank for a newborn child from a parent's memories.
    #[must_use]
    pub fn inherit_from(parent: &Self, decay_factor: f32) -> Self {
        let memories = parent
            .memories
            .iter()
            .map(|m| m.inherit(decay_factor))
            .filter(|m| m.strength >= 0.04)
            .collect();
        Self { memories }
    }

    /// Returns the average memory strength across all remembered miracles, or `0.0` if empty.
    #[must_use]
    pub fn average_strength(&self) -> f32 {
        if self.memories.is_empty() {
            return 0.0;
        }
        self.memories.iter().map(|m| m.strength).sum::<f32>() / (self.memories.len() as f32)
    }

    /// Returns the strongest memory currently carried by this citizen.
    #[must_use]
    pub fn strongest(&self) -> Option<&MiracleMemory> {
        self.memories
            .iter()
            .max_by(|a, b| a.strength.total_cmp(&b.strength))
    }

    /// Applies gentle time-based forgetting and prunes erased stories.
    pub fn erode_all(&mut self, delta_years: f32, rate_per_year: f32) {
        for mem in &mut self.memories {
            mem.erode(delta_years, rate_per_year);
        }
        self.memories.retain(|m| m.strength >= 0.04);
    }

    /// Boosts all memories in this bank (used by Prophets).
    pub fn revive_all(&mut self, amount: f32) {
        for mem in &mut self.memories {
            mem.revive(amount);
        }
    }

    fn trim_weakest(&mut self) {
        const MAX_MEMORIES: usize = 4;
        if self.memories.len() > MAX_MEMORIES {
            self.memories
                .sort_by(|a, b| b.strength.total_cmp(&a.strength));
            self.memories.truncate(MAX_MEMORIES);
        }
    }
}

/// Computes the generational memory decay chain across `generations` hand-offs.
#[must_use]
pub fn decay_over_generations(initial_strength: f32, decay_factor: f32, generations: u32) -> f32 {
    (initial_strength * decay_factor.clamp(0.1, 0.99).powi(generations as i32)).clamp(0.0, 1.0)
}
