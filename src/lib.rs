pub mod assets_gen;
pub mod config;
pub mod god_sim;
pub mod rts;
pub mod ui;
pub mod world;

use bevy::prelude::*;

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
