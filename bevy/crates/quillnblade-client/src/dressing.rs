//! Lived-in dressing for Oakhaven square: a bench by the well, firewood under
//! the eaves, Mira's herb stall, a half-unloaded cart, the trough by the road,
//! the notice board and a line of washing. Each design merges into one painted
//! mesh, so a repeat costs one more instance in either scope.
use bevy::prelude::*;
use quillnblade_core::TownPropKind;

use crate::oakhaven::Kit;

const OAK: u32 = 0x6b4630;
const OAK_LIGHT: u32 = 0x8f6440;
const BEAM: u32 = 0x422939;
const BARK: u32 = 0x55392b;
const HEARTWOOD: u32 = 0xc39a68;
const STONE: u32 = 0x958993;
const STONE_DARK: u32 = 0x6e6779;
const IRON: u32 = 0x3a3d48;
const PARCHMENT: u32 = 0xe8d9b5;
const SACK: u32 = 0xb59b72;
const LEAF: u32 = 0x306054;
const SAGE: u32 = 0x719155;
const ROSE: u32 = 0x9e5a5e;
const GOLD: u32 = 0xf4ca60;
const WATER: u32 = 0x2c3f4f;

fn cylinder(r: f32, h: f32) -> Mesh {
    Cylinder::new(r, h).mesh().resolution(10).build()
}

fn crate_box(k: &mut Kit, at: [f32; 3], size: f32, turn: f32) {
    let q = Quat::from_rotation_y(turn);
    k.add(Cuboid::from_length(size).into(), at, q, OAK_LIGHT);
    // Darker slats on the visible faces read as a crate rather than a block.
    for dy in [-0.32, 0.32] {
        k.add(
            Cuboid::new(size + 0.02, size * 0.12, size + 0.02).into(),
            [at[0], at[1] + dy * size, at[2]],
            q,
            OAK,
        );
    }
    k.add(
        Cuboid::new(size * 0.12, size + 0.02, size + 0.02).into(),
        at,
        q,
        OAK,
    );
}

fn bench() -> Mesh {
    let mut k = Kit::default();
    for x in [-0.68, 0.68] {
        k.block([x, 0.22, 0.], [0.26, 0.44, 0.5], STONE);
        k.block([x, 0.03, 0.02], [0.32, 0.06, 0.56], STONE_DARK);
    }
    k.block([0., 0.5, 0.], [1.86, 0.1, 0.56], 0xa8784c);
    k.block([0., 0.46, 0.27], [1.86, 0.05, 0.04], OAK);
    k.finish()
}

fn wood_pile() -> Mesh {
    let mut k = Kit::default();
    let log = |k: &mut Kit, x: f32, y: f32, r: f32| {
        let along = Quat::from_rotation_x(std::f32::consts::FRAC_PI_2);
        k.add(cylinder(r, 0.82), [x, y, 0.], along, BARK);
        k.add(cylinder(r * 0.72, 0.02), [x, y, 0.415], along, HEARTWOOD);
    };
    for (row, count) in [(0, 5), (1, 4), (2, 3), (3, 1)] {
        for i in 0..count {
            let r = 0.19 + 0.025 * (((row * 7 + i * 3) % 4) as f32 / 3.);
            let x = (i as f32 - (count - 1) as f32 * 0.5) * 0.4;
            log(&mut k, x, 0.2 + row as f32 * 0.33, r);
        }
    }
    // Chopping block with a split log and a hatchet left in it.
    k.add(
        cylinder(0.27, 0.48),
        [1.38, 0.24, 0.28],
        Quat::IDENTITY,
        BARK,
    );
    k.add(
        cylinder(0.22, 0.02),
        [1.38, 0.485, 0.28],
        Quat::IDENTITY,
        HEARTWOOD,
    );
    k.add(
        Cuboid::new(0.06, 0.62, 0.06).into(),
        [1.32, 0.74, 0.28],
        Quat::from_rotation_z(0.5),
        OAK_LIGHT,
    );
    k.add(
        Cuboid::new(0.22, 0.14, 0.04).into(),
        [1.48, 0.52, 0.28],
        Quat::from_rotation_z(0.5),
        IRON,
    );
    k.finish()
}

