use bevy::ecs::system::SystemParam;
use bevy::picking::events::PointerClick;
use bevy::picking::hover::Hovered;
use bevy::prelude::*;
use bevy::text::FontSize;
use bevy::ui::Pressed;
use bevy::ui_widgets::Button;

use crate::GameState;
use crate::config::BalanceConfig;
use crate::god_sim::agent::{
    ChronicleLog, CitizenMind, Faction, SelectedEntity, Unit, UnitKind, WorldChronology,
};
use crate::god_sim::memory::MemoryBank;
use crate::god_sim::miracles::{DivinePower, PendingMiracleCast, PowerCooldowns};
use crate::god_sim::whisperer::WhispererDirector;
use crate::rts::economy::{BuildPlacementState, Building, BuildingKind, KingdomResources};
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

#[derive(Component)]
pub struct RallyToggleButton;

#[derive(Component)]
pub struct QuickBuildButton(pub BuildingKind);

#[derive(Component)]
pub struct QuickTrainButton(pub UnitKind);

#[derive(Component)]
pub struct PauseButton;

/// Spawns the minimalist, high-contrast medieval HUD overlay with touch-friendly buttons.
pub fn spawn_hud(mut commands: Commands) {
    // Top resource bar & Faith vs. Whisperer balance gauge + Pause button.
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(8.0),
                left: Val::Px(10.0),
                right: Val::Px(10.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(5.0),
                padding: UiRect::axes(Val::Px(12.0), Val::Px(7.0)),
                border: UiRect::all(Val::Px(1.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.06, 0.07, 0.10, 0.86)),
            BorderColor::all(Color::srgba(0.86, 0.70, 0.32, 0.78)),
        ))
        .with_children(|parent| {
            parent
                .spawn(Node {
                    width: Val::Percent(100.0),
                    flex_direction: FlexDirection::Row,
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(10.0),
                    ..default()
                })
                .with_children(|top_row| {
                    top_row.spawn((
                        ResourceBarText,
                        Text::new("GOD VIEW: IRON & FAITH"),
                        TextFont {
                            font_size: FontSize::Px(14.5),
                            ..default()
                        },
                        TextColor(Color::srgb(0.98, 0.92, 0.76)),
                    ));

                    top_row
                        .spawn((
                            Button,
                            PauseButton,
                            Node {
                                padding: UiRect::axes(Val::Px(12.0), Val::Px(4.0)),
                                border: UiRect::all(Val::Px(1.0)),
                                ..default()
                            },
                            BackgroundColor(Color::srgba(0.18, 0.16, 0.14, 0.92)),
                            BorderColor::all(Color::srgba(0.88, 0.72, 0.32, 0.85)),
                        ))
                        .observe(
                            |_click: On<PointerClick>,
                             state: Res<State<GameState>>,
                             mut next_state: ResMut<NextState<GameState>>| {
                                match state.get() {
                                    GameState::Playing => next_state.set(GameState::Paused),
                                    GameState::Paused => next_state.set(GameState::Playing),
                                    _ => {}
                                }
                            },
                        )
                        .with_children(|btn| {
                            btn.spawn((
                                Text::new("II"),
                                TextFont {
                                    font_size: FontSize::Px(13.0),
                                    ..default()
                                },
                                TextColor(Color::srgb(0.98, 0.92, 0.74)),
                            ));
                        });
                });

            // Faith vs. Whisperer tug-of-war bar.
            parent
                .spawn((
                    Node {
                        width: Val::Percent(100.0),
                        height: Val::Px(7.0),
                        flex_direction: FlexDirection::Row,
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.18, 0.18, 0.24, 0.92)),
                ))
                .with_children(|bar| {
                    bar.spawn((
                        FaithBarFill,
                        Node {
                            width: Val::Percent(65.0),
                            height: Val::Percent(100.0),
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.96, 0.78, 0.22)),
                    ));
                    bar.spawn((
                        WhispererBarFill,
                        Node {
                            width: Val::Percent(15.0),
                            height: Val::Percent(100.0),
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.66, 0.18, 0.92)),
                    ));
                });
        });

    // Left live Chronicle log.
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(68.0),
                left: Val::Px(10.0),
                width: Val::Px(310.0),
                padding: UiRect::all(Val::Px(8.0)),
                border: UiRect::all(Val::Px(1.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.06, 0.07, 0.10, 0.74)),
            BorderColor::all(Color::srgba(0.55, 0.48, 0.34, 0.52)),
        ))
        .with_children(|parent| {
            parent.spawn((
                ChronicleText,
                Text::new("CHRONICLE"),
                TextFont {
                    font_size: FontSize::Px(11.5),
                    ..default()
                },
                TextColor(Color::srgb(0.90, 0.86, 0.78)),
            ));
        });

    // Right clickable Unit / Generation Inspector card.
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(68.0),
                right: Val::Px(10.0),
                width: Val::Px(265.0),
                padding: UiRect::all(Val::Px(8.0)),
                border: UiRect::all(Val::Px(1.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.06, 0.07, 0.10, 0.78)),
            BorderColor::all(Color::srgba(0.76, 0.60, 0.30, 0.60)),
        ))
        .with_children(|parent| {
            parent.spawn((
                InspectorText,
                Text::new("INSPECTOR\nTap or click any unit or building."),
                TextFont {
                    font_size: FontSize::Px(12.0),
                    ..default()
                },
                TextColor(Color::srgb(0.93, 0.90, 0.84)),
            ));
        });

    // Bottom touch-friendly controls: Divine Powers + Rally + Build + Train.
    commands
        .spawn(Node {
            position_type: PositionType::Absolute,
            bottom: Val::Px(10.0),
            left: Val::Px(8.0),
            right: Val::Px(8.0),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: Val::Px(6.0),
            ..default()
        })
        .with_children(|root| {
            // Row 1: Divine Powers + Rally Edict button.
            root.spawn(Node {
                flex_direction: FlexDirection::Row,
                column_gap: Val::Px(8.0),
                flex_wrap: FlexWrap::Wrap,
                justify_content: JustifyContent::Center,
                ..default()
            })
            .with_children(|row| {
                let powers = [
                    (DivinePower::BlessingOfPlenty, "Blessing (20)"),
                    (DivinePower::PillarOfFire, "Smite (30)"),
                    (DivinePower::ProphetsVision, "Prophet (35)"),
                    (DivinePower::TempestOmen, "Tempest (25)"),
                ];
                for (power, label) in powers {
                    row.spawn((
                        Button,
                        PowerButton(power),
                        Node {
                            padding: UiRect::axes(Val::Px(14.0), Val::Px(9.0)),
                            border: UiRect::all(Val::Px(1.5)),
                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.14, 0.12, 0.10, 0.92)),
                        BorderColor::all(Color::srgba(0.92, 0.74, 0.28, 0.9)),
                    ))
                    .observe(
                        move |_click: On<PointerClick>, mut pending: ResMut<PendingMiracleCast>| {
                            pending.0 = Some(power);
                        },
                    )
                    .with_children(|btn| {
                        btn.spawn((
                            Text::new(label),
                            TextFont {
                                font_size: FontSize::Px(13.0),
                                ..default()
                            },
                            TextColor(Color::srgb(0.99, 0.91, 0.68)),
                        ));
                    });
                }

                // Touch-friendly Rally Banner toggle button.
                row.spawn((
                    Button,
                    RallyToggleButton,
                    Node {
                        padding: UiRect::axes(Val::Px(14.0), Val::Px(9.0)),
                        border: UiRect::all(Val::Px(1.5)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.10, 0.18, 0.34, 0.92)),
                    BorderColor::all(Color::srgba(0.38, 0.68, 1.0, 0.9)),
                ))
                .observe(
                    |_click: On<PointerClick>,
                     mut build: ResMut<BuildPlacementState>,
                     mut chronicle: ResMut<ChronicleLog>| {
                        build.rally_mode = !build.rally_mode;
                        build.pending_building = None;
                        if build.rally_mode {
                            chronicle.push("Rally Mode ON: tap/click terrain to raise banner.");
                        }
                    },
                )
                .with_children(|btn| {
                    btn.spawn((
                        Text::new("Rally"),
                        TextFont {
                            font_size: FontSize::Px(13.0),
                            ..default()
                        },
                        TextColor(Color::srgb(0.84, 0.92, 1.0)),
                    ));
                });
            });

            // Row 2: Compact touch Build & Train buttons.
            root.spawn(Node {
                flex_direction: FlexDirection::Row,
                column_gap: Val::Px(6.0),
                flex_wrap: FlexWrap::Wrap,
                justify_content: JustifyContent::Center,
                ..default()
            })
            .with_children(|row| {
                for (kind, label) in [
                    (BuildingKind::House, "+House"),
                    (BuildingKind::Farm, "+Farm"),
                    (BuildingKind::Watchtower, "+Tower"),
                    (BuildingKind::Shrine, "+Shrine"),
                ] {
                    row.spawn((
                        Button,
                        QuickBuildButton(kind),
                        Node {
                            padding: UiRect::axes(Val::Px(10.0), Val::Px(6.0)),
                            border: UiRect::all(Val::Px(1.0)),
                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.12, 0.14, 0.12, 0.88)),
                        BorderColor::all(Color::srgba(0.62, 0.72, 0.48, 0.75)),
                    ))
                    .observe(
                        move |_click: On<PointerClick>,
                              mut build: ResMut<BuildPlacementState>,
                              mut chronicle: ResMut<ChronicleLog>| {
                            build.pending_building = Some(kind);
                            build.rally_mode = false;
                            chronicle
                                .push(format!("Placement: {} (tap/click terrain).", kind.label()));
                        },
                    )
                    .with_children(|btn| {
                        btn.spawn((
                            Text::new(label),
                            TextFont {
                                font_size: FontSize::Px(11.5),
                                ..default()
                            },
                            TextColor(Color::srgb(0.88, 0.94, 0.82)),
                        ));
                    });
                }

                for (kind, label) in [
                    (UnitKind::Villager, "+Vil"),
                    (UnitKind::Knight, "+Knight"),
                    (UnitKind::Archer, "+Archer"),
                ] {
                    row.spawn((
                        Button,
                        QuickTrainButton(kind),
                        Node {
                            padding: UiRect::axes(Val::Px(10.0), Val::Px(6.0)),
                            border: UiRect::all(Val::Px(1.0)),
                            ..default()
                        },
                        BackgroundColor(Color::srgba(0.16, 0.12, 0.10, 0.88)),
                        BorderColor::all(Color::srgba(0.76, 0.56, 0.36, 0.78)),
                    ))
                    .observe(
                        move |_click: On<PointerClick>, mut build: ResMut<BuildPlacementState>| {
                            build.pending_train = Some(kind);
                        },
                    )
                    .with_children(|btn| {
                        btn.spawn((
                            Text::new(label),
                            TextFont {
                                font_size: FontSize::Px(11.5),
                                ..default()
                            },
                            TextColor(Color::srgb(0.96, 0.86, 0.72)),
                        ));
                    });
                }
            });
        });
}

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
    pub build_state: Res<'w, BuildPlacementState>,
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

