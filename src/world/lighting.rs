use bevy::light::{DirectionalLightShadowMap, GlobalAmbientLight};
use bevy::prelude::*;

use crate::god_sim::agent::WorldChronology;

/// Marker component for the primary golden-hour sun directional light.
#[derive(Component)]
pub struct SunLight;

/// Spawns warm golden-hour sunlight, ambient sky fill, and directional shadow configuration.
pub fn spawn_lighting(mut commands: Commands) {
    commands.insert_resource(DirectionalLightShadowMap { size: 2048 });
    commands.insert_resource(GlobalAmbientLight {
        color: Color::srgb(0.86, 0.80, 0.68),
        brightness: 420.0,
        ..default()
    });
    commands.insert_resource(ClearColor(Color::srgb(0.76, 0.72, 0.60)));

    commands.spawn((
        Name::new("GoldenHourSun"),
        SunLight,
        DirectionalLight {
            color: Color::srgb(1.0, 0.90, 0.72),
            illuminance: 18_500.0,
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_xyz(58.0, 48.0, 38.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}

/// Subtle golden-hour day/night cycle tied to [`WorldChronology::day_phase`].
pub fn update_day_night_cycle(
    chronology: Res<WorldChronology>,
    mut clear_color: ResMut<ClearColor>,
    mut ambient: ResMut<GlobalAmbientLight>,
    mut sun_query: Query<(&mut Transform, &mut DirectionalLight), With<SunLight>>,
) {
    let angle = chronology.day_phase * std::f32::consts::TAU;
    let elevation = (angle.sin() * 0.42 + 0.52).clamp(0.16, 0.92);
    let sun_pos = Vec3::new(
        angle.cos() * 75.0,
        elevation * 78.0,
        (angle * 0.7).sin() * 52.0,
    );

    // Blend between warm dusk/dawn amber and bright golden midday.
    let warmth = 1.0 - ((elevation - 0.16) / 0.76).clamp(0.0, 1.0);
    let sun_color = Color::srgb(1.0, 0.93 - warmth * 0.28, 0.78 - warmth * 0.36);
    let illuminance = 10_500.0 + (1.0 - warmth) * 11_000.0;

    for (mut tf, mut light) in &mut sun_query {
        tf.translation = sun_pos;
        tf.look_at(Vec3::ZERO, Vec3::Y);
        light.color = sun_color;
        light.illuminance = illuminance;
    }

    ambient.brightness = 280.0 + (1.0 - warmth) * 240.0;
    clear_color.0 = Color::srgb(
        0.58 + (1.0 - warmth) * 0.20,
        0.55 + (1.0 - warmth) * 0.20,
        0.50 + (1.0 - warmth) * 0.14,
    );
}
