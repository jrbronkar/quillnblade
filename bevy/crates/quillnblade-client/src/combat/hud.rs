use bevy::asset::RenderAssetUsages;
use bevy::image::ImageSampler;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use quillnblade_core::{Scope, SentinelPhase};

use crate::camera::PlayerRig;
use crate::combat::state::CombatState;

// Gothic dark-fantasy / Elden-inspired palette matching Oakhaven & the Colossal Citadel
const GOLD_BRIGHT: Color = Color::srgb(0.86, 0.72, 0.40);
const GOLD_HAIRLINE: Color = Color::srgba(0.74, 0.61, 0.34, 0.78);
const GOLD_FAINT: Color = Color::srgba(0.72, 0.60, 0.34, 0.42);
const IRON_TROUGH: Color = Color::srgba(0.05, 0.05, 0.07, 0.78);
const IRON_SLOT: Color = Color::srgba(0.05, 0.05, 0.07, 0.72);
const PARCHMENT: Color = Color::srgb(0.93, 0.89, 0.78);
const PARCHMENT_SOFT: Color = Color::srgba(0.86, 0.82, 0.72, 0.86);
const CRIMSON_HP: Color = Color::srgb(0.68, 0.16, 0.15);
const INK_AZURE: Color = Color::srgb(0.20, 0.52, 0.68);
const STAMINA_MOSS: Color = Color::srgb(0.36, 0.56, 0.25);
const INK_GLOW: Color = Color::srgb(0.38, 0.88, 0.86);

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
pub struct PlayerHpFill;

#[derive(Component)]
pub struct PlayerInkFill;

#[derive(Component)]
pub struct PlayerStaminaFill;

#[derive(Component)]
pub struct ConcentrationBadge;

#[derive(Component)]
pub struct InkCountText;

#[derive(Component)]
pub struct ScopeLabelText;

#[derive(Component)]
pub struct SwapKeyText;

#[derive(Component)]
pub struct CombatBannerText;

#[derive(Component)]
pub struct QuickKeysText;