fn herb_stall() -> Mesh {
    let mut k = Kit::default();
    // Table, posts and a striped awning dropping toward the square.
    k.block([0., 0.88, 0.1], [2.5, 0.1, 0.95], OAK_LIGHT);
    k.block([0., 0.6, 0.55], [2.5, 0.4, 0.06], OAK);
    for x in [-1.18, 1.18] {
        k.block([x, 1.15, -0.45], [0.12, 2.3, 0.12], BEAM);
        k.block([x, 0.88, 0.55], [0.12, 1.76, 0.12], BEAM);
    }
    let slope = 0.4_f32;
    for i in 0..5 {
        let x = -1.0 + i as f32 * 0.5;
        k.add(
            Cuboid::new(0.5, 0.05, 1.3).into(),
            [x, 2.02, 0.07],
            Quat::from_rotation_x(slope),
            if i % 2 == 0 { PARCHMENT } else { ROSE },
        );
        // Scalloped valance on the front edge.
        k.block(
            [x, 1.68, 0.66],
            [0.44, 0.16, 0.04],
            if i % 2 == 0 { PARCHMENT } else { ROSE },
        );
    }
    // Herb bundles, a basket and stoppered jars.
    for (i, x) in [-0.95_f32, -0.6, -0.25].into_iter().enumerate() {
        k.add(
            Sphere::new(0.17).mesh().ico(1).unwrap(),
            [x, 1.07, 0.2 - i as f32 * 0.05],
            Quat::IDENTITY,
            if i % 2 == 0 { SAGE } else { LEAF },
        );
    }
    k.add(cylinder(0.26, 0.2), [0.35, 1.03, 0.15], Quat::IDENTITY, OAK);
    k.add(
        Sphere::new(0.2).mesh().ico(1).unwrap(),
        [0.35, 1.12, 0.15],
        Quat::IDENTITY,
        SAGE,
    );
    for (i, x) in [0.8_f32, 1.0].into_iter().enumerate() {
        k.add(
            cylinder(0.08, 0.24),
            [x, 1.05, 0.28 - i as f32 * 0.2],
            Quat::IDENTITY,
            0x7fa592,
        );
        k.add(
            cylinder(0.05, 0.05),
            [x, 1.19, 0.28 - i as f32 * 0.2],
            Quat::IDENTITY,
            OAK,
        );
    }
    // Drying bunches hung from the awning rail.
    for x in [-0.75, -0.15, 0.45] {
        k.block([x, 1.48, 0.5], [0.02, 0.28, 0.02], BEAM);
        k.block([x, 1.32, 0.5], [0.14, 0.16, 0.1], SAGE);
    }
    k.finish()
}

fn hand_cart() -> Mesh {
    let mut k = Kit::default();
    k.block([0.2, 0.74, 0.], [1.8, 0.1, 1.08], OAK_LIGHT);
    for z in [-0.52, 0.52] {
        k.block([0.2, 0.92, z], [1.8, 0.3, 0.06], OAK);
    }
    k.block([1.08, 0.92, 0.], [0.06, 0.3, 1.08], OAK);
    let wheel = Quat::from_rotation_x(std::f32::consts::FRAC_PI_2);
    for z in [-0.64, 0.64] {
        k.add(cylinder(0.44, 0.08), [0.35, 0.44, z], wheel, BEAM);
        k.add(cylinder(0.12, 0.1), [0.35, 0.44, z], wheel, IRON);
    }
    // Shafts resting on the cobbles.
    for z in [-0.4, 0.4] {
        k.add(
            Cuboid::new(1.5, 0.08, 0.08).into(),
            [-1.15, 0.42, z],
            Quat::from_rotation_z(0.26),
            OAK,
        );
    }
    // What's left of the load: sacks and a crate; one sack already set down.
    for (at, r) in [([0.55, 1.02, -0.2], 0.3), ([0.0, 0.98, 0.22], 0.27)] {
        k.add(
            Sphere::new(r).mesh().ico(1).unwrap(),
            at,
            Quat::IDENTITY,
            SACK,
        );
    }
    crate_box(&mut k, [0.62, 1.03, 0.26], 0.48, 0.2);
    k.add(
        Sphere::new(0.28).mesh().ico(1).unwrap(),
        [-0.65, 0.24, 0.78],
        Quat::IDENTITY,
        SACK,
    );
    k.finish()
}

fn trough() -> Mesh {
    let mut k = Kit::default();
    k.block([0., 0.36, 0.], [2.1, 0.08, 0.72], OAK);
    for z in [-0.34, 0.34] {
        k.block([0., 0.56, z], [2.1, 0.44, 0.08], OAK);
    }
    for x in [-1.03, 1.03] {
        k.block([x, 0.56, 0.], [0.08, 0.44, 0.72], OAK);
        k.block([x * 0.8, 0.16, 0.], [0.16, 0.32, 0.6], STONE_DARK);
    }
    for x in [-0.6, 0.6] {
        k.block([x, 0.58, 0.], [0.06, 0.46, 0.78], IRON);
    }
    k.block([0., 0.68, 0.], [1.98, 0.02, 0.6], WATER);
    k.finish()
}

