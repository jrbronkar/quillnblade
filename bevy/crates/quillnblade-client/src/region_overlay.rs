//! Elden Ring-style region discovery title overlays for Oakhaven and Mournveil Castle.

use bevy::prelude::*;
use quillnblade_core::ValleyWorld;

use crate::baseline::Baseline;
use crate::camera::{PlayerRig, ValleyWorldRes};
use crate::pixel_art::OCHRE;

// Illustrated storybook palette matching the rest of the Quill & Blade HUD.
const PARCHMENT: [f32; 3] = [0.94, 0.89, 0.76];
const PARCHMENT_SUBTITLE: [f32; 3] = [0.82, 0.76, 0.63];
const OCHRE_RGB: [f32; 3] = [
    OCHRE[0] as f32 / 255.0,
    OCHRE[1] as f32 / 255.0,
    OCHRE[2] as f32 / 255.0,
];
const SCRIM_RGB: [f32; 3] = [0.05, 0.06, 0.09];

/// Enter/exit radii with hysteresis so hovering near a border never flickers.
pub const OAKHAVEN_ENTER_RADIUS: f32 = 22.0;
pub const OAKHAVEN_EXIT_RADIUS: f32 = 32.0;
pub const MOURNVEIL_ENTER_RADIUS: f32 = 24.0;
pub const MOURNVEIL_EXIT_RADIUS: f32 = 36.0;

/// Timing curve (in seconds) for the dramatic slow fade-in, hold, and fade-out.
const INITIAL_SPAWN_DELAY_SECS: f32 = 0.45;
const FADE_IN_SECS: f32 = 0.85;
const HOLD_SECS: f32 = 2.40;
const FADE_OUT_SECS: f32 = 1.15;
const TOTAL_BANNER_SECS: f32 = FADE_IN_SECS + HOLD_SECS + FADE_OUT_SECS;
const REENTRY_COOLDOWN_SECS: f32 = 12.0;

const RULE_START_WIDTH_PX: f32 = 170.0;
const RULE_END_WIDTH_PX: f32 = 360.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Region {
    Oakhaven,
    MournveilCastle,
}

impl Region {
    fn index(self) -> usize {
        match self {
            Self::Oakhaven => 0,
            Self::MournveilCastle => 1,
        }
    }