/// Procedurally paints a crisp 48x48 ornate golden compass-rose medallion (top-left crest).
fn build_medallion_image() -> Image {
    let size = 48usize;
    let mut data = vec![0u8; size * size * 4];
    let c = (size as f32 - 1.0) * 0.5;

    for y in 0..size {
        for x in 0..size {
            let dx = x as f32 - c;
            let dy = y as f32 - c;
            let r = dx.hypot(dy);
            let ax = dx.abs();
            let ay = dy.abs();
            let diag = (ax - ay).abs() * 0.7071;

            let mut col = [0u8, 0, 0, 0];

            // Dark circular medallion plate
            if r <= 20.0 {
                col = [14, 15, 20, 225];
            }
            // Inner & outer antique-gold filigree rings
            if (r - 19.5).abs() <= 1.25 || (r - 15.2).abs() <= 0.9 || (r - 6.5).abs() <= 0.9 {
                col = [212, 178, 98, 255];
            }
            // Primary 4-point compass star (N/S/E/W)
            let on_cardinal = (ax < (23.0 - ay) * 0.22 && ay <= 22.8)
                || (ay < (23.0 - ax) * 0.22 && ax <= 22.8);
            if on_cardinal {
                col = [232, 202, 122, 255];
            }
            // Secondary 4-point diagonal rays
            let on_diag = diag < (18.5 - r) * 0.24 && r <= 18.2 && r >= 4.0;
            if on_diag && col[3] < 250 {
                col = [176, 142, 74, 240];
            }
            // Central jewel core
            if r <= 3.6 {
                col = [96, 212, 208, 255];
            }
            if r <= 1.6 {
                col = [245, 236, 198, 255];
            }

            let idx = (y * size + x) * 4;
            data[idx..idx + 4].copy_from_slice(&col);
        }
    }

    let mut img = Image::new(
        Extent3d {
            width: size as u32,
            height: size as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    img.sampler = ImageSampler::linear();
    img
}

/// Procedurally paints a warm glowing dark-fantasy torch/cinder vial icon for the bottom-left slot.
fn build_torch_icon_image() -> Image {
    let size = 40usize;
    let mut data = vec![0u8; size * size * 4];
    let cx = (size as f32 - 1.0) * 0.5;

    for y in 0..size {
        for x in 0..size {
            let dx = x as f32 - cx;
            let yf = y as f32;
            let mut col = [0u8, 0, 0, 0];

            // Soft warm ember glow behind the flame
            let glow_d = dx.hypot(yf - 14.0);
            if glow_d < 16.0 {
                let a = ((1.0 - glow_d / 16.0).powf(2.0) * 115.0) as u8;
                col = [235, 122, 32, a];
            }

            // Wooden torch handle (bottom)
            if yf >= 21.0 && yf <= 35.0 && dx.abs() <= 2.3 {
                col = [96, 62, 36, 255];
            }
            // Brass brazier collar & cup
            if yf >= 18.0 && yf <= 22.5 && dx.abs() <= 5.5 - (yf - 18.0) * 0.6 {
                col = [204, 166, 86, 255];
            }
            // Outer orange flame teardrop
            let fy = (19.0 - yf) / 14.5;
            if fy >= 0.0 && fy <= 1.0 {
                let half_w = (1.0 - fy).powf(0.65) * 6.4 * (fy * 3.2).min(1.0);
                if dx.abs() <= half_w {
                    col = [245, 130, 30, 255];
                }
                // Inner bright golden core
                let core_w = (1.0 - fy).powf(0.8) * 3.4 * (fy * 3.5).min(1.0);
                if dx.abs() <= core_w && fy < 0.78 {
                    col = [255, 232, 138, 255];
                }
            }

            let idx = (y * size + x) * 4;
            data[idx..idx + 4].copy_from_slice(&col);
        }
    }

    let mut img = Image::new(
        Extent3d {
            width: size as u32,
            height: size as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    img.sampler = ImageSampler::linear();
    img
}

pub fn setup_combat_hud(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let medallion_handle = images.add(build_medallion_image());
    let torch_icon_handle = images.add(build_torch_icon_image());

    // 1. TOP-LEFT: Ornate Gold Medallion + 3 Razor-Thin Stepped Horizontal Bars (HP / Ink / Stamina)
    commands
        .spawn(Node {
            position_type: PositionType::Absolute,
            left: Val::Px(20.0),
            top: Val::Px(16.0),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(5.0),
            ..default()
        })
        .with_children(|corner| {
            corner
                .spawn(Node {
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(4.0),
                    ..default()
                })
                .with_children(|row| {
                    // Ornate golden compass-rose crest medallion
                    row.spawn((
                        Node {
                            width: Val::Px(46.0),
                            height: Val::Px(46.0),
                            ..default()
                        },
                        ImageNode::new(medallion_handle),
                    ));

                    // 3 stepped hairline bars extending right from the medallion (no enclosing box!)
                    row.spawn(Node {
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(5.0),
                        margin: UiRect::left(Val::Px(-4.0)),
                        ..default()
                    })
                    .with_children(|bars| {
                        // HP bar (longest, crimson)
                        bars.spawn((
                            Node {
                                width: Val::Px(214.0),
                                height: Val::Px(8.0),
                                border: UiRect::all(Val::Px(1.0)),
                                ..default()
                            },
                            BorderColor::all(GOLD_HAIRLINE),
                            BackgroundColor(IRON_TROUGH),
                        ))
                        .with_children(|b| {
                            b.spawn((
                                Node {
                                    width: Val::Percent(100.0),
                                    height: Val::Percent(100.0),
                                    ..default()
                                },
                                BackgroundColor(CRIMSON_HP),
                                PlayerHpFill,
                            ));
                        });

                        // Ink bar (medium, deep azure-teal)
                        bars.spawn((
                            Node {
                                width: Val::Px(148.0),
                                height: Val::Px(6.5),
                                border: UiRect::all(Val::Px(1.0)),
                                ..default()
                            },
                            BorderColor::all(GOLD_HAIRLINE),
                            BackgroundColor(IRON_TROUGH),
                        ))
                        .with_children(|b| {
                            b.spawn((
                                Node {
                                    width: Val::Percent(100.0),
                                    height: Val::Percent(100.0),
                                    ..default()
                                },
                                BackgroundColor(INK_AZURE),
                                PlayerInkFill,
                            ));
                        });

                        // Stamina bar (medium-long, earthy emerald)
                        bars.spawn((
                            Node {
                                width: Val::Px(176.0),
                                height: Val::Px(6.5),
                                border: UiRect::all(Val::Px(1.0)),
                                ..default()
                            },
                            BorderColor::all(GOLD_HAIRLINE),
                            BackgroundColor(IRON_TROUGH),
                        ))
                        .with_children(|b| {
                            b.spawn((
                                Node {
                                    width: Val::Percent(100.0),
                                    height: Val::Percent(100.0),
                                    ..default()
                                },
                                BackgroundColor(STAMINA_MOSS),
                                PlayerStaminaFill,
                            ));
                        });
                    });
                });

            // Subtle Concentration indicator (hidden unless holding Shadow Pin)
            corner.spawn((
                Node {
                    margin: UiRect::left(Val::Px(50.0)),
                    ..default()
                },
                Text::new("✦ CONCENTRATION · SHADOW PIN"),
                TextFont {
                    font_size: 11.0,
                    ..default()
                },
                TextColor(INK_GLOW),
                Visibility::Hidden,
                ConcentrationBadge,
            ));
        });

    // 2. TOP-CENTER (Exploration): Whisper-thin Elden-style horizontal golden compass line (no box!)
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(14.0),
                left: Val::Percent(32.0),
                width: Val::Percent(36.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: Val::Px(3.0),
                ..default()
            },
            CompassHudRoot,
        ))
        .with_children(|compass| {
            compass.spawn((
                Text::new("W       ·       N       ·       E"),
                TextFont {
                    font_size: 12.0,
                    ..default()
                },
                TextColor(PARCHMENT_SOFT),
                CompassText,
            ));
            // Whisper-thin antique-gold hairline
            compass.spawn((
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Px(1.0),
                    ..default()
                },
                BackgroundColor(GOLD_FAINT),
            ));
        });

    // 3. TOP-CENTER (Boss Fight): Souls/Elden-style Ornate Boss Bar
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(14.0),
                left: Val::Percent(24.0),
                width: Val::Percent(52.0),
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
                    height: Val::Px(9.0),
                    border: UiRect::all(Val::Px(1.0)),
                    padding: UiRect::all(Val::Px(1.0)),
                    ..default()
                },
                BorderColor::all(GOLD_BRIGHT),
                BackgroundColor(IRON_TROUGH),
            ))
            .with_children(|bar| {
                bar.spawn((
                    Node {
                        width: Val::Percent(100.0),
                        height: Val::Percent(100.0),
                        ..default()
                    },
                    BackgroundColor(CRIMSON_HP),
                    BossHpFill,
                ));
            });
        });

    // 4. UPPER-CENTER: Floating parchment-gold combat toast (no background box)
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(54.0),
            width: Val::Percent(100.0),
            justify_content: JustifyContent::Center,
            ..default()
        },
        Text::new(""),
        TextFont {
            font_size: 15.0,
            ..default()
        },
        TextColor(GOLD_BRIGHT),
        TextLayout::new_with_justify(Justify::Center),
        CombatBannerText,
    ));

    // 5. BOTTOM-LEFT: Gold-framed Torch / Ink Crest Slot (inspired by Vesper Flask slot)
    commands
        .spawn(Node {
            position_type: PositionType::Absolute,
            left: Val::Px(24.0),
            bottom: Val::Px(22.0),
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::End,
            column_gap: Val::Px(10.0),
            ..default()
        })
        .with_children(|slot_row| {
            // Double-gold framed square icon box
            slot_row
                .spawn((
                    Node {
                        width: Val::Px(52.0),
                        height: Val::Px(52.0),
                        border: UiRect::all(Val::Px(1.5)),
                        padding: UiRect::all(Val::Px(3.0)),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BorderColor::all(GOLD_HAIRLINE),
                    BackgroundColor(IRON_SLOT),
                ))
                .with_children(|outer| {
                    outer
                        .spawn((
                            Node {
                                width: Val::Percent(100.0),
                                height: Val::Percent(100.0),
                                border: UiRect::all(Val::Px(1.0)),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                ..default()
                            },
                            BorderColor::all(GOLD_FAINT),
                        ))
                        .with_children(|inner| {
                            inner.spawn((
                                Node {
                                    width: Val::Px(36.0),
                                    height: Val::Px(36.0),
                                    ..default()
                                },
                                ImageNode::new(torch_icon_handle),
                            ));
                        });

                    // Ink charge count in bottom-right corner of the slot
                    outer.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            right: Val::Px(4.0),
                            bottom: Val::Px(2.0),
                            ..default()
                        },
                        Text::new("4"),
                        TextFont {
                            font_size: 13.0,
                            ..default()
                        },
                        TextColor(PARCHMENT),
                        InkCountText,
                    ));
                });

            // Minimal key-cap + label beside the square crest
            slot_row
                .spawn(Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(5.0),
                    margin: UiRect::bottom(Val::Px(3.0)),
                    ..default()
                })
                .with_children(|meta| {
                    // Row A: [1] Torch Flame
                    meta.spawn(Node {
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(7.0),
                        ..default()
                    })
                    .with_children(|r| {
                        r.spawn((
                            Node {
                                padding: UiRect::axes(Val::Px(5.0), Val::Px(1.0)),
                                border: UiRect::all(Val::Px(1.0)),
                                ..default()
                            },
                            BorderColor::all(GOLD_FAINT),
                            BackgroundColor(IRON_SLOT),
                        ))
                        .with_children(|k| {
                            k.spawn((
                                Text::new("1"),
                                TextFont {
                                    font_size: 11.0,
                                    ..default()
                                },
                                TextColor(PARCHMENT),
                            ));
                        });
                        r.spawn((
                            Text::new("Torch Flame"),
                            TextFont {
                                font_size: 13.0,
                                ..default()
                            },
                            TextColor(PARCHMENT_SOFT),
                        ));
                    });

                    // Row B: [TAB] Quill / Blade View
                    meta.spawn(Node {
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(7.0),
                        ..default()
                    })
                    .with_children(|r| {
                        r.spawn((
                            Node {
                                padding: UiRect::axes(Val::Px(5.0), Val::Px(1.0)),
                                border: UiRect::all(Val::Px(1.0)),
                                ..default()
                            },
                            BorderColor::all(GOLD_FAINT),
                            BackgroundColor(IRON_SLOT),
                        ))
                        .with_children(|k| {
                            k.spawn((
                                Text::new("TAB"),
                                TextFont {
                                    font_size: 10.0,
                                    ..default()
                                },
                                TextColor(GOLD_BRIGHT),
                                SwapKeyText,
                            ));
                        });
                        r.spawn((
                            Text::new("Quill View"),
                            TextFont {
                                font_size: 12.0,
                                ..default()
                            },
                            TextColor(INK_GLOW),
                            ScopeLabelText,
                        ));
                    });
                });
        });

    // 6. BOTTOM-RIGHT: Ultra-minimal gothic hairline strip for quick actions (no heavy box!)
    commands
        .spawn(Node {
            position_type: PositionType::Absolute,
            right: Val::Px(24.0),
            bottom: Val::Px(22.0),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::End,
            row_gap: Val::Px(4.0),
            ..default()
        })
        .with_children(|br| {
            br.spawn((
                Text::new("LMB Draw  ·  RMB Cleave  ·  F Talk  ·  5 Citadel"),
                TextFont {
                    font_size: 12.0,
                    ..default()
                },
                TextColor(PARCHMENT_SOFT),
                QuickKeysText,
            ));
            br.spawn((
                Node {
                    width: Val::Px(250.0),
                    height: Val::Px(1.0),
                    ..default()
                },
                BackgroundColor(GOLD_FAINT),
            ));
        });
}

