use bevy::input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll};
use bevy::input::touch::Touches;
use bevy::pbr::{DistanceFog, FogFalloff};
use bevy::prelude::*;

use crate::world::terrain::{TerrainMap, WORLD_HALF_SIZE};

/// AoE4-style pan-orbit-zoom 3D RTS camera rig with desktop + Android touch support.
#[derive(Component, Debug, Clone)]
pub struct RtsCamera {
    pub focus: Vec3,
    pub yaw: f32,
    pub pitch: f32,
    pub distance: f32,
}

impl Default for RtsCamera {
    fn default() -> Self {
        Self {
            focus: Vec3::new(0.0, 10.5, 4.0),
            yaw: 0.35,
            pitch: 0.72,
            distance: 46.0,
        }
    }
}

/// Spawns the main 3D RTS camera with warm atmospheric distance fog.
pub fn spawn_rts_camera(mut commands: Commands) {
    let rig = RtsCamera::default();
    let transform = compute_camera_transform(&rig);

    commands.spawn((
        Name::new("RtsCamera"),
        Camera3d::default(),
        Msaa::Off,
        transform,
        DistanceFog {
            color: Color::srgb(0.66, 0.76, 0.86),
            falloff: FogFalloff::Linear {
                start: 74.0,
                end: 205.0,
            },
            ..default()
        },
        rig,
    ));
}

/// Smooth RTS camera controls: WASD/Arrows pan, edge pan, wheel zoom, MMB/Q/E orbit,
/// plus Android single-finger drag pan and two-finger pinch zoom.
#[allow(clippy::too_many_arguments)]
pub fn update_rts_camera(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse_buttons: Res<ButtonInput<MouseButton>>,
    mouse_motion: Res<AccumulatedMouseMotion>,
    mouse_scroll: Res<AccumulatedMouseScroll>,
    touches: Res<Touches>,
    windows: Query<&Window>,
    terrain: Res<TerrainMap>,
    mut last_pinch: Local<Option<f32>>,
    mut query: Query<(&mut RtsCamera, &mut Transform)>,
) {
    let dt = time.delta_secs();
    let Ok((mut rig, mut tf)) = query.single_mut() else {
        return;
    };

    // Orbit via middle mouse drag or Q/E keys.
    if mouse_buttons.pressed(MouseButton::Middle) {
        let delta = mouse_motion.delta;
        rig.yaw -= delta.x * 0.0055;
        rig.pitch = (rig.pitch + delta.y * 0.0045).clamp(0.32, 1.32);
    }
    if keys.pressed(KeyCode::KeyQ) {
        rig.yaw += dt * 1.45;
    }
    if keys.pressed(KeyCode::KeyE) {
        rig.yaw -= dt * 1.45;
    }

    // Zoom with mouse wheel.
    let scroll_y = mouse_scroll.delta.y;
    if scroll_y.abs() > 0.01 {
        rig.distance = (rig.distance - scroll_y * 4.2).clamp(16.0, 118.0);
    }

    // Touch controls: 1-finger drag pan, 2-finger pinch zoom.
    let active_touches: Vec<_> = touches.iter().collect();
    if active_touches.len() >= 2 {
        let p0 = active_touches[0].position();
        let p1 = active_touches[1].position();
        let dist = p0.distance(p1);
        if let Some(prev) = *last_pinch {
            let pinch_delta = dist - prev;
            rig.distance = (rig.distance - pinch_delta * 0.14).clamp(16.0, 118.0);
        }
        *last_pinch = Some(dist);
    } else {
        *last_pinch = None;
        if let Some(t) = active_touches.first() {
            let delta = t.delta();
            if delta.length_squared() > 0.5 {
                let forward = Vec3::new(-rig.yaw.sin(), 0.0, -rig.yaw.cos());
                let right = Vec3::new(rig.yaw.cos(), 0.0, -rig.yaw.sin());
                let scale = 0.085 * (rig.distance / 46.0).clamp(0.55, 2.0);
                rig.focus += (-right * delta.x + forward * delta.y) * scale;
            }
        }
    }

    // Keyboard pan.
    let mut pan_input = Vec2::ZERO;
    if keys.pressed(KeyCode::KeyW) || keys.pressed(KeyCode::ArrowUp) {
        pan_input.y += 1.0;
    }
    if keys.pressed(KeyCode::KeyS) || keys.pressed(KeyCode::ArrowDown) {
        pan_input.y -= 1.0;
    }
    if keys.pressed(KeyCode::KeyD) || keys.pressed(KeyCode::ArrowRight) {
        pan_input.x += 1.0;
    }
    if keys.pressed(KeyCode::KeyA) || keys.pressed(KeyCode::ArrowLeft) {
        pan_input.x -= 1.0;
    }

    // Edge pan only on desktop mouse pointers (not when touching mobile screen edges).
    if active_touches.is_empty()
        && let Ok(window) = windows.single()
        && let Some(cursor) = window.cursor_position()
    {
        let edge = 16.0;
        if cursor.x < edge {
            pan_input.x -= 0.7;
        } else if cursor.x > window.width() - edge {
            pan_input.x += 0.7;
        }
        if cursor.y < edge {
            pan_input.y += 0.7;
        } else if cursor.y > window.height() - edge {
            pan_input.y -= 0.7;
        }
    }

    if pan_input.length_squared() > 0.0 {
        let forward = Vec3::new(-rig.yaw.sin(), 0.0, -rig.yaw.cos());
        let right = Vec3::new(rig.yaw.cos(), 0.0, -rig.yaw.sin());
        let speed = 30.0 * (rig.distance / 48.0).clamp(0.6, 2.2);
        let dir = (forward * pan_input.y + right * pan_input.x).normalize_or_zero();
        rig.focus += dir * speed * dt;
    }

    rig.focus.x = rig
        .focus
        .x
        .clamp(-WORLD_HALF_SIZE + 14.0, WORLD_HALF_SIZE - 14.0);
    rig.focus.z = rig
        .focus
        .z
        .clamp(-WORLD_HALF_SIZE + 14.0, WORLD_HALF_SIZE - 14.0);

    let target_y = terrain.height_at(rig.focus.x, rig.focus.z).max(1.5);
    rig.focus.y += (target_y - rig.focus.y) * (dt * 7.0).min(1.0);

    *tf = compute_camera_transform(&rig);
}

