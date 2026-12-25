use bevy::prelude::*;
use noise::{NoiseFn, Perlin};

/// World dimensions in meters (centered at X=0, Z=0).
pub const WORLD_HALF_SIZE: f32 = 96.0;
pub const WORLD_SIZE: f32 = WORLD_HALF_SIZE * 2.0;
/// Mesh grid resolution along each axis.
pub const TERRAIN_SUBDIVISIONS: usize = 96;
/// Radius of the fortified hilltop plateau where the Keep sits.
pub const PLATEAU_RADIUS: f32 = 22.0;
/// Elevation of the fortified hilltop plateau.
pub const PLATEAU_HEIGHT: f32 = 12.5;
/// Elevation of the valley floor / river level.
pub const WATER_LEVEL: f32 = 0.65;

/// Deterministic terraced medieval hill-valley heightmap and terrain query service.
#[derive(Debug, Clone, Resource)]
pub struct TerrainMap {
    seed: u32,
    perlin: Perlin,
}

impl Default for TerrainMap {
    fn default() -> Self {
        Self::new(1347)
    }
}

impl TerrainMap {
    #[must_use]
    pub fn new(seed: u32) -> Self {
        Self {
            seed,
            perlin: Perlin::new(seed),
        }
    }

    #[must_use]
    pub const fn seed(&self) -> u32 {
        self.seed
    }

    /// Returns the terrain height in meters at world coordinates `(x, z)`.
    #[must_use]
    pub fn height_at(&self, x: f32, z: f32) -> f32 {
        let dist = (x * x + z * z).sqrt();

        // Central fortified hilltop with subtle terraced steps for an AoE4 silhouette.
        let hill_t = smoothstep(PLATEAU_RADIUS + 34.0, PLATEAU_RADIUS - 2.0, dist);
        let terrace_raw = hill_t * 3.0;
        let terrace_idx = terrace_raw.floor();
        let terrace_frac = terrace_raw - terrace_idx;
        let terrace_smooth = (terrace_idx + smoothstep(0.18, 0.82, terrace_frac)) / 3.0;
        let mut h = terrace_smooth * PLATEAU_HEIGHT;

        // Outer valley rim ridges so the horizon feels enclosed.
        let rim = smoothstep(WORLD_HALF_SIZE - 26.0, WORLD_HALF_SIZE + 4.0, dist);
        h += rim * 16.0;

        // Winding approach road ramp from the south valley up to the southern gatehouse.
        let road_z = z.clamp(0.0, WORLD_HALF_SIZE);
        let road_center_x = (road_z * 0.085).sin() * 9.0;
        let road_dist = (x - road_center_x).abs();
        if z > 10.0 && z < 72.0 {
            let road_blend = smoothstep(6.5, 2.2, road_dist);
            let ramp_t = smoothstep(58.0, PLATEAU_RADIUS - 1.0, z);
            let road_h = 1.6 + ramp_t * (PLATEAU_HEIGHT - 1.6);
            h = lerp(h, road_h, road_blend * 0.92);
        }

        // Gentle secondary western chokepoint road.
        if x < -10.0 && x > -72.0 {
            let west_center_z = (x * 0.09).sin() * 7.5;
            let west_dist = (z - west_center_z).abs();
            let west_blend = smoothstep(5.5, 2.0, west_dist);
            let west_t = smoothstep(56.0, PLATEAU_RADIUS - 1.0, -x);
            let west_h = 1.8 + west_t * (PLATEAU_HEIGHT - 1.8);
            h = lerp(h, west_h, west_blend * 0.88);
        }

        // Winding river channel cutting across the southern/eastern valley.
        let river_z = self.river_center_z(x);
        let river_dist = (z - river_z).abs();
        let river_carve = smoothstep(7.2, 2.4, river_dist);
        let ford_mask = 1.0 - smoothstep(7.0, 2.0, (x - road_center_x).abs());
        h -= river_carve * 2.15 * ford_mask;

        // Natural multi-octave noise, suppressed on the flat hilltop plateau.
        let plateau_flat = 1.0 - smoothstep(PLATEAU_RADIUS + 4.0, PLATEAU_RADIUS - 3.0, dist);
        let n1 = self
            .perlin
            .get([f64::from(x) * 0.032, f64::from(z) * 0.032]) as f32;
        let n2 = self
            .perlin
            .get([f64::from(x) * 0.085 + 17.3, f64::from(z) * 0.085 - 9.1]) as f32;
        let detail = (n1 * 2.4 + n2 * 0.85) * plateau_flat;
        h += detail;

        h.max(-0.8)
    }