fn compass_label(yaw: f32) -> String {
    let deg = ((-yaw.to_degrees()).rem_euclid(360.0) / 45.0).round() as usize % 8;
    match deg {
        0 => "NW       ·       N       ·       NE",
        1 => "N       ·       NE       ·       E",
        2 => "NE       ·       E       ·       SE",
        3 => "E       ·       SE       ·       S",
        4 => "SE       ·       S       ·       SW",
        5 => "S       ·       SW       ·       W",
        6 => "SW       ·       W       ·       NW",
        _ => "W       ·       NW       ·       N",
    }
    .to_string()
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn update_combat_hud(
    rig: Res<PlayerRig>,
    combat: Res<CombatState>,
    mut boss_root_q: Query<
        &mut Visibility,
        (
            With<BossHudRoot>,
            Without<CompassHudRoot>,
            Without<ConcentrationBadge>,
        ),
    >,
    mut compass_root_q: Query<
        &mut Visibility,
        (
            With<CompassHudRoot>,
            Without<BossHudRoot>,
            Without<ConcentrationBadge>,
        ),
    >,
    mut conc_q: Query<
        &mut Visibility,
        (
            With<ConcentrationBadge>,
            Without<BossHudRoot>,
            Without<CompassHudRoot>,
        ),
    >,
    mut boss_fill_q: Query<
        &mut Node,
        (
            With<BossHpFill>,
            Without<PlayerHpFill>,
            Without<PlayerInkFill>,
            Without<PlayerStaminaFill>,
        ),
    >,
    mut hp_fill_q: Query<
        &mut Node,
        (
            With<PlayerHpFill>,
            Without<BossHpFill>,
            Without<PlayerInkFill>,
            Without<PlayerStaminaFill>,
        ),
    >,
    mut ink_fill_q: Query<
        &mut Node,
        (
            With<PlayerInkFill>,
            Without<BossHpFill>,
            Without<PlayerHpFill>,
            Without<PlayerStaminaFill>,
        ),
    >,
    mut stam_fill_q: Query<
        &mut Node,
        (
            With<PlayerStaminaFill>,
            Without<BossHpFill>,
            Without<PlayerHpFill>,
            Without<PlayerInkFill>,
        ),
    >,
    mut boss_text_q: Query<
        &mut Text,
        (
            With<BossStatusText>,
            Without<CompassText>,
            Without<InkCountText>,
            Without<ScopeLabelText>,
            Without<SwapKeyText>,
            Without<CombatBannerText>,
            Without<QuickKeysText>,
        ),
    >,
    mut compass_text_q: Query<
        &mut Text,
        (
            With<CompassText>,
            Without<BossStatusText>,
            Without<InkCountText>,
            Without<ScopeLabelText>,
            Without<SwapKeyText>,
            Without<CombatBannerText>,
            Without<QuickKeysText>,
        ),
    >,
    mut ink_count_q: Query<
        &mut Text,
        (
            With<InkCountText>,
            Without<BossStatusText>,
            Without<CompassText>,
            Without<ScopeLabelText>,
            Without<SwapKeyText>,
            Without<CombatBannerText>,
            Without<QuickKeysText>,
        ),
    >,
    mut scope_label_q: Query<
        (&mut Text, &mut TextColor),
        (
            With<ScopeLabelText>,
            Without<BossStatusText>,
            Without<CompassText>,
            Without<InkCountText>,
            Without<SwapKeyText>,
            Without<CombatBannerText>,
            Without<QuickKeysText>,
        ),
    >,
    mut swap_key_q: Query<
        &mut Text,
        (
            With<SwapKeyText>,
            Without<BossStatusText>,
            Without<CompassText>,
            Without<InkCountText>,
            Without<ScopeLabelText>,
            Without<CombatBannerText>,
            Without<QuickKeysText>,
        ),
    >,
    mut banner_text_q: Query<
        &mut Text,
        (
            With<CombatBannerText>,
            Without<BossStatusText>,
            Without<CompassText>,
            Without<InkCountText>,
            Without<ScopeLabelText>,
            Without<SwapKeyText>,
            Without<QuickKeysText>,
        ),
    >,
    mut quick_keys_q: Query<
        &mut Text,
        (
            With<QuickKeysText>,
            Without<BossStatusText>,
            Without<CompassText>,
            Without<InkCountText>,
            Without<ScopeLabelText>,
            Without<SwapKeyText>,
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

    // Smooth stepped hairline bars (HP, Ink, Stamina)
    if let Ok(mut fill) = hp_fill_q.single_mut() {
        let pct = (combat.resources.hp / combat.resources.max_hp).clamp(0.0, 1.0) * 100.0;
        fill.width = Val::Percent(pct);
    }
    if let Ok(mut fill) = ink_fill_q.single_mut() {
        let ink_val = (combat.resources.ink as f32 + combat.resources.ink_progress)
            / (combat.resources.max_ink as f32);
        fill.width = Val::Percent(ink_val.clamp(0.0, 1.0) * 100.0);
    }
    if let Ok(mut fill) = stam_fill_q.single_mut() {
        let pct = (combat.resources.stamina / combat.resources.max_stamina).clamp(0.0, 1.0) * 100.0;
        fill.width = Val::Percent(pct);
    }

    if let Ok(mut text) = ink_count_q.single_mut() {
        let s = combat.resources.ink.to_string();
        if text.0 != s {
            text.0 = s;
        }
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

    if let Ok((mut text, mut color)) = scope_label_q.single_mut() {
        let (label, col) = match rig.target_scope {
            Scope::Quill => ("Quill View", INK_GLOW),
            Scope::Blade => ("Blade View", GOLD_BRIGHT),
        };
        if text.0 != label {
            text.0 = label.to_string();
        }
        *color = TextColor(col);
    }

    if let Ok(mut text) = swap_key_q.single_mut() {
        let swap = if combat.resources.swap_cooldown > 0.05 {
            format!("{:.1}s", combat.resources.swap_cooldown)
        } else {
            "TAB".to_string()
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

    if let Ok(mut keys) = quick_keys_q.single_mut() {
        let msg = match rig.target_scope {
            Scope::Quill => "LMB Draw  ·  RMB Cleave  ·  F Talk  ·  5 Citadel",
            Scope::Blade => "LMB Blade  ·  RMB Parry  ·  F Talk  ·  5 Citadel",
        };
        if keys.0 != msg {
            keys.0 = msg.to_string();
        }
    }
}
