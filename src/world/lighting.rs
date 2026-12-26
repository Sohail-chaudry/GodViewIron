use bevy::light::{DirectionalLightShadowMap, GlobalAmbientLight};
use bevy::prelude::*;

use crate::god_sim::agent::WorldChronology;
use crate::world::terrain::PLATEAU_HEIGHT;

/// Marker component for the primary golden-hour sun directional light.
#[derive(Component)]
pub struct SunLight;

/// Spawns warm golden-hour sunlight, cool sky ambient fill, torch accents, and tuned shadows.
pub fn spawn_lighting(mut commands: Commands) {
    // 1024px shadow map stays crisp while running smoothly on integrated GPUs & Android.
    commands.insert_resource(DirectionalLightShadowMap { size: 1024 });
    commands.insert_resource(GlobalAmbientLight {
        // Cool sky-blue ambient fill creates warm/cool AoE4-style contrast against golden sunlight.
        color: Color::srgb(0.68, 0.78, 0.94),
        brightness: 380.0,
        ..default()
    });
    commands.insert_resource(ClearColor(Color::srgb(0.58, 0.72, 0.86)));

    commands.spawn((
        Name::new("GoldenHourSun"),
        SunLight,
        DirectionalLight {
            color: Color::srgb(1.0, 0.90, 0.68),
            illuminance: 24_000.0,
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_xyz(58.0, 52.0, 38.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    // Warm torchlight accents flanking the Keep courtyard, Gatehouse, and Shrine.
    let torch_positions = [
        Vec3::new(-4.8, PLATEAU_HEIGHT + 4.0, 5.2),
        Vec3::new(4.8, PLATEAU_HEIGHT + 4.0, 5.2),
        Vec3::new(0.0, PLATEAU_HEIGHT + 3.2, 19.2),
        Vec3::new(8.5, PLATEAU_HEIGHT + 2.8, -4.5),
    ];
    for pos in torch_positions {
        commands.spawn((
            PointLight {
                color: Color::srgb(1.0, 0.68, 0.28),
                intensity: 180_000.0,
                range: 18.0,
                shadow_maps_enabled: false,
                ..default()
            },
            Transform::from_translation(pos),
        ));
    }
}

/// Subtle golden-hour day/night cycle tied to [`WorldChronology::day_phase`].
pub fn update_day_night_cycle(
    chronology: Res<WorldChronology>,
    mut clear_color: ResMut<ClearColor>,
    mut ambient: ResMut<GlobalAmbientLight>,
    mut sun_query: Query<(&mut Transform, &mut DirectionalLight), With<SunLight>>,
) {
    let angle = chronology.day_phase * std::f32::consts::TAU;
    let elevation = (angle.sin() * 0.36 + 0.56).clamp(0.22, 0.92);
    let sun_pos = Vec3::new(
        angle.cos() * 75.0,
        elevation * 78.0,
        (angle * 0.7).sin() * 52.0,
    );

    let warmth = 1.0 - ((elevation - 0.22) / 0.70).clamp(0.0, 1.0);
    let sun_color = Color::srgb(1.0, 0.94 - warmth * 0.24, 0.78 - warmth * 0.34);
    let illuminance = 14_000.0 + (1.0 - warmth) * 12_000.0;

    for (mut tf, mut light) in &mut sun_query {
        tf.translation = sun_pos;
        tf.look_at(Vec3::ZERO, Vec3::Y);
        light.color = sun_color;
        light.illuminance = illuminance;
    }

    ambient.brightness = 300.0 + (1.0 - warmth) * 180.0;
    clear_color.0 = Color::srgb(
        0.52 + (1.0 - warmth) * 0.14 + warmth * 0.20,
        0.58 + (1.0 - warmth) * 0.18,
        0.64 + (1.0 - warmth) * 0.24 - warmth * 0.16,
    );
}
