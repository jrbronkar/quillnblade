use serde::{Deserialize, Serialize};

use crate::collision::Collider;
use crate::rng::{SeededRng, fbm_2d};
use crate::scope::ScopeVisibility;

/// Hermite step from 0 at `edge0` to 1 at `edge1` (edges may be given in either order).
fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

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

impl LandmarkKind {
    pub const WATCHPOST_TOWER_RADIUS: f32 = 3.2;
    pub const SHRINE_PILLAR_SIZE: f32 = 0.95;
    pub const SHRINE_INNER_PILLAR_OFFSET_X: f32 = 2.1;
    pub const SHRINE_OUTER_PILLAR_COUNT: usize = 5;
    pub const SHRINE_OUTER_RING_RADIUS: f32 = 5.8;
    pub const SHRINE_OUTER_PHASE: f32 = 0.4;
    pub const SHRINE_OUTER_SCALE: f32 = 0.75;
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
    Inn,
    Church,
}

impl CottageStyle {
    /// Ground-floor `[width, wall_height, depth]` in unscaled world units.
    pub const fn wall_dimensions(self) -> [f32; 3] {
        match self {
            Self::Inn => [9.6, 3.6, 8.4],
            Self::Church => [7.2, 5.6, 9.6],
            Self::Tavern => [6.6, 2.7, 5.2],
            Self::ClayRoof | Self::SlateRoof => [5.0, 3.1, 4.6],
        }
    }

    /// Ground-floor XZ half-extents `[hx, hz]` in unscaled world units.
    pub const fn footprint_half_extents(self) -> [f32; 2] {
        let [w, _, d] = self.wall_dimensions();
        [w * 0.5, d * 0.5]
    }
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
    /// Small stories placed where people would use them (art direction V4).
    WellBench,
    WoodPile,
    HerbStall,
    HandCart,
    Trough,
    NoticeBoard,
    CrateStack,
    LaundryLine,
    BakeOven,
}

impl TownPropKind {
    pub const WELL_BASIN_RADIUS: f32 = 1.35;
    pub const NORTHERN_GATE_PILLAR_OFFSET_X: f32 = 3.9;
    pub const NORTHERN_GATE_PILLAR_SIZE: f32 = 1.8;
    pub const FENCE_WIDTH: f32 = 4.2;
    pub const FENCE_HEIGHT: f32 = 1.8;
    pub const FENCE_HALF_DEPTH: f32 = 0.25;
    pub const POST_COLLIDER_RADIUS: f32 = 0.25;

    /// Unrotated XZ half-extents of a dressing prop's solid base, or `None` for
    /// the original structures, which have bespoke colliders.
    pub const fn dressing_half_extents(self) -> Option<[f32; 2]> {
        match self {
            Self::WellBench => Some([0.95, 0.32]),
            Self::WoodPile => Some([1.15, 0.45]),
            Self::HerbStall => Some([1.35, 0.6]),
            Self::HandCart => Some([1.25, 0.7]),
            Self::Trough => Some([1.05, 0.38]),
            Self::NoticeBoard => Some([0.75, 0.16]),
            Self::CrateStack => Some([0.62, 0.5]),
            Self::BakeOven => Some([1.0, 0.85]),
            // Two thin posts carry the line; the cloth between them is passable.
            Self::LaundryLine => None,
            _ => None,
        }
    }

