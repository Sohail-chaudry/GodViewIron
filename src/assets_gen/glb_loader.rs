use bevy::prelude::*;
use bevy::world_serialization::WorldAsset;
use std::collections::HashMap;
use std::path::Path;

/// Caches optional drop-in `.glb` scene overrides discovered under `assets/models/`.
/// When a file such as `assets/models/keep.glb` exists on disk, it is loaded and spawned
/// automatically instead of the procedural PBR mesh.
#[derive(Resource, Debug, Default)]
pub struct GlbOverrideCache {
    scenes: HashMap<String, Handle<WorldAsset>>,
}

const SUPPORTED_MODELS: &[&str] = &[
    "keep",
    "wall",
    "gatehouse",
    "watchtower",
    "house",
    "barracks",
    "archery_range",
    "farm",
    "shrine",
    "villager",
    "knight",
    "archer",
    "enemy_raider",
    "trebuchet",
    "tree",
    "stone_node",
    "gold_node",
    "berry_node",
];

impl GlbOverrideCache {
    /// Scans `assets/models/<name>.glb` and returns a handle if an override is loaded.
    #[must_use]
    pub fn get(&self, entity_name: &str) -> Option<Handle<WorldAsset>> {
        self.scenes.get(entity_name).cloned()
    }

    /// Returns the number of discovered `.glb` model overrides.
    #[must_use]
    pub fn count(&self) -> usize {
        self.scenes.len()
    }
}

/// Scans `assets/models/` at startup and preloads any present `.glb` override scenes.
pub fn scan_glb_overrides_system(mut commands: Commands, asset_server: Res<AssetServer>) {
    let mut cache = GlbOverrideCache::default();
    for &name in SUPPORTED_MODELS {
        let disk_path = format!("assets/models/{name}.glb");
        if Path::new(&disk_path).is_file() {
            let asset_path = format!("models/{name}.glb#Scene0");
            let handle: Handle<WorldAsset> = asset_server.load(asset_path);
            cache.scenes.insert(name.to_string(), handle);
            info!("Loaded GLB override: {disk_path}");
        }
    }
    commands.insert_resource(cache);
}
