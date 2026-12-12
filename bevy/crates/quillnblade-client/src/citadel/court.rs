//! Outer ward, measured from the old summit marker. The central walk
//! climbs in two flights with a four-metre landing between them.
use super::*;
use hall::{ivy, limb};

pub(super) fn rise(z: f32) -> f32 {
    ((-18. - z).clamp(0., 16.) + (-38. - z).clamp(0., 16.)) * 0.5
}

fn tree(k: &mut Kit, x: f32, z: f32, seed: f32) {
    let root = Vec3::new(x, 0., z);
    let fork = root + Vec3::new(seed, 5., 0.);
    limb(k, root, fork, 1.15, 0x392a39);
    for j in 0..9 {
        let a = j as f32 * 2.4 + seed;
        let dir = Vec3::new(a.sin(), 0., a.cos());
        limb(k, root + Vec3::Y * 1.4, root + dir * 2.4, 0.48, 0x47313b);
        let elbow = fork + dir * 2.6 + Vec3::Y * (1. + a.sin());
        let end = elbow + dir * (2.2 + a.cos()) + Vec3::Y * (2. + j as f32 * 0.58);
        limb(k, fork, elbow, 0.57, 0x563640);
        limb(k, elbow, end, 0.32, 0x523039);
        for i in 0..13 {
            let t = i as f32 * 2.4 + a;
            let p = end + Vec3::new(t.cos() * 2.2, (t * 3.).sin() * 1.3, t.sin() * 2.);
            k.add(
                Cuboid::new(3.4, 1.3, 2.6).into(),
                p.into(),
                Quat::from_rotation_y(t),
                [0x9f4943, 0xbf6840, 0xe39948, 0xffc966, 0x874046][(i + j) % 5],
            );
        }
    }
}

