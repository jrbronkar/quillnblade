//! The Citadel of the Broken Sun. Coordinates are relative to the summit.
//! Keep the distant silhouette and the walk-up gate in the same geometry.
use crate::oakhaven::Kit;
use quillnblade_core::ValleyWorld;
mod court;
const SCALE: f32 = ValleyWorld::KEEP_SCALE;

pub(crate) fn elevation(x: f32, z: f32) -> f32 {
    if z > ValleyWorld::KEEP_Z + 32. * SCALE {
        court::rise(z - ValleyWorld::CITADEL_Z)
    } else {
        ValleyWorld::KEEP_RISE + SCALE * hall::level(x / SCALE, (z - ValleyWorld::KEEP_Z) / SCALE)
    }
}
use bevy::prelude::*;
use std::f32::consts::{FRAC_PI_2, TAU};

const BASALT: u32 = 0x363650;
const SLATE: u32 = 0x525574;
const EDGE: u32 = 0x8384a0;
const ROOF: u32 = 0x20233e;
const RECESS: u32 = 0x16182a;
const BRASS: u32 = 0xca9052;
const LIGHT: u32 = 0xffbf62;

fn drum(k: &mut Kit, at: [f32; 3], radius: f32, height: f32, c: u32) {
    k.add(
        Cylinder::new(radius, height).mesh().resolution(12).build(),
        at,
        Quat::IDENTITY,
        c,
    );
}
fn spire(k: &mut Kit, x: f32, z: f32, base: f32, r: f32, h: f32) {
    k.add(
        Cone::new(r, h).mesh().resolution(12).build(),
        [x, base + h * 0.5, z],
        Quat::IDENTITY,
        ROOF,
    );
    drum(k, [x, base, z], r, 0.7, EDGE);
    drum(k, [x, base + h, z], 0.28, 4., BRASS);
}
fn tower(k: &mut Kit, lit: &mut Kit, x: f32, z: f32, r: f32, h: f32, needle: f32) {
    let base = if r == 12. {
        40.
    } else if r == 7.6 || r == 5.6 {
        16.
    } else {
        -4.
    };
    drum(k, [x, (h + base) * 0.5, z], r, h - base, SLATE);
    for y in [h * 0.45, h - 11., h - 2.] {
        drum(k, [x, y, z], r + 0.55, 1.5, BASALT);
        drum(k, [x, y + 0.82, z], r + 0.6, 0.3, EDGE);
    }
    for i in 0..12 {
        let a = i as f32 * TAU / 12.;
        let at = |d: f32, y| [x + d * a.sin(), y, z + d * a.cos()];
        let rot = Quat::from_rotation_y(a);
        k.add(
            Cuboid::new(0.8, h - base, 1.).into(),
            at(r, (h + base) * 0.5),
            rot,
            BASALT,
        );
        if i % 3 == 0 {
            let [tx, _, tz] = at(r, 0.);
            drum(k, [tx, h - 2., tz], r * 0.21, 9., BASALT);
            spire(k, tx, tz, h + 2., r * 0.25, needle * 0.32);
        }
        let b = a + TAU / 24.;
        let window = |d: f32, y| [x + d * b.sin(), y, z + d * b.cos()];
        for (row, y) in [h - 6.5, h * 0.62, h * 0.33].into_iter().enumerate() {
            if y < base {
                continue;
            }
            k.add(
                Cuboid::new(r * 0.27, 6., 0.36).into(),
                window(r * 0.97, y),
                Quat::from_rotation_y(b),
                RECESS,
            );
            if row == 0 || (i + row) % 3 == 0 {
                lit.add(
                    Cuboid::new(r * 0.135, 4.3, 0.26).into(),
                    window(r * 0.97 + 0.22, y),
                    Quat::from_rotation_y(b),
                    LIGHT,
                );
            }
        }
    }
    spire(k, x, z, h, r * 1.16, needle);
}

