use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::text::FontSize;
use bevy::ui::Pressed;
use bevy::ui_widgets::Button;

use crate::GameState;
use crate::config::BalanceConfig;
use crate::god_sim::agent::{
    ChronicleLog, CitizenMind, Faction, SelectedEntity, Unit, WorldChronology,
};
use crate::god_sim::memory::MemoryBank;
use crate::god_sim::miracles::{DivinePower, PendingMiracleCast, PowerCooldowns};
use crate::god_sim::whisperer::WhispererDirector;
use crate::rts::economy::{Building, KingdomResources};
use crate::rts::waves::SiegeWaveDirector;

#[derive(Component)]
pub struct ResourceBarText;

#[derive(Component)]
pub struct FaithBarFill;

#[derive(Component)]
pub struct WhispererBarFill;

#[derive(Component)]
pub struct InspectorText;

#[derive(Component)]
pub struct ChronicleText;

#[derive(Component)]
pub struct OverlayRoot;

#[derive(Component)]
pub struct PowerButton(pub DivinePower);

#[derive(Component)]
pub struct StartButton;

/// Spawns the minimalist, high-contrast medieval HUD overlay.
pub fn spawn_hud(mut commands: Commands) {
    // Top resource bar & Faith vs. Whisperer balance gauge.
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(10.0),
                left: Val::Px(12.0),
                right: Val::Px(12.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(6.0),
                padding: UiRect::axes(Val::Px(14.0), Val::Px(8.0)),
                border: UiRect::all(Val::Px(1.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.08, 0.08, 0.10, 0.84)),
            BorderColor::all(Color::srgba(0.82, 0.68, 0.34, 0.72)),
        ))
        .with_children(|parent| {
            parent.spawn((
                ResourceBarText,
                Text::new("GOD VIEW: IRON & FAITH"),
                TextFont {
                    font_size: FontSize::Px(16.0),
                    ..default()
                },
                TextColor(Color::srgb(0.96, 0.91, 0.76)),
            ));

            // Faith vs. Whisperer tug-of-war bar.
            parent
                .spawn((
                    Node {
                        width: Val::Percent(100.0),
                        height: Val::Px(8.0),
                        flex_direction: FlexDirection::Row,
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.18, 0.18, 0.22, 0.9)),
                ))
                .with_children(|bar| {
                    bar.spawn((
                        FaithBarFill,
                        Node {
                            width: Val::Percent(65.0),
                            height: Val::Percent(100.0),
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.94, 0.76, 0.24)),
                    ));
                    bar.spawn((
                        WhispererBarFill,
                        Node {
                            width: Val::Percent(15.0),
                            height: Val::Percent(100.0),
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.62, 0.18, 0.88)),
                    ));
                });
        });

    // Left live Chronicle log.
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(76.0),
                left: Val::Px(12.0),
                width: Val::Px(340.0),
                padding: UiRect::all(Val::Px(10.0)),
                border: UiRect::all(Val::Px(1.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.07, 0.07, 0.09, 0.76)),
            BorderColor::all(Color::srgba(0.55, 0.48, 0.34, 0.55)),
        ))
        .with_children(|parent| {
            parent.spawn((
                ChronicleText,
                Text::new("CHRONICLE"),
                TextFont {
                    font_size: FontSize::Px(12.5),
                    ..default()
                },
                TextColor(Color::srgb(0.88, 0.84, 0.76)),
            ));
        });

    // Right clickable Unit / Generation Inspector card.
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(76.0),
                right: Val::Px(12.0),
                width: Val::Px(285.0),
                padding: UiRect::all(Val::Px(10.0)),
                border: UiRect::all(Val::Px(1.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.07, 0.07, 0.09, 0.78)),
            BorderColor::all(Color::srgba(0.72, 0.58, 0.30, 0.58)),
        ))
        .with_children(|parent| {
            parent.spawn((
                InspectorText,
                Text::new("INSPECTOR\nClick any unit or building."),
                TextFont {
                    font_size: FontSize::Px(13.0),
                    ..default()
                },
                TextColor(Color::srgb(0.92, 0.89, 0.82)),
            ));
        });

    // Bottom Divine Powers hotbar + quick controls hint.
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                bottom: Val::Px(12.0),
                left: Val::Px(12.0),
                right: Val::Px(12.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: Val::Px(6.0),
                ..default()
            },
        ))
        .with_children(|root| {
            root.spawn((Node {
                flex_direction: FlexDirection::Row,
                column_gap: Val::Px(10.0),
                ..default()
            },))
                .with_children(|row| {
                    let powers = [
                        (DivinePower::BlessingOfPlenty, "[1] Blessing (20)"),
                        (DivinePower::PillarOfFire, "[2] Smite (30)"),
                        (DivinePower::ProphetsVision, "[3] Prophet (35)"),
                        (DivinePower::TempestOmen, "[4] Tempest (25)"),
                    ];
                    for (power, label) in powers {
                        row.spawn((
                            Button,
                            PowerButton(power),
                            Node {
                                padding: UiRect::axes(Val::Px(14.0), Val::Px(8.0)),
                                border: UiRect::all(Val::Px(1.0)),
                                ..default()
                            },
                            BackgroundColor(Color::srgba(0.14, 0.12, 0.10, 0.90)),
                            BorderColor::all(Color::srgba(0.90, 0.72, 0.28, 0.85)),
                        ))
                        .with_children(|btn| {
                            btn.spawn((
                                Text::new(label),
                                TextFont {
                                    font_size: FontSize::Px(13.5),
                                    ..default()
                                },
                                TextColor(Color::srgb(0.98, 0.90, 0.68)),
                            ));
                        });
                    }
                });

            root.spawn((
                Text::new("WASD Pan | Wheel Zoom | MMB/Q/E Orbit | RMB Rally Edict | [5-9] Build | [V/K/X] Train | [P] Pause"),
                TextFont {
                    font_size: FontSize::Px(11.5),
                    ..default()
                },
                TextColor(Color::srgba(0.92, 0.90, 0.84, 0.82)),
            ));
        });
}

