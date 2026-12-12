use bevy::prelude::*;
use quillnblade_core::{MAX_INK_CHARGES, Scope, SentinelPhase};

use crate::camera::PlayerRig;
use crate::combat::state::CombatState;

// Shared Quill & Blade illustrated dark-fantasy UI palette
const IRON_BG: Color = Color::srgba(0.06, 0.06, 0.09, 0.72);
const IRON_DEEP: Color = Color::srgba(0.04, 0.04, 0.06, 0.88);
const BRASS_BORDER: Color = Color::srgba(0.76, 0.61, 0.31, 0.85);
const BRASS_DIM: Color = Color::srgba(0.45, 0.37, 0.22, 0.55);
const PARCHMENT: Color = Color::srgb(0.94, 0.89, 0.76);
const PARCHMENT_MUTED: Color = Color::srgba(0.78, 0.74, 0.65, 0.82);
const CRIMSON_FILL: Color = Color::srgb(0.78, 0.16, 0.19);
const CRIMSON_HALF: Color = Color::srgb(0.46, 0.11, 0.14);
const CRIMSON_EMPTY: Color = Color::srgba(0.14, 0.07, 0.08, 0.75);
const STAMINA_FILL: Color = Color::srgb(0.36, 0.74, 0.44);
const INK_TEAL: Color = Color::srgb(0.24, 0.84, 0.82);
const INK_EMPTY: Color = Color::srgba(0.09, 0.14, 0.17, 0.75);
const GOLD_ACCENT: Color = Color::srgb(0.95, 0.76, 0.32);

const HEART_CRESTS: usize = 5;

#[derive(Component)]
pub struct BossHudRoot;

#[derive(Component)]
pub struct BossHpFill;

#[derive(Component)]
pub struct BossStatusText;

#[derive(Component)]
pub struct CompassHudRoot;

#[derive(Component)]
pub struct CompassText;

#[derive(Component)]
pub struct HeartCrest(pub usize);

#[derive(Component)]
pub struct InkGem(pub u32);

#[derive(Component)]
pub struct PlayerStaminaFill;

#[derive(Component)]
pub struct ConcentrationBadge;

#[derive(Component)]
pub struct ScopeBadgeText;

#[derive(Component)]
pub struct SwapCooldownText;

#[derive(Component)]
pub struct CombatBannerText;

#[derive(Component)]
pub struct ControlsHintText;