// The south front is visible at two very different scales. Keep the tracery
// in the existing two batches and reserve the brightest glass for the centre.
fn rose(k: &mut Kit, lit: &mut Kit, y: f32, z: f32, r: f32) {
    let disc = |kit: &mut Kit, x, h, depth, radius, color| {
        kit.add(
            Cylinder::new(radius, 0.08).mesh().resolution(24).build(),
            [x, h, depth],
            Quat::from_rotation_x(FRAC_PI_2),
            color,
        );
    };
    disc(k, 0., y, z, r * 1.15, BRASS);
    disc(k, 0., y, z + 0.06, r * 1.06, RECESS);
    for i in 0..8 {
        let a = i as f32 * TAU / 8.;
        let (s, c) = a.sin_cos();
        let x = r * 0.64 * s;
        let h = y + r * 0.64 * c;
        disc(k, x, h, z + 0.12, r * 0.28, BRASS);
        disc(
            lit,
            x,
            h,
            z + 0.18,
            r * 0.215,
            if i % 2 == 0 { 0xffe396 } else { 0xef7737 },
        );
        k.add(
            Cuboid::new(r * 0.07, r * 0.48, 0.09).into(),
            [x, h, z + 0.26],
            Quat::from_rotation_z(-a),
            RECESS,
        );
    }
    disc(k, 0., y, z + 0.12, r * 0.39, BRASS);
    disc(lit, 0., y, z + 0.18, r * 0.30, 0xffefb5);
    k.add(
        Cuboid::new(r * 0.24, r * 0.24, 0.12).into(),
        [0., y, z + 0.27],
        Quat::from_rotation_z(TAU / 8.),
        RECESS,
    );
}

fn gate_wings(k: &mut Kit, lit: &mut Kit, s: f32) {
    // Stepped piers and paired stone needles frame the recessed doors.
    for (x, h) in [(6.15, 16.), (9.35, 21.)] {
        k.block([s * x, h / 2., 31.6], [0.88, h, 1.65], BASALT);
        k.block([s * x, h / 2., 32.46], [0.32, h, 0.19], EDGE);
        for y in [0.5, 2.1, 7.8, h - 0.6] {
            k.block([s * x, y, 31.8], [1.21, 0.44, 1.91], SLATE);
            k.block([s * x, y + 0.24, 31.8], [1.27, 0.09, 1.97], EDGE);
        }
        spire(k, s * x, 31.6, h, 0.86, 4.5);
    }
    // Sewn gold chevrons around a split lozenge on a wine-red gonfalon.
    let x = s * 7.75;
    k.block([x, 14.9, 32.58], [3.1, 0.15, 0.18], BRASS);
    for i in -4..=4 {
        let u = i as f32 * 0.24;
        let h = 9.8 - u.abs() * 1.4;
        k.block(
            [x + u, 14.88 - h / 2., 32.57],
            [0.245, h, 0.16],
            match i {
                -4 | 4 => BRASS,
                -2 | 1 => 0x7c1734,
                _ => 0xb72840,
            },
        );
    }
    for t in [-1., 1.] {
        for y in [6.22, 6.72, 13.15] {
            k.add(
                Cuboid::new(1.42, 0.11, 0.1).into(),
                [x + t * 0.47, y, 32.69],
                Quat::from_rotation_z(t * 0.82),
                BRASS,
            );
        }
    }
    for (size, z, color) in [(1.04, 32.7, BRASS), (0.68, 32.79, 0x781528)] {
        k.add(
            Cuboid::new(size, size, 0.11).into(),
            [x, 10., z],
            Quat::from_rotation_z(TAU / 8.),
            color,
        );
    }
    k.block([x, 9.9, 32.9], [0.12, 3.75, 0.09], BRASS);

    // Wall lantern with a hot core and a dark iron cage.
    let x = s * 6.15;
    k.block([x, 3.3, 32.86], [0.28, 0.28, 1.1], RECESS);
    lit.block([x, 4., 33.17], [0.72, 1.18, 0.72], 0xffcf73);
    for y in [3.35, 4.63] {
        k.block([x, y, 33.17], [1., 0.19, 1.], RECESS);
        k.block([x, y + 0.1, 33.17], [0.94, 0.07, 0.94], BRASS);
    }
    for t in [-1., 1.] {
        k.block([x + t * 0.34, 4., 33.54], [0.09, 1.25, 0.11], RECESS);
    }
    k.add(
        Cone::new(0.65, 0.73).mesh().resolution(8).build(),
        [x, 5.08, 33.17],
        Quat::IDENTITY,
        BRASS,
    );
}

