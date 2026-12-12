//! The pilgrim stair follows the same blended grade as the valley collider.
use super::*;

const FLAGS: [u32; 6] = [0x747788, 0x666979, 0x838392, 0x737884, 0x6d7282, 0x777580];

pub(crate) fn spawn(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    seed: u64,
) {
    let stone = materials.add(StandardMaterial {
        perceptual_roughness: 0.96,
        ..default()
    });
    let glass = materials.add(StandardMaterial {
        unlit: true,
        ..default()
    });
    let mut glow = Kit::default();
    for (leg, segment) in ValleyWorld::ASCENT_PATH.windows(2).enumerate() {
        let mut k = Kit::default();

        let a = Vec3::from_array(segment[0]).xz();
        let b = Vec3::from_array(segment[1]).xz();
        let along = (b - a).normalize();
        let normal = along.perp();
        let rotation = Quat::from_rotation_y(along.x.atan2(along.y));
        let count = (a.distance(b) / 0.86).ceil() as usize;
        let run = a.distance(b) / count as f32;
        let height = |p: Vec2| ValleyWorld::terrain_height(p.x, p.y, seed);
        if leg == 0 {
            // Flag the junction where the valley path turns sharply east.
            for ix in -3..=3 {
                for iz in -3..=3 {
                    let q = a + Vec2::new(ix as f32, iz as f32) * 1.46;
                    if q.distance(a) > 5.45 || (q - a).dot(along) > 0.8 {
                        continue;
                    }
                    k.block(
                        [q.x, height(q) - 0.26, q.y],
                        [1.45, 0.6, 1.45],
                        FLAGS[((ix + iz + 6) % 6) as usize],
                    );
                }
            }
        }
        for i in 0..count {
            let p = a + along * ((i as f32 + 0.5) * run);
            let index = leg * 133 + i;
            let at = |offset: f32| p + normal * offset;
            // Split each course into flags so the inside of a switchback can
            // follow the other flight where their roadbeds overlap.
            for j in 0..5 {
                let q = at((j as f32 - 2.) * 1.8);
                let y = height(q) + 0.055 + leg as f32 * 0.006;
                k.add(
                    Cuboid::new(1.792, 0.66, run - 0.008).into(),
                    [q.x, y - 0.33, q.y],
                    rotation,
                    FLAGS[(index * 7 + j * 3 + i * j / 3) % FLAGS.len()],
                );
                if (j == 0 || j == 4) && ValleyWorld::road_distance(q.x, q.y, seed) > 3.45 {
                    let r = at((j as f32 - 2.) * 1.64);
                    k.add(
                        Cuboid::new(0.12, 0.02, run - 0.014).into(),
                        [r.x, y, r.y],
                        rotation,
                        if index % 8 == 0 { BRASS } else { 0x9b9ba3 },
                    );
                }
            }
            for side in [-1., 1.] {
                let q = at(side * 4.93);
                // Leave gaps for adjoining flights, especially at hairpins.
                if ValleyWorld::road_distance(q.x, q.y, seed) < 4.78 {
                    continue;
                }
                let y = height(q);
                let crest = height(at(side * 4.1)) + if index % 19 < 4 { 0.23 } else { 0.71 };
                k.add(
                    Cuboid::new(0.86, 3.6, run - 0.01).into(),
                    [q.x, crest - 1.8, q.y],
                    rotation,
                    BASALT,
                );
                k.add(
                    Cuboid::new(1.02, 0.17, run - 0.01).into(),
                    [q.x, crest, q.y],
                    rotation,
                    SLATE,
                );
                if index % 15 == 6 {
                    k.add(
                        Cuboid::new(1.21, 3.5, 1.21).into(),
                        [q.x, y - 0.1, q.y],
                        rotation,
                        SLATE,
                    );
                    for (h, w, c) in [(1.55, 1.45, EDGE), (1.81, 1.1, RECESS), (2.7, 1.08, BRASS)] {
                        k.add(
                            Cuboid::new(w, 0.16, w).into(),
                            [q.x, y + h, q.y],
                            rotation,
                            c,
                        );
                    }
                    glow.add(
                        Cuboid::new(0.64, 0.86, 0.64).into(),
                        [q.x, y + 2.25, q.y],
                        rotation,
                        LIGHT,
                    );
                    // A squat copper roof with a pierced cage, scaled to the post.
                    k.add(
                        Cone::new(0.85, 0.86).mesh().resolution(4).build(),
                        [q.x, y + 3.18, q.y],
                        rotation * Quat::from_rotation_y(TAU / 8.),
                        ROOF,
                    );
                    drum(&mut k, [q.x, y + 3.64, q.y], 0.095, 0.32, BRASS);
                    for corner in [-1., 1.] {
                        for edge in [-1., 1.] {
                            let c = q + along * corner * 0.34 + normal * edge * 0.34;
                            k.add(
                                Cuboid::new(0.076, 0.9, 0.076).into(),
                                [c.x, y + 2.25, c.y],
                                rotation,
                                RECESS,
                            );
                        }
                    }
                    // Alternate pools along the road, leaving the opposite
                    // verge cool and the distant summit in silhouette.
                    if (index / 15 % 2 == 0) == (side > 0.) {
                        let r = at(side * 4.22);
                        commands.spawn((
                            PointLight {
                                color: Color::srgb_u8(255, 174, 93),
                                intensity: 310_000.,
                                range: 10.,
                                ..default()
                            },
                            Transform::from_xyz(r.x, y + 2.2, r.y),
                        ));
                    }
                }
                let phase = index as f32 * 0.47 + side * 3.;
                if phase.sin() > -0.18 {
                    let r = at(side * 4.2);
                    fronds(&mut k, Vec3::new(r.x, height(r) + 0.08, r.y), phase);
                    if i % 3 == 0 {
                        let r = at(side * 4.38);
                        hall::ivy(&mut k, Vec3::new(r.x, crest + 0.14, r.y), 0.84, phase);
                    }
                }
                if i % 4 == 1 && phase.cos() > -0.5 {
                    let r = at(side * 6.5);
                    if ValleyWorld::road_distance(r.x, r.y, seed) > 5.9 {
                        let foot = Vec3::new(r.x, height(r), r.y);
                        for j in 0..5 {
                            let d = phase + j as f32 * 2.4;
                            k.add(
                                Cuboid::new(1.8, 2.3 + d.sin(), 1.55).into(),
                                (foot + Vec3::new(d.cos(), 0., d.sin())).into(),
                                Quat::from_rotation_y(d) * Quat::from_rotation_z(0.23 * d.cos()),
                                [0x244942, 0x416244, 0x637441, 0x354f3b, 0x567959][j],
                            );
                        }
                    }
                }
            }
        }
        // Carry the paving across the last few metres to the outer doors.
        if leg == ValleyWorld::ASCENT_PATH.len() - 2 {
            for row in 0..4 {
                for col in -2..=2 {
                    k.block(
                        [
                            b.x + col as f32 * 1.6,
                            height(b) - 0.16,
                            b.y - row as f32 - 0.5,
                        ],
                        [1.59, 0.43, 0.99],
                        FLAGS[((row + col + 2) % 6) as usize],
                    );
                }
            }
        }
        // Cap each turn with a round landing. The sunburst points out
        // across the valley where the procession reverses direction.
        if leg < ValleyWorld::ASCENT_PATH.len() - 3 {
            let y = height(b);
            let r = 5.25;
            drum(&mut k, [b.x, y - 0.16, b.y], r, 0.54, SLATE);
            drum(&mut k, [b.x, y + 0.125, b.y], 2.7, 0.04, BRASS);
            drum(&mut k, [b.x, y + 0.15, b.y], 2.54, 0.03, BASALT);
            for j in 0..16 {
                let a = j as f32 * TAU / 16.;
                k.add(
                    Cuboid::new(0.19, 0.04, if j % 2 == 0 { 1.8 } else { 1.12 }).into(),
                    [b.x + 1.44 * a.sin(), y + 0.17, b.y + 1.44 * a.cos()],
                    Quat::from_rotation_y(a),
                    EDGE,
                );
            }
            drum(&mut k, [b.x, y + 0.19, b.y], 0.74, 0.05, BRASS);
        }
        // One batch per leg so distant portions can leave the frustum.
        commands.spawn((
            Mesh3d(meshes.add(k.finish())),
            MeshMaterial3d(stone.clone()),
            Transform::IDENTITY,
        ));
    }
    commands.spawn((
        Mesh3d(meshes.add(glow.finish())),
        MeshMaterial3d(glass),
        Transform::IDENTITY,
    ));
}

pub(super) fn fronds(k: &mut Kit, root: Vec3, phase: f32) {
    for j in 0..8 {
        let a = phase + j as f32 * 2.4;
        let h = 0.36 + 0.52 * a.cos().abs();
        let rot = Quat::from_rotation_y(a) * Quat::from_rotation_z(0.4 + 0.84 * a.sin().abs());
        let tip = root + rot * Vec3::Y * h;
        k.add(
            Cuboid::new(0.22, h, 0.12).into(),
            ((root + tip) * 0.5).into(),
            rot,
            [0x285649, 0x537844, 0x7b984f, 0x48634d][j % 4],
        );
        if j == 1 && phase.sin() > 0.4 {
            k.block(tip.into(), [0.16, 0.13, 0.17], 0xe5bd7b);
        }
    }
}