use bevy::ecs::system::SystemParam;

/// Grouped read-only HUD telemetry resources for [`update_hud_system`].
#[derive(SystemParam)]
pub struct HudData<'w> {
    pub resources: Res<'w, KingdomResources>,
    pub chronology: Res<'w, WorldChronology>,
    pub whisperer: Res<'w, WhispererDirector>,
    pub waves: Res<'w, SiegeWaveDirector>,
    pub chronicle: Res<'w, ChronicleLog>,
    pub selected: Res<'w, SelectedEntity>,
    pub cooldowns: Res<'w, PowerCooldowns>,
    pub balance: Res<'w, BalanceConfig>,
}

type ResourceTextQuery<'w, 's> = Query<
    'w,
    's,
    &'static mut Text,
    (
        With<ResourceBarText>,
        Without<ChronicleText>,
        Without<InspectorText>,
    ),
>;
type ChronicleTextQuery<'w, 's> = Query<
    'w,
    's,
    &'static mut Text,
    (
        With<ChronicleText>,
        Without<ResourceBarText>,
        Without<InspectorText>,
    ),
>;
type InspectorTextQuery<'w, 's> = Query<
    'w,
    's,
    &'static mut Text,
    (
        With<InspectorText>,
        Without<ResourceBarText>,
        Without<ChronicleText>,
    ),
>;