// Stone voussoirs follow two circular arcs meeting in a point over the doors.
fn portal(k: &mut Kit, lit: &mut Kit) {
    k.block([0., 14.5, 27.], [20., 13., 8.], SLATE);
    for side in [-1., 1.] {
        k.block([side * 6.9, 3.5, 27.], [6.2, 9., 8.], SLATE);
        // Oak leaves folded back against the passage.
        for i in 0..6 {
            k.block(
                [side * 3.72, 3.9, 30.65 - i as f32 * 0.63],
                [0.15, 7.8, 0.6],
                0x512f36,
            );
        }
        for y in [1.1, 5.9, 7.6] {
            k.block([side * 3.58, y, 29.1], [0.16, 0.21, 3.78], BRASS);
        }
        gate_wings(k, lit, side);
        for i in 0..3 {
            let x = side * (2.14 + 0.52 * i as f32);
            let h = 3.4 - 0.75 * i as f32;
            lit.block([x, 8.1 + h / 2., 31.32], [0.28, h, 0.12], LIGHT);
        }
        for j in 0..3 {
            let r = 4.1 + j as f32 * 0.68;
            let c = [BRASS, RECESS, EDGE][j];
            k.block([side * r, 3.95, 31.6], [0.64, 8., 0.68], c);
            for i in 0..11 {
                let a = (i as f32 + 0.5) * 0.1;
                k.add(
                    Cuboid::new(0.66, (r + 3.6) * 0.098, 0.68).into(),
                    [
                        side * ((r + 3.6) * a.cos() - 3.6),
                        7.9 + (r + 3.6) * a.sin(),
                        31.6,
                    ],
                    Quat::from_rotation_z(side * a),
                    if j == 2 && i % 2 == 0 { SLATE } else { c },
                );
            }
        }
        for i in 0..8 {
            k.block(
                [side * 7.7, 1.28 + i as f32 * 2.55, 31.5],
                [2.4, 2.49, 1.5],
                if i % 2 == 0 { BASALT } else { SLATE },
            );
        }
    }
    rose(k, lit, 10.32, 31.37, 1.8);
    for i in -5..=5 {
        k.block([i as f32 * 1.72, 21.72, 30.7], [1.05, 1.48, 1.15], SLATE);
    }
    for y in [19.5, 20.7] {
        k.block([0., y, 31.3], [20.5, 0.34, 1.15], EDGE);
    }
    // The same split sun as the cloak clasp, repeated in the gate and clerestory.
    // The clerestory sun sits high on the tall keep, clear of the gatehouse roof
    // when seen from the forecourt below.
    for (y, z, r) in [(46., 14.42, 7.2)] {
        lit.add(
            Cylinder::new(r, 0.22).mesh().resolution(32).build(),
            [0., y, z],
            Quat::from_rotation_x(FRAC_PI_2),
            LIGHT,
        );
        for i in 0..24 {
            let a = i as f32 * TAU / 24.;
            let rot = Quat::from_rotation_z(-a);
            k.add(
                Cuboid::new(r * 0.29, r * 0.15, 0.32).into(),
                [r * a.sin(), y + r * a.cos(), z + 0.16],
                rot,
                BRASS,
            );
            if i % 3 == 0 {
                k.add(
                    Cuboid::new(r * 0.095, r * 0.94, 0.25).into(),
                    [0.5 * r * a.sin(), y + 0.5 * r * a.cos(), z + 0.16],
                    rot,
                    RECESS,
                );
            }
        }
        k.add(
            Cuboid::new(r * 0.41, r * 0.41, 0.33).into(),
            [0., y, z + 0.23],
            Quat::from_rotation_z(TAU / 8.),
            BRASS,
        );
    }
}

