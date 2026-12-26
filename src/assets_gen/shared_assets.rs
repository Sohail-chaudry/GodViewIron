use bevy::prelude::*;

/// Centralized pool of shared 3D meshes and PBR materials created once at startup.
/// Eliminates per-frame `meshes.add(...)` / `materials.add(...)` GPU memory leaks and
/// dramatically reduces draw overhead on integrated GPUs and Android devices.
#[derive(Resource, Clone)]
pub struct SharedAssets {
    // Shared unit/building meshes
    pub unit_body: Handle<Mesh>,
    pub unit_head: Handle<Mesh>,
    pub unit_leg: Handle<Mesh>,
    pub sword_mesh: Handle<Mesh>,
    pub shield_mesh: Handle<Mesh>,
    pub bow_mesh: Handle<Mesh>,
    pub treb_base: Handle<Mesh>,
    pub treb_post: Handle<Mesh>,
    pub treb_arm: Handle<Mesh>,
    pub treb_weight: Handle<Mesh>,
    pub tree_trunk: Handle<Mesh>,
    pub pine_lower: Handle<Mesh>,
    pub pine_upper: Handle<Mesh>,
    pub node_sphere: Handle<Mesh>,
    pub boulder_rock: Handle<Mesh>,

    // Shared projectile & particle meshes
    pub arrow_mesh: Handle<Mesh>,
    pub boulder_mesh: Handle<Mesh>,
    pub particle_sphere: Handle<Mesh>,
    pub golden_pillar: Handle<Mesh>,
    pub smite_pillar: Handle<Mesh>,
    pub tempest_ring: Handle<Mesh>,
    pub banner_pole: Handle<Mesh>,
    pub banner_flag: Handle<Mesh>,
    pub banner_ring: Handle<Mesh>,
    pub selection_ring: Handle<Mesh>,
    pub health_bar_bg: Handle<Mesh>,
    pub health_bar_fg: Handle<Mesh>,

    // Shared building PBR materials
    pub stone: Handle<StandardMaterial>,
    pub dark_stone: Handle<StandardMaterial>,
    pub moss_stone: Handle<StandardMaterial>,
    pub timber: Handle<StandardMaterial>,
    pub plaster: Handle<StandardMaterial>,
    pub thatch: Handle<StandardMaterial>,
    pub slate_roof: Handle<StandardMaterial>,
    pub gold_banner: Handle<StandardMaterial>,
    pub royal_blue: Handle<StandardMaterial>,
    pub warm_window: Handle<StandardMaterial>,
    pub soil: Handle<StandardMaterial>,
    pub wheat: Handle<StandardMaterial>,

    // Shared unit PBR materials
    pub tunic_villager: Handle<StandardMaterial>,
    pub tunic_knight: Handle<StandardMaterial>,
    pub tunic_archer: Handle<StandardMaterial>,
    pub tunic_treb: Handle<StandardMaterial>,
    pub tunic_rebel: Handle<StandardMaterial>,
    pub tunic_enemy: Handle<StandardMaterial>,
    pub steel: Handle<StandardMaterial>,
    pub skin: Handle<StandardMaterial>,
    pub trunk_mat: Handle<StandardMaterial>,
    pub foliage_dark: Handle<StandardMaterial>,
    pub foliage_mid: Handle<StandardMaterial>,
    pub gold_ore: Handle<StandardMaterial>,
    pub berry_mat: Handle<StandardMaterial>,

    // Shared VFX & UI indicator materials
    pub arrow_mat: Handle<StandardMaterial>,
    pub boulder_mat: Handle<StandardMaterial>,
    pub fire_mat: Handle<StandardMaterial>,
    pub smoke_mat: Handle<StandardMaterial>,
    pub whisper_mat: Handle<StandardMaterial>,
    pub golden_beam_mat: Handle<StandardMaterial>,
    pub smite_mat: Handle<StandardMaterial>,
    pub tempest_mat: Handle<StandardMaterial>,
    pub banner_pole_mat: Handle<StandardMaterial>,
    pub banner_flag_mat: Handle<StandardMaterial>,
    pub selection_ring_mat: Handle<StandardMaterial>,
    pub health_bg_mat: Handle<StandardMaterial>,
    pub health_loyal_mat: Handle<StandardMaterial>,
    pub health_enemy_mat: Handle<StandardMaterial>,
}