fn notice_board() -> Mesh {
    let mut k = Kit::default();
    for x in [-0.66, 0.66] {
        k.block([x, 1.08, 0.], [0.12, 2.16, 0.12], BEAM);
    }
    k.block([0., 1.45, 0.02], [1.36, 0.96, 0.06], OAK);
    for side in [-1., 1.] {
        k.add(
            Cuboid::new(0.82, 0.07, 0.4).into(),
            [side * 0.36, 2.2, 0.],
            Quat::from_rotation_z(-side * 0.38),
            BEAM,
        );
    }
    // Pinned notices, and one letter sealed with a little gold sun.
    for (x, y, w, h, turn) in [
        (-0.36, 1.58, 0.4, 0.5, 0.06),
        (0.18, 1.62, 0.36, 0.3, -0.08),
        (0.3, 1.22, 0.42, 0.34, 0.04),
        (-0.3, 1.14, 0.3, 0.26, -0.05),
    ] {
        k.add(
            Cuboid::new(w, h, 0.02).into(),
            [x, y, 0.065],
            Quat::from_rotation_z(turn),
            PARCHMENT,
        );
    }
    k.block([0.3, 1.22, 0.08], [0.08, 0.08, 0.02], GOLD);
    k.finish()
}

fn crate_stack() -> Mesh {
    let mut k = Kit::default();
    crate_box(&mut k, [-0.3, 0.3, 0.05], 0.6, 0.05);
    crate_box(&mut k, [0.32, 0.27, -0.06], 0.54, -0.12);
    crate_box(&mut k, [-0.18, 0.86, 0.], 0.52, 0.2);
    k.add(cylinder(0.24, 0.62), [0.4, 0.31, 0.42], Quat::IDENTITY, OAK);
    k.add(cylinder(0.25, 0.06), [0.4, 0.5, 0.42], Quat::IDENTITY, BEAM);
    k.finish()
}

fn bake_oven() -> Mesh {
    let mut k = Kit::default();
    // Stone plinth, clay dome, a dark mouth with embers and a short flue.
    k.block([0., 0.35, 0.], [1.9, 0.7, 1.6], STONE);
    k.block([0., 0.72, 0.], [2.0, 0.08, 1.7], STONE_DARK);
    k.add(
        Sphere::new(0.82).mesh().uv(16, 8),
        [0., 0.76, -0.05],
        Quat::IDENTITY,
        0xa0634a,
    );
    k.block([0., 1.0, 0.72], [0.74, 0.5, 0.12], 0x8b5640);
    k.block([0., 0.98, 0.76], [0.5, 0.36, 0.08], 0x1c1418);
    k.block([0., 0.84, 0.79], [0.38, 0.07, 0.04], 0xe0782e);
    k.block([0.42, 1.72, -0.3], [0.26, 0.5, 0.26], STONE_DARK);
    // Flour sacks and a long peel leaning on the plinth.
    for (at, r) in [([-0.72, 0.26, 1.02], 0.26), ([-0.36, 0.22, 1.08], 0.22)] {
        k.add(
            Sphere::new(r).mesh().ico(1).unwrap(),
            at,
            Quat::IDENTITY,
            PARCHMENT,
        );
    }
    k.add(
        Cuboid::new(0.06, 1.7, 0.06).into(),
        [0.86, 0.84, 0.86],
        Quat::from_rotation_z(-0.22),
        OAK_LIGHT,
    );
    k.add(
        Cuboid::new(0.3, 0.36, 0.03).into(),
        [0.68, 0.14, 0.86],
        Quat::from_rotation_z(-0.22),
        OAK_LIGHT,
    );
    // Tomorrow's loaves cooling on a board.
    k.block([-0.25, 0.83, 0.5], [0.9, 0.05, 0.44], OAK);
    for x in [-0.52, -0.25, 0.02] {
        k.add(
            Sphere::new(0.13).mesh().ico(1).unwrap(),
            [x, 0.9, 0.5],
            Quat::IDENTITY,
            0xc98a45,
        );
    }
    k.finish()
}