fn compute_camera_transform(rig: &RtsCamera) -> Transform {
    let horiz = rig.distance * rig.pitch.cos();
    let vert = rig.distance * rig.pitch.sin();
    let offset = Vec3::new(rig.yaw.sin() * horiz, vert, rig.yaw.cos() * horiz);
    Transform::from_translation(rig.focus + offset).looking_at(rig.focus, Vec3::Y)
}

/// Projects a screen position (mouse cursor or touch point) onto the terrain surface.
#[must_use]
pub fn screen_to_ground_pos(
    screen_pos: Vec2,
    camera_query: &Query<(&Camera, &GlobalTransform), With<RtsCamera>>,
    terrain: &TerrainMap,
) -> Option<Vec2> {
    let (camera, cam_tf) = camera_query.single().ok()?;
    let ray = camera.viewport_to_world(cam_tf, screen_pos).ok()?;

    let mut t = 1.0;
    while t < 240.0 {
        let p = ray.origin + ray.direction * t;
        let h = terrain.height_at(p.x, p.z);
        if p.y <= h {
            return Some(Vec2::new(p.x, p.z));
        }
        t += 1.6;
    }

    if ray.direction.y.abs() > 0.001 {
        let plane_t = -ray.origin.y / ray.direction.y;
        if plane_t > 0.0 {
            let p = ray.origin + ray.direction * plane_t;
            return Some(Vec2::new(p.x, p.z));
        }
    }
    None
}

/// Projects the active mouse cursor position onto the terrain surface.
#[must_use]
pub fn cursor_ground_pos(
    windows: &Query<&Window>,
    camera_query: &Query<(&Camera, &GlobalTransform), With<RtsCamera>>,
    terrain: &TerrainMap,
) -> Option<Vec2> {
    let window = windows.single().ok()?;
    let cursor = window.cursor_position()?;
    screen_to_ground_pos(cursor, camera_query, terrain)
}
