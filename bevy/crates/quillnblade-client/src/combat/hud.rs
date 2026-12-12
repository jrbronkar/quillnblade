use bevy::asset::RenderAssetUsages;
use bevy::image::ImageSampler;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use quillnblade_core::{MAX_INK_CHARGES, Scope, SentinelPhase};

use crate::camera::PlayerRig;
use crate::combat::state::CombatState;
use crate::pixel_art::OCHRE;

// Quill & Blade illustrated storybook palette (shared with Oakhaven traveler, well & Citadel)
const PARCHMENT: Color = Color::srgb(0.93, 0.88, 0.75);
const PARCHMENT_MUTED: Color = Color::srgba(0.84, 0.79, 0.67, 0.84);
const OCHRE_TRIM: Color = Color::srgb_u8(OCHRE[0], OCHRE[1], OCHRE[2]);
const OCHRE_HAIRLINE: Color = Color::srgba(0.82, 0.64, 0.30, 0.72);
const OCHRE_FAINT: Color = Color::srgba(0.76, 0.60, 0.32, 0.38);
const SLATE_INK: Color = Color::srgba(0.07, 0.08, 0.11, 0.78);
const SLATE_SLOT: Color = Color::srgba(0.07, 0.08, 0.11, 0.70);
const WAX_CRIMSON: Color = Color::srgb(0.72, 0.18, 0.19);
const WELL_TEAL: Color = Color::srgb_u8(47, 161, 157);
const WELL_TEAL_BRIGHT: Color = Color::srgb(0.32, 0.86, 0.82);
const WELL_TEAL_EMPTY: Color = Color::srgba(0.10, 0.16, 0.18, 0.72);
const HEARTH_OCHRE: Color = Color::srgb(0.84, 0.64, 0.28);

#[derive(Component)]
pub struct BossHudRoot;

#[derive(Component)]
pub struct BossHpFill;

#[derive(Component)]
pub struct CompassHudRoot;

#[derive(Component)]
pub struct PlayerHpFill;

#[derive(Component)]
pub struct InkPip(pub u32);

#[derive(Component)]
pub struct PlayerStaminaFill;

#[derive(Component)]
pub struct ConcentrationBadge;

#[derive(Component)]
pub struct ScopeSealIcon;

#[derive(Component)]
pub struct ToolSlotIcon;

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub enum HudLabel {
    BossStatus,
    Compass,
    InkCount,
    ScopeLabel,
    SwapKey,
    Banner,
    QuickKeys,
}

#[derive(Resource)]
pub struct HudIcons {
    quill_seal: Handle<Image>,
    blade_seal: Handle<Image>,
    quill_inkwell: Handle<Image>,
    blade_torch: Handle<Image>,
}

/// Crisp nearest-neighbor 24x24 pixel-art seal: sweeping notched ivory feather quill (2D Quill View).
fn build_quill_seal() -> Image {
    const ART: [&str; 24] = [
        "......GGGGGGGGGGGG......",
        ".....GDDDDDDDDDDDDG.....",
        "....GD            DG....",
        "...GD        KKKK  DG...",
        "..GD       KKWWWWK  DG..",
        ".GD       KWWWWWWPK  DG.",
        "GD       KWWPWWWWPPK  DG",
        "GD      KWWPWWWWPPK   DG",
        "GD     KWWPWWWWRPPK   DG",
        "GD     KWWWWWWRPPK    DG",
        "GD    KWWWWWWRPPK     DG",
        "GD    KWWWWWRPPK      DG",
        "GD   KWWWWWRPPK       DG",
        "GD   KWWPWRPPK        DG",
        "GD   KWWWRPPK         DG",
        "GD   KWWRPPK          DG",
        "GD   KWRPKK           DG",
        "GD   KRRK             DG",
        ".GD KTTK             DG.",
        "..GDKTTK            DG..",
        "...GDKK            DG...",
        "....GD            DG....",
        ".....GDDDDDDDDDDDDG.....",
        "......GGGGGGGGGGGG......",
    ];
    parse_ascii_sprite(&ART)
}