pub fn setup_combat_hud(mut commands: Commands) {
    // 1. TOP-LEFT: Zelda-inspired Vitality Crests (5 ruby hearts) + Skyrim Stamina + Ink Phials
    commands
        .spawn(Node {
            position_type: PositionType::Absolute,
            left: Val::Px(20.0),
            top: Val::Px(18.0),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(7.0),
            ..default()
        })
        .with_children(|root| {
            // Row 1: 5 framed crimson vitality crests
            root.spawn(Node {
                flex_direction: FlexDirection::Row,
                column_gap: Val::Px(6.0),
                align_items: AlignItems::Center,
                ..default()
            })
            .with_children(|row| {
                for i in 0..HEART_CRESTS {
                    row.spawn((
                        Node {
                            width: Val::Px(16.0),
                            height: Val::Px(16.0),
                            border: UiRect::all(Val::Px(1.5)),
                            ..default()
                        },
                        BorderRadius::all(Val::Px(4.0)),
                        BorderColor::all(BRASS_BORDER),
                        BackgroundColor(CRIMSON_FILL),
                        HeartCrest(i),
                    ));
                }
            });

            // Row 2: Sleek tarnished-gold framed Stamina bar (Skyrim-style)
            root.spawn((
                Node {
                    width: Val::Px(132.0),
                    height: Val::Px(7.0),
                    border: UiRect::all(Val::Px(1.0)),
                    padding: UiRect::all(Val::Px(1.0)),
                    ..default()
                },
                BorderRadius::all(Val::Px(3.0)),
                BorderColor::all(BRASS_DIM),
                BackgroundColor(IRON_DEEP),
            ))
            .with_children(|bar| {
                bar.spawn((
                    Node {
                        width: Val::Percent(100.0),
                        height: Val::Percent(100.0),
                        ..default()
                    },
                    BorderRadius::all(Val::Px(2.0)),
                    BackgroundColor(STAMINA_FILL),
                    PlayerStaminaFill,
                ));
            });

            // Row 3: 4 luminous teal Ink Phials + optional Concentration seal
            root.spawn(Node {
                flex_direction: FlexDirection::Row,
                column_gap: Val::Px(6.0),
                align_items: AlignItems::Center,
                margin: UiRect::top(Val::Px(1.0)),
                ..default()
            })
            .with_children(|row| {
                for i in 0..MAX_INK_CHARGES {
                    row.spawn((
                        Node {
                            width: Val::Px(13.0),
                            height: Val::Px(13.0),
                            border: UiRect::all(Val::Px(1.5)),
                            ..default()
                        },
                        BorderRadius::all(Val::Px(7.0)),
                        BorderColor::all(BRASS_BORDER),
                        BackgroundColor(INK_TEAL),
                        InkGem(i),
                    ));
                }

                row.spawn((
                    Node {
                        margin: UiRect::left(Val::Px(6.0)),
                        padding: UiRect::axes(Val::Px(6.0), Val::Px(2.0)),
                        border: UiRect::all(Val::Px(1.0)),
                        ..default()
                    },
                    BorderRadius::all(Val::Px(3.0)),
                    BorderColor::all(INK_TEAL),
                    BackgroundColor(IRON_BG),
                    Visibility::Hidden,
                    ConcentrationBadge,
                ))
                .with_children(|badge| {
                    badge.spawn((
                        Text::new("CONCENTRATION"),
                        TextFont {
                            font_size: 10.0,
                            ..default()
                        },
                        TextColor(INK_TEAL),
                    ));
                });
            });
        });

    // 2. TOP-CENTER (Exploration): Skyrim-inspired minimalist compass bar
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(14.0),
                left: Val::Percent(34.0),
                width: Val::Percent(32.0),
                justify_content: JustifyContent::Center,
                padding: UiRect::axes(Val::Px(14.0), Val::Px(4.0)),
                border: UiRect::vertical(Val::Px(1.0)),
                ..default()
            },
            BorderColor::all(BRASS_DIM),
            BackgroundColor(Color::srgba(0.05, 0.05, 0.08, 0.48)),
            CompassHudRoot,
        ))
        .with_children(|compass| {
            compass.spawn((
                Text::new("W   ·   N ◆   ·   E"),
                TextFont {
                    font_size: 13.0,
                    ..default()
                },
                TextColor(PARCHMENT_MUTED),
                CompassText,
            ));
        });

    // 3. TOP-CENTER (Boss Fight): Ornate Dark-Fantasy Boss Health Bar
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(14.0),
                left: Val::Percent(24.0),
                width: Val::Percent(52.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: Val::Px(5.0),
                ..default()
            },
            Visibility::Hidden,
            BossHudRoot,
        ))
        .with_children(|boss| {
            boss.spawn((
                Text::new("HOLLOW SENTINEL"),
                TextFont {
                    font_size: 15.0,
                    ..default()
                },
                TextColor(PARCHMENT),
                BossStatusText,
            ));
            boss.spawn((
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Px(13.0),
                    border: UiRect::all(Val::Px(1.5)),
                    padding: UiRect::all(Val::Px(2.0)),
                    ..default()
                },
                BorderRadius::all(Val::Px(3.0)),
                BorderColor::all(BRASS_BORDER),
                BackgroundColor(IRON_DEEP),
            ))
            .with_children(|bar| {
                bar.spawn((
                    Node {
                        width: Val::Percent(100.0),
                        height: Val::Percent(100.0),
                        ..default()
                    },
                    BorderRadius::all(Val::Px(1.5)),
                    BackgroundColor(CRIMSON_FILL),
                    BossHpFill,
                ));
            });
        });

    // 4. UPPER-CENTER: Floating parchment-gold combat toast (no harsh box)
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(58.0),
            width: Val::Percent(100.0),
            justify_content: JustifyContent::Center,
            ..default()
        },
        Text::new(""),
        TextFont {
            font_size: 16.0,
            ..default()
        },
        TextColor(GOLD_ACCENT),
        TextLayout::new_with_justify(Justify::Center),
        CombatBannerText,
    ));

    // 5. BOTTOM-CENTER: Minimalist Scope Medallion + Key-Cap Action Strip
    commands
        .spawn(Node {
            position_type: PositionType::Absolute,
            bottom: Val::Px(16.0),
            width: Val::Percent(100.0),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        })
        .with_children(|bar| {
            bar.spawn((
                Node {
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(12.0),
                    padding: UiRect::axes(Val::Px(14.0), Val::Px(6.0)),
                    border: UiRect::all(Val::Px(1.0)),
                    ..default()
                },
                BorderRadius::all(Val::Px(6.0)),
                BorderColor::all(BRASS_DIM),
                BackgroundColor(IRON_BG),
            ))
            .with_children(|pill| {
                // Scope Crest label
                pill.spawn((
                    Text::new("QUILL"),
                    TextFont {
                        font_size: 12.0,
                        ..default()
                    },
                    TextColor(INK_TEAL),
                    ScopeBadgeText,
                ));

                // Tab cooldown / ready indicator
                pill.spawn((
                    Text::new("[TAB]"),
                    TextFont {
                        font_size: 11.0,
                        ..default()
                    },
                    TextColor(GOLD_ACCENT),
                    SwapCooldownText,
                ));

                // Subtle vertical divider
                pill.spawn((
                    Node {
                        width: Val::Px(1.0),
                        height: Val::Px(14.0),
                        ..default()
                    },
                    BackgroundColor(BRASS_DIM),
                ));

                // Compact contextual key hints
                pill.spawn((
                    Text::new(""),
                    TextFont {
                        font_size: 12.0,
                        ..default()
                    },
                    TextColor(PARCHMENT_MUTED),
                    ControlsHintText,
                ));
            });
        });
}

