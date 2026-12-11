use serde::{Deserialize, Serialize};

use crate::rng::{fbm_2d, SeededRng};
use crate::scope::ScopeVisibility;

/// Fixed major anchor landmarks that shape every run, with procedural terrain and encounters
/// generated between them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LandmarkKind {
    StartingVillage,
    WaysideShrine,
    MidValleyHamlet,
    NorthernWatchpost,
    ColossalCitadel,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnchorLandmark {
    pub name: String,
    pub kind: LandmarkKind,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub clear_radius: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CottageStyle {
    ClayRoof,
    SlateRoof,
    Tavern,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CottagePlacement {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub yaw: f32,
    pub scale: f32,
    pub style: CottageStyle,
    pub lit_windows: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TownPropKind {
    StoneWell,
    LanternPost,
    NorthernGate,
    WoodenFence,
    Signpost,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TownPropPlacement {
    pub kind: TownPropKind,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub yaw: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PinePlacement {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub height: f32,
    pub radius: f32,
    pub hue_shift: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BoulderPlacement {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub scale: f32,
    pub yaw: f32,
}

/// 2D-only ground sigils / ley-lines readable only from Quill View.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuillSigil {
    pub label: String,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub radius: f32,
    pub visibility: ScopeVisibility,
}

/// 3D-only cursed anomalies that cannot be seen in 2D Quill View,
/// but radiate creeping ink-darkness at the corners of the 2D screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AnomalyKind {
    CursedMonolith,
    RidgeWatcher,
    SignalBeacon,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BladeAnomaly {
    pub name: String,
    pub kind: AnomalyKind,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub height: f32,
    /// Radius within which the anomaly exerts creeping corner ink-darkness in 2D Quill View.
    pub dread_radius: f32,
    pub visibility: ScopeVisibility,
}

/// Output of sampling the reactive creeping ink-darkness at a world coordinate.
#[derive(Debug, Clone)]
pub struct DarknessReading {
    /// Combined corner-ink intensity in [0.0, 1.0].
    pub intensity: f32,
    /// Distance in world units to the closest hidden 3D anomaly.
    pub nearest_anomaly_dist: f32,
    /// Name of the nearest anomaly when inside its dread radius.
    pub nearest_anomaly_name: Option<String>,
}

/// Complete deterministic world layout shared identically by 2D Quill View and 3D Blade View.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValleyWorld {
    pub seed: u64,
    /// Half-width of playable valley in X (`[-half_width, +half_width]`).
    pub half_width: f32,
    /// Playable Z bounds (`[z_min, z_max]`, north is `-Z`).
    pub z_min: f32,
    pub z_max: f32,
    /// Center of the cobblestone Oakhaven Town Square.
    pub town_center: [f32; 2],
    pub town_plaza_radius: f32,
    pub spawn_pos: [f32; 3],
    pub landmarks: Vec<AnchorLandmark>,
    pub road_points: Vec<[f32; 3]>,
    pub cottages: Vec<CottagePlacement>,
    pub town_props: Vec<TownPropPlacement>,
    pub pines: Vec<PinePlacement>,
    pub boulders: Vec<BoulderPlacement>,
    pub quill_sigils: Vec<QuillSigil>,
    pub blade_anomalies: Vec<BladeAnomaly>,
}

impl ValleyWorld {
    pub const DEFAULT_SEED: u64 = 0x5155_494C_4C30_0001;
    pub const TOWN_CENTER_Z: f32 = 100.0;
    pub const TOWN_PLAZA_RADIUS: f32 = 16.0;

    /// Smoothly winding valley road centerline `x(z)` from Oakhaven Town (`z = 135`)
    /// north toward the northern pass (`z = -155`) leading up to the colossal Citadel.
    pub fn road_center_x(z: f32, seed: u64) -> f32 {
        let phase = ((seed & 0xFF) as f32) * 0.01;
        let primary = (z * 0.024 + phase).sin() * 14.0;
        let secondary = (z * 0.061 - 0.8 + phase * 0.5).cos() * 4.5;
        // Straighten cleanly through Oakhaven Town Square (z ~ 82..120) so the town & northern gate
        // frame the Citadel vista directly ahead.
        let town_blend = ((z - Self::TOWN_CENTER_Z).abs() / 28.0).clamp(0.0, 1.0);
        let north_blend = ((z + 150.0).abs() / 30.0).clamp(0.0, 1.0);
        (primary + secondary) * town_blend * north_blend
    }

    /// Distance from `(x, z)` to the valley road centerline.
    pub fn road_distance(x: f32, z: f32, seed: u64) -> f32 {
        if !(-165.0..=140.0).contains(&z) {
            return 999.0;
        }
        (x - Self::road_center_x(z, seed)).abs()
    }

    /// Distance from `(x, z)` to Oakhaven's cobblestone town square center.
    pub fn town_plaza_distance(x: f32, z: f32, seed: u64) -> f32 {
        let tx = Self::road_center_x(Self::TOWN_CENTER_Z, seed);
        (x - tx).hypot(z - Self::TOWN_CENTER_Z)
    }

    /// Heightfield `y(x, z)` for Oakhaven's level town terrace, rolling valley floor,
    /// flanking pine ridges, and colossal northern mountain wall.
    pub fn terrain_height(x: f32, z: f32, seed: u64) -> f32 {
        let road_x = Self::road_center_x(z, seed);
        let dist_from_road = (x - road_x).abs();
        let town_d = Self::town_plaza_distance(x, z, seed);

        // Flatten Oakhaven Town Square cleanly into a cozy elevated village terrace
        // so 2D pixel cottages, lanterns, and the stone well sit neatly like a classic RPG town!
        let town_flat = ((town_d - 16.0) / 14.0).clamp(0.0, 1.0);
        let town_smooth = town_flat * town_flat * (3.0 - 2.0 * town_flat);

        // Valley cross-section: meadow floor near road, rising into forested ridges on flanks
        let valley_wall = ((dist_from_road - 15.0).max(0.0) / 52.0).powf(1.65) * 34.0;

        // Rolling organic hills (suppressed on the roadbed and town square)
        let road_flatten = ((dist_from_road - 3.5) / 8.0).clamp(0.0, 1.0);
        let hill_noise = (fbm_2d(x * 0.018, z * 0.018, seed ^ 0xA11C_E001, 4) - 0.45) * 14.0;
        let micro_noise = (fbm_2d(x * 0.075, z * 0.075, seed ^ 0xBEEF_0042, 2) - 0.5) * 1.4;

        // Oakhaven sits on a gentle elevated southern terrace dipping into the valley floor
        let overlook = ((z - 62.0).max(0.0) / 50.0).clamp(0.0, 1.0).powf(1.3) * 8.5;
        let foothills = ((-55.0 - z).max(0.0) / 110.0).powf(1.55) * 28.0;

        // Massive mountain massif rising behind z = -140 under the colossal Citadel
        let mountain_surge = if z < -140.0 {
            let m_t = ((-140.0 - z) / 130.0).clamp(0.0, 1.6);
            let crag = fbm_2d(x * 0.018, z * 0.018, seed ^ 0xC17A_DE11, 4);
            let central_peak = (1.0 - (x.abs() / 200.0).clamp(0.0, 1.0)).powf(1.2);
            m_t.powf(1.3) * (88.0 + central_peak * 105.0) * (0.65 + crag * 0.65)
        } else {
            0.0
        };

        let town_terrace_y = 6.2;
        let wild_y = overlook
            + foothills
            + valley_wall
            + (hill_noise + micro_noise) * (0.20 + 0.80 * road_flatten)
            + mountain_surge;

        town_terrace_y + (wild_y - town_terrace_y) * town_smooth
    }

    /// Generate the full deterministic valley world from a seed.
    pub fn generate(seed: u64) -> Self {
        let mut rng = SeededRng::new(seed);
        let half_width = 135.0;
        let z_min = -145.0;
        let z_max = 128.0;

        let town_z = Self::TOWN_CENTER_Z;
        let town_x = Self::road_center_x(town_z, seed);

        // 1. Set Anchor Landmarks (handcrafted narrative spine of the valley)
        let shrine_z = 38.0;
        let shrine_x = Self::road_center_x(shrine_z, seed) - 18.0;

        let hamlet_z = -16.0;
        let hamlet_x = Self::road_center_x(hamlet_z, seed);

        let watch_z = -96.0;
        let watch_x = Self::road_center_x(watch_z, seed) + 12.0;

        let citadel_x = 0.0;
        let citadel_z = -245.0;
        let citadel_y = Self::terrain_height(citadel_x, citadel_z, seed).max(115.0);

        let landmarks = vec![
            AnchorLandmark {
                name: "Oakhaven Town Square".to_string(),
                kind: LandmarkKind::StartingVillage,
                x: town_x,
                y: Self::terrain_height(town_x, town_z, seed),
                z: town_z,
                clear_radius: 24.0,
            },
            AnchorLandmark {
                name: "Sunken Ley-Shrine".to_string(),
                kind: LandmarkKind::WaysideShrine,
                x: shrine_x,
                y: Self::terrain_height(shrine_x, shrine_z, seed),
                z: shrine_z,
                clear_radius: 12.0,
            },
            AnchorLandmark {
                name: "Millbrook Hollow".to_string(),
                kind: LandmarkKind::MidValleyHamlet,
                x: hamlet_x,
                y: Self::terrain_height(hamlet_x, hamlet_z, seed),
                z: hamlet_z,
                clear_radius: 20.0,
            },
            AnchorLandmark {
                name: "Ashen Watchpost".to_string(),
                kind: LandmarkKind::NorthernWatchpost,
                x: watch_x,
                y: Self::terrain_height(watch_x, watch_z, seed),
                z: watch_z,
                clear_radius: 14.0,
            },
            AnchorLandmark {
                name: "The Colossal Citadel".to_string(),
                kind: LandmarkKind::ColossalCitadel,
                x: citadel_x,
                y: citadel_y,
                z: citadel_z,
                clear_radius: 50.0,
            },
        ];

        // 2. Road ribbon polyline points
        let mut road_points = Vec::new();
        let mut z = 132.0;
        while z >= -155.0 {
            let rx = Self::road_center_x(z, seed);
            let ry = Self::terrain_height(rx, z, seed);
            road_points.push([rx, ry, z]);
            z -= 3.0;
        }

        // 3. Oakhaven Town Square cottages & tavern + valley hamlet cottages
        // Notice cottages in Oakhaven face cleanly toward the town square (+Z / south toward camera)
        // so both 2D pixel sprites AND 3D doorways align!
        let mut cottages = Vec::new();
        let town_buildings: &[(f32, f32, f32, f32, CottageStyle, bool)] = &[
            // Oakhaven Tavern (northwest anchor of the town square!)
            (-11.5, 92.0, 0.08, 1.25, CottageStyle::Tavern, true),
            // Apothecary / Quill-scribe cottage (northeast of square)
            (11.5, 92.5, -0.08, 1.05, CottageStyle::SlateRoof, true),
            // Western town cottages framing the plaza
            (-14.5, 102.5, 0.25, 1.0, CottageStyle::ClayRoof, true),
            (-12.0, 113.0, 0.15, 0.96, CottageStyle::SlateRoof, true),
            // Eastern town cottages framing the plaza
            (14.5, 102.5, -0.25, 1.02, CottageStyle::ClayRoof, true),
            (12.0, 113.5, -0.18, 0.95, CottageStyle::ClayRoof, true),
            // Guardhouse cottages flanking the road just north of the gate
            (-12.5, 76.0, 0.22, 0.94, CottageStyle::SlateRoof, true),
            (12.5, 73.0, -0.28, 0.92, CottageStyle::ClayRoof, false),
        ];

        for &(dx, cz, yaw, scale, style, lit) in town_buildings {
            let cx = town_x + dx;
            let cy = Self::terrain_height(cx, cz, seed);
            cottages.push(CottagePlacement {
                x: cx,
                y: cy,
                z: cz,
                yaw,
                scale,
                style,
                lit_windows: lit,
            });
        }

        let valley_cottages: &[(f32, f32, f32, CottageStyle, bool)] = &[
            // Mid-valley hamlet nestled in the hollow
            (-13.0, -6.0, 0.35, CottageStyle::ClayRoof, true),
            (14.5, -12.0, -0.25, CottageStyle::SlateRoof, true),
            (-17.0, -22.0, 0.45, CottageStyle::Tavern, true),
            (11.5, -28.0, -0.35, CottageStyle::ClayRoof, true),
            (-11.0, -35.0, 0.15, CottageStyle::SlateRoof, false),
            // Scattered hillside cottages
            (-26.0, 14.0, 0.4, CottageStyle::ClayRoof, true),
            (25.0, 26.0, -0.4, CottageStyle::ClayRoof, true),
            (23.0, -54.0, -0.3, CottageStyle::SlateRoof, false),
        ];

        for &(dx, cz, yaw, style, lit) in valley_cottages {
            let cx = Self::road_center_x(cz, seed) + dx + rng.range_f32(-1.0, 1.0);
            let cy = Self::terrain_height(cx, cz, seed);
            cottages.push(CottagePlacement {
                x: cx,
                y: cy,
                z: cz,
                yaw,
                scale: rng.range_f32(0.92, 1.12),
                style,
                lit_windows: lit,
            });
        }

        // 4. Oakhaven Town Square props (central well, warm street lanterns, fences, northern gate, signpost)
        let mut town_props = Vec::new();
        let prop_specs: &[(TownPropKind, f32, f32, f32)] = &[
            // Central stone well right in the middle of the square
            (TownPropKind::StoneWell, 0.0, 99.0, 0.0),
            // Northern town gate framing the exit onto the dark valley road
            (TownPropKind::NorthernGate, 0.0, 84.5, 0.0),
            // Warm iron street lanterns lighting Oakhaven Square
            (TownPropKind::LanternPost, -5.8, 93.5, 0.0),
            (TownPropKind::LanternPost, 5.8, 93.5, 0.0),
            (TownPropKind::LanternPost, -7.2, 106.5, 0.0),
            (TownPropKind::LanternPost, 7.2, 106.5, 0.0),
            (TownPropKind::LanternPost, -4.5, 84.5, 0.0),
            (TownPropKind::LanternPost, 4.5, 84.5, 0.0),
            // Wooden town signpost near the northern gate pointing to the Citadel & Shrine
            (TownPropKind::Signpost, 4.8, 88.0, -0.3),
            // Cozy wooden fences edging the northern town border & cottage gardens
            (TownPropKind::WoodenFence, -7.5, 85.0, 0.0),
            (TownPropKind::WoodenFence, -12.0, 85.0, 0.0),
            (TownPropKind::WoodenFence, 7.5, 85.0, 0.0),
            (TownPropKind::WoodenFence, 12.0, 85.0, 0.0),
            (TownPropKind::WoodenFence, -10.5, 117.5, 0.0),
            (TownPropKind::WoodenFence, 10.5, 117.5, 0.0),
        ];

        for &(kind, dx, pz, yaw) in prop_specs {
            let px = town_x + dx;
            let py = Self::terrain_height(px, pz, seed);
            town_props.push(TownPropPlacement {
                kind,
                x: px,
                y: py,
                z: pz,
                yaw,
            });
        }

        // 5. 2D-Only Quill View Ley-Line Sigils (inscribed on the valley floor, invisible in 3D!)
        let quill_sigils = vec![
            QuillSigil {
                label: "Hearthward Seal".to_string(),
                x: town_x,
                y: Self::terrain_height(town_x, town_z - 1.0, seed),
                z: town_z - 1.0,
                radius: 5.5,
                visibility: ScopeVisibility::QuillOnly,
            },
            QuillSigil {
                label: "Sunken Ley-Ring".to_string(),
                x: shrine_x,
                y: Self::terrain_height(shrine_x, shrine_z, seed),
                z: shrine_z,
                radius: 9.0,
                visibility: ScopeVisibility::QuillOnly,
            },
            QuillSigil {
                label: "Hollow Crossing Glyph".to_string(),
                x: hamlet_x,
                y: Self::terrain_height(hamlet_x, hamlet_z, seed),
                z: hamlet_z,
                radius: 8.5,
                visibility: ScopeVisibility::QuillOnly,
            },
            QuillSigil {
                label: "Watchpost Ward".to_string(),
                x: watch_x,
                y: Self::terrain_height(watch_x, watch_z, seed),
                z: watch_z,
                radius: 7.0,
                visibility: ScopeVisibility::QuillOnly,
            },
        ];

        // 6. 3D-Only Blade View Anomalies (completely hidden in 2D, driving reactive corner ink-darkness!)
        let mono1_z = 60.0;
        let mono1_x = Self::road_center_x(mono1_z, seed) + 9.5;

        let mono2_z = shrine_z;
        let mono2_x = shrine_x;

        let mono3_z = -68.0;
        let mono3_x = Self::road_center_x(mono3_z, seed) - 12.0;

        let watcher_l_x = -58.0;
        let watcher_l_z = 18.0;

        let watcher_r_x = 64.0;
        let watcher_r_z = -46.0;

        let beacon_x = 46.0;
        let beacon_z = -92.0;

        let blade_anomalies = vec![
            BladeAnomaly {
                name: "Weeping Monolith".to_string(),
                kind: AnomalyKind::CursedMonolith,
                x: mono1_x,
                y: Self::terrain_height(mono1_x, mono1_z, seed),
                z: mono1_z,
                height: 16.0,
                dread_radius: 36.0,
                visibility: ScopeVisibility::BladeOnly,
            },
            BladeAnomaly {
                name: "Obelisk of the Sunken Ley".to_string(),
                kind: AnomalyKind::CursedMonolith,
                x: mono2_x,
                y: Self::terrain_height(mono2_x, mono2_z, seed),
                z: mono2_z,
                height: 18.5,
                dread_radius: 40.0,
                visibility: ScopeVisibility::BladeOnly,
            },
            BladeAnomaly {
                name: "Ashen Spire Shard".to_string(),
                kind: AnomalyKind::CursedMonolith,
                x: mono3_x,
                y: Self::terrain_height(mono3_x, mono3_z, seed),
                z: mono3_z,
                height: 21.0,
                dread_radius: 46.0,
                visibility: ScopeVisibility::BladeOnly,
            },
            BladeAnomaly {
                name: "Westridge Watcher".to_string(),
                kind: AnomalyKind::RidgeWatcher,
                x: watcher_l_x,
                y: Self::terrain_height(watcher_l_x, watcher_l_z, seed),
                z: watcher_l_z,
                height: 30.0,
                dread_radius: 58.0,
                visibility: ScopeVisibility::BladeOnly,
            },
            BladeAnomaly {
                name: "Eastridge Watcher".to_string(),
                kind: AnomalyKind::RidgeWatcher,
                x: watcher_r_x,
                y: Self::terrain_height(watcher_r_x, watcher_r_z, seed),
                z: watcher_r_z,
                height: 34.0,
                dread_radius: 62.0,
                visibility: ScopeVisibility::BladeOnly,
            },
            BladeAnomaly {
                name: "Co-op Ridge Signal Fire".to_string(),
                kind: AnomalyKind::SignalBeacon,
                x: beacon_x,
                y: Self::terrain_height(beacon_x, beacon_z, seed),
                z: beacon_z,
                height: 12.0,
                dread_radius: 32.0,
                visibility: ScopeVisibility::BladeOnly,
            },
        ];

        // 7. Procedural pine forests filling the valley flanks & framing the edges of Oakhaven
        let mut pines = Vec::with_capacity(650);
        // Add a curated cozy ring of framing pines just outside Oakhaven's fences
        let town_border_pines: &[(f32, f32, f32)] = &[
            (-21.0, 90.0, 9.5),
            (-22.5, 99.0, 10.5),
            (-20.5, 109.0, 9.0),
            (-18.5, 118.0, 10.0),
            (21.0, 89.0, 10.0),
            (22.5, 98.5, 9.2),
            (21.0, 108.5, 10.8),
            (18.5, 118.5, 9.5),
            (-17.5, 81.0, 8.8),
            (17.5, 81.5, 9.4),
        ];
        for &(dx, pz, h) in town_border_pines {
            let px = town_x + dx;
            let py = Self::terrain_height(px, pz, seed);
            pines.push(PinePlacement {
                x: px,
                y: py,
                z: pz,
                height: h,
                radius: 2.3,
                hue_shift: 0.0,
            });
        }

        for _ in 0..1450 {
            if pines.len() >= 620 {
                break;
            }
            let px = rng.range_f32(-half_width + 6.0, half_width - 6.0);
            let pz = rng.range_f32(-162.0, 130.0);

            // Keep road corridor & Oakhaven town square open
            if Self::road_distance(px, pz, seed) < 8.5 {
                continue;
            }
            if Self::town_plaza_distance(px, pz, seed) < 23.0 {
                continue;
            }

            if cottages
                .iter()
                .any(|c| (px - c.x).hypot(pz - c.z) < 7.5 * c.scale)
            {
                continue;
            }

            if blade_anomalies
                .iter()
                .any(|a| (px - a.x).hypot(pz - a.z) < 6.5)
            {
                continue;
            }

            let dist_road = Self::road_distance(px, pz, seed);
            let cluster = fbm_2d(px * 0.045, pz * 0.045, seed ^ 0xF02E_5700, 3);
            let density_threshold = if dist_road < 22.0 { 0.58 } else { 0.34 };
            if cluster < density_threshold {
                continue;
            }

            let py = Self::terrain_height(px, pz, seed);
            pines.push(PinePlacement {
                x: px,
                y: py,
                z: pz,
                height: rng.range_f32(6.5, 13.5),
                radius: rng.range_f32(1.7, 3.0),
                hue_shift: rng.range_f32(-0.08, 0.08),
            });
        }

        // 8. Procedural valley boulders & mossy outcrops
        let mut boulders = Vec::with_capacity(90);
        for _ in 0..180 {
            if boulders.len() >= 85 {
                break;
            }
            let bx = rng.range_f32(-half_width + 10.0, half_width - 10.0);
            let bz = rng.range_f32(-150.0, 125.0);
            if Self::road_distance(bx, bz, seed) < 5.5 {
                continue;
            }
            if Self::town_plaza_distance(bx, bz, seed) < 21.0 {
                continue;
            }
            if cottages
                .iter()
                .any(|c| (bx - c.x).hypot(bz - c.z) < 6.0)
            {
                continue;
            }
            let by = Self::terrain_height(bx, bz, seed);
            boulders.push(BoulderPlacement {
                x: bx,
                y: by,
                z: bz,
                scale: rng.range_f32(0.7, 2.4),
                yaw: rng.range_f32(0.0, std::f32::consts::TAU),
            });
        }

        // Spawn right in Oakhaven Town Square just south of the stone well, facing north through the town gate!
        let spawn_z = 106.5;
        let spawn_x = town_x;
        let spawn_y = Self::terrain_height(spawn_x, spawn_z, seed);

        Self {
            seed,
            half_width,
            z_min,
            z_max,
            town_center: [town_x, town_z],
            town_plaza_radius: Self::TOWN_PLAZA_RADIUS,
            spawn_pos: [spawn_x, spawn_y, spawn_z],
            landmarks,
            road_points,
            cottages,
            town_props,
            pines,
            boulders,
            quill_sigils,
            blade_anomalies,
        }
    }

    /// Evaluates the reactive creeping corner ink-darkness for 2D Quill View at `(x, z)`.
    /// Approaches 0.08 inside Oakhaven Town Square and surges toward 1.0 near hidden 3D anomalies
    /// or as the player ventures north toward the colossal Citadel.
    pub fn darkness_pressure_at(&self, x: f32, z: f32) -> DarknessReading {
        let north_dread = ((84.0 - z) / 250.0).clamp(0.0, 0.42);

        let mut max_anomaly_pressure = 0.0_f32;
        let mut nearest_dist = f32::MAX;
        let mut nearest_name: Option<String> = None;

        for anomaly in &self.blade_anomalies {
            let d = (x - anomaly.x).hypot(z - anomaly.z);
            if d < nearest_dist {
                nearest_dist = d;
            }
            if d < anomaly.dread_radius {
                let norm = 1.0 - (d / anomaly.dread_radius);
                let pressure = norm * norm * (3.0 - 2.0 * norm);
                if pressure > max_anomaly_pressure {
                    max_anomaly_pressure = pressure;
                    nearest_name = Some(anomaly.name.clone());
                }
            }
        }

        let intensity = (0.09 + north_dread * 0.55 + max_anomaly_pressure * 0.85).clamp(0.0, 1.0);

        DarknessReading {
            intensity,
            nearest_anomaly_dist: nearest_dist,
            nearest_anomaly_name: nearest_name,
        }
    }
}
