use bevy::prelude::*;
use quillnblade_core::{Scope, SentinelPhase};

use crate::camera::PlayerRig;
use crate::combat::state::CombatState;

#[derive(Component)]
pub struct BossHudRoot;

#[derive(Component)]
pub struct BossHpFill;

#[derive(Component)]
pub struct BossStatusText;

#[derive(Component)]
pub struct PlayerHpFill;

#[derive(Component)]
pub struct PlayerStaminaFill;

#[derive(Component)]
pub struct PlayerInkText;

#[derive(Component)]
pub struct CombatBannerText;

#[derive(Component)]
pub struct ControlsHintText;

pub fn setup_combat_hud(mut commands: Commands) {
    // Top-center Hollow Sentinel Boss Bar (visible inside Citadel Forecourt)
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(14.0),
                left: Val::Percent(25.0),
                width: Val::Percent(50.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: Val::Px(4.0),
                ..default()
            },
            Visibility::Hidden,
            BossHudRoot,
        ))
        .with_children(|boss| {
            boss.spawn((
                Text::new("HOLLOW SENTINEL — CITADEL GATEKEEPER"),
                TextFont {
                    font_size: 16.0,
                    ..default()
                },
                TextColor(Color::srgb(0.95, 0.88, 0.72)),
                BossStatusText,
            ));
            boss.spawn((
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Px(12.0),
                    padding: UiRect::all(Val::Px(2.0)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.06, 0.06, 0.09, 0.88)),
            ))
            .with_children(|bar| {
                bar.spawn((
                    Node {
                        width: Val::Percent(100.0),
                        height: Val::Percent(100.0),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.76, 0.16, 0.18)),
                    BossHpFill,
                ));
            });
        });

    // Center-top Combat Toast Banner
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(64.0),
            width: Val::Percent(100.0),
            justify_content: JustifyContent::Center,
            ..default()
        },
        Text::new(""),
        TextFont {
            font_size: 17.0,
            ..default()
        },
        TextColor(Color::srgb(1.0, 0.86, 0.45)),
        TextLayout::new_with_justify(Justify::Center),
        CombatBannerText,
    ));

    // Bottom-left Player Vitals (HP, Stamina, Ink Pips, Concentration, Tab Cooldown)
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(16.0),
                bottom: Val::Px(16.0),
                width: Val::Px(260.0),
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(5.0),
                padding: UiRect::all(Val::Px(10.0)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.06, 0.07, 0.11, 0.78)),
        ))
        .with_children(|panel| {
            // HP bar
            panel
                .spawn((
                    Node {
                        width: Val::Percent(100.0),
                        height: Val::Px(10.0),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.18, 0.08, 0.09)),
                ))
                .with_children(|bar| {
                    bar.spawn((
                        Node {
                            width: Val::Percent(100.0),
                            height: Val::Percent(100.0),
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.82, 0.20, 0.22)),
                        PlayerHpFill,
                    ));
                });

            // Stamina bar
            panel
                .spawn((
                    Node {
                        width: Val::Percent(100.0),
                        height: Val::Px(8.0),
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.12, 0.16, 0.10)),
                ))
                .with_children(|bar| {
                    bar.spawn((
                        Node {
                            width: Val::Percent(100.0),
                            height: Val::Percent(100.0),
                            ..default()
                        },
                        BackgroundColor(Color::srgb(0.32, 0.78, 0.44)),
                        PlayerStaminaFill,
                    ));
                });

            panel.spawn((
                Text::new("INK: ●●●● | TAB READY"),
                TextFont {
                    font_size: 13.0,
                    ..default()
                },
                TextColor(Color::srgb(0.56, 0.92, 0.96)),
                PlayerInkText,
            ));
        });

    // Bottom-right contextual controls hint
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            right: Val::Px(16.0),
            bottom: Val::Px(16.0),
            padding: UiRect::axes(Val::Px(10.0), Val::Px(8.0)),
            ..default()
        },
        BackgroundColor(Color::srgba(0.06, 0.07, 0.11, 0.74)),
        Text::new(""),
        TextFont {
            font_size: 13.0,
            ..default()
        },
        TextColor(Color::srgb(0.86, 0.88, 0.92)),
        ControlsHintText,
    ));
}

