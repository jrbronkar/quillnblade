//! Small painted architectural kits. Merge the solids once per design so
//! repeating a facade costs one extra mesh instance, including during a dive.
use bevy::prelude::*;

const BEAM: u32 = 0x422939;
const EDGE: u32 = 0x915038;
const BRASS: u32 = 0xe4aa53;
const SLATE: u32 = 0x575875;
const STONE: u32 = 0x958993;
const LEAF: u32 = 0x306054;
const SAGE: u32 = 0x719155;

#[derive(Default)]
pub(crate) struct Kit(Option<Mesh>);
impl Kit {
    pub(crate) fn add(&mut self, mut mesh: Mesh, at: [f32; 3], rotation: Quat, paint: u32) {
        let color = Color::srgb_u8((paint >> 16) as u8, (paint >> 8) as u8, paint as u8)
            .to_linear()
            .to_f32_array();
        mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, vec![color; mesh.count_vertices()]);
        let part =
            mesh.transformed_by(Transform::from_translation(at.into()).with_rotation(rotation));
        if let Some(base) = &mut self.0 {
            base.merge(&part).expect("indexed solids")
        } else {
            self.0 = Some(part)
        }
    }
    pub(crate) fn block(&mut self, at: [f32; 3], size: [f32; 3], paint: u32) {
        self.add(
            Cuboid::from_size(size.into()).into(),
            at,
            Quat::IDENTITY,
            paint,
        );
    }
    pub(crate) fn finish(self) -> Mesh {
        self.0.expect("nonempty kit")
    }
    fn barrel(&mut self, x: f32, z: f32) {
        for (r, h, y, c) in [
            (0.42, 1., 0.5, EDGE),
            (0.44, 0.09, 0.18, BEAM),
            (0.44, 0.09, 0.81, BEAM),
            (0.38, 0.04, 1., 0xad7450),
        ] {
            self.add(
                Cylinder::new(r, h).mesh().resolution(10).build(),
                [x, y, z],
                Quat::IDENTITY,
                c,
            );
        }
    }
}

pub fn facade(tavern: bool, reverse: bool) -> Mesh {
    let mut k = Kit::default();
    if tavern {
        for side in [-1., 1.] {
            for i in 0..4 {
                k.block(
                    [side * (0.115 + i as f32 * 0.198), 0.94, 2.64],
                    [0.182, 1.88, 0.072],
                    if i % 2 == 0 { 0x965236 } else { 0x83432d },
                );
            }
            for y in [0.32, 1.56] {
                k.block([side * 0.56, y, 2.7], [0.55, 0.09, 0.065], BEAM);
            }
            k.block([side * 0.21, 0.95, 2.72], [0.1, 0.16, 0.1], BRASS);
            for x in [1.83, 2.16] {
                k.block([side * x, 1.77, 2.635], [0.052, 0.72, 0.075], BEAM);
            }
            k.block([side * 1.99, 1.77, 2.64], [0.91, 0.064, 0.076], BEAM);
        }
        k.block([0., 0.06, 2.93], [2.33, 0.12, 0.68], STONE);
    }
    let (w, h, d, rise, run) = if tavern {
        (8., 5.1, 2.6, 3.15_f32, 3.25_f32)
    } else {
        (5.7, 3.1, 2.3, 2.75, 2.6)
    };
    for side in [-1., 1.] {
        // Cut ends, deep fascias and projecting purlins on both pitches.
        k.block([0., h - 0.29, side * run], [w, 0.2, 0.18], BEAM);
        k.block([0., h - 0.21, side * run], [w + 0.07, 0.064, 0.22], EDGE);
        for end in [-1., 1.] {
            k.add(
                Cuboid::new(0.18, 0.24, rise.hypot(run) + 0.27).into(),
                [end * w * 0.5, h - 0.25 + rise * 0.5, side * run * 0.5],
                Quat::from_rotation_x(side * rise.atan2(run)),
                BEAM,
            );
        }
        let jamb = if tavern { 0.9 } else { 0.56 };
        k.block([side * jamb, 0.98, d + 0.07], [0.17, 1.96, 0.23], BEAM);
        k.block([side * jamb, 0.24, d + 0.09], [0.27, 0.48, 0.31], SLATE);
    }
    k.block([0., h + rise - 0.25, 0.], [w + 0.3, 0.22, 0.28], BEAM);
    k.block(
        [0., 2., d + 0.1],
        [if tavern { 2.2 } else { 1.53 }, 0.19, 0.36],
        EDGE,
    );
    if tavern {
        k.block([0., 2.7, 0.], [7.24, 0.25, 5.86], BEAM);
        for x in [-3.15, -1.28, 1.28, 3.15] {
            k.block([x, 1.3, 2.77], [0.23, 2.6, 0.27], BEAM);
            k.add(
                Cuboid::new(0.22, 0.94, 0.21).into(),
                [x, 2.27, 2.98],
                Quat::from_rotation_x(0.62),
                EDGE,
            );
        }
        k.barrel(-2.62, 3.27);
        k.barrel(-1.88, 3.69);
        // Suspended sign with a gilt lozenge and enamel inset.
        k.block([2., 2.67, 3.38], [0.14, 0.14, 1.28], BEAM);
        for x in [1.75, 2.25] {
            k.block([x, 2.36, 3.82], [0.055, 0.63, 0.06], BEAM);
        }
        k.block([2., 1.84, 3.82], [1.09, 0.88, 0.16], BEAM);
        for (z, size, c) in [(3.92, 0.54, BRASS), (3.95, 0.32, LEAF)] {
            k.add(
                Cuboid::new(size, size, 0.055).into(),
                [2., 1.84, z],
                Quat::from_rotation_z(0.785),
                c,
            );
        }
    } else {
        let x = if reverse { -1.48 } else { 1.48 };
        for s in [-1., 1.] {
            k.add(
                Cuboid::new(0.31, 0.86, 0.11).into(),
                [x + s * 0.54, 2.24, 2.44],
                Quat::from_rotation_y(s * 0.54),
                LEAF,
            );
        }
        k.block([x, 1.59, 2.5], [1.39, 0.32, 0.45], EDGE);
        k.block([x, 1.73, 2.51], [1.48, 0.09, 0.5], BEAM);
        for i in 0..5 {
            let a = x - 0.52 + i as f32 * 0.26;
            k.block(
                [a, 1.83, 2.54],
                [0.3, 0.18, 0.36],
                if i % 2 == 0 { SAGE } else { LEAF },
            );
            k.block(
                [a, 1.94, 2.65],
                [0.14, 0.15, 0.15],
                if reverse { BRASS } else { 0xcf5260 },
            );
        }
        for (dx, y, r, c) in [
            (-0.53, 0.44, 0.71, LEAF),
            (0.4, 0.32, 0.62, SAGE),
            (0., 0.76, 0.52, LEAF),
        ] {
            k.add(
                Sphere::new(r).mesh().ico(1).unwrap(),
                [-x + dx, y, 2.63],
                Quat::IDENTITY,
                c,
            );
        }
    }
    k.finish()
}