/// Crisp nearest-neighbor 24x24 pixel-art seal: dead-center upright steel broadsword (3D Blade View).
fn build_blade_seal() -> Image {
    const ART: [&str; 24] = [
        "......GGGGGGGGGGGG......",
        ".....GDDDDDDDDDDDDG.....",
        "....GD     KK     DG....",
        "...GD     KSHK     DG...",
        "..GD      KSHK      DG..",
        ".GD       KSHK       DG.",
        "GD        KSHK        DG",
        "GD        KSHK        DG",
        "GD        KSHK        DG",
        "GD        KSHK        DG",
        "GD        KSHK        DG",
        "GD        KSHK        DG",
        "GD        KSHK        DG",
        "GD        KSHK        DG",
        "GD        KSHK        DG",
        "GD     KKKBBBBKKK     DG",
        "GD     KBBBBBBBBK     DG",
        "GD     KKKBBBBKKK     DG",
        ".GD       KRRK       DG.",
        "..GD      KRRK      DG..",
        "...GD     KGGK     DG...",
        "....GD     KK     DG....",
        ".....GDDDDDDDDDDDDG.....",
        "......GGGGGGGGGGGG......",
    ];
    parse_ascii_sprite(&ART)
}

/// Crisp nearest-neighbor 20x20 pixel-art notched quill feather dipped in an Oakhaven teal inkwell.
fn build_inkwell_icon() -> Image {
    const ART: [&str; 20] = [
        "..............WWWW..",
        "............WWWWWPP.",
        "...........WWWPWWPP.",
        "..........WWWPWWPP..",
        ".........WWPWWWRP...",
        "........WWPWWWRPP...",
        ".......WWPWWWRPP....",
        "......WWPWWWRP......",
        "......WWWRWWP.......",
        ".....KWWWRPP........",
        "....KBBBBK..........",
        "...KBBBBBBK.........",
        "..KGGTTTTGGK........",
        "..KGTTTTTTGK........",
        ".KGTTTTTTTTGK.......",
        ".KGTTHTTTTTGK.......",
        ".KGTTTTTTTTGK.......",
        "..KGTTTTTTGK........",
        "...KKKKKKKK.........",
        "....................",
    ];
    parse_ascii_sprite(&ART)
}

fn parse_ascii_sprite(rows: &[&str]) -> Image {
    let n = rows.len();
    let mut px = vec![[0u8; 4]; n * n];
    for (y, row) in rows.iter().enumerate() {
        for (x, ch) in row.chars().enumerate().take(n) {
            let col = match ch {
                '.' => [0, 0, 0, 0],
                ' ' => [19, 22, 30, 238],
                'G' => [216, 176, 94, 255],
                'D' => [118, 90, 44, 255],
                'K' => [12, 14, 20, 255],
                'S' => [186, 198, 214, 255],
                'H' => [238, 245, 252, 255],
                'B' => [210, 164, 76, 255],
                'W' => [246, 239, 218, 255],
                'P' => [204, 192, 162, 255],
                'R' => [138, 120, 92, 255],
                'T' => [54, 196, 190, 255],
                _ => [0, 0, 0, 0],
            };
            px[y * n + x] = col;
        }
    }
    pixel_image(n, px)
}

/// Crisp nearest-neighbor 20x20 pixel-art Iron Torch (shown in 3D Blade View).
fn build_torch_icon() -> Image {
    const N: usize = 20;
    let mut px = vec![[0u8; 4]; N * N];
    let mut set = |x: i32, y: i32, col: [u8; 4]| {
        if (0..N as i32).contains(&x) && (0..N as i32).contains(&y) {
            px[y as usize * N + x as usize] = col;
        }
    };

    let wood = [112, 74, 42, 255];
    let iron = [68, 74, 86, 255];
    let brass = [212, 170, 86, 255];
    let orange = [244, 128, 34, 255];
    let gold = [255, 224, 118, 255];

    // Handle
    for y in 11..=17 {
        set(9, y, wood);
        set(10, y, wood);
    }
    // Iron brazier cup & brass rim
    for x in 7..=12 {
        set(x, 9, brass);
    }
    for x in 8..=11 {
        set(x, 10, iron);
    }
    // Crisp pixel flame
    for (y, half) in [(8, 3), (7, 3), (6, 2), (5, 2), (4, 1), (3, 1), (2, 0)] {
        for x in (9 - half)..=(10 + half) {
            set(x, y, orange);
        }
    }
    for (y, half) in [(8, 1), (7, 1), (6, 1), (5, 0)] {
        for x in (9 - half)..=(10 + half) {
            set(x, y, gold);
        }
    }

    pixel_image(N, px)
}

