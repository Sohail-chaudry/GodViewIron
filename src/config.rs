use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

use bevy::prelude::Resource;

/// Top-level game balance configuration loaded from `config/balance.ron` with sensible defaults.
#[derive(Debug, Clone, Resource, Serialize, Deserialize)]
pub struct BalanceConfig {
    pub starting_food: i32,
    pub starting_wood: i32,
    pub starting_stone: i32,
    pub starting_gold: i32,
    pub starting_faith: i32,
    pub max_faith: i32,
    pub max_population: usize,
    pub generation_years: f32,
    pub max_age_years: f32,
    pub years_per_second: f32,
    pub memory_decay_factor: f32,
    pub whisperer_base_interval: f32,
    pub wave_base_interval: f32,
    pub wave_min_interval: f32,
    pub waves_to_win: u32,
    pub blessing_cost: f32,
    pub blessing_cooldown: f32,
    pub smite_cost: f32,
    pub smite_cooldown: f32,
    pub prophet_cost: f32,
    pub prophet_cooldown: f32,
    pub tempest_cost: f32,
    pub tempest_cooldown: f32,
}

impl Default for BalanceConfig {
    fn default() -> Self {
        Self {
            starting_food: 220,
            starting_wood: 200,
            starting_stone: 140,
            starting_gold: 100,
            starting_faith: 65,
            max_faith: 100,
            max_population: 48,
            generation_years: 28.0,
            max_age_years: 74.0,
            years_per_second: 0.45,
            memory_decay_factor: 0.58,
            whisperer_base_interval: 7.5,
            wave_base_interval: 42.0,
            wave_min_interval: 22.0,
            waves_to_win: 6,
            blessing_cost: 20.0,
            blessing_cooldown: 16.0,
            smite_cost: 30.0,
            smite_cooldown: 18.0,
            prophet_cost: 35.0,
            prophet_cooldown: 28.0,
            tempest_cost: 25.0,
            tempest_cooldown: 22.0,
        }
    }
}

impl BalanceConfig {
    /// Loads balance parameters from a RON file, falling back to [`Self::default`] on error.
    #[must_use]
    pub fn load_or_default(path: impl AsRef<Path>) -> Self {
        let Ok(raw) = fs::read_to_string(path) else {
            return Self::default();
        };
        ron::from_str::<Self>(&raw).unwrap_or_default()
    }
}