type PowerButtonQuery<'w, 's> = Query<
    'w,
    's,
    (
        Option<&'static Pressed>,
        Option<&'static Hovered>,
        &'static PowerButton,
        &'static mut BackgroundColor,
    ),
    Without<RallyToggleButton>,
>;

/// Refreshes HUD resource numbers, Faith vs. Whisperer gauge, Chronicle log, Inspector card, and button highlights.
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
    mut buttons: PowerButtonQuery,
    mut rally_btn: Query<&mut BackgroundColor, With<RallyToggleButton>>,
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
            "Food {}  Wood {}  Stone {}  Gold {}  Faith {:.0}  Pop {}/{}  Gen {}  Yr {:.0}  Wave {}/{} ({:.0}s)  Doubt {:.0}%",
            resources.food,
            resources.wood,
            resources.stone,
            resources.gold,
            resources.faith,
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
                    "{} [{}]\n{}   HP {:.0}/{:.0}\n",
                    unit.name,
                    unit.faction.label(),
                    unit.kind.label(),
                    unit.hp,
                    unit.max_hp
                );
                if let Some(mind) = mind_opt {
                    info.push_str(&format!(
                        "{}  Gen {}  Age {:.0}\nFaith {:.0}%  Doubt {:.0}%\nHunger {:.0}%  {}\n{}\n",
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
                        info.push_str("ANOINTED PROPHET\n");
                    }
                }
                if let Some(mem) = mem_opt {
                    if let Some(strongest) = mem.strongest() {
                        info.push_str(&format!(
                            "Memory: {} ({:.0}%)\n",
                            strongest.title,
                            strongest.strength * 100.0,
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
            text.0 = "INSPECTOR\nTap or click any unit/building.".to_string();
        }
    }

    for (pressed, hovered, btn, mut bg) in &mut buttons {
        let on_cd = cooldowns.remaining(btn.0) > 0.0;
        let is_hovered = hovered.is_some_and(|h| h.get());
        if pressed.is_some() {
            bg.0 = Color::srgba(0.46, 0.34, 0.12, 0.96);
        } else if is_hovered {
            bg.0 = if on_cd {
                Color::srgba(0.22, 0.14, 0.14, 0.90)
            } else {
                Color::srgba(0.28, 0.22, 0.12, 0.95)
            };
        } else {
            bg.0 = if on_cd {
                Color::srgba(0.12, 0.10, 0.10, 0.65)
            } else {
                Color::srgba(0.14, 0.12, 0.10, 0.92)
            };
        }
    }

    if let Ok(mut bg) = rally_btn.single_mut() {
        bg.0 = if data.build_state.rally_mode {
            Color::srgba(0.24, 0.46, 0.88, 0.98)
        } else {
            Color::srgba(0.10, 0.18, 0.34, 0.92)
        };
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
            "Drag to pan · Pinch to zoom · Tap to inspect · Raise Banners · Cast Miracles",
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
            BackgroundColor(Color::srgba(0.04, 0.05, 0.08, 0.68)),
        ))
        .with_children(|root| {
            root.spawn((
                Text::new(title),
                TextFont {
                    font_size: FontSize::Px(42.0),
                    ..default()
                },
                TextColor(Color::srgb(0.98, 0.82, 0.34)),
            ));
            root.spawn((
                Text::new(subtitle),
                TextFont {
                    font_size: FontSize::Px(17.0),
                    ..default()
                },
                TextColor(Color::srgb(0.92, 0.90, 0.84)),
            ));
            root.spawn((
                Button,
                StartButton,
                Node {
                    padding: UiRect::axes(Val::Px(38.0), Val::Px(16.0)),
                    border: UiRect::all(Val::Px(2.0)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.24, 0.16, 0.06, 0.96)),
                BorderColor::all(Color::srgb(0.98, 0.80, 0.30)),
            ))
            .observe(
                |_click: On<PointerClick>, mut next_state: ResMut<NextState<GameState>>| {
                    next_state.set(GameState::Playing);
                },
            )
            .with_children(|btn| {
                btn.spawn((
                    Text::new(button_label),
                    TextFont {
                        font_size: FontSize::Px(22.0),
                        ..default()
                    },
                    TextColor(Color::srgb(1.0, 0.94, 0.76)),
                ));
            });
        });
}

pub fn despawn_state_overlay(mut commands: Commands, existing: Query<Entity, With<OverlayRoot>>) {
    for entity in &existing {
        commands.entity(entity).despawn();
    }
}

/// Handles pause hotkeys (`Esc` / `P`) and quick start (`Enter` / `Space`).
pub fn handle_state_transitions(
    keys: Res<ButtonInput<KeyCode>>,
    state: Res<State<GameState>>,
    mut next_state: ResMut<NextState<GameState>>,
) {
    if keys.just_pressed(KeyCode::KeyP) || keys.just_pressed(KeyCode::Escape) {
        match state.get() {
            GameState::Playing => next_state.set(GameState::Paused),
            GameState::Paused => next_state.set(GameState::Playing),
            _ => {}
        }
    }

    if (keys.just_pressed(KeyCode::Enter) || keys.just_pressed(KeyCode::Space))
        && *state.get() != GameState::Playing
    {
        next_state.set(GameState::Playing);
    }
}