/// Refreshes HUD resource numbers, Faith vs. Whisperer gauge, Chronicle log, and Inspector card.
#[allow(clippy::too_many_arguments)]
pub fn update_hud_system(
    data: HudData,
    mut resource_text: ResourceTextQuery,
    mut chronicle_text: ChronicleTextQuery,
    mut inspector_text: InspectorTextQuery,
    mut faith_bar: Query<&mut Node, (With<FaithBarFill>, Without<WhispererBarFill>)>,
    mut whisper_bar: Query<&mut Node, (With<WhispererBarFill>, Without<FaithBarFill>)>,
    units: Query<(&Unit, Option<&CitizenMind>, Option<&MemoryBank>)>,
    buildings: Query<&Building>,
    mut buttons: Query<(
        Option<&Pressed>,
        Option<&Hovered>,
        &PowerButton,
        &mut BackgroundColor,
    )>,
    mut pending_miracle: ResMut<PendingMiracleCast>,
) {
    let resources = &data.resources;
    let chronology = &data.chronology;
    let whisperer = &data.whisperer;
    let waves = &data.waves;
    let chronicle = &data.chronicle;
    let selected = &data.selected;
    let cooldowns = &data.cooldowns;
    let balance = &data.balance;
    let pop = units
        .iter()
        .filter(|(u, _, _)| u.faction != Faction::Enemy)
        .count();

    if let Ok(mut text) = resource_text.single_mut() {
        text.0 = format!(
            "Food: {}   Wood: {}   Stone: {}   Gold: {}   Faith: {:.0}/{:.0}   Pop: {}/{}   Gen: {}   Yr: {:.0}   Wave: {}/{} (Next: {:.0}s)   Whisperer: {:.0}%",
            resources.food,
            resources.wood,
            resources.stone,
            resources.gold,
            resources.faith,
            resources.max_faith,
            pop,
            balance.max_population,
            chronology.highest_generation,
            chronology.year,
            waves.current_wave,
            waves.waves_to_win,
            waves.countdown.max(0.0),
            whisperer.influence,
        );
    }

    if let Ok(mut node) = faith_bar.single_mut() {
        node.width = Val::Percent(
            (resources.faith / resources.max_faith.max(1.0) * 100.0).clamp(2.0, 100.0),
        );
    }
    if let Ok(mut node) = whisper_bar.single_mut() {
        node.width = Val::Percent(whisperer.influence.clamp(2.0, 100.0));
    }

    if let Ok(mut text) = chronicle_text.single_mut() {
        let mut s = String::from("CHRONICLE\n");
        for entry in &chronicle.entries {
            s.push_str("• ");
            s.push_str(entry);
            s.push('\n');
        }
        text.0 = s;
    }

    if let Ok(mut text) = inspector_text.single_mut() {
        if let Some(entity) = selected.0 {
            if let Ok((unit, mind_opt, mem_opt)) = units.get(entity) {
                let mut info = format!(
                    "{} [{}]\nRole: {}   HP: {:.0}/{:.0}\n",
                    unit.name,
                    unit.faction.label(),
                    unit.kind.label(),
                    unit.hp,
                    unit.max_hp
                );
                if let Some(mind) = mind_opt {
                    info.push_str(&format!(
                        "Trait: {}  Gen: {}  Age: {:.0}\nFaith: {:.0}%  Doubt: {:.0}%\nHunger: {:.0}%  Edict: {}\nIntent: {}\n",
                        mind.trait_kind.label(),
                        mind.generation,
                        mind.age_years,
                        mind.faith,
                        mind.doubt,
                        mind.hunger,
                        if mind.obeys_current_edict { "Obeys" } else { "Defies" },
                        mind.intent.label(),
                    ));
                    if mind.is_prophet {
                        info.push_str("STATUS: ANOINTED PROPHET\n");
                    }
                }
                if let Some(mem) = mem_opt {
                    if let Some(strongest) = mem.strongest() {
                        info.push_str(&format!(
                            "Memory: {} ({:.0}%, {})\n",
                            strongest.title,
                            strongest.strength * 100.0,
                            strongest.tier().label()
                        ));
                    } else {
                        info.push_str("Memory: Forgotten past\n");
                    }
                }
                text.0 = info;
            } else if let Ok(b) = buildings.get(entity) {
                text.0 = format!(
                    "{}\nHP: {:.0}/{:.0}\nStatus: {}\n",
                    b.kind.label(),
                    b.hp,
                    b.max_hp,
                    if b.burning { "BURNING!" } else { "Intact" }
                );
            } else {
                text.0 = "INSPECTOR\nSelection lost.".to_string();
            }
        } else {
            text.0 =
                "INSPECTOR\nClick any unit or building to view traits, Faith/Doubt & memories."
                    .to_string();
        }
    }

    for (pressed, hovered, btn, mut bg) in &mut buttons {
        let on_cd = cooldowns.remaining(btn.0) > 0.0;
        let is_hovered = hovered.is_some_and(|h| h.get());
        if pressed.is_some() {
            if !on_cd {
                pending_miracle.0 = Some(btn.0);
            }
            bg.0 = Color::srgba(0.42, 0.32, 0.12, 0.96);
        } else if is_hovered {
            bg.0 = if on_cd {
                Color::srgba(0.20, 0.14, 0.14, 0.90)
            } else {
                Color::srgba(0.26, 0.22, 0.14, 0.95)
            };
        } else {
            bg.0 = if on_cd {
                Color::srgba(0.12, 0.10, 0.10, 0.72)
            } else {
                Color::srgba(0.14, 0.12, 0.10, 0.90)
            };
        }
    }
}

