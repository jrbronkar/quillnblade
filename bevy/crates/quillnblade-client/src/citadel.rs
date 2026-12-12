//! The Citadel of the Broken Sun. Coordinates are relative to the summit.
//! Keep the distant silhouette and the walk-up gate in the same geometry.
use crate::oakhaven::Kit;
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
    drum(k, [x, h * 0.5 - 2., z], r, h + 4., SLATE);
    for y in [h * 0.45, h - 11., h - 2.] {
        drum(k, [x, y, z], r + 0.55, 1.5, BASALT);
        drum(k, [x, y + 0.82, z], r + 0.6, 0.3, EDGE);
    }
    for i in 0..12 {
        let a = i as f32 * TAU / 12.;
        let at = |d: f32, y| [x + d * a.sin(), y, z + d * a.cos()];
        let rot = Quat::from_rotation_y(a);
        k.add(
            Cuboid::new(0.8, h + 2., 1.).into(),
            at(r, h * 0.5),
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

// Stone voussoirs follow two circular arcs meeting in a point over the doors.
fn portal(k: &mut Kit, lit: &mut Kit) {
    k.block([0., 10., 27.], [20., 22., 8.], SLATE);
    k.block([0., 5., 31.1], [9., 10., 0.3], RECESS);
    for side in [-1., 1.] {
        for i in 0..6 {
            k.block(
                [side * (0.31 + i as f32 * 0.63), 3.9, 31.31],
                [0.6, 7.8, 0.13],
                0x512f36,
            );
        }
        for y in [1.1, 5.9, 7.6] {
            k.block([side * 1.97, y, 31.43], [3.78, 0.21, 0.16], RECESS);
        }
        for i in 1..=5 {
            let x = side * (0.25 + i as f32 * 0.65);
            for y in [1.1, 5.9] {
                k.block([x, y, 31.56], [0.12, 0.12, 0.09], BRASS);
            }
            let height = 5.9 - (i as f32 - 1.) * 0.82;
            lit.block(
                [side * (i as f32 - 0.5) * 0.61, 8. + height * 0.5, 31.41],
                [0.26, height, 0.18],
                LIGHT,
            );
        }
        k.block([side * 0.12, 3.82, 31.5], [0.09, 7.62, 0.16], BRASS);
        for j in 0..3 {
            let r = 4.1 + j as f32 * 0.68;
            let c = [BRASS, BASALT, EDGE][j];
            k.block([side * r, 3.95, 31.6], [0.64, 8., 0.68], c);
            for i in 0..11 {
                let a = (i as f32 + 0.5) * 0.1;
                k.add(
                    Cuboid::new(0.66, (r + 3.6) * 0.1, 0.68).into(),
                    [
                        side * ((r + 3.6) * a.cos() - 3.6),
                        7.9 + (r + 3.6) * a.sin(),
                        31.6,
                    ],
                    Quat::from_rotation_z(side * a),
                    c,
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
        lit.block([side * 6.42, 3.9, 32.02], [0.36, 1.8, 0.38], LIGHT);
    }
    // The same split sun as the cloak clasp, repeated in the gate and clerestory.
    for (y, z, r) in [(4., 31.67, 1.37), (36., 14.42, 7.2)] {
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

pub fn spawn(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    pos: Vec3,
) {
    let mut stone = Kit::default();
    let mut lit = Kit::default();
    let k = &mut stone;
    k.block([0., 7., 0.], [72., 22., 52.], BASALT);
    for i in -12..=12 {
        k.block([i as f32 * 2.9, 19., 25.], [1.8, 2.5, 2.], SLATE);
    }
    k.block([0., 29., 0.], [33., 39., 28.], SLATE);
    for i in 0..13 {
        k.block(
            [0., 49. + i as f32, 0.],
            [34. - 2.52 * i as f32, 1.1, 28.],
            ROOF,
        );
    }
    for s in [-1., 1.] {
        // Terraced outer wards flank the chapel, breaking the outline of the crag.
        k.block([s * 41., 12., -3.], [24., 27., 29.], BASALT);
        for i in 0..6 {
            k.block([s * (33. + 3.8 * i as f32), 26., 10.], [2., 2.5, 3.], SLATE);
        }
        tower(
            k,
            &mut lit,
            52. * s,
            1.,
            8.,
            if s > 0. { 57. } else { 45. },
            29.,
        );
        tower(k, &mut lit, 34. * s, 20., 6.5, 39., 20.);
        tower(k, &mut lit, 12.7 * s, 24., 5.2, 28., 14.);
        tower(
            k,
            &mut lit,
            21. * s,
            6.,
            7.6,
            if s < 0. { 80. } else { 68. },
            29.,
        );
        tower(
            k,
            &mut lit,
            32. * s,
            -16.,
            5.6,
            if s < 0. { 68. } else { 89. },
            22.,
        );
        for x in [10., 14.] {
            k.block([x * s, 34., 14.1], [2.8, 24., 0.6], BASALT);
            lit.block([x * s, 35., 14.52], [1.1, 14., 0.4], LIGHT);
        }
        k.block([s * 22., 13., 26.25], [4.2, 12., 0.42], 0x912b43);
        k.block([s * 22., 14., 26.6], [2., 2., 0.39], BRASS);
    }
    tower(k, &mut lit, -4., -11., 12., 108., 42.);
    portal(k, &mut lit);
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
    for (kit, material) in [(stone, masonry), (lit, glass)] {
        commands.spawn((
            Mesh3d(meshes.add(kit.finish())),
            MeshMaterial3d(material),
            Transform::from_translation(pos),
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
            Transform::from_translation(pos + Vec3::new(x, 4., 34.)),
        ));
    }
    // Place a pale disc beyond the far terrain, behind the tallest roof.
    commands.spawn((
        Mesh3d(meshes.add(Sphere::new(109.))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb_u8(237, 203, 164),
            unlit: true,
            fog_enabled: false,
            ..default()
        })),
        Transform::from_translation(pos + Vec3::new(-34., 195., -235.)),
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