/// The castle is built tall: from the crest lookout, 420 units away, it should
/// tower over the valley. Towers and the keep take their extra height in their
/// shafts, so windows, spires, battlements and the rose keep their proportions,
/// and the gate stays at human scale.
const TALL: f32 = 1.35;
/// Spires grow a little less than the shafts below them.
const NEEDLE: f32 = 1.2;

pub fn spawn(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    pos: Vec3,
) {
    court::spawn(commands, meshes, materials, pos);
    let pos = pos
        + Vec3::new(
            0.,
            ValleyWorld::KEEP_RISE,
            ValleyWorld::KEEP_Z - ValleyWorld::CITADEL_Z,
        );
    let keep = Transform::from_translation(pos).with_scale(Vec3::splat(SCALE));
    let mut stone = Kit::default();
    let mut lit = Kit::default();
    let k = &mut stone;
    for side in [-1., 1.] {
        for end in [-1., 1.] {
            k.block([side * 24., 5., end * 19.], [24., 26., 14.], BASALT);
        }
        k.block([side * 19., 12., 0.], [14., 12., 24.], BASALT);
        k.block([side * 7.9, 7., 24.], [8.2, 22., 4.], BASALT);
        k.block([side * 14.25, 29., 0.], [4.5, 39., 28.], SLATE);
        k.block([0., 17., side * 18.], [24., 2., 8.], BASALT);
        k.block([0., 32., side * 13.5], [24., 32., 1.], SLATE);
    }
    k.block([0., 7., -24.], [24., 22., 4.], BASALT);
    k.block([0., 13., 24.], [8., 10., 4.], BASALT);
    for i in -12..=12 {
        k.block([i as f32 * 2.9, 19., 25.], [1.8, 2.5, 2.], SLATE);
    }
    // The keep rises from the base block (top at 18) to the eaves.
    let eaves = 18. + 31. * TALL;
    k.block([0., (40. + eaves) / 2., 0.], [33., eaves - 40., 28.], SLATE);
    for i in 0..13 {
        k.block(
            [0., eaves + i as f32, 0.],
            [34. - 2.52 * i as f32, 1.1, 28.],
            ROOF,
        );
    }
    for s in [-1., 1.] {
        // Terraced outer wards flank the chapel, breaking the outline of the crag.
        let ward = 32.5;
        k.block([s * 39.5, 24.5, -3.], [27., 16., 30.], BASALT);
        k.block([s * 47.5, 4., -3.], [11., 25., 30.], BASALT);
        k.block([s * 39., 4., -15.], [6., 25., 6.], BASALT);
        k.block([s * 39., 4., 13.], [6., 25., 2.], BASALT);
        for i in 0..6 {
            k.block(
                [s * (33. + 3.8 * i as f32), ward + 0.5, 10.],
                [2., 2.5, 3.],
                SLATE,
            );
        }
        tower(
            k,
            &mut lit,
            52. * s,
            1.,
            8.,
            if s > 0. { 57. } else { 45. } * TALL,
            29. * NEEDLE,
        );
        tower(k, &mut lit, 34. * s, 20., 6.5, 39. * TALL, 20. * NEEDLE);
        tower(k, &mut lit, 12.7 * s, 24., 5.2, 28. * TALL, 14. * NEEDLE);
        tower(
            k,
            &mut lit,
            21. * s,
            6.,
            7.6,
            if s < 0. { 80. } else { 68. } * TALL,
            29. * NEEDLE,
        );
        tower(
            k,
            &mut lit,
            32. * s,
            -16.,
            5.6,
            if s < 0. { 68. } else { 89. } * TALL,
            22. * NEEDLE,
        );
        // Tall clerestory lancets either side of the sun window.
        for x in [10., 14.] {
            k.block([x * s, 44., 14.1], [2.8, 30., 0.6], BASALT);
            lit.block([x * s, 45., 14.52], [1.1, 20., 0.4], LIGHT);
        }
        k.block([s * 22., 13., 26.25], [4.2, 12., 0.42], 0x912b43);
        k.block([s * 22., 14., 26.6], [2., 2., 0.39], BRASS);
    }
    tower(k, &mut lit, -4., -11., 12., 108. * TALL, 42. * NEEDLE);
    portal(k, &mut lit);
    let mut floor = Kit::default();
    hall::build(&mut floor, k, &mut lit);
    floor.block([0., -0.1, 27.], [7.6, 0.25, 10.], SLATE);
    hall::lanterns(commands, pos, k, &mut lit);
    for (x, y, z, color, power) in [
        (0., 7., -18., 0xff985c, 950000.),
        (0., 10., 0., 0x739cff, 2100000.),
        (34., 6., -8., 0xffb45a, 980000.),
        (-32., -2., 0., 0x6dabbc, 145000.),
    ] {
        commands.spawn((
            PointLight {
                color: Color::srgb_u8((color >> 16) as u8, (color >> 8) as u8, color as u8),
                intensity: power * SCALE * SCALE,
                range: 18. * SCALE,
                ..default()
            },
            Transform::from_translation(pos + SCALE * Vec3::new(x, y, z)),
        ));
    }
    let masonry = materials.add(StandardMaterial {
        fog_enabled: false,
        perceptual_roughness: 0.95,
        ..default()
    });
    let glass = materials.add(StandardMaterial {
        unlit: true,
        fog_enabled: false,
        ..default()
    });
    commands.spawn((
        Mesh3d(meshes.add(floor.finish())),
        MeshMaterial3d(masonry.clone()),
        keep,
    ));
    let mut flecks = Kit::default();
    hall::light_and_bloom(&mut flecks);
    commands.spawn((
        Mesh3d(meshes.add(flecks.finish())),
        MeshMaterial3d(glass.clone()),
        keep,
    ));
    for (kit, material) in [(stone, masonry), (lit, glass)] {
        commands.spawn((
            Shell,
            Mesh3d(meshes.add(kit.finish())),
            MeshMaterial3d(material),
            keep,
        ));
    }
    // Illuminated ribs and ironwork stay readable when looking up from the threshold.
    for x in [-6.42, 6.42] {
        commands.spawn((
            PointLight {
                color: Color::srgb_u8(255, 174, 82),
                intensity: 86_000.,
                range: 15.,
                shadows_enabled: false,
                ..default()
            },
            Transform::from_translation(pos + SCALE * Vec3::new(x, 4., 34.)),
        ));
    }
    // Place a pale disc beyond the far terrain, up and to the west of the towers,
    // so the summit stands clear against the clouds.
    commands.spawn((
        Mesh3d(meshes.add(Sphere::new(109.))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb_u8(237, 203, 164),
            unlit: true,
            fog_enabled: false,
            ..default()
        })),
        Transform::from_translation(pos + Vec3::new(-175., 215., -235.)),
    ));
}