/// Spawns the Main Menu / Pause / Victory / Defeat modal overlay when not in `Playing`.
pub fn spawn_state_overlay(
    mut commands: Commands,
    state: Res<State<GameState>>,
    existing: Query<Entity, With<OverlayRoot>>,
) {
    for entity in &existing {
        commands.entity(entity).despawn();
    }

    let (title, subtitle, button_label) = match state.get() {
        GameState::MainMenu => (
            "GOD VIEW: IRON & FAITH",
            "Command a medieval hill fortress where citizens possess free will,\ngenerational memories decay, and The Whisperer sows heresy.",
            "BEGIN REIGN",
        ),
        GameState::Paused => ("PAUSED", "Time stands still above the valley.", "RESUME"),
        GameState::Victory => (
            "VICTORY",
            "The warlord armies broke upon your hill. Faith endures across generations.",
            "PLAY AGAIN",
        ),
        GameState::Defeat => (
            "THE KEEP HAS FALLEN",
            "Doubt and iron overwhelmed the citadel.",
            "TRY AGAIN",
        ),
        GameState::Playing => return,
    };

    commands
        .spawn((
            OverlayRoot,
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(18.0),
                ..default()
            },
            BackgroundColor(Color::srgba(0.05, 0.05, 0.07, 0.72)),
        ))
        .with_children(|root| {
            root.spawn((
                Text::new(title),
                TextFont {
                    font_size: FontSize::Px(44.0),
                    ..default()
                },
                TextColor(Color::srgb(0.96, 0.80, 0.34)),
            ));
            root.spawn((
                Text::new(subtitle),
                TextFont {
                    font_size: FontSize::Px(18.0),
                    ..default()
                },
                TextColor(Color::srgb(0.90, 0.88, 0.82)),
            ));
            root.spawn((
                Button,
                StartButton,
                Node {
                    padding: UiRect::axes(Val::Px(32.0), Val::Px(12.0)),
                    border: UiRect::all(Val::Px(2.0)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.22, 0.16, 0.08, 0.96)),
                BorderColor::all(Color::srgb(0.96, 0.78, 0.30)),
            ))
            .with_children(|btn| {
                btn.spawn((
                    Text::new(button_label),
                    TextFont {
                        font_size: FontSize::Px(20.0),
                        ..default()
                    },
                    TextColor(Color::srgb(1.0, 0.92, 0.72)),
                ));
            });
        });
}

pub fn despawn_state_overlay(mut commands: Commands, existing: Query<Entity, With<OverlayRoot>>) {
    for entity in &existing {
        commands.entity(entity).despawn();
    }
}

/// Handles pause hotkeys (`Esc` / `P`) and overlay button presses.
pub fn handle_state_transitions(
    keys: Res<ButtonInput<KeyCode>>,
    state: Res<State<GameState>>,
    mut next_state: ResMut<NextState<GameState>>,
    buttons: Query<(), (With<StartButton>, Added<Pressed>)>,
) {
    if keys.just_pressed(KeyCode::KeyP) || keys.just_pressed(KeyCode::Escape) {
        match state.get() {
            GameState::Playing => next_state.set(GameState::Paused),
            GameState::Paused => next_state.set(GameState::Playing),
            _ => {}
        }
    }

    if !buttons.is_empty() {
        next_state.set(GameState::Playing);
    }
}