/// Initializes the shared mesh and material cache during `Startup`.
pub fn init_shared_assets(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let assets = SharedAssets {
        unit_body: meshes.add(Cylinder::new(0.32, 0.96)),
        unit_head: meshes.add(Sphere::new(0.24).mesh().uv(8, 6)),
        unit_leg: meshes.add(Cuboid::new(0.18, 0.56, 0.18)),
        sword_mesh: meshes.add(Cuboid::new(0.08, 1.15, 0.12)),
        shield_mesh: meshes.add(Cuboid::new(0.56, 0.74, 0.10)),
        bow_mesh: meshes.add(Torus::new(0.30, 0.36)),
        treb_base: meshes.add(Cuboid::new(2.8, 0.45, 4.6)),
        treb_post: meshes.add(Cuboid::new(0.32, 3.6, 0.36)),
        treb_arm: meshes.add(Cuboid::new(0.28, 0.32, 5.4)),
        treb_weight: meshes.add(Cuboid::new(1.1, 1.0, 1.1)),
        tree_trunk: meshes.add(Cylinder::new(0.26, 2.8)),
        pine_lower: meshes.add(Cone::new(1.85, 3.6)),
        pine_upper: meshes.add(Cone::new(1.25, 2.8)),
        node_sphere: meshes.add(Sphere::new(1.25).mesh().uv(8, 6)),
        boulder_rock: meshes.add(Sphere::new(0.95).mesh().uv(7, 5)),

        arrow_mesh: meshes.add(Cuboid::new(0.09, 0.09, 1.05)),
        boulder_mesh: meshes.add(Sphere::new(0.58).mesh().uv(7, 5)),
        particle_sphere: meshes.add(Sphere::new(0.38).mesh().uv(6, 5)),
        golden_pillar: meshes.add(Cylinder::new(2.8, 36.0)),
        smite_pillar: meshes.add(Cylinder::new(3.2, 40.0)),
        tempest_ring: meshes.add(Torus::new(13.5, 16.0)),
        banner_pole: meshes.add(Cylinder::new(0.11, 5.2)),
        banner_flag: meshes.add(Cuboid::new(0.14, 1.5, 2.1)),
        banner_ring: meshes.add(Torus::new(3.4, 3.75)),
        selection_ring: meshes.add(Torus::new(1.25, 1.5)),
        health_bar_bg: meshes.add(Cuboid::new(1.9, 0.22, 0.10)),
        health_bar_fg: meshes.add(Cuboid::new(1.82, 0.16, 0.12)),

        stone: materials.add(StandardMaterial {
            base_color: Color::srgb(0.68, 0.64, 0.56),
            perceptual_roughness: 0.86,
            ..default()
        }),
        dark_stone: materials.add(StandardMaterial {
            base_color: Color::srgb(0.42, 0.40, 0.36),
            perceptual_roughness: 0.92,
            ..default()
        }),
        moss_stone: materials.add(StandardMaterial {
            base_color: Color::srgb(0.46, 0.49, 0.41),
            perceptual_roughness: 0.94,
            ..default()
        }),
        timber: materials.add(StandardMaterial {
            base_color: Color::srgb(0.38, 0.24, 0.13),
            perceptual_roughness: 0.85,
            ..default()
        }),
        plaster: materials.add(StandardMaterial {
            base_color: Color::srgb(0.88, 0.81, 0.68),
            perceptual_roughness: 0.84,
            ..default()
        }),
        thatch: materials.add(StandardMaterial {
            base_color: Color::srgb(0.72, 0.56, 0.26),
            perceptual_roughness: 0.92,
            ..default()
        }),
        slate_roof: materials.add(StandardMaterial {
            base_color: Color::srgb(0.20, 0.30, 0.44),
            perceptual_roughness: 0.55,
            metallic: 0.12,
            ..default()
        }),
        gold_banner: materials.add(StandardMaterial {
            base_color: Color::srgb(0.95, 0.74, 0.18),
            metallic: 0.48,
            perceptual_roughness: 0.38,
            ..default()
        }),
        royal_blue: materials.add(StandardMaterial {
            base_color: Color::srgb(0.14, 0.34, 0.72),
            perceptual_roughness: 0.68,
            ..default()
        }),
        warm_window: materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.82, 0.36),
            emissive: LinearRgba::rgb(3.2, 1.9, 0.5),
            unlit: true,
            ..default()
        }),
        soil: materials.add(StandardMaterial {
            base_color: Color::srgb(0.34, 0.24, 0.13),
            perceptual_roughness: 0.96,
            ..default()
        }),
        wheat: materials.add(StandardMaterial {
            base_color: Color::srgb(0.88, 0.74, 0.22),
            perceptual_roughness: 0.88,
            ..default()
        }),

        tunic_villager: materials.add(StandardMaterial {
            base_color: Color::srgb(0.42, 0.58, 0.32),
            perceptual_roughness: 0.72,
            ..default()
        }),
        tunic_knight: materials.add(StandardMaterial {
            base_color: Color::srgb(0.16, 0.36, 0.76),
            perceptual_roughness: 0.62,
            ..default()
        }),
        tunic_archer: materials.add(StandardMaterial {
            base_color: Color::srgb(0.18, 0.52, 0.38),
            perceptual_roughness: 0.72,
            ..default()
        }),
        tunic_treb: materials.add(StandardMaterial {
            base_color: Color::srgb(0.46, 0.30, 0.15),
            perceptual_roughness: 0.85,
            ..default()
        }),
        tunic_rebel: materials.add(StandardMaterial {
            base_color: Color::srgb(0.62, 0.16, 0.82),
            emissive: LinearRgba::rgb(0.35, 0.05, 0.55),
            perceptual_roughness: 0.62,
            ..default()
        }),
        tunic_enemy: materials.add(StandardMaterial {
            base_color: Color::srgb(0.72, 0.14, 0.14),
            perceptual_roughness: 0.68,
            ..default()
        }),
        steel: materials.add(StandardMaterial {
            base_color: Color::srgb(0.78, 0.80, 0.84),
            metallic: 0.85,
            perceptual_roughness: 0.24,
            ..default()
        }),
        skin: materials.add(StandardMaterial {
            base_color: Color::srgb(0.88, 0.74, 0.58),
            perceptual_roughness: 0.78,
            ..default()
        }),
        trunk_mat: materials.add(StandardMaterial {
            base_color: Color::srgb(0.32, 0.20, 0.11),
            perceptual_roughness: 0.92,
            ..default()
        }),
        foliage_dark: materials.add(StandardMaterial {
            base_color: Color::srgb(0.12, 0.30, 0.14),
            perceptual_roughness: 0.88,
            ..default()
        }),
        foliage_mid: materials.add(StandardMaterial {
            base_color: Color::srgb(0.18, 0.38, 0.17),
            perceptual_roughness: 0.86,
            ..default()
        }),
        gold_ore: materials.add(StandardMaterial {
            base_color: Color::srgb(0.96, 0.76, 0.18),
            metallic: 0.88,
            perceptual_roughness: 0.25,
            ..default()
        }),
        berry_mat: materials.add(StandardMaterial {
            base_color: Color::srgb(0.82, 0.16, 0.22),
            perceptual_roughness: 0.62,
            ..default()
        }),

        arrow_mat: materials.add(StandardMaterial {
            base_color: Color::srgb(0.94, 0.88, 0.66),
            unlit: true,
            ..default()
        }),
        boulder_mat: materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.45, 0.10),
            emissive: LinearRgba::rgb(6.5, 2.2, 0.25),
            unlit: true,
            ..default()
        }),
        fire_mat: materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.48, 0.10),
            emissive: LinearRgba::rgb(5.8, 1.9, 0.3),
            unlit: true,
            ..default()
        }),
        smoke_mat: materials.add(StandardMaterial {
            base_color: Color::srgba(0.18, 0.16, 0.15, 0.68),
            alpha_mode: AlphaMode::Blend,
            ..default()
        }),
        whisper_mat: materials.add(StandardMaterial {
            base_color: Color::srgba(0.62, 0.16, 0.90, 0.82),
            emissive: LinearRgba::rgb(2.4, 0.45, 3.8),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        }),
        golden_beam_mat: materials.add(StandardMaterial {
            base_color: Color::srgba(1.0, 0.88, 0.38, 0.42),
            emissive: LinearRgba::rgb(4.6, 3.6, 1.1),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        }),
        smite_mat: materials.add(StandardMaterial {
            base_color: Color::srgba(1.0, 0.42, 0.08, 0.72),
            emissive: LinearRgba::rgb(7.5, 2.4, 0.4),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        }),
        tempest_mat: materials.add(StandardMaterial {
            base_color: Color::srgba(0.64, 0.78, 0.94, 0.38),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            ..default()
        }),
        banner_pole_mat: materials.add(StandardMaterial {
            base_color: Color::srgb(0.96, 0.78, 0.28),
            metallic: 0.65,
            emissive: LinearRgba::rgb(0.85, 0.62, 0.16),
            ..default()
        }),
        banner_flag_mat: materials.add(StandardMaterial {
            base_color: Color::srgb(0.18, 0.46, 0.96),
            emissive: LinearRgba::rgb(0.32, 0.65, 1.6),
            ..default()
        }),
        selection_ring_mat: materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.86, 0.26),
            emissive: LinearRgba::rgb(2.2, 1.8, 0.35),
            unlit: true,
            ..default()
        }),
        health_bg_mat: materials.add(StandardMaterial {
            base_color: Color::srgb(0.12, 0.10, 0.10),
            unlit: true,
            ..default()
        }),
        health_loyal_mat: materials.add(StandardMaterial {
            base_color: Color::srgb(0.22, 0.86, 0.34),
            unlit: true,
            ..default()
        }),
        health_enemy_mat: materials.add(StandardMaterial {
            base_color: Color::srgb(0.92, 0.22, 0.18),
            unlit: true,
            ..default()
        }),
    };

    commands.insert_resource(assets);
}