fn compass_label(yaw: f32) -> String {
    // yaw == 0 faces north (-Z), increasing yaw turns left (west).
    let deg = ((-yaw.to_degrees()).rem_euclid(360.0) / 45.0).round() as usize % 8;
    match deg {
        0 => "NW   ·   [N ◆]   ·   NE",
        1 => "N ◆   ·   [NE]   ·   E",
        2 => "NE   ·   [E]   ·   SE",
        3 => "E   ·   [SE]   ·   S",
        4 => "SE   ·   [S]   ·   SW",
        5 => "S   ·   [SW]   ·   W",
        6 => "SW   ·   [W]   ·   NW",
        _ => "W   ·   [NW]   ·   N ◆",
    }
    .to_string()
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn update_combat_hud(
    rig: Res<PlayerRig>,
    combat: Res<CombatState>,
    mut boss_root_q: Query<&mut Visibility, (With<BossHudRoot>, Without<CompassHudRoot>, Without<ConcentrationBadge>)>,
    mut compass_root_q: Query<&mut Visibility, (With<CompassHudRoot>, Without<BossHudRoot>, Without<ConcentrationBadge>)>,
    mut conc_q: Query<&mut Visibility, (With<ConcentrationBadge>, Without<BossHudRoot>, Without<CompassHudRoot>)>,
    mut boss_fill_q: Query<&mut Node, (With<BossHpFill>, Without<PlayerStaminaFill>)>,
    mut stam_fill_q: Query<&mut Node, (With<PlayerStaminaFill>, Without<BossHpFill>)>,
    mut hearts_q: Query<(&HeartCrest, &mut BackgroundColor, &mut BorderColor), Without<InkGem>>,
    mut ink_q: Query<(&InkGem, &mut BackgroundColor, &mut BorderColor), Without<HeartCrest>>,
    mut boss_text_q: Query<
        &mut Text,
        (
            With<BossStatusText>,
            Without<CompassText>,
            Without<ScopeBadgeText>,
            Without<SwapCooldownText>,
            Without<CombatBannerText>,
            Without<ControlsHintText>,
        ),
    >,
    mut compass_text_q: Query<
        &mut Text,
        (
            With<CompassText>,
            Without<BossStatusText>,
            Without<ScopeBadgeText>,
            Without<SwapCooldownText>,
            Without<CombatBannerText>,
            Without<ControlsHintText>,
        ),
    >,
    mut scope_text_q: Query<
        (&mut Text, &mut TextColor),
        (
            With<ScopeBadgeText>,
            Without<BossStatusText>,
            Without<CompassText>,
            Without<SwapCooldownText>,
            Without<CombatBannerText>,
            Without<ControlsHintText>,
        ),
    >,
    mut swap_text_q: Query<
        &mut Text,
        (
            With<SwapCooldownText>,
            Without<BossStatusText>,
            Without<CompassText>,
            Without<ScopeBadgeText>,
            Without<CombatBannerText>,
            Without<ControlsHintText>,
        ),
    >,
    mut banner_text_q: Query<
        &mut Text,
        (
            With<CombatBannerText>,
            Without<BossStatusText>,
            Without<CompassText>,
            Without<ScopeBadgeText>,
            Without<SwapCooldownText>,
            Without<ControlsHintText>,
        ),
    >,
    mut hint_text_q: Query<
        &mut Text,
        (
            With<ControlsHintText>,
            Without<BossStatusText>,
            Without<CompassText>,
            Without<ScopeBadgeText>,
            Without<SwapCooldownText>,
            Without<CombatBannerText>,
        ),
    >,
) {
    // Toggle between Skyrim Compass (exploring) and Boss Bar (Citadel Forecourt)
    if let Ok(mut vis) = boss_root_q.single_mut() {
        *vis = if combat.in_arena {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
    if let Ok(mut vis) = compass_root_q.single_mut() {
        *vis = if combat.in_arena {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        };
    }
    if let Ok(mut vis) = conc_q.single_mut() {
        *vis = if combat.resources.concentration.is_some() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }

    if let Ok(mut text) = compass_text_q.single_mut() {
        let heading = compass_label(rig.yaw);
        if text.0 != heading {
            text.0 = heading;
        }
    }

    // Update 5 Zelda-style Vitality Crests (20 HP per crest)
    let hp_per_crest = combat.resources.max_hp / HEART_CRESTS as f32;
    for (HeartCrest(idx), mut bg, mut border) in &mut hearts_q {
        let filled = (combat.resources.hp - (*idx as f32) * hp_per_crest).clamp(0.0, hp_per_crest);
        if filled >= hp_per_crest * 0.65 {
            *bg = BackgroundColor(CRIMSON_FILL);
            *border = BorderColor::all(BRASS_BORDER);
        } else if filled > 0.5 {
            *bg = BackgroundColor(CRIMSON_HALF);
            *border = BorderColor::all(BRASS_BORDER);
        } else {
            *bg = BackgroundColor(CRIMSON_EMPTY);
            *border = BorderColor::all(BRASS_DIM);
        }
    }

    // Update 4 Ink Phials
    for (InkGem(idx), mut bg, mut border) in &mut ink_q {
        if *idx < combat.resources.ink {
            *bg = BackgroundColor(INK_TEAL);
            *border = BorderColor::all(BRASS_BORDER);
        } else {
            *bg = BackgroundColor(INK_EMPTY);
            *border = BorderColor::all(BRASS_DIM);
        }
    }

    if let Ok(mut fill) = stam_fill_q.single_mut() {
        let pct = (combat.resources.stamina / combat.resources.max_stamina).clamp(0.0, 1.0) * 100.0;
        fill.width = Val::Percent(pct);
    }

    if let Ok(mut fill) = boss_fill_q.single_mut() {
        let pct = (combat.sentinel.hp / combat.sentinel.max_hp).clamp(0.0, 1.0) * 100.0;
        fill.width = Val::Percent(pct);
    }

    if let Ok(mut text) = boss_text_q.single_mut() {
        let status = if !combat.sentinel.is_alive() {
            "HOLLOW SENTINEL  ·  VANQUISHED   [R] Reset"
        } else if combat.sentinel.phase == SentinelPhase::Staggered {
            "HOLLOW SENTINEL  ·  STAGGERED"
        } else if combat.sentinel.ley_line_intact() {
            "HOLLOW SENTINEL  ·  LEY-HEAL ACTIVE"
        } else {
            "HOLLOW SENTINEL  ·  LEY-LINE SEVERED"
        };
        if text.0 != status {
            text.0 = status.to_string();
        }
    }

    if let Ok((mut text, mut color)) = scope_text_q.single_mut() {
        let (label, col) = match rig.target_scope {
            Scope::Quill => ("QUILL", INK_TEAL),
            Scope::Blade => ("BLADE", GOLD_ACCENT),
        };
        if text.0 != label {
            text.0 = label.to_string();
        }
        *color = TextColor(col);
    }

    if let Ok(mut text) = swap_text_q.single_mut() {
        let swap = if combat.resources.swap_cooldown > 0.05 {
            format!("[TAB {:.1}s]", combat.resources.swap_cooldown)
        } else {
            "[TAB]".to_string()
        };
        if text.0 != swap {
            text.0 = swap;
        }
    }

    if let Ok(mut banner) = banner_text_q.single_mut() {
        if banner.0 != combat.status_banner {
            banner.0 = combat.status_banner.clone();
        }
    }

    if let Ok(mut hint) = hint_text_q.single_mut() {
        let msg = match rig.target_scope {
            Scope::Quill => {
                "LMB Drag Wall/Sigil  ·  RMB Cleave  ·  1 Torch  ·  F Talk  ·  5 Citadel"
            }
            Scope::Blade => {
                "LMB Blade  ·  RMB Parry  ·  1 Torch  ·  F Talk  ·  5 Citadel"
            }
        };
        if hint.0 != msg {
            hint.0 = msg.to_string();
        }
    }
}