    pub const fn title(self) -> &'static str {
        match self {
            Self::Oakhaven => "O A K H A V E N",
            Self::MournveilCastle => "M O U R N V E I L   C A S T L E",
        }
    }

    pub const fn subtitle(self) -> &'static str {
        match self {
            Self::Oakhaven => "VALLEY VILLAGE",
            Self::MournveilCastle => "CITADEL OF THE CRAG",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct ActiveBanner {
    region: Region,
    elapsed: f32,
    delay: f32,
}

impl ActiveBanner {
    fn active_time(self) -> f32 {
        (self.elapsed - self.delay).max(0.0)
    }

    fn is_finished(self) -> bool {
        self.elapsed >= self.delay + TOTAL_BANNER_SECS
    }

    fn alpha(self) -> f32 {
        if self.elapsed <= self.delay {
            return 0.0;
        }
        let t = self.active_time();
        if t < FADE_IN_SECS {
            let p = (t / FADE_IN_SECS).clamp(0.0, 1.0);
            // Smooth cubic ease-out for a dignified entrance.
            1.0 - (1.0 - p).powi(3)
        } else if t < FADE_IN_SECS + HOLD_SECS {
            1.0
        } else if t < TOTAL_BANNER_SECS {
            let p = ((t - FADE_IN_SECS - HOLD_SECS) / FADE_OUT_SECS).clamp(0.0, 1.0);
            // Smooth ease-in-out fade away.
            1.0 - p * p * (3.0 - 2.0 * p)
        } else {
            0.0
        }
    }

    fn rule_width_px(self) -> f32 {
        let p = (self.active_time() / (FADE_IN_SECS + 0.35)).clamp(0.0, 1.0);
        let eased = 1.0 - (1.0 - p).powi(3);
        RULE_START_WIDTH_PX + (RULE_END_WIDTH_PX - RULE_START_WIDTH_PX) * eased
    }
}

#[derive(Resource, Debug, Default)]
pub struct RegionOverlayState {
    initialized: bool,
    clock: f32,
    active_region: Option<Region>,
    last_shown: [Option<f32>; 2],
    banner: Option<ActiveBanner>,
}

impl RegionOverlayState {
    /// Detect which named region contains `(x, z)` using enter/exit hysteresis.
    pub fn classify_region(
        x: f32,
        z: f32,
        seed: u64,
        current: Option<Region>,
    ) -> Option<Region> {
        let town_dist = ValleyWorld::town_plaza_distance(x, z, seed);
        let citadel_dist = ValleyWorld::citadel_forecourt_distance(x, z);

        let oakhaven_threshold = if current == Some(Region::Oakhaven) {
            OAKHAVEN_EXIT_RADIUS
        } else {
            OAKHAVEN_ENTER_RADIUS
        };
        if town_dist <= oakhaven_threshold {
            return Some(Region::Oakhaven);
        }

        let mournveil_threshold = if current == Some(Region::MournveilCastle) {
            MOURNVEIL_EXIT_RADIUS
        } else {
            MOURNVEIL_ENTER_RADIUS
        };
        if citadel_dist <= mournveil_threshold || z < ValleyWorld::CITADEL_FORECOURT_Z {
            return Some(Region::MournveilCastle);
        }

        None
    }

    /// Advance the region tracker and active banner animation by `dt` seconds.
    pub fn tick(&mut self, x: f32, z: f32, seed: u64, dt: f32) {
        let dt = dt.clamp(0.0, 0.1);
        self.clock += dt;

        let next_region = Self::classify_region(x, z, seed, self.active_region);
        let first_frame = !self.initialized;
        self.initialized = true;

        if next_region != self.active_region {
            self.active_region = next_region;
            if let Some(region) = next_region {
                let on_cooldown = self.last_shown[region.index()]
                    .is_some_and(|shown_at| self.clock - shown_at < REENTRY_COOLDOWN_SECS);
                if !on_cooldown {
                    self.last_shown[region.index()] = Some(self.clock);
                    self.banner = Some(ActiveBanner {
                        region,
                        elapsed: 0.0,
                        delay: if first_frame {
                            INITIAL_SPAWN_DELAY_SECS
                        } else {
                            0.0
                        },
                    });
                }
            }
        }

        if let Some(banner) = &mut self.banner {
            banner.elapsed += dt;
            if banner.is_finished() {
                self.banner = None;
            }
        }
    }

    fn current_visual(&self) -> Option<(Region, f32, f32)> {
        let banner = self.banner?;
        let alpha = banner.alpha();
        if alpha <= 0.001 {
            return None;
        }
        Some((banner.region, alpha, banner.rule_width_px()))
    }
}

#[derive(Component)]
struct RegionOverlayRoot;

#[derive(Component)]
struct RegionScrimOuter;

#[derive(Component)]
struct RegionScrimInner;

#[derive(Component)]
struct RegionTitleText;

#[derive(Component)]
struct RegionRuleLine;

#[derive(Component)]
struct RegionOrnamentText;

#[derive(Component)]
struct RegionSubtitleText;

pub struct RegionOverlayPlugin;

impl Plugin for RegionOverlayPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<RegionOverlayState>()
            .add_systems(Startup, spawn_region_overlay)
            .add_systems(Update, update_region_overlay);
    }
}

