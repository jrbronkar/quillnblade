//! Summit-local plan. The low course remains visible under the Quill cutaway.
use super::*;

const BAYS: [f32; 5] = [-16., -8., 0., 8., 16.];

pub(super) fn limb(k: &mut Kit, a: Vec3, b: Vec3, w: f32, c: u32) {
    let d = b - a;
    k.add(
        Cuboid::new(w, d.length() + w * 0.35, w).into(),
        ((a + b) * 0.5).into(),
        Quat::from_rotation_arc(Vec3::Y, d.normalize()),
        c,
    );
}

pub(super) fn ivy(k: &mut Kit, root: Vec3, length: f32, seed: f32) {
    let mut p = root;
    for i in 1..=(length / 0.36) as usize {
        let t = i as f32;
        let q = root
            + Vec3::new(
                0.24 * (seed + t * 0.47).sin(),
                -t * 0.36,
                0.16 * (seed + t).cos(),
            );
        limb(k, p, q, 0.065, 0x353c32);
        let side = if i % 2 == 0 { 1. } else { -1. };
        k.add(
            Cuboid::new(0.32, 0.50, 0.11).into(),
            (q + Vec3::X * side * 0.15).into(),
            Quat::from_rotation_y(seed + t) * Quat::from_rotation_z(side * 0.68),
            [0x32635a, 0x65935f, 0x9aba71, 0x477876][i % 4],
        );
        p = q;
    }
}