    /// Approximate river centerline Z coordinate for a given X.
    #[must_use]
    pub fn river_center_z(&self, x: f32) -> f32 {
        44.0 + (x * 0.065).sin() * 8.0 + (x * 0.021).cos() * 4.0
    }

    /// Returns true if `(x, z)` lies inside the river channel (excluding the stone ford crossing).
    #[must_use]
    pub fn is_water(&self, x: f32, z: f32) -> bool {
        let road_center_x = (z.clamp(0.0, WORLD_HALF_SIZE) * 0.085).sin() * 9.0;
        let on_ford = (x - road_center_x).abs() < 4.5 && z > 34.0 && z < 56.0;
        !on_ford && self.height_at(x, z) < WATER_LEVEL
    }

    /// Returns true if `(x, z)` lies on the main winding approach roads.
    #[must_use]
    pub fn is_road(&self, x: f32, z: f32) -> bool {
        let road_center_x = (z.clamp(0.0, WORLD_HALF_SIZE) * 0.085).sin() * 9.0;
        let south_road = z > 12.0 && z < 76.0 && (x - road_center_x).abs() < 4.2;
        let west_center_z = (x * 0.09).sin() * 7.5;
        let west_road = x < -12.0 && x > -76.0 && (z - west_center_z).abs() < 3.6;
        south_road || west_road
    }

    /// Estimates the surface normal using central finite differences.
    #[must_use]
    pub fn normal_at(&self, x: f32, z: f32) -> Vec3 {
        let eps = 0.75;
        let hl = self.height_at(x - eps, z);
        let hr = self.height_at(x + eps, z);
        let hd = self.height_at(x, z - eps);
        let hu = self.height_at(x, z + eps);
        Vec3::new(hl - hr, 2.0 * eps, hd - hu).normalize_or_zero()
    }

    /// Returns the terrain slope in `[0.0, 1.0]` where `0.0` is flat and `1.0` is vertical.
    #[must_use]
    pub fn slope_at(&self, x: f32, z: f32) -> f32 {
        let normal = self.normal_at(x, z);
        (1.0 - normal.y.clamp(0.0, 1.0)).clamp(0.0, 1.0)
    }

    /// Determines whether a unit can walk across `(x, z)`.
    #[must_use]
    pub fn is_walkable(&self, x: f32, z: f32) -> bool {
        if x.abs() > WORLD_HALF_SIZE - 4.0 || z.abs() > WORLD_HALF_SIZE - 4.0 {
            return false;
        }
        if self.is_water(x, z) {
            return false;
        }
        self.slope_at(x, z) < 0.48
    }

    /// Returns a vertex color RGBA array blending grass, road cobbles, cliff rock, plateau turf, and riverbed sand.
    #[must_use]
    pub fn color_at(&self, x: f32, z: f32) -> [f32; 4] {
        let h = self.height_at(x, z);
        let slope = self.slope_at(x, z);
        let dist = (x * x + z * z).sqrt();

        // Base meadow green with subtle patch variation.
        let patch =
            (self.perlin.get([f64::from(x) * 0.11, f64::from(z) * 0.11]) as f32) * 0.5 + 0.5;
        let meadow = lerp_rgb([0.24, 0.36, 0.15], [0.33, 0.43, 0.19], patch);
        let plateau_grass = lerp_rgb([0.34, 0.42, 0.21], [0.43, 0.46, 0.24], patch);
        let rock = lerp_rgb([0.36, 0.34, 0.31], [0.48, 0.45, 0.40], patch);
        let dirt_road = lerp_rgb([0.52, 0.44, 0.32], [0.58, 0.50, 0.37], patch);
        let sand = [0.56, 0.50, 0.35];

        let mut col = lerp_rgb(
            meadow,
            plateau_grass,
            smoothstep(PLATEAU_RADIUS + 8.0, PLATEAU_RADIUS, dist),
        );

        if h < WATER_LEVEL + 0.85 {
            col = lerp_rgb(
                sand,
                col,
                smoothstep(WATER_LEVEL - 0.1, WATER_LEVEL + 0.85, h),
            );
        }

        if self.is_road(x, z) {
            col = lerp_rgb(col, dirt_road, 0.82);
        }

        // Cobblestone courtyard around the Keep.
        if dist < 11.5 {
            col = lerp_rgb(col, [0.54, 0.52, 0.47], smoothstep(11.5, 7.5, dist) * 0.72);
        }

        // Steep terrace cliffs show exposed limestone/slate.
        let rock_t = smoothstep(0.11, 0.30, slope);
        col = lerp_rgb(col, rock, rock_t);

        // Snow/pale stone dusting on outer mountain rim.
        if h > 19.5 {
            col = lerp_rgb(col, [0.68, 0.68, 0.64], smoothstep(19.5, 26.5, h) * 0.65);
        }

        [col[0], col[1], col[2], 1.0]
    }
}