    /// Half-span of the laundry line between its posts.
    pub const LAUNDRY_HALF_SPAN: f32 = 2.2;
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

impl PinePlacement {
    pub fn trunk_collider_radius(&self) -> f32 {
        self.radius * 0.55
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BoulderPlacement {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub scale: f32,
    pub yaw: f32,
}

impl BoulderPlacement {
    pub fn collider_radius(&self) -> f32 {
        self.scale * 1.08
    }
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
    pub colliders: Vec<Collider>,
}

impl ValleyWorld {
    pub const DEFAULT_SEED: u64 = 0x5155_494C_4C30_0001;
    pub const TOWN_CENTER_X: f32 = 0.;
    pub const TOWN_CENTER_Z: f32 = 100.0;
    pub const TOWN_PLAZA_RADIUS: f32 = 16.0;

    /// Center of the Citadel's crag-top plateau, due north of Oakhaven's gate.
    pub const CITADEL_X: f32 = 0.0;
    pub const CITADEL_Z: f32 = -222.0;
    /// The upper keep has its own architectural grid above the outer ward.
    pub const KEEP_Z: f32 = Self::CITADEL_Z - 102.;
    pub const KEEP_SCALE: f32 = 1.5;
    pub const KEEP_RISE: f32 = 16.;
    /// Height of the level crag the Citadel stands on, high above the town terrace.
    pub const CITADEL_PLATEAU_Y: f32 = 72.0;
    /// East, west, east, then a short approach to the gate. World x, height, z.
    pub const ASCENT_PATH: [[f32; 3]; 6] = [
        [0., 2., -92.],
        [60., 14., -111.],
        [-60., 36., -132.],
        [60., 58., -153.],
        [0., 68.25, -172.],
        [0., Self::CITADEL_PLATEAU_Y, -186.],
    ];
    pub const ASCENT_FOOT_Z: f32 = Self::ASCENT_PATH[0][2];
    pub const ROAD_HALF_WIDTH: f32 = 4.5;
    /// Players stop in the forecourt in front of the Citadel gatehouse.
    pub const CITADEL_FORECOURT_Z: f32 = -188.0;
    /// Hairpin vertices of `ASCENT_PATH`, where the road turns back on itself.
    const ASCENT_HAIRPINS: [usize; 3] = [1, 2, 3];
    /// The road south of Oakhaven winds up a wooded slope to a level crest that
    /// looks back over the roofs to the Citadel. World x, height, z. The slope is
    /// gentle by the town and steepens toward the top, so from the lookout the
    /// road stays in view all the way down.
    pub const CREST_PATH: [[f32; 3]; 6] = [
        [0., 6.2, 123.],
        [-16., 9., 148.],
        [16., 15., 173.],
        [-14., 23., 200.],
        [6., 30.5, 224.],
        [0., 34., 238.],
    ];
    pub const CREST_Z: f32 = Self::CREST_PATH[Self::CREST_PATH.len() - 1][2];
    /// The valley road hands over to the crest road just south of the square.
    const CREST_JUNCTION_Z: f32 = Self::CREST_PATH[0][2];

    /// Smoothly winding valley road centerline `x(z)` from Oakhaven Town (`z = 135`)
    /// north to the foot of the Citadel switchbacks.
    pub fn road_center_x(z: f32, seed: u64) -> f32 {
        let z = z.max(Self::ASCENT_FOOT_Z);
        let phase = ((seed & 0xFF) as f32) * 0.01;
        let primary = (z * 0.024 + phase).sin() * 14.0;
        let secondary = (z * 0.061 - 0.8 + phase * 0.5).cos() * 4.5;
        // Straighten cleanly through Oakhaven Town Square (z ~ 82..120) so the town & northern gate
        // frame the Citadel vista directly ahead. South of the square the crest road takes over
        // on the same axis.
        let town_blend = smoothstep(18., 55., (Self::TOWN_CENTER_Z - z).max(0.));
        // Straighten again into the foot of the ascent, directly below the Citadel.
        let north_blend = ((z - Self::ASCENT_FOOT_Z) / 30.0).clamp(0.0, 1.0);
        // The western lane clears the well and rejoins the gate on axis.
        let bypass = smoothstep(85., 98., z) * smoothstep(123., 107., z);
        (primary + secondary) * town_blend * north_blend - 3.65 * bypass
    }

    fn valley_road_distance(x: f32, z: f32, seed: u64) -> f32 {
        if !(Self::ASCENT_FOOT_Z..=Self::CREST_JUNCTION_Z + 1.).contains(&z) {
            return 999.0;
        }
        (x - Self::road_center_x(z, seed)).abs()
    }

    /// Distance to the switchbacks and their graded height at `(x, z)`.
    fn ascent(x: f32, z: f32) -> (f32, f32) {
        Self::follow(&Self::ASCENT_PATH, &Self::ASCENT_HAIRPINS, x, z)
    }

    /// Distance to the crest road and its graded height at `(x, z)`.
    fn crest(x: f32, z: f32) -> (f32, f32) {
        Self::follow(&Self::CREST_PATH, &[], x, z)
    }

    /// Project onto each leg of a graded road. The last 18 units either side of
    /// a hairpin share a landing so opposite grades never fight over the same ground.
    fn follow(path: &[[f32; 3]], hairpins: &[usize], x: f32, z: f32) -> (f32, f32) {
        let mut nearest = f32::INFINITY;
        let mut total = 0.;
        let mut height = 0.;
        for (i, pair) in path.windows(2).enumerate() {
            let [ax, ay, az] = pair[0];
            let [bx, by, bz] = pair[1];
            let (dx, dz) = (bx - ax, bz - az);
            let len = dx.hypot(dz);
            let t = (((x - ax) * dx + (z - az) * dz) / (len * len)).clamp(0., 1.);
            let d = (x - ax - t * dx).hypot(z - az - t * dz);
            nearest = nearest.min(d);
            if d > 16. {
                continue;
            }
            let start = if hairpins.contains(&i) { 18. } else { 0. };
            let end = if hairpins.contains(&(i + 1)) {
                len - 18.
            } else {
                len
            };
            let grade = ((t * len - start) / (end - start)).clamp(0., 1.);
            // Inverse quartic influence keeps the centerline on its grade
            // while avoiding a hard seam between parallel terraces.
            let w = (1. - smoothstep(12., 16., d)) / (1. + d * d).powi(2);
            height += w * (ay + (by - ay) * grade);
            total += w;
        }
        (nearest, height / total.max(f32::MIN_POSITIVE))
    }

    pub fn road_distance(x: f32, z: f32, seed: u64) -> f32 {
        let valley = Self::valley_road_distance(x, z, seed);
        if z > Self::CREST_JUNCTION_Z - 16. {
            return valley.min(Self::crest(x, z).0);
        }
        if z > Self::ASCENT_FOOT_Z + 16. {
            return valley;
        }
        valley.min(Self::ascent(x, z).0)
    }

    pub fn citadel_forecourt_distance(x: f32, z: f32) -> f32 {
        let [gx, _, gz] = Self::ASCENT_PATH[Self::ASCENT_PATH.len() - 1];
        (x - gx).hypot(z - gz)
    }

    /// Distance from `(x, z)` to Oakhaven's cobblestone town square center.
    pub fn town_plaza_distance(x: f32, z: f32, _seed: u64) -> f32 {
        let tx = Self::TOWN_CENTER_X;
        (x - tx).hypot(z - Self::TOWN_CENTER_Z)
    }

    /// Heightfield `y(x, z)` for Oakhaven's level town terrace, rolling valley floor,
    /// flanking pine ridges, the Citadel crag with its switchback road, and the mountain wall.
    pub fn terrain_height(x: f32, z: f32, seed: u64) -> f32 {
        let town_d = Self::town_plaza_distance(x, z, seed)
            .min((x + 11.5).hypot(z - 92.) + 8.)
            .min((x - 15.).hypot(z - 103.5) + 8.);

        // Flatten Oakhaven Town Square cleanly into a cozy elevated village terrace
        // so 2D pixel cottages, lanterns, and the stone well sit neatly like a classic RPG town!
        let town_flat = ((town_d - 16.0) / 14.0).clamp(0.0, 1.0);
        let town_smooth = town_flat * town_flat * (3.0 - 2.0 * town_flat);

        let mut wild_y = Self::natural_height(x, z, seed);
        if z >= Self::ASCENT_FOOT_Z {
            let lane = 1.
                - smoothstep(
                    Self::ROAD_HALF_WIDTH,
                    12.,
                    Self::valley_road_distance(x, z, seed),
                );
            let bed = 2. + 4.2 * smoothstep(46., 84., z);
            wild_y += (bed - wild_y) * lane;
        }
        if z < Self::ASCENT_FOOT_Z + 16. {
            let radius = (x - Self::CITADEL_X).hypot(z - Self::CITADEL_Z);
            let plateau = (1. - smoothstep(64., 79., radius)) * smoothstep(-167., -188., z);
            wild_y += (Self::CITADEL_PLATEAU_Y - wild_y) * plateau;
            let (distance, grade) = Self::ascent(x, z);
            wild_y += (grade - wild_y) * (1. - smoothstep(Self::ROAD_HALF_WIDTH, 15., distance));
        }
        if z > Self::CREST_JUNCTION_Z - 16. {
            let (distance, grade) = Self::crest(x, z);
            // The roadbed widens into a lookout at the top of the climb.
            let [cx, _, cz] = Self::CREST_PATH[Self::CREST_PATH.len() - 1];
            let lookout = 1. - smoothstep(4., 9., (x - cx).hypot(z - cz));
            let bed = 1. - smoothstep(Self::ROAD_HALF_WIDTH, 15., distance);
            wild_y += (grade - wild_y) * bed.max(lookout);
        }

        let town_terrace_y = 6.2;
        town_terrace_y + (wild_y - town_terrace_y) * town_smooth
    }

    /// Uncarved landscape: valley floor, ridges, the Citadel crag and the northern massif.
    fn natural_height(x: f32, z: f32, seed: u64) -> f32 {
        let road_x = Self::road_center_x(z, seed);
        let dist_from_road = (x - road_x).abs();

        // Valley cross-section: meadow floor near road, rising into forested ridges on flanks
        let valley_wall = ((dist_from_road - 15.0).max(0.0) / 52.0).powf(1.65) * 34.0;

        // Rolling organic hills (suppressed on the roadbed)
        let road_flatten = ((dist_from_road - 3.5) / 8.0).clamp(0.0, 1.0);
        let hill_noise = (fbm_2d(x * 0.018, z * 0.018, seed ^ 0xA11C_E001, 4) - 0.45) * 14.0;
        let micro_noise = (fbm_2d(x * 0.075, z * 0.075, seed ^ 0xBEEF_0042, 2) - 0.5) * 1.4;

        // Oakhaven sits on a gentle elevated southern terrace dipping into the valley floor.
        // South of the town a wooded slope climbs to the crest, then falls away behind it.
        let overlook = ((z - 62.0).max(0.0) / 50.0).clamp(0.0, 1.0).powf(1.3) * 8.5
            + ((z - Self::CREST_JUNCTION_Z) / (Self::CREST_Z - Self::CREST_JUNCTION_Z))
                .clamp(0., 1.)
                .powf(1.35)
                * 26.0
            - smoothstep(Self::CREST_Z + 10., Self::CREST_Z + 70., z) * 24.0;

        // The Citadel crag rises at the head of the valley straight up to its plateau, then
        // falls away behind into a low pass so the castle stands against open sky.
        let foothills = ((-55.0 - z).max(0.0) / 110.0).powf(1.55) * 28.0;
        let foothills = foothills.min(9.0);
        let face = smoothstep(-104., -204., z) * (Self::CITADEL_PLATEAU_Y - 6.0);
        let pass_drop = smoothstep(-255.0, -320.0, z) * 30.0;
        let crag = foothills + face - pass_drop;

        // Massive mountain shoulders flank the crag and the pass on either side.
        let shoulders = if z < -120.0 {
            let m_t = ((-120.0 - z) / 150.0).clamp(0.0, 1.6);
            let rock = fbm_2d(x * 0.018, z * 0.018, seed ^ 0xC17A_DE11, 4);
            let flank = smoothstep(78., 152., x.abs());
            m_t.min(1.) * (60. + rock * 64.) * flank
        } else {
            0.0
        };

        overlook
            + crag
            + valley_wall * (1. - 0.63 * smoothstep(-85., -218., z))
            + (hill_noise + micro_noise) * (0.20 + 0.80 * road_flatten)
            + shoulders
    }

    /// Generate the full deterministic valley world from a seed.
    pub fn generate(seed: u64) -> Self {
        let mut rng = SeededRng::new(seed);
        let half_width = 135.0;
        let z_min = Self::CITADEL_FORECOURT_Z;
        let z_max = Self::CREST_Z + 6.0;

        let town_z = Self::TOWN_CENTER_Z;
        let town_x = Self::TOWN_CENTER_X;

        // 1. Set Anchor Landmarks (handcrafted narrative spine of the valley)
        let shrine_z = 38.0;
        let shrine_x = Self::road_center_x(shrine_z, seed) - 18.0;

        let hamlet_z = -16.0;
        let hamlet_x = Self::road_center_x(hamlet_z, seed);

        let watch_z = -74.0;
        let watch_x = Self::road_center_x(watch_z, seed) + 12.0;

        let citadel_x = Self::CITADEL_X;
        let citadel_z = Self::CITADEL_Z;
        let citadel_y = Self::CITADEL_PLATEAU_Y;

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

        // 2. Road ribbon polyline points: down from the crest, the valley road,
        // then the switchbacks to the gate
        let mut road_points = Vec::new();
        let graded = |road_points: &mut Vec<[f32; 3]>, path: &[[f32; 3]]| {
            for pair in path.windows(2) {
                let ([ax, _, az], [bx, _, bz]) = (pair[0], pair[1]);
                let steps = ((bx - ax).hypot(bz - az) / 3.0).ceil() as usize;
                for k in 0..steps {
                    let t = k as f32 / steps as f32;
                    let (px, pz) = (ax + (bx - ax) * t, az + (bz - az) * t);
                    road_points.push([px, Self::terrain_height(px, pz, seed), pz]);
                }
            }
        };
        let mut descent = Self::CREST_PATH;
        descent.reverse();
        graded(&mut road_points, &descent);
        let mut z = Self::CREST_JUNCTION_Z;
        while z > Self::ASCENT_FOOT_Z {
            let rx = Self::road_center_x(z, seed);
            let ry = Self::terrain_height(rx, z, seed);
            road_points.push([rx, ry, z]);
            z -= 1.0;
        }
        graded(&mut road_points, &Self::ASCENT_PATH);
        let end = Self::ASCENT_PATH[Self::ASCENT_PATH.len() - 1];
        road_points.push(end);

        // 3. Oakhaven Town Square cottages & tavern + valley hamlet cottages
        // Faces follow the square and its side lanes.
        let mut cottages = Vec::new();
        let town_buildings: &[(f32, f32, f32, f32, CottageStyle, bool)] = &[
            // The inn opens south toward the square.
            (-11.5, 92.0, 0., 1., CottageStyle::Inn, true),
            // Apothecary / Quill-scribe cottage (northeast of square)
            (11.5, 92.5, -0.46, 1.05, CottageStyle::SlateRoof, true),
            // Western town cottages framing the plaza. Setbacks differ on each side
            // so the square reads as grown, not mirrored.
            (-14.6, 101.4, 0.82, 1.0, CottageStyle::ClayRoof, true),
            (-12.8, 113.8, 2.74, 0.96, CottageStyle::SlateRoof, true),
            // The church opens west toward the well.
            (
                15.,
                103.5,
                -std::f32::consts::FRAC_PI_2,
                1.,
                CottageStyle::Church,
                true,
            ),
            (11.6, 112.6, -2.53, 0.92, CottageStyle::ClayRoof, true),
            // Guardhouse cottages flanking the road just north of the gate
            (-12.5, 76.0, 1.23, 0.94, CottageStyle::SlateRoof, true),
            (12.5, 73.0, -1.36, 0.92, CottageStyle::ClayRoof, false),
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
            // Dressing grouped where it would be used, clear of the crossing and errands.
            (TownPropKind::WellBench, 3.6, 106.4, 0.0),
            // Bram's oven backs onto his cottage; his errand runs between it and the square.
            (TownPropKind::BakeOven, -10.95, 101.1, 0.0),
            (TownPropKind::WoodPile, -18.2, 93.8, 0.0),
            (TownPropKind::CrateStack, -17.9, 96.4, 0.2),
            (TownPropKind::HerbStall, 7.5, 95.7, -0.12),
            (TownPropKind::CrateStack, 14.0, 96.0, -0.3),
            (TownPropKind::HandCart, 16.4, 97.3, -0.42),
            (TownPropKind::Trough, 6.9, 88.9, 0.0),
            (TownPropKind::NoticeBoard, -5.9, 89.6, 0.0),
            (TownPropKind::WoodPile, -8.6, 113.6, 0.0),
            (TownPropKind::LaundryLine, 16.4, 108.6, 0.0),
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

        // Lanterns mark the foot of the climb, the outside of each hairpin and the gate
        // forecourt, so the switchbacks read as a lit zig-zag from the town below.
        let ascent_lights: &[(TownPropKind, f32, f32, f32)] = &[
            (TownPropKind::Signpost, 6.5, -85.0, -0.3),
            (TownPropKind::LanternPost, -6.5, -92.0, 0.0),
            (TownPropKind::LanternPost, 65.5, -111.0, 0.0),
            (TownPropKind::LanternPost, -65.5, -132.0, 0.0),
            (TownPropKind::LanternPost, 65.5, -153.0, 0.0),
            (TownPropKind::LanternPost, -7.0, -183.0, 0.0),
            (TownPropKind::LanternPost, 7.0, -183.0, 0.0),
        ];
        for &(kind, px, pz, yaw) in ascent_lights {
            town_props.push(TownPropPlacement {
                kind,
                x: px,
                y: Self::terrain_height(px, pz, seed),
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

        let beacon_x = 41.0;
        let beacon_z = -83.0;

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
            // Keep the Citadel crag top bare so its walls rise straight from the rock.
            if (px - citadel_x).hypot(pz - citadel_z) < 72.0 {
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

        // Clear the lookout's sightline. Removing trees after planting keeps the rest in place.
        pines.retain(|p| !Self::blocks_crest_view(p.x, p.y + p.height, p.z, seed));
        // The slope south of town has its own stream so the valley forest above keeps its layout.
        Self::plant_crest_slope(seed, &cottages, &mut pines);

        // 8. Procedural valley boulders & mossy outcrops
        let mut boulders = Vec::with_capacity(90);
        for _ in 0..180 {
            if boulders.len() >= 85 {
                break;
            }
            let bx = rng.range_f32(-half_width + 10.0, half_width - 10.0);
            let bz = rng.range_f32(-150.0, 125.0);
            if Self::road_distance(bx, bz, seed) < 8.0 {
                continue;
            }
            if Self::town_plaza_distance(bx, bz, seed) < 21.0 {
                continue;
            }
            if cottages.iter().any(|c| (bx - c.x).hypot(bz - c.z) < 6.0) {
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
        let spawn_x = Self::road_center_x(spawn_z, seed);
        let spawn_y = Self::terrain_height(spawn_x, spawn_z, seed);

        let colliders =
            Collider::build_world_colliders(&cottages, &pines, &boulders, &town_props, &landmarks);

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
            colliders,
        }
    }

    /// Eye height of a traveler standing at the crest lookout.
    pub fn crest_eye(seed: u64) -> [f32; 3] {
        let [x, _, z] = Self::CREST_PATH[Self::CREST_PATH.len() - 1];
        [x, Self::terrain_height(x, z, seed) + 1.7, z]
    }

    /// Whether a point at `(x, top, z)` would rise into the lookout's view of the
    /// valley: the cone from the crest toward the town, over the descending slope.
    pub fn blocks_crest_view(x: f32, top: f32, z: f32, seed: u64) -> bool {
        let [ex, ey, ez] = Self::crest_eye(seed);
        let ahead = ez - z;
        // Oakhaven's own border pines stand beside the square, not in front of it.
        if ahead < 4. || z < Self::TOWN_CENTER_Z + 25. {
            return false;
        }
        // About 26 degrees either side of due north.
        if (x - ex).abs() > ahead * 0.49 + 3. {
            return false;
        }
        // The sightline falls toward the square's roofs.
        let target_y = Self::terrain_height(Self::TOWN_CENTER_X, Self::TOWN_CENTER_Z, seed) + 4.;
        let t = ahead / (ez - Self::TOWN_CENTER_Z);
        top > ey + (target_y - ey) * t - 0.5
    }

    fn plant_crest_slope(seed: u64, cottages: &[CottagePlacement], pines: &mut Vec<PinePlacement>) {
        let mut rng = SeededRng::new(seed ^ 0xC2E5_7000_0000_0001);
        let [ex, _, ez] = Self::crest_eye(seed);
        // Tall dark pines either side of the lookout frame the view.
        let framing: &[(f32, f32, f32)] = &[
            (-11.5, -3.0, 15.5),
            (-15.0, 3.5, 13.0),
            (-9.0, 7.0, 12.0),
            (12.0, -2.0, 16.5),
            (16.5, 4.0, 13.5),
            (10.0, 8.5, 12.5),
        ];
        for &(dx, dz, height) in framing {
            let (px, pz) = (ex + dx, ez + dz);
            pines.push(PinePlacement {
                x: px,
                y: Self::terrain_height(px, pz, seed),
                z: pz,
                height,
                radius: 2.6,
                hue_shift: -0.06,
            });
        }
        let mut planted = 0;
        for _ in 0..900 {
            if planted >= 190 {
                break;
            }
            let px = rng.range_f32(-120.0, 120.0);
            let pz = rng.range_f32(Self::TOWN_CENTER_Z + 30.0, Self::CREST_Z + 30.0);
            let height = rng.range_f32(7.0, 14.0);
            let radius = rng.range_f32(1.8, 3.0);
            let hue_shift = rng.range_f32(-0.08, 0.04);
            let cluster = fbm_2d(px * 0.05, pz * 0.05, seed ^ 0x51DE_0E00, 3);
            let road = Self::road_distance(px, pz, seed);
            if road < 8.5 || cluster < if road < 22. { 0.55 } else { 0.36 } {
                continue;
            }
            if (px - ex).hypot(pz - ez) < 9.0 || Self::town_plaza_distance(px, pz, seed) < 30.0 {
                continue;
            }
            if cottages
                .iter()
                .any(|c| (px - c.x).hypot(pz - c.z) < 7.5 * c.scale)
            {
                continue;
            }
            let py = Self::terrain_height(px, pz, seed);
            if Self::blocks_crest_view(px, py + height, pz, seed) {
                continue;
            }
            pines.push(PinePlacement {
                x: px,
                y: py,
                z: pz,
                height,
                radius,
                hue_shift,
            });
            planted += 1;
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

#[cfg(test)]
mod tests {
    use super::*;

    const SEED: u64 = ValleyWorld::DEFAULT_SEED;

    #[test]
    fn road_reaches_the_citadel_gate_at_a_walkable_grade() {
        let world = ValleyWorld::generate(SEED);
        let road = &world.road_points;
        let (start, end) = (road[0], road[road.len() - 1]);
        assert!(start[2] > world.spawn_pos[2], "road starts south of spawn");
        assert!(
            end[2] >= world.z_min,
            "road end {end:?} is outside the playable bounds"
        );
        assert!(
            ValleyWorld::citadel_forecourt_distance(end[0], end[2]) < 1.0,
            "road ends at the forecourt"
        );
        assert!((end[1] - ValleyWorld::CITADEL_PLATEAU_Y).abs() < 0.5);

        for pair in road.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            let run = (b[0] - a[0]).hypot(b[2] - a[2]);
            assert!(run < 4.5, "gap in road between {a:?} and {b:?}");
            let grade = (b[1] - a[1]).abs() / run;
            assert!(grade < 0.32, "grade {grade:.2} between {a:?} and {b:?}");
        }
    }

    #[test]
    fn roadbed_is_level_across_its_width() {
        let legs = ValleyWorld::ASCENT_PATH.windows(2);
        for pair in legs.chain(ValleyWorld::CREST_PATH.windows(2)) {
            let ([ax, _, az], [bx, _, bz]) = (pair[0], pair[1]);
            let (a, b) = ([ax, az], [bx, bz]);
            let len = (b[0] - a[0]).hypot(b[1] - a[1]);
            let normal = [-(b[1] - a[1]) / len, (b[0] - a[0]) / len];
            for k in 1..8 {
                let t = k as f32 / 8.0;
                let c = [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
                let y = |s: f32| {
                    ValleyWorld::terrain_height(c[0] + normal[0] * s, c[1] + normal[1] * s, SEED)
                };
                let tilt = (y(3.0) - y(-3.0)).abs();
                assert!(tilt < 1.2, "roadbed tilts {tilt:.2} at {c:?}");
            }
        }
    }

    #[test]
    fn citadel_stands_on_its_plateau_in_view_of_the_town() {
        let world = ValleyWorld::generate(SEED);
        let citadel = world
            .landmarks
            .iter()
            .find(|l| l.kind == LandmarkKind::ColossalCitadel)
            .unwrap();
        for (dx, dz) in [
            (0.0, 0.0),
            (36.0, 26.0),
            (-36.0, 26.0),
            (36.0, -26.0),
            (-36.0, -26.0),
        ] {
            let y = ValleyWorld::terrain_height(citadel.x + dx, citadel.z + dz, SEED);
            assert!(
                (y - citadel.y).abs() < 0.5,
                "footprint corner ({dx}, {dz}) at {y}"
            );
        }

        // An eye at the town gate sees the foot of the gatehouse over the valley and crag face.
        let eye = [world.town_center[0], world.spawn_pos[1] + 1.7, 84.0];
        let target = [citadel.x, citadel.y + 2.0, citadel.z + 32.0];
        for k in 1..200 {
            let t = k as f32 / 200.0;
            let p: [f32; 3] = std::array::from_fn(|i| eye[i] + (target[i] - eye[i]) * t);
            let ground = ValleyWorld::terrain_height(p[0], p[2], SEED);
            assert!(
                ground < p[1],
                "terrain at {p:?} hides the Citadel ({ground})"
            );
        }
    }
    #[test]
    fn the_crest_looks_over_the_roofs_to_the_citadel() {
        for seed in [SEED, 0, 73, 255] {
            let world = ValleyWorld::generate(seed);
            let eye = ValleyWorld::crest_eye(seed);
            assert!(eye[2] <= world.z_max, "the lookout is out of bounds");
            assert!(
                eye[1] - world.spawn_pos[1] > 25.,
                "the crest stands {} above the square",
                eye[1] - world.spawn_pos[1]
            );
            let well = [
                world.town_center[0],
                world.spawn_pos[1] + 1.0,
                world.town_center[1],
            ];
            let gate = [
                ValleyWorld::CITADEL_X,
                ValleyWorld::CITADEL_PLATEAU_Y + 2.0,
                ValleyWorld::CITADEL_FORECOURT_Z,
            ];
            for target in [well, gate] {
                for k in 1..400 {
                    let t = k as f32 / 400.0;
                    let p: [f32; 3] = std::array::from_fn(|i| eye[i] + (target[i] - eye[i]) * t);
                    let ground = ValleyWorld::terrain_height(p[0], p[2], seed);
                    assert!(ground < p[1], "{seed}: terrain at {p:?} hides {target:?}");
                }
            }
            for pine in &world.pines {
                assert!(
                    !ValleyWorld::blocks_crest_view(pine.x, pine.y + pine.height, pine.z, seed),
                    "{seed}: pine at ({}, {}) blocks the lookout",
                    pine.x,
                    pine.z
                );
            }
        }
    }

    #[test]
    fn the_approach_is_clear_at_walking_intervals() {
        for seed in [SEED, 0, 73, 255] {
            let world = ValleyWorld::generate(seed);
            for pair in world.road_points.windows(2) {
                let [x, _, z] = pair[0];
                let [bx, _, bz] = pair[1];
                let mut last = ValleyWorld::terrain_height(x, z, seed);
                let stride = (bx - x).hypot(bz - z) / 16.;
                for step in 1..=16 {
                    let t = step as f32 / 16.;
                    let (px, pz) = (x + (bx - x) * t, z + (bz - z) * t);
                    let y = ValleyWorld::terrain_height(px, pz, seed);
                    let grade = (y - last).abs() / stride;
                    assert!(grade < 0.32, "{seed} at {px},{pz} grade {grade}");
                    assert!(ValleyWorld::road_distance(px, pz, seed) < 0.25);
                    last = y;
                }
            }
            let [sx, _, sz] = world.spawn_pos;
            assert!(ValleyWorld::road_distance(sx, sz, seed) < 0.01);
            for prop in &world.town_props {
                let distance = ValleyWorld::road_distance(prop.x, prop.z, seed);
                match prop.kind {
                    TownPropKind::StoneWell => assert!(distance > 2.5),
                    TownPropKind::NorthernGate => assert!(distance < 0.1),
                    TownPropKind::LanternPost => assert!(distance > 2.),
                    _ => {}
                }
            }
            for p in &world.pines {
                assert!(
                    ValleyWorld::road_distance(p.x, p.z, seed)
                        > ValleyWorld::ROAD_HALF_WIDTH + p.radius
                );
            }
            for b in &world.boulders {
                assert!(
                    ValleyWorld::road_distance(b.x, b.z, seed)
                        > ValleyWorld::ROAD_HALF_WIDTH + b.scale
                );
            }
        }
    }

    #[test]
    fn dressing_leaves_the_square_walkable() {
        let world = ValleyWorld::generate(SEED);
        let well = [world.town_center[0], world.town_center[1] - 1.0];
        let mut dressed = 0;
        for prop in &world.town_props {
            let reach = match (prop.kind.dressing_half_extents(), prop.kind) {
                (Some([hx, hz]), _) => hx.hypot(hz),
                (None, TownPropKind::LaundryLine) => TownPropKind::LAUNDRY_HALF_SPAN,
                _ => continue,
            };
            dressed += 1;
            let at = format!("{:?} at ({}, {})", prop.kind, prop.x, prop.z);
            // The Quill ring of broken arcs needs a visible margin around it.
            let ring = (prop.x - well[0]).hypot(prop.z - well[1]) - 5.5;
            assert!(ring.abs() > reach + 0.4, "{at} crowds the well ring");
            assert!(
                ValleyWorld::road_distance(prop.x, prop.z, SEED) > ValleyWorld::ROAD_HALF_WIDTH,
                "{at} sits on the road"
            );
            for c in &world.cottages {
                let [hx, hz] = c.style.footprint_half_extents();
                let dx = (prop.x - c.x).abs() - hx * c.scale;
                let dz = (prop.z - c.z).abs() - hz * c.scale;
                assert!(dx.max(dz) > 0.1, "{at} is inside a building");
            }
        }
        assert!(dressed >= 8, "the square lost its small stories");
    }
}