fn pixel_image(size: usize, pixels: Vec<[u8; 4]>) -> Image {
    let mut data = Vec::with_capacity(size * size * 4);
    for c in pixels {
        data.extend_from_slice(&c);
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
    img.sampler = ImageSampler::nearest();
    img
}

pub fn setup_combat_hud(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let quill_seal = images.add(build_quill_seal());
    let blade_seal = images.add(build_blade_seal());
    let quill_inkwell = images.add(build_inkwell_icon());
    let blade_torch = images.add(build_torch_icon());
    commands.insert_resource(HudIcons {
        quill_seal: quill_seal.clone(),
        blade_seal,
        quill_inkwell: quill_inkwell.clone(),
        blade_torch,
    });

    // 1. TOP-LEFT: Pixel-art Quill & Blade Seal (3x crisp scale) + Stepped Storybook Bars
    commands
        .spawn(Node {
            position_type: PositionType::Absolute,
            left: Val::Px(24.0),
            top: Val::Px(20.0),
            flex_direction: FlexDirection::Column,
            row_gap: Val::Px(6.0),
            ..default()
        })
        .with_children(|corner| {
            corner
                .spawn(Node {
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: Val::Px(10.0),
                    ..default()
                })
                .with_children(|row| {
                    // Crisp nearest-neighbor Scope Seal (Quill in 2D, Blade in 3D — exact 3x scale)
                    row.spawn((
                        Node {
                            width: Val::Px(72.0),
                            height: Val::Px(72.0),
                            ..default()
                        },
                        ImageNode::new(quill_seal),
                        ScopeSealIcon,
                    ));

                    // Stepped minimal bars floating over the scene (zero box clutter)
                    row.spawn(Node {
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::Px(7.0),
                        ..default()
                    })
                    .with_children(|bars| {
                        // Row A: Wax-seal crimson HP bar
                        bars.spawn((
                            Node {
                                width: Val::Px(264.0),
                                height: Val::Px(12.0),
                                border: UiRect::all(Val::Px(1.5)),
                                ..default()
                            },
                            BorderColor::all(OCHRE_HAIRLINE),
                            BackgroundColor(SLATE_INK),
                        ))
                        .with_children(|b| {
                            b.spawn((
                                Node {
                                    width: Val::Percent(100.0),
                                    height: Val::Percent(100.0),
                                    ..default()
                                },
                                BackgroundColor(WAX_CRIMSON),
                                PlayerHpFill,
                            ));
                        });

                        // Row B: 4 discrete Oakhaven-teal Ink Charges (reads your exact D&D spell slots!)
                        bars.spawn(Node {
                            flex_direction: FlexDirection::Row,
                            column_gap: Val::Px(6.0),
                            ..default()
                        })
                        .with_children(|ink_row| {
                            for i in 0..MAX_INK_CHARGES {
                                ink_row.spawn((
                                    Node {
                                        width: Val::Px(46.0),
                                        height: Val::Px(9.0),
                                        border: UiRect::all(Val::Px(1.5)),
                                        ..default()
                                    },
                                    BorderColor::all(OCHRE_HAIRLINE),
                                    BackgroundColor(WELL_TEAL),
                                    InkPip(i),
                                ));
                            }
                        });

                        // Row C: Traveler ochre Stamina bar
                        bars.spawn((
                            Node {
                                width: Val::Px(224.0),
                                height: Val::Px(9.0),
                                border: UiRect::all(Val::Px(1.5)),
                                ..default()
                            },
                            BorderColor::all(OCHRE_FAINT),
                            BackgroundColor(SLATE_INK),
                        ))
                        .with_children(|b| {
                            b.spawn((
                                Node {
                                    width: Val::Percent(100.0),
                                    height: Val::Percent(100.0),
                                    ..default()
                                },
                                BackgroundColor(HEARTH_OCHRE),
                                PlayerStaminaFill,
                            ));
                        });
                    });
                });

            // Subtle Concentration marginalia tag (only visible while holding Shadow Pin)
            corner.spawn((
                Node {
                    margin: UiRect::left(Val::Px(82.0)),
                    ..default()
                },
                Text::new("✦ CONCENTRATION · SHADOW PIN"),
                TextFont {
                    font_size: 13.0,
                    ..default()
                },
                TextColor(WELL_TEAL_BRIGHT),
                Visibility::Hidden,
                ConcentrationBadge,
            ));
        });

    // 2. TOP-CENTER (Exploration): Storybook folio marginalia compass
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(18.0),
                left: Val::Percent(32.0),
                width: Val::Percent(36.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: Val::Px(4.0),
                ..default()
            },
            CompassHudRoot,
        ))
        .with_children(|compass| {
            compass.spawn((
                Text::new("W     ·     N     ·     E"),
                TextFont {
                    font_size: 15.0,
                    ..default()
                },
                TextColor(PARCHMENT_MUTED),
                HudLabel::Compass,
            ));
            compass.spawn((
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Px(1.5),
                    ..default()
                },
                BackgroundColor(OCHRE_FAINT),
            ));
        });

    // 3. TOP-CENTER (Boss Fight): Illuminated chapter-heading Boss Bar
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(18.0),
                left: Val::Percent(22.0),
                width: Val::Percent(56.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: Val::Px(6.0),
                ..default()
            },
            Visibility::Hidden,
            BossHudRoot,
        ))
        .with_children(|boss| {
            boss.spawn((
                Text::new("— HOLLOW SENTINEL —"),
                TextFont {
                    font_size: 19.0,
                    ..default()
                },
                TextColor(PARCHMENT),
                HudLabel::BossStatus,
            ));
            boss.spawn((
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Px(13.0),
                    border: UiRect::all(Val::Px(1.5)),
                    padding: UiRect::all(Val::Px(2.0)),
                    ..default()
                },
                BorderColor::all(OCHRE_TRIM),
                BackgroundColor(SLATE_INK),
            ))
            .with_children(|bar| {
                bar.spawn((
                    Node {
                        width: Val::Percent(100.0),
                        height: Val::Percent(100.0),
                        ..default()
                    },
                    BackgroundColor(WAX_CRIMSON),
                    BossHpFill,
                ));
            });
        });

    // 4. UPPER-CENTER: Floating parchment combat callout (no box)
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(68.0),
            width: Val::Percent(100.0),
            justify_content: JustifyContent::Center,
            ..default()
        },
        Text::new(""),
        TextFont {
            font_size: 18.0,
            ..default()
        },
        TextColor(PARCHMENT),
        TextLayout::new_with_justify(Justify::Center),
        HudLabel::Banner,
    ));

    // 5. BOTTOM-LEFT: Woodcut-framed Scope Stamp (exact 3x scale: 20 -> 60)
    commands
        .spawn(Node {
            position_type: PositionType::Absolute,
            left: Val::Px(26.0),
            bottom: Val::Px(24.0),
            flex_direction: FlexDirection::Row,
            align_items: AlignItems::End,
            column_gap: Val::Px(14.0),
            ..default()
        })
        .with_children(|slot_row| {
            slot_row
                .spawn((
                    Node {
                        width: Val::Px(72.0),
                        height: Val::Px(72.0),
                        border: UiRect::all(Val::Px(2.0)),
                        padding: UiRect::all(Val::Px(4.0)),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BorderColor::all(OCHRE_HAIRLINE),
                    BackgroundColor(SLATE_SLOT),
                ))
                .with_children(|outer| {
                    outer.spawn((
                        Node {
                            width: Val::Px(60.0),
                            height: Val::Px(60.0),
                            ..default()
                        },
                        ImageNode::new(quill_inkwell),
                        ToolSlotIcon,
                    ));

                    // Remaining Ink charges tucked cleanly in the corner
                    outer.spawn((
                        Node {
                            position_type: PositionType::Absolute,
                            right: Val::Px(5.0),
                            bottom: Val::Px(2.0),
                            ..default()
                        },
                        Text::new("4"),
                        TextFont {
                            font_size: 16.0,
                            ..default()
                        },
                        TextColor(PARCHMENT),
                        HudLabel::InkCount,
                    ));
                });

            slot_row
                .spawn(Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: Val::Px(7.0),
                    margin: UiRect::bottom(Val::Px(4.0)),
                    ..default()
                })
                .with_children(|meta| {
                    meta.spawn(Node {
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(9.0),
                        ..default()
                    })
                    .with_children(|r| {
                        r.spawn((
                            Node {
                                padding: UiRect::axes(Val::Px(7.0), Val::Px(2.0)),
                                border: UiRect::all(Val::Px(1.5)),
                                ..default()
                            },
                            BorderColor::all(OCHRE_FAINT),
                            BackgroundColor(SLATE_SLOT),
                        ))
                        .with_children(|k| {
                            k.spawn((
                                Text::new("1"),
                                TextFont {
                                    font_size: 14.0,
                                    ..default()
                                },
                                TextColor(PARCHMENT),
                            ));
                        });
                        r.spawn((
                            Text::new("Torch"),
                            TextFont {
                                font_size: 16.0,
                                ..default()
                            },
                            TextColor(PARCHMENT_MUTED),
                        ));
                    });

                    meta.spawn(Node {
                        flex_direction: FlexDirection::Row,
                        align_items: AlignItems::Center,
                        column_gap: Val::Px(9.0),
                        ..default()
                    })
                    .with_children(|r| {
                        r.spawn((
                            Node {
                                padding: UiRect::axes(Val::Px(7.0), Val::Px(2.0)),
                                border: UiRect::all(Val::Px(1.5)),
                                ..default()
                            },
                            BorderColor::all(OCHRE_FAINT),
                            BackgroundColor(SLATE_SLOT),
                        ))
                        .with_children(|k| {
                            k.spawn((
                                Text::new("TAB"),
                                TextFont {
                                    font_size: 13.0,
                                    ..default()
                                },
                                TextColor(OCHRE_TRIM),
                                HudLabel::SwapKey,
                            ));
                        });
                        r.spawn((
                            Text::new("Quill View"),
                            TextFont {
                                font_size: 15.0,
                                ..default()
                            },
                            TextColor(WELL_TEAL_BRIGHT),
                            HudLabel::ScopeLabel,
                        ));
                    });
                });
        });

    // 6. BOTTOM-RIGHT: Minimal storybook footnote above a single ochre hairline
    commands
        .spawn(Node {
            position_type: PositionType::Absolute,
            right: Val::Px(26.0),
            bottom: Val::Px(24.0),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::End,
            row_gap: Val::Px(5.0),
            ..default()
        })
        .with_children(|br| {
            br.spawn((
                Text::new("LMB Draw  ·  RMB Cleave  ·  C Roll  ·  J Slash  ·  K Heavy  ·  F Talk  ·  5 Citadel"),
                TextFont {
                    font_size: 14.0,
                    ..default()
                },
                TextColor(PARCHMENT_MUTED),
                HudLabel::QuickKeys,
            ));
            br.spawn((
                Node {
                    width: Val::Px(320.0),
                    height: Val::Px(1.5),
                    ..default()
                },
                BackgroundColor(OCHRE_FAINT),
            ));
        });
}