/// Builds the vertex-colored Bevy [`Mesh`] for the terraced hill valley.
#[must_use]
pub fn build_terrain_mesh(terrain: &TerrainMap) -> Mesh {
    use bevy::asset::RenderAssetUsages;
    use bevy::mesh::{Indices, PrimitiveTopology};

    let n = TERRAIN_SUBDIVISIONS;
    let verts_per_side = n + 1;
    let mut positions = Vec::with_capacity(verts_per_side * verts_per_side);
    let mut normals = Vec::with_capacity(verts_per_side * verts_per_side);
    let mut uvs = Vec::with_capacity(verts_per_side * verts_per_side);
    let mut colors = Vec::with_capacity(verts_per_side * verts_per_side);
    let mut indices = Vec::with_capacity(n * n * 6);

    let step = WORLD_SIZE / (n as f32);
    for gz in 0..=n {
        let z = -WORLD_HALF_SIZE + (gz as f32) * step;
        for gx in 0..=n {
            let x = -WORLD_HALF_SIZE + (gx as f32) * step;
            let y = terrain.height_at(x, z);
            positions.push([x, y, z]);
            let norm = terrain.normal_at(x, z);
            normals.push([norm.x, norm.y, norm.z]);
            uvs.push([gx as f32 / n as f32, gz as f32 / n as f32]);
            colors.push(terrain.color_at(x, z));
        }
    }

    for gz in 0..n {
        for gx in 0..n {
            let i0 = (gz * verts_per_side + gx) as u32;
            let i1 = i0 + 1;
            let i2 = i0 + verts_per_side as u32;
            let i3 = i2 + 1;
            indices.extend_from_slice(&[i0, i2, i1, i1, i2, i3]);
        }
    }

    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
    .with_inserted_indices(Indices::U32(indices))
}

/// Marker component for the terrain mesh entity.
#[derive(Component)]
pub struct TerrainEntity;

/// Marker component for the river water plane entity.
#[derive(Component)]
pub struct WaterPlane;

/// Spawns the terraced hill terrain and river plane.
pub fn spawn_terrain(
    mut commands: Commands,
    terrain: Res<TerrainMap>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let terrain_mesh = meshes.add(build_terrain_mesh(&terrain));
    let terrain_mat = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        perceptual_roughness: 0.92,
        metallic: 0.0,
        ..default()
    });

    commands.spawn((
        Name::new("TerracedHillTerrain"),
        TerrainEntity,
        Mesh3d(terrain_mesh),
        MeshMaterial3d(terrain_mat),
        Transform::default(),
    ));

    // Translucent river plane sitting at WATER_LEVEL.
    let water_mesh = meshes.add(Plane3d::default().mesh().size(WORLD_SIZE, 28.0));
    let water_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(0.14, 0.34, 0.44, 0.78),
        perceptual_roughness: 0.12,
        metallic: 0.18,
        alpha_mode: AlphaMode::Blend,
        ..default()
    });
    commands.spawn((
        Name::new("ValleyRiver"),
        WaterPlane,
        Mesh3d(water_mesh),
        MeshMaterial3d(water_mat),
        Transform::from_xyz(0.0, WATER_LEVEL, 44.0),
    ));

    // Stone ford bridge slabs crossing the river on the southern approach.
    let stone_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.55, 0.52, 0.47),
        perceptual_roughness: 0.86,
        ..default()
    });
    for i in 0..5 {
        let z = 39.0 + i as f32 * 2.5;
        let x = (z * 0.085).sin() * 9.0;
        let y = terrain.height_at(x, z) - 0.1;
        commands.spawn((
            Name::new("StoneFordSlab"),
            Mesh3d(meshes.add(Cuboid::new(6.8, 0.45, 2.3))),
            MeshMaterial3d(stone_mat.clone()),
            Transform::from_xyz(x, y, z),
        ));
    }
}

#[inline]
fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

#[inline]
fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

#[inline]
fn lerp_rgb(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [
        lerp(a[0], b[0], t),
        lerp(a[1], b[1], t),
        lerp(a[2], b[2], t),
    ]
}