pub fn canopy() -> Mesh {
    let mut k = Kit::default();
    for i in 0..16 {
        let a = i as f32 * std::f32::consts::TAU / 16.;
        k.add(
            Cuboid::new(0.46, 0.2, 0.38).into(),
            [1.22 * a.sin(), 1.27, 1.22 * a.cos()],
            Quat::from_rotation_y(a),
            if i % 3 == 0 { STONE } else { 0x726b81 },
        );
    }
    for side in [-1., 1.] {
        k.block([0., 2.68, side * 1.35], [3.22, 0.16, 0.15], BEAM);
        k.block([side * 1.1, 1.49, 0.], [0.34, 0.14, 0.34], EDGE);
        k.add(
            Cuboid::new(0.14, 0.89, 0.18).into(),
            [side * 0.84, 2.62, 0.],
            Quat::from_rotation_z(side * 0.72),
            EDGE,
        );
        k.block([side * 1.47, 4.23, 0.], [0.16, 0.42, 0.18], BRASS);
    }
    k.finish()
}

pub fn hearthward(radius: f32) -> Mesh {
    let mut k = Kit::default();
    for i in 0..36 {
        if i % 12 >= 9 {
            continue;
        }
        let a = i as f32 * std::f32::consts::TAU / 36.;
        let r = radius - 0.24;
        let at = [r * a.sin(), 0., r * a.cos()];
        let turn = Quat::from_rotation_y(a);
        k.add(Cuboid::new(0.81, 0.09, 0.48).into(), at, turn, SLATE);
        k.add(
            Cuboid::new(0.72, 0.1, 0.39).into(),
            at,
            turn,
            if i % 12 == 4 { BRASS } else { STONE },
        );
    }
    k.finish()
}

pub fn lamplight(garden: bool) -> Mesh {
    let mut k = Kit::default();
    for y in [2.63, 3.27] {
        k.block([0.55, y, 0.], [0.61, 0.09, 0.58], BEAM);
    }
    for x in [0.31, 0.79] {
        k.block([x, 2.95, 0.], [0.045, 0.63, 0.49], BEAM);
    }
    k.block([0., 0.32, 0.], [0.46, 0.64, 0.46], SLATE);
    k.block([0., 0.66, 0.], [0.5, 0.11, 0.5], STONE);
    if garden {
        // Low beds beneath the south lamps leave the central crossing open.
        k.block([0., 0.16, 0.], [3.25, 0.32, 1.75], SLATE);
        for j in 0..9 {
            let a = j as f32 * std::f32::consts::TAU / 9.;
            let (x, z) = (1.16 * a.sin(), 0.62 * a.cos());
            k.add(
                Sphere::new(0.51).mesh().ico(1).unwrap(),
                [x, 0.45, z],
                Quat::from_rotation_y(a),
                if j % 3 == 0 { SAGE } else { LEAF },
            );
            for dx in [-0.16, 0.11] {
                k.block(
                    [x + dx, 0.9, z + dx],
                    [0.15, 0.17, 0.15],
                    if j % 2 == 0 { 0xedab52 } else { 0xd47575 },
                );
            }
        }
    }
    k.finish()
}