#[allow(clippy::too_many_arguments)]
pub fn update_combat_hud(
    rig: Res<PlayerRig>,
    combat: Res<CombatState>,
    mut boss_root_q: Query<&mut Visibility, With<BossHudRoot>>,
    mut boss_fill_q: Query<
        &mut Node,
        (
            With<BossHpFill>,
            Without<PlayerHpFill>,
            Without<PlayerStaminaFill>,
        ),
    >,
    mut boss_text_q: Query<
        &mut Text,
        (
            With<BossStatusText>,
            Without<PlayerInkText>,
            Without<CombatBannerText>,
            Without<ControlsHintText>,
        ),
    >,
    mut hp_fill_q: Query<
        &mut Node,
        (
            With<PlayerHpFill>,
            Without<BossHpFill>,
            Without<PlayerStaminaFill>,
        ),
    >,
    mut stam_fill_q: Query<
        &mut Node,
        (
            With<PlayerStaminaFill>,
            Without<BossHpFill>,
            Without<PlayerHpFill>,
        ),
    >,
    mut ink_text_q: Query<
        &mut Text,
        (
            With<PlayerInkText>,
            Without<BossStatusText>,
            Without<CombatBannerText>,
            Without<ControlsHintText>,
        ),
    >,
    mut banner_text_q: Query<
        &mut Text,
        (
            With<CombatBannerText>,
            Without<BossStatusText>,
            Without<PlayerInkText>,
            Without<ControlsHintText>,
        ),
    >,
    mut hint_text_q: Query<
        &mut Text,
        (
            With<ControlsHintText>,
            Without<BossStatusText>,
            Without<PlayerInkText>,
            Without<CombatBannerText>,
        ),
    >,
) {
    if let Ok(mut vis) = boss_root_q.single_mut() {
        *vis = if combat.in_arena {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }

    if let Ok(mut fill) = boss_fill_q.single_mut() {
        let pct = (combat.sentinel.hp / combat.sentinel.max_hp).clamp(0.0, 1.0) * 100.0;
        fill.width = Val::Percent(pct);
    }

    if let Ok(mut text) = boss_text_q.single_mut() {
        let status = if !combat.sentinel.is_alive() {
            "HOLLOW SENTINEL — VANQUISHED! [R] Reset"
        } else if combat.sentinel.phase == SentinelPhase::Staggered {
            "HOLLOW SENTINEL [STAGGERED]"
        } else if combat.sentinel.ley_line_intact() {
            "HOLLOW SENTINEL [LEY-HEAL ACTIVE — CUT IN 2D]"
        } else {
            "HOLLOW SENTINEL [LEY-LINE SEVERED]"
        };
        if text.0 != status {
            text.0 = status.to_string();
        }
    }

    if let Ok(mut fill) = hp_fill_q.single_mut() {
        let pct = (combat.resources.hp / combat.resources.max_hp).clamp(0.0, 1.0) * 100.0;
        fill.width = Val::Percent(pct);
    }
    if let Ok(mut fill) = stam_fill_q.single_mut() {
        let pct = (combat.resources.stamina / combat.resources.max_stamina).clamp(0.0, 1.0) * 100.0;
        fill.width = Val::Percent(pct);
    }

    if let Ok(mut text) = ink_text_q.single_mut() {
        let mut pips = String::new();
        for i in 0..combat.resources.max_ink {
            pips.push(if i < combat.resources.ink { '●' } else { '○' });
        }
        let swap = if combat.resources.swap_cooldown > 0.05 {
            format!("TAB {:.1}s", combat.resources.swap_cooldown)
        } else {
            "TAB READY".to_string()
        };
        let conc = if combat.resources.concentration.is_some() {
            " | CONC: PIN"
        } else {
            ""
        };
        let line = format!("INK {pips} | {swap}{conc}");
        if text.0 != line {
            text.0 = line;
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
                "QUILL (2D): [LMB Drag] Wall/Sigil | [RMB] Cleave | [1] Torch | [Click] Pin/Cut | [5] Citadel | [2] Feedback"
            }
            Scope::Blade => {
                "BLADE (3D): [LMB] Swing (Aim Up = Crit) | [RMB] Parry (+2 Ink) | [1] Torch Ignite | [5] Citadel | [2] Feedback"
            }
        };
        if hint.0 != msg {
            hint.0 = msg.to_string();
        }
    }
}