fn laundry_frame() -> Mesh {
    let mut k = Kit::default();
    let span = TownPropKind::LAUNDRY_HALF_SPAN;
    for x in [-span, span] {
        k.block([x, 1.1, 0.], [0.12, 2.2, 0.12], BEAM);
        k.block([x, 2.08, 0.], [0.32, 0.07, 0.07], BEAM);
    }
    // A slight sag, drawn as three straight runs.
    let points = [
        [-span, 2.08],
        [-span * 0.33, 1.94],
        [span * 0.33, 1.94],
        [span, 2.08],
    ];
    for w in points.windows(2) {
        let (a, b) = (Vec2::from(w[0]), Vec2::from(w[1]));
        let mid = (a + b) * 0.5;
        k.add(
            Cuboid::new(a.distance(b), 0.025, 0.025).into(),
            [mid.x, mid.y, 0.],
            Quat::from_rotation_z((b.y - a.y).atan2(b.x - a.x)),
            PARCHMENT,
        );
    }
    k.finish()
}

/// Cloth hung from a line; swings back under its own weight in the shared breeze.
#[derive(Component)]
pub struct Washing {
    phase: f32,
    weight: f32,
}

pub struct Dressing {
    meshes: Vec<(TownPropKind, Handle<Mesh>)>,
    cloth: Vec<(Handle<Mesh>, f32, f32)>,
}

impl Dressing {
    pub fn new(meshes: &mut Assets<Mesh>) -> Self {
        let mut list = Vec::new();
        for (kind, mesh) in [
            (TownPropKind::WellBench, bench()),
            (TownPropKind::WoodPile, wood_pile()),
            (TownPropKind::HerbStall, herb_stall()),
            (TownPropKind::HandCart, hand_cart()),
            (TownPropKind::Trough, trough()),
            (TownPropKind::NoticeBoard, notice_board()),
            (TownPropKind::CrateStack, crate_stack()),
            (TownPropKind::LaundryLine, laundry_frame()),
            (TownPropKind::BakeOven, bake_oven()),
        ] {
            list.push((kind, meshes.add(mesh)));
        }
        // Sheet, shirt, cloth: offset along the line with their drop.
        let mut cloth = Vec::new();
        for (x, w, h, color) in [
            (-1.35, 0.9, 0.95, PARCHMENT),
            (-0.15, 0.6, 0.7, ROSE),
            (0.75, 0.7, 0.8, 0x5f7396),
            (1.6, 0.45, 0.55, 0xd8c7a0),
        ] {
            let mut k = Kit::default();
            k.block([0., -h * 0.5, 0.], [w, h, 0.03], color);
            // Clothes pegs.
            for px in [-w * 0.38, w * 0.38] {
                k.block([px, -0.02, 0.], [0.05, 0.09, 0.05], OAK_LIGHT);
            }
            cloth.push((meshes.add(k.finish()), x, w));
        }
        Self {
            meshes: list,
            cloth,
        }
    }

    pub fn spawn(
        &self,
        p: &mut ChildSpawnerCommands,
        kind: TownPropKind,
        paint: &Handle<StandardMaterial>,
    ) {
        let Some((_, mesh)) = self.meshes.iter().find(|(k, _)| *k == kind) else {
            return;
        };
        p.spawn((Mesh3d(mesh.clone()), MeshMaterial3d(paint.clone())));
        if kind == TownPropKind::LaundryLine {
            let span = TownPropKind::LAUNDRY_HALF_SPAN;
            for (i, (cloth, x, w)) in self.cloth.iter().enumerate() {
                // Rope height under this piece of washing.
                let sag = 1.94 + 0.14 * ((x.abs() - span * 0.33) / (span * 0.67)).max(0.);
                p.spawn((
                    Mesh3d(cloth.clone()),
                    MeshMaterial3d(paint.clone()),
                    Transform::from_xyz(*x, sag, 0.),
                    Washing {
                        phase: i as f32 * 1.7,
                        weight: 1.0 / w.max(0.3),
                    },
                ));
            }
        }
    }
}

/// One prevailing breeze from the west. Gusts arrive slowly; each cloth lags by its phase.
pub fn sway(time: Res<Time>, mut q: Query<(&Washing, &mut Transform)>) {
    let t = time.elapsed_secs();
    let gust = 0.55 + 0.45 * (t * 0.31).sin() * (t * 0.17 + 1.3).sin();
    for (w, mut tf) in &mut q {
        let swing = (t * 1.6 * w.weight.sqrt() + w.phase).sin();
        let flutter = (t * 4.3 + w.phase * 2.1).sin() * 0.04;
        tf.rotation = Quat::from_rotation_x(-(0.12 + 0.2 * gust) * (0.6 + 0.4 * swing) + flutter)
            * Quat::from_rotation_z(0.05 * gust * swing);
    }
}