/// Paired gilded milestones show the next bend even when the road turns
/// out of the first-person view. Keep their bases outside the walking lane.
pub fn milestones(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    seed: u64,
) {
    use quillnblade_core::ValleyWorld;
    let mut posts = Kit::default();
    for segment in ValleyWorld::ASCENT_PATH.windows(2) {
        let a = Vec3::from_array(segment[0]).xz();
        let b = Vec3::from_array(segment[1]).xz();
        let count = (a.distance(b) / 13.).ceil() as usize;
        let normal = (b - a).normalize().perp();
        for i in 1..count {
            for side in [-1., 1.] {
                let p = a.lerp(b, i as f32 / count as f32) + normal * 5.1 * side;
                if ValleyWorld::road_distance(p.x, p.y, seed) < 4.8 {
                    continue;
                }
                let y = ValleyWorld::terrain_height(p.x, p.y, seed);
                posts.block([p.x, y + 0.22, p.y], [0.52, 1.9, 0.52], SLATE);
                posts.block([p.x, y + 1.12, p.y], [0.6, 0.23, 0.6], LIGHT);
                posts.block([p.x, y + 1.32, p.y], [0.66, 0.19, 0.66], BASALT);
            }
        }
    }
    commands.spawn((
        Mesh3d(meshes.add(posts.finish())),
        MeshMaterial3d(materials.add(StandardMaterial {
            unlit: true,
            ..default()
        })),
    ));
}

#[derive(Component)]
pub(crate) struct Shell;
pub(crate) mod hall;