pub(super) fn build(low: &mut Kit, k: &mut Kit, lit: &mut Kit) {
    low.block([0., -8.25, 0.], [91., 0.4, 52.], RECESS);
    wings(low, k, lit);
    low.block([0., -0.12, 0.], [24., 0.28, 44.], RECESS);
    for i in -6..6 {
        for j in -11..11 {
            let shade = [0x48495b, 0x383c50, 0x414358, 0x353749, 0x505062]
                [((i * 37 + j * 13 + i * j + 500) % 5) as usize];
            low.block(
                [2. * i as f32 + 1., 0.03, 2. * j as f32 + 1.],
                [1.96, 0.04, 1.96],
                shade,
            );
        }
    }
    // Torn processional carpet with a narrow tarnished selvage.
    for j in -17..22 {
        if [-9, -8, 3, 12, 13].contains(&j) {
            continue;
        }
        let z = j as f32 + 0.5;
        low.block([0., 0.058, z], [3.6, 0.014, 0.99], 0x592536);
        for s in [-1., 1.] {
            low.block([s * 1.6, 0.07, z], [0.07, 0.01, 0.99], 0x996448);
        }
    }
    low.block([0., 0.55, -22.], [24., 1.1, 0.6], BASALT);
    rose(k, lit, 10., -21.87, 4.5);
    low.block([0., 0.24, -19.6], [4.2, 0.48, 4.6], SLATE);
    low.block([0., 0.9, -19.6], [2., 1., 1.8], RECESS);
    k.block([0., 2.65, -20.4], [2.1, 4.5, 0.4], 0x492337);
    for s in [-1., 1.] {
        low.block([s * 7.8, 0.6, 22.], [8., 1.2, 0.5], BASALT);
        low.block([s * 3.75, 0.6, 27.], [0.5, 1.2, 10.], BASALT);
        low.block([s, 1.22, -19.6], [0.25, 1.5, 2.], BRASS);
        for i in 0..4 {
            let x = s * (0.15 + i as f32 * 0.3);
            spire(k, x, -20.4, 4.8, 0.18, 2. - x.abs());
        }
        // Sepulchres in the outer aisles.
        for z in [-12., 12.] {
            for (w, y, d, c) in [
                (1.65, 0.24, 3.3, BASALT),
                (1.4, 0.7, 3., SLATE),
                (1.72, 1.14, 3.32, EDGE),
            ] {
                low.block([s * 9.65, y, z], [w, 0.45, d], c);
            }
            low.block([s * 9.65, 1.4, z], [0.56, 0.1, 0.56], BRASS);
        }
        for (n, z) in BAYS.into_iter().enumerate() {
            let x = s * 6.;
            let h = if z.abs() > 13. { 9. } else { 23. };
            drum(low, [x, 0.52, z], 1.17, 1.04, BASALT);
            drum(low, [x, 1.06, z], 1., 0.16, EDGE);
            drum(k, [x, h / 2. + 0.5, z], 0.77, h - 1., SLATE);
            for d in [-1., 1.] {
                drum(k, [x + d * 0.72, h / 2. + 0.5, z], 0.19, h - 1., BASALT);
            }
            for y in [1.4, 7.8, h] {
                drum(k, [x, y, z], 1.04, 0.38, EDGE);
            }
            // Paired circular arcs meet in a cusp above the nave.
            for (height, radius, width) in [(h, 11., 0.78), (h + 0.8, 11., 0.25)] {
                let point = |i: f32| {
                    let a = i * (5. / radius as f32).acos() / 12.;
                    Vec3::new(s * (radius * a.cos() - 5.), height + radius * a.sin(), z)
                };
                for i in 0..12 {
                    limb(
                        k,
                        point(i as f32),
                        point(i as f32 + 1.),
                        width,
                        if i % 3 == 0 { EDGE } else { BASALT },
                    );
                }
            }
            if z.abs() < 13. {
                limb(
                    k,
                    Vec3::new(x, h, z),
                    Vec3::new(s * 12., 39.8, z),
                    0.7,
                    BASALT,
                );
            }
            for j in 0..5 {
                let seed = n as f32 * 7. + j as f32 + s;
                ivy(
                    k,
                    Vec3::new(x + j as f32 * 0.36 - 0.72, 7.9, z + 0.87),
                    3.9 + 3.5 * seed.sin(),
                    seed,
                );
            }
            for j in 0..24 {
                let a = j as f32 * 2.4;
                let r = 1.2 + 0.9 * (a * 1.7).sin().abs();
                low.add(
                    Cuboid::new(0.22, 0.16 + 0.39 * (a * 3.).sin().abs(), 0.14).into(),
                    [x + r * a.cos(), 0.17, z + r * a.sin()],
                    Quat::from_rotation_z(a.sin()),
                    [0x729850, 0x386658, 0x9da95e, 0x687889][j % 4],
                );
            }
        }
        for z in [-18., -10., 0., 10., 18.] {
            for j in -1..=1 {
                let h = 8. - 2. * (j as f32).abs();
                let depth = z + j as f32 * 0.82;
                k.block([s * 11.9, 8., depth], [0.3, 10., 0.81], RECESS);
                lit.block([s * 11.7, 4. + h / 2., depth], [0.12, h, 0.44], 0x779fc0);
                for y in [5., 7., 9.] {
                    k.block([s * 11.6, y, depth], [0.12, 0.14, 0.65], BASALT);
                }
            }
            ivy(k, Vec3::new(s * 11.42, 12., z + 1.2), 11., z);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use quillnblade_core::{PLAYER_RADIUS, ValleyWorld};
    fn walk(p: Vec3, delta: Vec3, w: &ValleyWorld) -> Vec3 {
        let world = |v: Vec3| [v.x * SCALE, ValleyWorld::KEEP_Z + v.z * SCALE];
        let [x, z] = w.move_with_collision(world(p), world(p + delta), PLAYER_RADIUS);
        Vec3::new(x / SCALE, p.y, (z - ValleyWorld::KEEP_Z) / SCALE)
    }
    #[test]
    fn both_wings_loop_back_and_cells_open_between_bars() {
        let w = ValleyWorld::generate(ValleyWorld::DEFAULT_SEED);
        for x in [-32., 34.] {
            let mut p = Vec3::new(0., 72., 5.);
            for (dx, dz) in [(x, 0.), (0., -10.), (-x, 0.)] {
                let delta = Vec3::new(dx, 0., dz);
                assert!(walk(p, delta, &w).distance(p + delta) < 0.005);
                p += delta;
            }
        }
        for z in [-9., -3., 3., 9.] {
            let p = Vec3::new(-32., 66., z);
            assert!((walk(p, -Vec3::X * 7., &w).x + 39.).abs() < 0.005);
            assert!(walk(p + Vec3::Z * 1.5, -Vec3::X * 7., &w).x > -36.);
        }
        assert_eq!(level(-34., 0.), -6.);
        assert_eq!(level(34., -9.), 0.8);
    }

    #[test]
    fn gate_aisles_and_return() {
        let w = ValleyWorld::generate(ValleyWorld::DEFAULT_SEED);
        let center = Vec3::ZERO;
        let start = [0., -187.];
        let end = w.move_with_collision(start, [0., ValleyWorld::KEEP_Z], PLAYER_RADIUS);
        assert!((end[1] - ValleyWorld::KEEP_Z).abs() < 0.03);
        assert!((w.move_with_collision(end, start, PLAYER_RADIUS)[1] - start[1]).abs() < 0.03);
        for side in [-1., 1.] {
            let aisle = walk(center + Vec3::Z * 4., Vec3::X * side * 15., &w);
            assert!(aisle.x.abs() > 12.);
            assert!(walk(center, Vec3::X * side * 10., &w).x.abs() < 5.);
            assert_eq!(
                w.move_with_collision([side * 5., -187.], [side * 5., -210.], PLAYER_RADIUS)[1],
                -188.
            );
        }
        assert!(walk(center, -Vec3::Z * 40., &w).z > -17.);
    }
}

pub(crate) fn level(x: f32, z: f32) -> f32 {
    if x > 26. {
        return ((-z - 6.) * 0.4).clamp(0., 0.8);
    }
    ((x + 12.) * 6. / 14.).clamp(-6., 0.)
}

fn wings(low: &mut Kit, k: &mut Kit, lit: &mut Kit) {
    for s in [-1., 1.] {
        let floor = level(s * 34., 0.);
        low.block([s * 34., floor - 0.08, 0.], [16., 0.24, 24.], RECESS);
        for i in 0..8 {
            for j in 0..12 {
                let z = j as f32 * 2. - 11.;
                let y = level(s * 34., z);
                low.block(
                    [s * (27. + i as f32 * 2.), y - 0.36, z],
                    [1.98, 0.84, 1.98],
                    if (i + j) % 3 == 0 { BASALT } else { 0x45485a },
                );
            }
        }
        for (z, d) in [(0., 5.), (-9.75, 4.5), (9.75, 4.5)] {
            k.block([s * 19., -1., z], [14., 14., d], BASALT);
            for i in 0..14 {
                let x = s * (12.5 + i as f32);
                low.block([x, level(x, 0.) + 0.4, z], [1., 1.35, d], SLATE);
            }
        }
        for end in [-1., 1.] {
            low.block([s * 17., 0.5, end * 17.], [11., 1., 10.], BASALT);
            low.block([s * 34., floor + 0.6, end * 12.3], [16., 1.2, 0.6], SLATE);
            let z = end * 5.;
            for i in 0..28 {
                let x = s * (12.25 + i as f32 * 0.5);
                let y = level(x, z);
                low.block(
                    [x, y - 0.16, z],
                    [0.5, 0.46, 5.],
                    if i % 2 == 0 { SLATE } else { BASALT },
                );
                if i % 7 == 0 {
                    for edge in [-2.38, 2.38] {
                        k.block([x, y + 2.5, z + edge], [0.38, 5., 0.32], RECESS);
                        lit.block(
                            [x, y + 2., z + edge * 0.9],
                            [0.16, 0.55, 0.16],
                            if s < 0. { 0x78acbe } else { LIGHT },
                        );
                    }
                }
            }
        }
        low.block([s * 42., floor + 0.6, 0.], [0.6, 1.2, 24.], SLATE);
    }
    // A collapsed, low ceiling over the prison gallery.
    k.block([-34., 8., 0.], [16., 20., 24.], BASALT);
    for z in [-9., -3., 3., 9.] {
        k.block([-34., -2.22, z], [16., 0.45, 0.5], RECESS);
        for side in [-1., 1.] {
            let depth = z + side * 2.22;
            low.block([-36., -5.55, depth], [0.24, 0.9, 1.56], RECESS);
            for i in 0..5 {
                k.block(
                    [-36., -4., depth + 0.32 * (i as f32 - 2.)],
                    [0.11, 4., 0.11],
                    0x191923,
                );
            }
            k.block([-36., -4.3, depth], [0.17, 0.14, 1.56], BRASS);
        }
        ivy(k, Vec3::new(-35.7, -2.3, z + 2.), 3.4, z);
        lit.block([-41.95, -3.05, z], [0.12, 0.38, 1.2], 0x50798e);
        low.block([-40., -5.77, z + 1.9], [2.8, 0.48, 1.2], 0x513c39);
    }
    for z in [-6., 0., 6.] {
        low.block([-39., -5.45, z], [6., 1.1, 0.35], SLATE);
        k.block([-39., -3.45, z], [6., 2.95, 0.35], SLATE);
    }
    // Chapel chancel, flanked by banks of pews and a triptych of lancets.
    for i in 0..4 {
        low.block(
            [34., 0.2 * i as f32, -6.25 - i as f32 * 0.5],
            [16., 0.54, 0.5],
            SLATE,
        );
    }
    low.block([34., 1.38, -9.6], [3.7, 1.1, 1.3], EDGE);
    low.block([34., 1.96, -9.6], [4.25, 0.18, 1.55], BRASS);
    for s in [-1., 1.] {
        for z in [-3., 0., 3., 6.] {
            low.block([34. + s * 3.7, 0.44, z], [3.2, 0.65, 0.58], 0x4e3035);
            low.block([34. + s * 3.7, 0.94, z + 0.31], [3.2, 0.65, 0.16], 0x673e37);
        }
        for z in [-8., 0., 8.] {
            limb(
                k,
                Vec3::new(34. + s * 8., 9., z),
                Vec3::new(34., 16.4, z),
                0.56,
                EDGE,
            );
            ivy(k, Vec3::new(34. + s * 7.6, 9., z), 8.8, z);
        }
        for i in 0..5 {
            let x = 34. + s * (0.5 + i as f32 * 0.32);
            let y = 2.22 + 0.11 * (i % 3) as f32;
            k.block([x, y, -9.6], [0.13, 2. * (y - 2.), 0.13], 0xffdead);
            lit.block([x, 2. * y - 1.9, -9.6], [0.09, 0.19, 0.09], LIGHT);
        }
    }
    chapel_icon(low, k, lit);
    for i in -4..=4 {
        let x = 34. + i as f32 * 1.26;
        let h = 11. - (i as f32).abs() * 1.45;
        for j in 0..8 {
            lit.block(
                [x, 3. + (j as f32 + 0.5) * h / 8., -11.88],
                [1.04, h / 8. - 0.09, 0.15],
                [0x482b54, 0x613557, 0x39345e, 0x294169][((i + j + 4) % 4) as usize],
            );
        }
        for s in [-1., 1.] {
            limb(
                k,
                Vec3::new(x + s * 0.59, 3. + h, -11.7),
                Vec3::new(x, 4.5 + h, -11.7),
                0.16,
                BRASS,
            );
        }
    }
}

// Broken strokes of light on the flagstones. Keep them in world space so
// the painted edges stay fixed to the floor as the camera dives.
pub(super) fn light_and_bloom(k: &mut Kit) {
    let mut state = 739_u32;
    let mut rand = || {
        state = state.wrapping_mul(1664525).wrapping_add(1013904223);
        (state >> 8) as f32 / 16777216.
    };
    let moon = [0x35445b, 0x405275, 0x506986, 0x577b8a, 0x859eab];
    let sun = [0x583852, 0x804056, 0xaf645a, 0xcc895e, 0xffca83];
    for (x, y, z, w, d, colors) in [
        (-3., 0.085, 10., 6., 2.4, moon),
        (3., 0.085, -5., 5., 1.9, moon),
        (0., 0.085, -14., 3., 1.5, sun),
        (34., 0.078, -4., 5., 1.7, sun),
        (34., 0.078, 1.5, 3.8, 1.5, moon),
        (-31., -5.92, 1., 4., 4., moon),
        (-34., -5.92, 8., 2., 2., moon),
    ] {
        for i in 0..105 {
            let u = rand() * 2. - 1.;
            let v = rand() * 2. - 1.;
            let weight = 1. - u * u - v * v;
            if weight <= 0. {
                continue;
            }
            let tint = (weight * (1.4 + rand() * 3.6)) as usize;
            let width = 0.18 + rand() * 0.94;
            k.block(
                [x + u * w, y + i as f32 * 0.00018, z + v * d - u * d * 0.55],
                [width, 0.005, 0.06 + rand() * 0.24],
                colors[tint],
            );
        }
    }
    for side in [-1., 1.] {
        for (cx, cz) in BAYS
            .map(|z| (side * 6., z))
            .into_iter()
            .chain([(34. + side * 6.4, -5.), (34. + side * 6.5, 5.)])
        {
            for _ in 0..55 {
                let a = rand() * TAU;
                let r = 1.15 + rand() * 1.35;
                let x = cx + a.cos() * r;
                let z = cz + a.sin() * r;
                if x > 41.7 || x > 26. && z < -5.8 {
                    continue;
                }
                let h = 0.1 + rand() * 0.48;
                let color = [0x253e3b, 0x344d48, 0x435c48, 0x637453][(rand() * 4.) as usize];
                k.add(
                    Cuboid::new(0.13, h, 0.12).into(),
                    [x, h * 0.5 + 0.06, z],
                    Quat::from_rotation_z(a.cos() * 0.8),
                    color,
                );
                if rand() < 0.21 {
                    k.block(
                        [x - a.cos() * h * 0.35, h * 0.89 + 0.06, z],
                        [0.12, 0.09, 0.13],
                        if rand() < 0.65 { 0xabbacf } else { 0xe6b475 },
                    );
                }
            }
        }
    }
}

// Warm pools alternate with the cold lancets. Anchor each cage to the
// masonry and offset the source toward the aisle to light the stonework.
pub(super) fn lanterns(commands: &mut Commands, origin: Vec3, k: &mut Kit, lit: &mut Kit) {
    for side in [-1., 1.] {
        for (x, y, z, normal) in [
            (side * 5.1, 3.6, 8., -side),
            (side * 5.1, 3.6, -8., -side),
            (34. + side * 8., 3.1, 0., -side),
            (-36., -3.4, side * 6., 1.),
        ] {
            let cx = x + normal * 0.5;
            k.block([x + normal * 0.25, y + 0.56, z], [0.8, 0.1, 0.12], RECESS);
            k.block([cx, y + 0.39, z], [0.07, 0.36, 0.07], BRASS);
            lit.block([cx, y, z], [0.32, 0.56, 0.32], 0xffcc74);
            for sign in [-1., 1.] {
                k.block([cx, y + sign * 0.31, z], [0.48, 0.09, 0.48], BRASS);
                for edge in [-1., 1.] {
                    k.block(
                        [cx + sign * 0.17, y, z + edge * 0.17],
                        [0.045, 0.6, 0.045],
                        RECESS,
                    );
                }
            }
            commands.spawn((
                PointLight {
                    color: Color::srgb_u8(255, 158, 78),
                    intensity: if y < 0. { 117000. } else { 416250. },
                    range: if y < 0. { 5. } else { 8. },
                    ..default()
                },
                Transform::from_translation(origin + SCALE * Vec3::new(cx + normal * 0.25, y, z)),
            ));
        }
    }
}

// The Keeper of the Last Light. Mirror one half of the leaded window
// around the central seam, with the brightest glass reserved for the sun.
fn chapel_icon(low: &mut Kit, k: &mut Kit, lit: &mut Kit) {
    let pane = [
        "......g.........",
        "....ggggg.......",
        "..gg.....gg.....",
        ".g...g.g...g....",
        "g...ggggg...g...",
        "g...gwwwg...g...",
        "g...hdddh...g...",
        ".g..hdsdh..g....",
        "..g.hhshh.g.....",
        "...ggbhbgg......",
    ];
    // A radiant nimbus, drawn in front of the central lancets.
    for (row, line) in pane.iter().enumerate() {
        for (col, pixel) in line.bytes().enumerate() {
            let color = match pixel {
                b'g' => 0xffb851,
                b'w' => 0xffefb2,
                b'h' => 0x271c3d,
                b'd' => 0x64384b,
                b's' => 0xfda366,
                b'b' => 0x62a7b5,
                _ => continue,
            };
            lit.block(
                [
                    34. + (col as f32 - 6.) * 0.315,
                    12.82 - row as f32 * 0.315,
                    -11.45,
                ],
                [0.307, 0.307, 0.08],
                color,
            );
        }
    }
    for s in [-1., 1.] {
        // Feathered wings climb the outer panes.
        for feather in 0..6 {
            let f = feather as f32;
            let root = Vec3::new(34. + s * 0.8, 8.95 - f * 0.46, -11.55);
            let elbow = Vec3::new(34. + s * (2.9 - 0.1 * f), 9.28 - f * 0.64, -11.55);
            let tip = Vec3::new(34. + s * (5.05 - 0.42 * f), 10.86 - f * 1.13, -11.55);
            for (a, b) in [(root, elbow), (elbow, tip)] {
                limb(
                    lit,
                    a,
                    b,
                    0.32,
                    [0xffde93, 0xec9861, 0xc36455, 0x964765, 0x87567d, 0x697295][feather],
                );
            }
        }
        // Robes and embroidered orphreys.
        for row in 0..22 {
            let w = 0.56 + row as f32 * 0.078;
            let y = 9.76 - row as f32 * 0.30;
            lit.block(
                [34. + s * w * 0.5, y, -11.24],
                [w, 0.295, 0.1],
                if row % 4 == 0 { 0x214779 } else { 0x24608a },
            );
            for (u, color) in [(0.4, 0x4599ab), (0.94, 0xe5a353)] {
                lit.block([34. + s * w * u, y, -11.14], [0.16, 0.29, 0.08], color);
            }
        }
        let shoulder = Vec3::new(34. + 0.75 * s, 9.52, -10.99);
        let elbow = Vec3::new(34. + 1.46 * s, 7.08, -10.99);
        limb(lit, shoulder, elbow, 0.42, 0x5395aa);
        limb(
            lit,
            elbow,
            Vec3::new(34. + s * 0.46, 7.58, -10.99),
            0.27,
            0xffc887,
        );
        // Pendants echo the same broken disc on either side of the altar.
        let x = 34. + s * 6.75;
        k.block([x, 7.4, -11.62], [1.9, 9., 0.18], 0x742942);
        k.block([x, 12., -11.54], [2.42, 0.16, 0.3], BRASS);
        for edge in [-1., 1.] {
            k.block([x + edge * 0.84, 7.4, -11.48], [0.08, 9., 0.09], BRASS);
        }
        sun_icon(lit, x, 8.6, -11.35, 0.65);
    }
    sun_icon(lit, 34., 8.44, -10.62, 1.08);
    sun_icon(low, 34., 1.43, -8.89, 0.43);
}

fn sun_icon(k: &mut Kit, x: f32, y: f32, z: f32, r: f32) {
    for i in 0..16 {
        let a = i as f32 * TAU / 16.;
        let (s, c) = a.sin_cos();
        k.add(
            Cuboid::new(r * 0.12, r * if i % 2 == 0 { 0.46 } else { 0.24 }, 0.05).into(),
            [x + r * s, y + r * c, z],
            Quat::from_rotation_z(-a),
            0xffbd55,
        );
    }
    for i in 1..=5 {
        let d = i as f32 * 0.13;
        for side in [-1., 1.] {
            k.block(
                [x + side * d * r, y, z],
                [0.125 * r, 2. * r * (0.49 - d * d).sqrt(), 0.07],
                0xffefaf,
            );
        }
    }
}