pub(super) fn spawn(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    pos: Vec3,
) {
    let mut base = Kit::default();
    let mut high = Kit::default();
    let mut glow = Kit::default();
    let k = &mut high;
    portal(k, &mut glow);
    // A deep plinth carries the keep across the pass beyond the old cliff.
    base.block([0., -31., -102.], [162., 68., 84.], BASALT);
    base.block([0., -12., 2.], [86., 24., 44.], RECESS);
    base.block([0., -0.1, 28.], [8., 0.24, 12.], SLATE);
    for i in -14..14 {
        for j in -6..8 {
            let x = i as f32 * 3. + 1.5;
            let z = j as f32 * 3. + 1.5;
            if z > 22. && x.abs() > 4. {
                continue;
            }
            base.block(
                [x, 0.02, z],
                [2.96, 0.08, 2.96],
                [0x62667c, 0x555b72, 0x696a81, 0x53556e]
                    [((i * 13 + j * 31 + i * j + 600) % 4) as usize],
            );
        }
    }
    for s in [-1., 1.] {
        base.block([s * 41.8, 0.65, 2.], [0.9, 1.3, 41.], SLATE);
        base.block([s * 22.5, 0.65, 22.8], [38., 1.3, 1.4], SLATE);
        base.block([s * 3.8, 0.6, 27.], [0.5, 1.2, 10.], BASALT);
        k.block([s * 26., 8., 26.], [32., 20., 7.], BASALT);
        k.block([s * 44., 11., 2.], [5., 29., 52.], BASALT);
        k.block([s * 25., 9., -20.5], [30., 26., 5.], SLATE);
        base.block([s * 25., 0.6, -19.], [30., 1.2, 2.], BASALT);
        for i in 0..11 {
            k.block(
                [s * (11. + i as f32 * 2.9), 19., 26.],
                [1.7, 2.5, 6.],
                SLATE,
            );
            k.block([s * 43., 26., -21. + i as f32 * 4.5], [4., 2., 2.5], SLATE);
        }
        for (x, z, r, h) in [
            (16., 30., 5.4, 45.),
            (45., 31., 8., 70.),
            (50., 0., 7., 88.),
            (46., -25., 9., 78.),
            (32., -47., 8.5, 99.),
        ] {
            tower(k, &mut glow, s * x, z, r, h + 7. * s, 0.39 * h);
        }
        // Blind lancets and stepped buttresses break up the stair retaining walls.
        for i in 0..5 {
            let x = s * (13. + 6. * i as f32);
            k.block([x, 8., -17.97], [4.2, 12., 0.35], RECESS);
            for d in [-1., 1.] {
                k.block([x + d * 2.16, 8., -17.68], [0.38, 12.4, 0.6], EDGE);
                limb(
                    k,
                    Vec3::new(x + d * 2.16, 14., -17.68),
                    Vec3::new(x, 18., -17.68),
                    0.45,
                    EDGE,
                );
                k.block([x + d * 0.65, 10., -17.72], [0.46, 7., 0.27], BRASS);
                glow.block([x + d * 0.65, 10., -17.54], [0.22, 6.8, 0.13], 0xffce79);
            }
            let pier = x + 3. * s;
            k.block([pier, 10., -17.65], [1.1, 21., 1.5], BASALT);
            spire(k, pier, -17.65, 20., 1.18, 6.);
            for y in [1., 5., 14., 19.] {
                k.block([pier, y, -17.5], [1.44, 0.36, 1.7], EDGE);
            }
            for j in 0..4 {
                ivy(
                    k,
                    Vec3::new(pier + j as f32 * 0.32 - 0.5, 19., -16.55),
                    7. + 6. * (pier + j as f32).sin(),
                    pier,
                );
            }
        }
        for z in [-25., -33., -41., -49.] {
            let x = 11.52 * s;
            k.block([x, 19., z], [0.52, 22., 1.2], SLATE);
            for y in [14., 23., 29.] {
                k.block([x, y, z], [1., 0.42, 1.7], EDGE);
            }
            for j in 0..4 {
                ivy(
                    k,
                    Vec3::new(x - s * 0.59, 23., z + j as f32 * 0.35),
                    6. + 5. * (z + j as f32).sin(),
                    z,
                );
            }
        }
        // Cloister and overhead gallery.
        k.block([s * 36., 16., 2.], [12., 2., 41.], SLATE);
        for z in [-14., -6., 2., 10., 18.] {
            let x = 31. * s;
            drum(&mut base, [x, 0.6, z], 1.18, 1.2, SLATE);
            drum(k, [x, 7.8, z], 0.85, 14.5, BASALT);
            for y in [1.3, 9., 14.5] {
                drum(k, [x, y, z], 1.12, 0.55, EDGE);
            }
            for side in [-1., 1.] {
                let point =
                    |a: f32| Vec3::new(x, 9. + 7. * a.sin(), z + side * 7. * (1. - a.cos()));
                for j in 0..8 {
                    limb(
                        k,
                        point(j as f32 * 0.142),
                        point((j + 1) as f32 * 0.142),
                        0.85,
                        SLATE,
                    );
                }
            }
            for j in 0..4 {
                ivy(
                    k,
                    Vec3::new(x - s, 14.8, z + j as f32 * 0.45),
                    6. + 5. * (z + j as f32).cos(),
                    z,
                );
            }
        }
        // Low basin walls, still water, islands and drifting flecks of gold.
        let x = 18.5 * s;
        base.block([x, 0.17, 2.], [12., 0.25, 21.], 0x285166);
        for side in [-1., 1.] {
            base.block([x + 5.9 * side, 0.24, 2.], [0.55, 0.48, 21.], EDGE);
            base.block([x, 0.24, 2. + 10.3 * side], [12., 0.48, 0.56], EDGE);
        }
        let z = 2. + s * 3.;
        drum(&mut base, [x, 0.48, z], 3.1, 0.6, 0x385345);
        tree(k, x, z, s);
        for j in 0..150 {
            let a = j as f32 * 2.4;
            let px = x + 5.3 * a.cos() * (a * 0.37).sin();
            let pz = 2. + 9.8 * (a * 0.7).cos();
            base.block(
                [px, 0.31 + j as f32 * 0.0002, pz],
                [0.2 + 0.5 * a.sin().abs(), 0.02, 0.09],
                [0x7393a4, 0x518094, 0xce8745, 0xffc66f][j % 4],
            );
        }
        for x in [5.6, 6.] {
            base.block([s * x, 0.07, 2.], [0.14, 0.02, 40.], BRASS);
        }
        for z in [-17., -27., -36., -46., -53.] {
            let y = rise(z);
            let x = s * 10.9;
            base.block([x, y + 0.65, z], [1.7, 2.1, 1.7], BASALT);
            drum(&mut base, [x, y + 1.72, z], 1.12, 0.28, EDGE);
            drum(k, [x, y + 2.7, z], 0.48, 2., BRASS);
            drum(k, [x, y + 3.65, z], 1.23, 0.4, RECESS);
            for j in 0..7 {
                let a = j as f32 * 2.4;
                let h = 1.5 + 0.8 * a.cos();
                glow.add(
                    Cone::new(0.48, h).mesh().resolution(6).build(),
                    [x + 0.57 * a.cos(), y + 3.8 + h / 2., z + 0.57 * a.sin()],
                    Quat::IDENTITY,
                    if j % 2 == 0 { 0xff8b33 } else { 0xffdb86 },
                );
            }
            if z == -17. || z == -36. || z == -53. {
                commands.spawn((
                    PointLight {
                        color: Color::srgb_u8(255, 152, 64),
                        intensity: 420000.,
                        range: 13.,
                        ..default()
                    },
                    Transform::from_translation(pos + Vec3::new(x, y + 4.4, z)),
                ));
            }
        }
        for z in [-30., -49.] {
            k.block([s * 19., 13., z], [15., 34., 16.], BASALT);
            tower(k, &mut glow, s * 19., z, 5., 55. + s * 5., 22.);
            k.block([s * 19., 19., z + 8.2], [5., 19., 0.35], 0x862c42);
            k.add(
                Cuboid::new(2.4, 2.4, 0.4).into(),
                [s * 19., 21., z + 8.5],
                Quat::from_rotation_z(TAU / 8.),
                BRASS,
            );
        }
    }
    for i in 0..72 {
        let z = -18.25 - i as f32 * 0.5;
        let h = rise(z);
        for side in [-1., 1.] {
            let phase = i as f32 * 0.31 + side;
            if phase.sin() > 0.06 {
                approach::fronds(
                    &mut base,
                    Vec3::new(side * (9.87 + phase.cos() * 0.37), h, z),
                    phase,
                );
                base.block([side * 10.02, h + 0.025, z], [0.64, 0.08, 0.5], 0x405b40);
            }
        }
        base.block(
            [0., h - 12., z],
            [21., 24., 0.5],
            if i % 2 == 0 { SLATE } else { 0x676a83 },
        );
        for s in [-1., 1.] {
            base.block([s * 10.95, h - 10., z], [1.2, 22., 0.5], BASALT);
            base.block([s * 10.95, h + 1., z], [1.3, 0.16, 0.5], EDGE);
            base.block([s * 5.8, h + 0.01, z], [0.29, 0.03, 0.5], BRASS);
        }
    }
    base.block([0., 3., -61.5], [21., 26., 15.], SLATE);
    let stone = materials.add(StandardMaterial {
        perceptual_roughness: 0.92,
        ..default()
    });
    let glass = materials.add(StandardMaterial {
        unlit: true,
        ..default()
    });
    for (kit, mat, cut) in [
        (base, stone.clone(), false),
        (high, stone, true),
        (glow, glass, true),
    ] {
        let mut entity = commands.spawn((
            Mesh3d(meshes.add(kit.finish())),
            MeshMaterial3d(mat),
            Transform::from_translation(pos),
        ));
        if cut {
            entity.insert(Shell);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use quillnblade_core::PLAYER_RADIUS;

    #[test]
    fn two_flights_match_the_keep_and_leave_the_landing_flat() {
        for (z, height) in [
            (22., 0.),
            (-18., 0.),
            (-34., 8.),
            (-38., 8.),
            (-54., ValleyWorld::KEEP_RISE),
        ] {
            assert_eq!(elevation(0., ValleyWorld::CITADEL_Z + z), height);
        }
    }

    #[test]
    fn court_has_two_side_walks_and_bounded_stairs() {
        let w = ValleyWorld::generate(ValleyWorld::DEFAULT_SEED);
        for s in [-1., 1.] {
            let start = [0., ValleyWorld::CITADEL_Z + 16.];
            let side = w.move_with_collision(start, [s * 36., start[1]], PLAYER_RADIUS);
            assert!(side[0].abs() > 35.);
            let far =
                w.move_with_collision(side, [side[0], ValleyWorld::CITADEL_Z - 16.], PLAYER_RADIUS);
            assert!(far[1] < ValleyWorld::CITADEL_Z - 15.);
            for (z, limit) in [(0., 12.), (-28., 10.)] {
                let z = ValleyWorld::CITADEL_Z + z;
                let x = w.move_with_collision([0., z], [s * 30., z], PLAYER_RADIUS)[0].abs();
                assert!(x <= limit && x > limit - 0.3);
            }
        }
    }
}