fn spawn_region_overlay(mut commands: Commands) {
    // Full-width, non-blocking overlay positioned gracefully in the upper-middle third
    // so it never overlaps the compass/boss bar at top or the player/crosshair at center.
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: Val::Percent(27.0),
                left: Val::Px(0.0),
                width: Val::Percent(100.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            GlobalZIndex(10),
            Visibility::Hidden,
            RegionOverlayRoot,
        ))
        .with_children(|root| {
            // Soft outer feathered horizontal backdrop strip
            root.spawn((
                Node {
                    width: Val::Percent(100.0),
                    padding: UiRect::vertical(Val::Px(10.0)),
                    flex_direction: FlexDirection::Column,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                BackgroundColor(Color::srgba(SCRIM_RGB[0], SCRIM_RGB[1], SCRIM_RGB[2], 0.0)),
                RegionScrimOuter,
            ))
            .with_children(|outer| {
                // Slightly richer inner horizontal band framing the title
                outer
                    .spawn((
                        Node {
                            width: Val::Percent(100.0),
                            padding: UiRect::vertical(Val::Px(16.0)),
                            flex_direction: FlexDirection::Column,
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            row_gap: Val::Px(8.0),
                            ..default()
                        },
                        BackgroundColor(Color::srgba(
                            SCRIM_RGB[0],
                            SCRIM_RGB[1],
                            SCRIM_RGB[2],
                            0.0,
                        )),
                        RegionScrimInner,
                    ))
                    .with_children(|inner| {
                        // Main Elden Ring-style region title
                        inner.spawn((
                            Text::new(""),
                            TextFont {
                                font_size: 40.0,
                                ..default()
                            },
                            TextColor(Color::srgba(PARCHMENT[0], PARCHMENT[1], PARCHMENT[2], 0.0)),
                            TextShadow {
                                offset: Vec2::new(0.0, 2.0),
                                color: Color::srgba(0.0, 0.0, 0.0, 0.0),
                            },
                            TextLayout::new_with_justify(Justify::Center),
                            RegionTitleText,
                        ));

                        // Ornamental ochre hairline with centered diamond pip
                        inner
                            .spawn(Node {
                                flex_direction: FlexDirection::Row,
                                align_items: AlignItems::Center,
                                justify_content: JustifyContent::Center,
                                column_gap: Val::Px(10.0),
                                ..default()
                            })
                            .with_children(|rule_row| {
                                rule_row.spawn((
                                    Node {
                                        width: Val::Px(RULE_START_WIDTH_PX * 0.5),
                                        height: Val::Px(1.5),
                                        ..default()
                                    },
                                    BackgroundColor(Color::srgba(
                                        OCHRE_RGB[0],
                                        OCHRE_RGB[1],
                                        OCHRE_RGB[2],
                                        0.0,
                                    )),
                                    RegionRuleLine,
                                ));
                                rule_row.spawn((
                                    Text::new("✦"),
                                    TextFont {
                                        font_size: 11.0,
                                        ..default()
                                    },
                                    TextColor(Color::srgba(
                                        OCHRE_RGB[0],
                                        OCHRE_RGB[1],
                                        OCHRE_RGB[2],
                                        0.0,
                                    )),
                                    RegionOrnamentText,
                                ));
                                rule_row.spawn((
                                    Node {
                                        width: Val::Px(RULE_START_WIDTH_PX * 0.5),
                                        height: Val::Px(1.5),
                                        ..default()
                                    },
                                    BackgroundColor(Color::srgba(
                                        OCHRE_RGB[0],
                                        OCHRE_RGB[1],
                                        OCHRE_RGB[2],
                                        0.0,
                                    )),
                                    RegionRuleLine,
                                ));
                            });

                        // Subtle storybook subtitle beneath the rule
                        inner.spawn((
                            Text::new(""),
                            TextFont {
                                font_size: 13.0,
                                ..default()
                            },
                            TextColor(Color::srgba(
                                PARCHMENT_SUBTITLE[0],
                                PARCHMENT_SUBTITLE[1],
                                PARCHMENT_SUBTITLE[2],
                                0.0,
                            )),
                            TextShadow {
                                offset: Vec2::new(0.0, 1.0),
                                color: Color::srgba(0.0, 0.0, 0.0, 0.0),
                            },
                            TextLayout::new_with_justify(Justify::Center),
                            RegionSubtitleText,
                        ));
                    });
            });
        });
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn update_region_overlay(
    time: Res<Time>,
    rig: Res<PlayerRig>,
    world: Res<ValleyWorldRes>,
    baseline: Option<Res<Baseline>>,
    mut state: ResMut<RegionOverlayState>,
    mut root_q: Query<&mut Visibility, With<RegionOverlayRoot>>,
    mut scrim_outer_q: Query<&mut BackgroundColor, (With<RegionScrimOuter>, Without<RegionScrimInner>, Without<RegionRuleLine>)>,
    mut scrim_inner_q: Query<&mut BackgroundColor, (With<RegionScrimInner>, Without<RegionScrimOuter>, Without<RegionRuleLine>)>,
    mut title_q: Query<(&mut Text, &mut TextColor, &mut TextShadow), (With<RegionTitleText>, Without<RegionSubtitleText>, Without<RegionOrnamentText>)>,
    mut subtitle_q: Query<(&mut Text, &mut TextColor, &mut TextShadow), (With<RegionSubtitleText>, Without<RegionTitleText>, Without<RegionOrnamentText>)>,
    mut ornament_q: Query<&mut TextColor, (With<RegionOrnamentText>, Without<RegionTitleText>, Without<RegionSubtitleText>)>,
    mut rule_q: Query<(&mut Node, &mut BackgroundColor), (With<RegionRuleLine>, Without<RegionScrimOuter>, Without<RegionScrimInner>)>,
) {
    if baseline.is_some() {
        for mut vis in &mut root_q {
            *vis = Visibility::Hidden;
        }
        return;
    }

    state.tick(rig.pos.x, rig.pos.z, world.0.seed, time.delta_secs());

    let Some((region, alpha, rule_width)) = state.current_visual() else {
        for mut vis in &mut root_q {
            *vis = Visibility::Hidden;
        }
        return;
    };

    for mut vis in &mut root_q {
        *vis = Visibility::Visible;
    }
    for mut bg in &mut scrim_outer_q {
        bg.0 = Color::srgba(SCRIM_RGB[0], SCRIM_RGB[1], SCRIM_RGB[2], 0.24 * alpha);
    }
    for mut bg in &mut scrim_inner_q {
        bg.0 = Color::srgba(SCRIM_RGB[0], SCRIM_RGB[1], SCRIM_RGB[2], 0.34 * alpha);
    }
    for (mut text, mut color, mut shadow) in &mut title_q {
        if text.0 != region.title() {
            text.0 = region.title().to_string();
        }
        color.0 = Color::srgba(PARCHMENT[0], PARCHMENT[1], PARCHMENT[2], alpha);
        shadow.color = Color::srgba(0.0, 0.0, 0.0, 0.72 * alpha);
    }
    for (mut text, mut color, mut shadow) in &mut subtitle_q {
        if text.0 != region.subtitle() {
            text.0 = region.subtitle().to_string();
        }
        color.0 = Color::srgba(
            PARCHMENT_SUBTITLE[0],
            PARCHMENT_SUBTITLE[1],
            PARCHMENT_SUBTITLE[2],
            0.88 * alpha,
        );
        shadow.color = Color::srgba(0.0, 0.0, 0.0, 0.55 * alpha);
    }
    for mut color in &mut ornament_q {
        color.0 = Color::srgba(OCHRE_RGB[0], OCHRE_RGB[1], OCHRE_RGB[2], 0.85 * alpha);
    }
    let half_rule = rule_width * 0.5;
    for (mut node, mut bg) in &mut rule_q {
        node.width = Val::Px(half_rule);
        bg.0 = Color::srgba(OCHRE_RGB[0], OCHRE_RGB[1], OCHRE_RGB[2], 0.75 * alpha);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_oakhaven_and_mournveil_with_hysteresis() {
        let seed = ValleyWorld::DEFAULT_SEED;
        // Inside Oakhaven Town Square
        assert_eq!(
            RegionOverlayState::classify_region(0.0, 100.0, seed, None),
            Some(Region::Oakhaven)
        );
        // Between enter (22) and exit (32) radius: stays in Oakhaven if already there,
        // does not trigger if approaching from outside.
        assert_eq!(
            RegionOverlayState::classify_region(0.0, 73.0, seed, None),
            None
        );
        assert_eq!(
            RegionOverlayState::classify_region(0.0, 73.0, seed, Some(Region::Oakhaven)),
            Some(Region::Oakhaven)
        );
        // Past exit radius: leaves Oakhaven
        assert_eq!(
            RegionOverlayState::classify_region(0.0, 65.0, seed, Some(Region::Oakhaven)),
            None
        );

        // Reaching Mournveil Castle forecourt
        assert_eq!(
            RegionOverlayState::classify_region(0.0, -173.0, seed, None),
            Some(Region::MournveilCastle)
        );
        // Hysteresis band for Mournveil Castle (between 24 and 36 from z=-186)
        assert_eq!(
            RegionOverlayState::classify_region(0.0, -156.0, seed, None),
            None
        );
        assert_eq!(
            RegionOverlayState::classify_region(0.0, -156.0, seed, Some(Region::MournveilCastle)),
            Some(Region::MournveilCastle)
        );
    }

    #[test]
    fn spawn_triggers_oakhaven_after_brief_delay_and_fades_out() {
        let seed = ValleyWorld::DEFAULT_SEED;
        let mut state = RegionOverlayState::default();

        // Initial spawn inside Oakhaven waits for the brief startup beat.
        state.tick(0.0, 106.5, seed, 0.05);
        assert!(state.current_visual().is_none());

        // Advance past startup delay into fade-in and hold.
        for _ in 0..15 {
            state.tick(0.0, 106.5, seed, 0.1);
        }
        let (region, alpha, width) = state.current_visual().expect("Oakhaven banner visible");
        assert_eq!(region, Region::Oakhaven);
        assert!((alpha - 1.0).abs() < 0.01);
        assert!(width > RULE_START_WIDTH_PX);

        // Advance past total duration: banner clears cleanly.
        for _ in 0..40 {
            state.tick(0.0, 106.5, seed, 0.1);
        }
        assert!(state.current_visual().is_none());
    }

    #[test]
    fn reentry_respects_cooldown_and_entering_mournveil_triggers_immediately() {
        let seed = ValleyWorld::DEFAULT_SEED;
        let mut state = RegionOverlayState::default();

        // Spawn in Oakhaven
        state.tick(0.0, 106.5, seed, 0.1);
        // Leave Oakhaven immediately
        state.tick(0.0, 50.0, seed, 0.1);
        // Re-enter Oakhaven within cooldown: should not restart banner
        for _ in 0..60 {
            state.tick(0.0, 50.0, seed, 0.1);
        }
        assert!(state.current_visual().is_none());
        state.tick(0.0, 100.0, seed, 0.1);
        assert!(state.current_visual().is_none());

        // Arrive at Mournveil Castle forecourt: triggers immediately with no spawn delay
        state.tick(0.0, -173.0, seed, 0.1);
        let (region, alpha, _) = state
            .current_visual()
            .expect("Mournveil Castle banner visible immediately");
        assert_eq!(region, Region::MournveilCastle);
        assert!(alpha > 0.0);

        // Leave Mournveil and wait out Oakhaven cooldown, then re-enter Oakhaven
        for _ in 0..70 {
            state.tick(0.0, 50.0, seed, 0.1);
        }
        state.tick(0.0, 100.0, seed, 0.1);
        let (region, alpha, _) = state
            .current_visual()
            .expect("Oakhaven banner re-triggers after cooldown");
        assert_eq!(region, Region::Oakhaven);
        assert!(alpha > 0.0);
    }
}