fn compass_label(yaw: f32) -> String {
    let deg = ((-yaw.to_degrees()).rem_euclid(360.0) / 45.0).round() as usize % 8;
    match deg {
        0 => "NW     ·     N     ·     NE",
        1 => "N     ·     NE     ·     E",
        2 => "NE     ·     E     ·     SE",
        3 => "E     ·     SE     ·     S",
        4 => "SE     ·     S     ·     SW",
        5 => "S     ·     SW     ·     W",
        6 => "SW     ·     W     ·     NW",
        _ => "W     ·     NW     ·     N",
    }
    .to_string()
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn update_combat_hud(
    rig: Res<PlayerRig>,
    combat: Res<CombatState>,
    icons: Res<HudIcons>,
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
            Without<PlayerStaminaFill>,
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
    mut ink_pips_q: Query<(&InkPip, &mut BackgroundColor, &mut BorderColor)>,
    mut seal_icon_q: Query<&mut ImageNode, (With<ScopeSealIcon>, Without<ToolSlotIcon>)>,
    mut tool_icon_q: Query<&mut ImageNode, (With<ToolSlotIcon>, Without<ScopeSealIcon>)>,
    mut labels_q: Query<(&HudLabel, &mut Text, &mut TextColor)>,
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

    if let Ok(mut fill) = hp_fill_q.single_mut() {
        let pct = (combat.resources.hp / combat.resources.max_hp).clamp(0.0, 1.0) * 100.0;
        fill.width = Val::Percent(pct);
    }
    if let Ok(mut fill) = stam_fill_q.single_mut() {
        let pct = (combat.resources.stamina / combat.resources.max_stamina).clamp(0.0, 1.0) * 100.0;
        fill.width = Val::Percent(pct);
    }
    if let Ok(mut fill) = boss_fill_q.single_mut() {
        let pct = (combat.sentinel.hp / combat.sentinel.max_hp).clamp(0.0, 1.0) * 100.0;
        fill.width = Val::Percent(pct);
    }

    for (InkPip(idx), mut bg, mut border) in &mut ink_pips_q {
        if *idx < combat.resources.ink {
            *bg = BackgroundColor(WELL_TEAL);
            *border = BorderColor::all(OCHRE_HAIRLINE);
        } else {
            *bg = BackgroundColor(WELL_TEAL_EMPTY);
            *border = BorderColor::all(OCHRE_FAINT);
        }
    }

    // Swap top-left seal between Quill (2D) and Blade (3D)
    if let Ok(mut img) = seal_icon_q.single_mut() {
        let desired = match rig.target_scope {
            Scope::Quill => &icons.quill_seal,
            Scope::Blade => &icons.blade_seal,
        };
        if &img.image != desired {
            img.image = desired.clone();
        }
    }

    // Swap bottom-left woodcut icon between Inkwell (Quill View) and Iron Torch (Blade View)
    if let Ok(mut img) = tool_icon_q.single_mut() {
        let desired = match rig.target_scope {
            Scope::Quill => &icons.quill_inkwell,
            Scope::Blade => &icons.blade_torch,
        };
        if &img.image != desired {
            img.image = desired.clone();
        }
    }

    for (label, mut text, mut color) in &mut labels_q {
        match label {
            HudLabel::Compass => {
                let heading = compass_label(rig.yaw);
                if text.0 != heading {
                    text.0 = heading;
                }
            }
            HudLabel::InkCount => {
                let s = combat.resources.ink.to_string();
                if text.0 != s {
                    text.0 = s;
                }
            }
            HudLabel::BossStatus => {
                let status = if !combat.sentinel.is_alive() {
                    "— HOLLOW SENTINEL · VANQUISHED   [R] Reset —"
                } else if combat.sentinel.phase == SentinelPhase::Staggered {
                    "— HOLLOW SENTINEL · STAGGERED —"
                } else if combat.sentinel.ley_line_intact() {
                    "— HOLLOW SENTINEL · LEY-HEAL ACTIVE —"
                } else {
                    "— HOLLOW SENTINEL · LEY-LINE SEVERED —"
                };
                if text.0 != status {
                    text.0 = status.to_string();
                }
            }
            HudLabel::ScopeLabel => {
                let (name, col) = match rig.target_scope {
                    Scope::Quill => ("Quill View", WELL_TEAL_BRIGHT),
                    Scope::Blade => ("Blade View", OCHRE_TRIM),
                };
                if text.0 != name {
                    text.0 = name.to_string();
                }
                *color = TextColor(col);
            }
            HudLabel::SwapKey => {
                let swap = if combat.resources.swap_cooldown > 0.05 {
                    format!("{:.1}s", combat.resources.swap_cooldown)
                } else {
                    "TAB".to_string()
                };
                if text.0 != swap {
                    text.0 = swap;
                }
            }
            HudLabel::Banner => {
                if text.0 != combat.status_banner {
                    text.0 = combat.status_banner.clone();
                }
            }
            HudLabel::QuickKeys => {
                let msg = match rig.target_scope {
                    Scope::Quill => {
                        "LMB Draw  ·  RMB Cleave  ·  C Roll  ·  J Slash  ·  K Heavy  ·  F Talk  ·  5 Citadel"
                    }
                    Scope::Blade => {
                        "LMB Blade  ·  RMB Parry  ·  C Roll  ·  J Slash  ·  K Heavy  ·  F Talk  ·  5 Citadel"
                    }
                };
                if text.0 != msg {
                    text.0 = msg.to_string();
                }
            }
        }
    }
}
