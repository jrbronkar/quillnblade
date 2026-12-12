//! Oakhaven public houses. The serialized feet height disambiguates the two
//! inn floors, including on reconnect. No teleport or separate interior map.
use crate::{camera::PlayerRig, oakhaven::Kit};
use bevy::prelude::*;
use quillnblade_core::{Collider, CottagePlacement, CottageStyle, PLAYER_RADIUS, ValleyWorld};

const STOREY: f32 = 3.6;
const WOOD: u32 = 0x583439;
const OAK: u32 = 0xa35b38;
const GOLD: u32 = 0xefaf55;
const PALE: u32 = 0xf2d29c;
const STONE: u32 = 0x888499;
const DARK: u32 = 0x30263a;
const TEAL: u32 = 0x32716c;
const WINE: u32 = 0x963b46;

fn inn_near(world: &ValleyWorld, p: Vec3) -> Option<&CottagePlacement> {
    world
        .cottages
        .iter()
        .find(|c| c.style == CottageStyle::Inn && (p.x - c.x).abs() < 7. && (p.z - c.z).abs() < 7.)
}

pub fn room(world: &ValleyWorld, p: Vec3) -> Option<(CottageStyle, bool)> {
    world
        .cottages
        .iter()
        .filter(|c| c.is_public())
        .find_map(|c| {
            let [x, z] = c.local_xz(p.x, p.z);
            let [w, d] = c.style.footprint_half_extents();
            (x.abs() < w && z.abs() < d).then_some((c.style, p.y > c.y + STOREY / 2.))
        })
}

pub fn ground(world: &ValleyWorld, p: Vec3) -> f32 {
    let Some(c) = inn_near(world, p) else {
        return ValleyWorld::terrain_height(p.x, p.z, world.seed);
    };
    let [x, z] = c.local_xz(p.x, p.z);
    if x.abs() > 4.8 || z.abs() > 4.2 {
        return ValleyWorld::terrain_height(p.x, p.z, world.seed);
    }
    let fraction = if x < -2.55 && z.abs() <= 2.1 {
        (2.1 - z) / 4.2
    } else if p.y > c.y + STOREY / 2. {
        1.
    } else {
        0.
    };
    c.y + STOREY * fraction
}

pub fn walk(world: &ValleyWorld, p: Vec3, delta: Vec3, extra: &[Collider]) -> [f32; 2] {
    let mut colliders;
    let obstacles = if let Some(c) = inn_near(world, p) {
        let upper = p.y > c.y + STOREY / 2.;
        colliders = extra.to_vec();
        let furniture: &[[f32; 4]] = if upper {
            // Closed facade and the rail across the foot of the stairwell.
            &[
                [0., 4.2, 1.2, 0.13],
                [-3.67, 2.1, 1.12, 0.08],
                [3.25, -2.15, 1.08, 1.45],
                [3.25, 2.15, 1.08, 1.45],
                [2.6, 0., 2.2, 0.09],
                [0.15, -3.62, 1.12, 0.4],
            ]
        } else {
            &[
                [-3.67, -2.1, 1.12, 0.08],
                [1.4, -2., 2.28, 0.48],
                [1.4, -3.94, 2.4, 0.23],
                [2.76, 1.45, 1.01, 1.28],
                [-1.88, -3.65, 0.78, 0.45],
            ]
        };
        for &[x, z, hx, hz] in furniture {
            colliders.push(c.solid(x, z, hx, hz));
        }
        &colliders[..]
    } else {
        extra
    };
    world.move_with_collision_with_extra(
        [p.x, p.z],
        [p.x + delta.x, p.z + delta.z],
        PLAYER_RADIUS,
        obstacles,
    )
}

#[derive(Component)]
pub struct Layer {
    center: Vec3,
    half: Vec2,
    kind: Part,
}
#[derive(Clone, Copy)]
enum Part {
    Shell,
    Lower,
    Upper,
    Stair,
}

pub fn cutaway(rig: Res<PlayerRig>, mut layers: Query<(&Layer, &mut Visibility)>) {
    for (layer, mut vis) in &mut layers {
        let p = rig.pos - layer.center;
        let cut = rig.dive_t < 0.93
            && p.x.abs() < layer.half.x + 0.55
            && p.z < layer.half.y + 0.6
            && p.z > -layer.half.y - 5.;
        let upper = p.y > STOREY * 0.5 && p.z.abs() < layer.half.y;
        let hidden = cut
            && match layer.kind {
                Part::Shell => true,
                Part::Upper => !upper,
                Part::Lower => upper,
                Part::Stair => false,
            };
        *vis = if hidden {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        };
    }
}

pub fn spawn(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    c: &CottagePlacement,
) {
    let inn = c.style == CottageStyle::Inn;
    let center = Vec3::new(c.x, c.y, c.z);
    let tf = Transform::from_translation(center).with_rotation(Quat::from_rotation_y(c.yaw));
    let [w, d] = c.style.footprint_half_extents();
    let half = if inn {
        Vec2::new(w, d)
    } else {
        Vec2::new(d, w)
    };
    let mut shell = Kit::default();
    let mut glow = Kit::default();
    let mut lower = Kit::default();
    let mut upper = Kit::default();
    let mut stair = Kit::default();
    building(&mut shell, &mut glow, &mut lower, w, d, inn);
    if inn {
        taproom(&mut lower, &mut shell, &mut glow, &mut upper, &mut stair)
    } else {
        church(&mut lower, &mut shell, &mut glow)
    }
    let painted = materials.add(StandardMaterial {
        perceptual_roughness: 0.95,
        ..default()
    });
    let glass = materials.add(StandardMaterial {
        unlit: true,
        ..default()
    });
    let mut parts = vec![
        (shell, Part::Shell, painted.clone()),
        (glow, Part::Shell, glass),
        (lower, Part::Lower, painted.clone()),
    ];
    if inn {
        parts.extend([
            (upper, Part::Upper, painted.clone()),
            (stair, Part::Stair, painted),
        ]);
    }
    for (kit, kind, material) in parts {
        commands.spawn((
            Mesh3d(meshes.add(kit.finish())),
            MeshMaterial3d(material),
            tf,
            Layer { kind, center, half },
        ));
    }
    let mut garden = Kit::default();
    doorstep(&mut garden, w, d, inn);
    commands.spawn((
        Mesh3d(meshes.add(garden.finish())),
        MeshMaterial3d(materials.add(StandardMaterial::default())),
        tf,
    ));
    let lights: &[(f32, f32, f32, f32, u32)] = if inn {
        &[
            (0., 2.62, 0., 168000., 0xffbc77),
            (-1.72, 1.2, -2.82, 34000., 0xff7429),
            (0., 6., 0., 164000., 0xffbb73),
        ]
    } else {
        &[
            (0., 4., 0., 205000., 0xffcf93),
            (0., 2.6, -3., 52000., 0xf9955a),
        ]
    };
    for &(x, y, z, power, col) in lights {
        commands.spawn((
            PointLight {
                color: Color::srgb_u8((col >> 16) as u8, (col >> 8) as u8, col as u8),
                intensity: power,
                range: 6.5,
                ..default()
            },
            Transform::from_translation(tf.transform_point(Vec3::new(x, y, z))),
        ));
    }
}

fn building(k: &mut Kit, g: &mut Kit, low: &mut Kit, w: f32, d: f32, inn: bool) {
    let h = if inn { 7.2 } else { 5.6 };
    let wall = if inn { 0xd39b67 } else { 0xaaa1a0 };
    let timber = if inn { WOOD } else { 0x544f67 };
    let rise = if inn { 3.1 } else { 4.6 };
    let roof = if inn {
        [0x993e36, 0xb9583c, 0x79313a]
    } else {
        [0x365371, 0x416682, 0x293c59]
    };
    for i in 0..24 {
        let dz = d / 12.;
        low.block(
            [0., 0., -d + dz * (i as f32 + 0.5)],
            [2. * w, 0.14, dz - 0.012],
            if inn {
                [0x995939, 0x844732, 0x985332, 0x764238][i % 4]
            } else {
                [STONE, 0x79768b, 0x706b81][i % 3]
            },
        );
    }
    for (kit, y, height) in [
        (&mut *low, 0.38, 0.76),
        (&mut *k, (h + 0.76) / 2., h - 0.76),
    ] {
        let color = if y < 1. { timber } else { wall };
        kit.block([0., y, -d], [2. * w, height, 0.26], color);
        for s in [-1., 1.] {
            kit.block([s * w, y, 0.], [0.26, height, 2. * d], color);
            kit.block(
                [s * (w + 1.16) * 0.5, y, d],
                [w - 1.16, height, 0.26],
                color,
            );
        }
    }
    k.block([0., (h + 2.9) / 2., d], [2.32, h - 2.9, 0.26], wall);
    for s in [-1., 1.] {
        // Two plank leaves held open against the jambs.
        for j in 0..5 {
            k.block(
                [s * 1.15, 1.38, d - 0.13 - j as f32 * 0.219],
                [0.13, 2.66, 0.21],
                if j % 2 == 0 { OAK } else { WOOD },
            );
        }
        for y in [0.45, 2.18] {
            k.block([s * 1.15, y, d - 0.55], [0.19, 0.13, 1.11], DARK);
            k.block([s * 1.15, y, d - 0.98], [0.21, 0.09, 0.09], GOLD);
        }
        k.block([s * 1.05, 1.2, d - 0.89], [0.19, 0.16, 0.16], GOLD);
        k.block([s * 1.18, 1.47, d], [0.23, 2.94, 0.64], timber);
        k.block([s * 1.39, 2.34, d + 0.43], [0.42, 0.75, 0.42], WOOD);
        g.block([s * 1.39, 2.34, d + 0.45], [0.44, 0.53, 0.45], 0xffbd57);
        for z in [-d, 0., d] {
            k.block([s * w, h / 2., z], [0.48, h, 0.5], timber);
        }
        for z in [-d, d] {
            for x in [1.15, w - 0.35] {
                k.block([s * x, h / 2., z], [0.24, h, 0.44], timber);
            }
            if s < 0. {
                continue;
            }
            k.block([0., h - 0.17, z], [2. * w + 0.3, 0.26, 0.46], timber);
            if z < 0. {
                k.block([0., 0.78, z], [2. * w + 0.3, 0.26, 0.46], timber);
            } else {
                for side in [-1., 1.] {
                    k.block(
                        [side * (w + 1.16) / 2., 0.78, z],
                        [w - 1.16, 0.26, 0.46],
                        timber,
                    );
                }
            }
            for i in 0..15 {
                let t = (i as f32 + 0.5) / 15.;
                k.block(
                    [0., h + t * rise, z],
                    [2. * w * (1. - t), rise / 15. + 0.02, 0.26],
                    wall,
                );
            }
            k.block([0., h + rise * 0.5, z], [0.3, rise, 0.44], timber);
        }
        for i in 0..13 {
            let t = (i as f32 + 0.5) / 13.;
            k.block(
                [s * (w + 0.5) * (1. - t), h - 0.18 + t * (rise + 0.24), 0.],
                [(w + 0.5) / 13. + 0.09, 0.48, 2. * d + 1.2],
                roof[i % 3],
            );
        }
        for z in [-d - 0.63, d + 0.63] {
            beam(
                k,
                Vec3::new(s * (w + 0.55), h - 0.25, z),
                Vec3::new(0., h + rise + 0.24, z),
                0.25,
                timber,
            );
        }
        // Leaded glass on both sides of the nave and guest chambers.
        for z in [-2.25, 2.25] {
            for y in if inn { vec![1.85, 5.45] } else { vec![2.95] } {
                let height = if inn { 1.38 } else { 3.25 };
                k.block([s * w, y, z], [0.39, height + 0.32, 1.66], timber);
                for j in -1..=1 {
                    g.block(
                        [s * w, y, z + j as f32 * 0.45],
                        [0.43, height, 0.38],
                        if inn {
                            0xffbf69
                        } else {
                            [0x618fad, 0xf1b157, 0xaa5c75][(j + 1) as usize]
                        },
                    );
                }
                for dy in [-0.22, 0.22] {
                    k.block([s * w, y + dy * height, z], [0.48, 0.08, 1.5], timber);
                }
            }
        }
    }
    k.block([0., 2.91, d], [2.65, 0.26, 0.62], timber);
    k.block(
        [0., h + rise + 0.21, 0.],
        [0.44, 0.33, 2. * d + 1.5],
        timber,
    );
}

fn beam(k: &mut Kit, a: Vec3, b: Vec3, width: f32, color: u32) {
    let v = b - a;
    k.add(
        Cuboid::new(width, v.length(), width).into(),
        ((a + b) / 2.).into(),
        Quat::from_rotation_arc(Vec3::Y, v.normalize()),
        color,
    );
}

pub fn headroom(world: &ValleyWorld, p: Vec3) -> Option<f32> {
    let c = inn_near(world, p)?;
    let [x, z] = c.local_xz(p.x, p.z);
    (x.abs() < 4.9 && z.abs() < 4.6 && p.y < c.y + STOREY / 2.)
        .then_some(if z > 3.5 && x.abs() < 1.3 { 0.66 } else { 1.05 })
}

fn taproom(low: &mut Kit, k: &mut Kit, g: &mut Kit, up: &mut Kit, steps: &mut Kit) {
    // The gallery wraps the stair opening. Keep the north landing open.
    for i in 0..24 {
        let z = -4.2 + (i as f32 + 0.5) * 0.35;
        let left = if z.abs() < 2.1 { -2.55 } else { -4.8 };
        up.block(
            [(4.8 + left) / 2., STOREY - 0.08, z],
            [4.8 - left, 0.23, 0.348],
            if i % 2 == 0 { 0x89503a } else { 0x995e41 },
        );
    }
    for i in 0..15 {
        let t = (i as f32 + 0.5) / 15.;
        let h = STOREY * t;
        steps.block([-3.675, h / 2., 2.1 - t * 4.2], [2.25, h, 0.28], WOOD);
        steps.block(
            [-3.675, h, 2.1 - t * 4.2],
            [2.25, 0.09, 0.29],
            if i % 2 == 0 { 0xc58751 } else { 0xb97646 },
        );
        if i % 2 == 0 {
            steps.block([-2.55, h + 0.47, 2.1 - t * 4.2], [0.12, 0.96, 0.13], WOOD);
            up.block(
                [-2.55, STOREY + 0.48, 2.1 - t * 4.2],
                [0.11, 1., 0.12],
                WOOD,
            );
        }
    }
    beam(
        steps,
        Vec3::new(-2.55, 0.97, 2.1),
        Vec3::new(-2.55, 4.57, -2.1),
        0.15,
        GOLD,
    );
    up.block([-2.55, 4.6, 0.], [0.18, 0.16, 4.33], OAK);
    up.block([-3.67, 4.08, 2.1], [2.25, 1., 0.14], WOOD);
    up.block([-3.67, 4.62, 2.1], [2.25, 0.1, 0.23], GOLD);
    for s in [-1., 1.] {
        // Timbered upper story and shuttered windows.
        for y in [3.45, 6.89] {
            k.block([0., y, s * 4.2], [10., 0.34, 0.52], WOOD);
            k.block([s * 4.8, y, 0.], [0.48, 0.34, 8.6], WOOD);
        }
        for y in [1.8, 5.35] {
            let x = 2.96 * s;
            k.block([x, y, 4.2], [1.93, 1.82, 0.45], WOOD);
            for a in [-1., 1.] {
                for b in [-1., 1.] {
                    g.block(
                        [x + a * 0.38, y + b * 0.36, 4.2],
                        [0.68, 0.61, 0.47],
                        0xffc06b,
                    );
                }
                k.block([x + a * 1.16, y, 4.46], [0.36, 1.6, 0.13], TEAL);
            }
            k.block([x, y - 0.94, 4.43], [2.48, 0.16, 0.64], OAK);
        }
        beam(
            k,
            Vec3::new(1.18 * s, 3.6, 4.39),
            Vec3::new(2. * s, 4.75, 4.39),
            0.19,
            WOOD,
        );
        // Separated sleeping bays, each with a quilt, pillow and bedside chest.
        let z = s * 2.15;
        up.block([3.25, 3.94, z], [2.16, 0.61, 2.9], WOOD);
        up.block([3.25, 4.3, z], [2.08, 0.22, 2.78], PALE);
        up.block(
            [3.25, 4.44, z + s * 0.3],
            [2.12, 0.16, 2.18],
            if s < 0. { TEAL } else { WINE },
        );
        up.block([3.25, 4.5, z - s * 0.97], [1.46, 0.22, 0.53], 0xffe1a4);
        for i in 0..4 {
            up.block(
                [2.51 + i as f32 * 0.49, 4.53, z + s * 0.3],
                [0.055, 0.02, 2.12],
                GOLD,
            );
        }
        up.block([4.35, 4.38, z], [0.12, 1.43, 2.9], WOOD);
        // Ground-floor table, benches, plates and mugs.
        low.block([2.76, 0.41, 1.45 + s * 1.03], [2., 0.60, 0.43], WOOD);
        low.block([2.76, 0.71, 1.45 + s * 1.03], [2.08, 0.12, 0.48], OAK);
        low.block([2.76 + s * 0.7, 0.57, 1.45], [0.18, 1., 0.9], WOOD);
        low.block([2.76 + s * 0.47, 1.19, 1.45], [0.51, 0.055, 0.51], PALE);
        low.block([2.76 + s * 0.74, 1.32, 1.12], [0.18, 0.31, 0.18], GOLD);
    }
    low.block([2.76, 1.09, 1.45], [2.02, 0.15, 1.24], OAK);
    up.block([2.6, 4.35, 0.], [4.4, 1.5, 0.18], WOOD);
    k.block([2.6, 6., 0.], [4.4, 1.9, 0.18], 0xd1a474);
    up.block([0.15, 4.08, -3.62], [2.24, 0.94, 0.8], TEAL);
    up.block([0.15, 4.6, -3.62], [2.3, 0.13, 0.88], OAK);
    up.block([-0.64, 3.67, 0.], [2.8, 0.035, 4.4], WINE);
    low.block([0., 0.092, 1.78], [2.35, 0.04, 4.55], WINE);
    for s in [-1., 1.] {
        low.block([s, 0.12, 1.78], [0.06, 0.02, 4.5], GOLD);
        up.block([-0.64 + s * 1.22, 3.7, 0.], [0.07, 0.02, 4.15], GOLD);
    }
    innkeeper(low);
    // Bar, bottle shelves and a stone hearth.
    low.block([1.4, 0.65, -2.], [4.56, 1.16, 0.88], WOOD);
    low.block([1.4, 1.29, -2.], [4.74, 0.17, 1.05], OAK);
    for i in 0..9 {
        let x = -0.58 + i as f32 * 0.49;
        low.block([x, 0.71, -1.54], [0.38, 0.86, 0.07], 0x9a5132);
        for row in 0..3 {
            let y = 1.13 + row as f32 * 0.72;
            if i == 0 {
                k.block([1.4, y, -3.85], [4.8, 0.11, 0.52], WOOD);
            }
            let col = [TEAL, 0x425633, 0x933d39, GOLD][(i + row) % 4];
            k.block([x, y + 0.23, -3.8], [0.23, 0.37, 0.24], col);
            k.block([x, y + 0.47, -3.8], [0.12, 0.14, 0.13], col);
        }
    }
    low.block([-1.88, 0.6, -3.65], [1.56, 1.1, 0.91], DARK);
    k.block([-1.88, 2.37, -3.65], [1.59, 2.4, 0.92], STONE);
    k.block([-1.88, 1.45, -3.56], [1.89, 0.23, 1.12], WOOD);
    k.block([-1.88, 9., -3.5], [1.15, 4.8, 1.18], STONE);
    for i in 0..5 {
        let h = [0.48, 0.91, 0.73, 1., 0.42][i];
        g.block(
            [-2.36 + 0.24 * i as f32, 0.13 + h / 2., -3.16],
            [0.23, h, 0.1],
            if i % 2 == 0 { 0xff7632 } else { GOLD },
        );
    }
    // Flowers on the sill, and a second lamp over the guest landing.
    for side in [-1., 1.] {
        for j in 0..11 {
            let x = side * 2.96 + (j as f32 - 5.) * 0.18;
            let y = 1.02 + 0.14 * (j as f32 * 1.7).sin();
            k.block(
                [x, y, 4.68],
                [0.21, 0.26, 0.25],
                if j % 2 == 0 { 0x427249 } else { 0x769242 },
            );
            if j % 3 != 0 {
                k.block(
                    [x, y + 0.16, 4.73],
                    [0.14, 0.14, 0.16],
                    if j % 2 == 0 { 0xffba37 } else { 0xe56040 },
                );
            }
        }
        up.block([side * 4.7, 3.96, 0.], [0.16, 0.68, 8.28], WOOD);
        up.block([0., 3.96, side * 4.12], [9.55, 0.68, 0.16], WOOD);
        for z in [-2.15_f32, 2.15] {
            k.block(
                [3.24 + side * 0.79, 5.26, z.signum() * 3.9],
                [0.33, 2.38, 0.22],
                TEAL,
            );
        }
    }
    for x in [-1.3, 1.45] {
        k.block([x, 6.49, -3.55], [0.06, 1.25, 0.06], WOOD);
        g.block([x, 5.73, -3.55], [0.38, 0.51, 0.34], LIGHT);
        for y in [5.44, 6.] {
            k.block([x, y, -3.55], [0.48, 0.09, 0.45], GOLD);
        }
    }
    // Table service and the brass keys on the rail behind the bar.
    for j in 0..3 {
        let x = 2.3 + j as f32 * 0.43;
        low.block([x, 1.55, -2.], [0.25, 0.41, 0.25], OAK);
        low.block([x, 1.76, -2.], [0.24, 0.05, 0.24], PALE);
        low.block([x + 0.15, 1.56, -2.], [0.1, 0.17, 0.08], GOLD);
    }
    for x in [-0.45, 0., 0.45] {
        k.block([x, 2.99, -3.81], [0.11, 0.11, 0.13], GOLD);
        k.block([x, 2.86, -3.81], [0.04, 0.18, 0.07], GOLD);
        k.block([x + 0.04, 2.78, -3.81], [0.11, 0.055, 0.08], GOLD);
    }
    // Projecting sign with a foaming tankard in brass.
    k.block([1.84, 3.42, 5.02], [0.16, 0.22, 1.85], WOOD);
    k.block([1.84, 2.6, 5.71], [1.26, 1.42, 0.17], WOOD);
    k.block([1.84, 2.6, 5.81], [1.09, 1.22, 0.05], TEAL);
    k.block([1.75, 2.52, 5.86], [0.47, 0.57, 0.07], GOLD);
    k.block([2.06, 2.52, 5.86], [0.23, 0.36, 0.04], GOLD);
    k.block([2.06, 2.52, 5.89], [0.13, 0.22, 0.04], TEAL);
    k.block([1.75, 2.87, 5.87], [0.57, 0.15, 0.08], PALE);
}

fn church(low: &mut Kit, k: &mut Kit, g: &mut Kit) {
    low.block([0., 0.09, 0.51], [1.78, 0.04, 8.42], TEAL);
    for s in [-1., 1.] {
        low.block([s * 0.77, 0.12, 0.51], [0.065, 0.02, 8.3], GOLD);
        for z in [-1.45, 0.55, 2.55] {
            low.block([s * 2.14, 0.46, z], [1.94, 0.73, 0.65], WOOD);
            low.block([s * 2.14, 0.84, z], [2., 0.11, 0.72], OAK);
            low.block([s * 2.14, 1.09, z + 0.27], [2., 0.67, 0.13], WOOD);
        }
        for z in [-3.6, 0., 3.6] {
            beam(
                k,
                Vec3::new(s * 3.55, 4.5, z),
                Vec3::new(0., 9.67, z),
                0.22,
                WOOD,
            );
            k.block([s * 3.6, 2.3, z], [0.56, 4.6, 0.5], STONE);
        }
        for i in 0..3 {
            let x = s * (0.69 + i as f32 * 0.26);
            let h = 0.42 + i as f32 * 0.12;
            low.block([x, 1.38 + h / 2., -3.69], [0.1, h, 0.1], PALE);
            g.block([x, 1.47 + h, -3.69], [0.08, 0.15, 0.08], LIGHT);
        }
    }
    low.block([0., 0.73, -3.72], [2.72, 1.35, 0.98], STONE);
    low.block([0., 1.36, -3.72], [2.91, 0.15, 1.07], GOLD);
    for (z, y, r) in [(-4.8, 3.69, 1.68), (4.8, 4.41, 1.03)] {
        for (radius, depth, col) in [(1.14, 0.36, DARK), (1.05, 0.42, GOLD), (0.96, 0.48, WOOD)] {
            k.add(
                Cylinder::new(radius * r, depth)
                    .mesh()
                    .resolution(24)
                    .build(),
                [0., y, z],
                Quat::from_rotation_x(std::f32::consts::FRAC_PI_2),
                col,
            );
        }
        for j in 0..8 {
            let a = j as f32 * std::f32::consts::TAU / 8.;
            g.add(
                Cuboid::new(0.29 * r, 0.52 * r, 0.54).into(),
                [0.59 * r * a.sin(), y + 0.59 * r * a.cos(), z],
                Quat::from_rotation_z(-a),
                [0xffbc5f, 0x7cc0c6, 0xea7170, 0x9997dc][j % 4],
            );
        }
        g.block([0., y, z], [0.41 * r, 0.41 * r, 0.58], LIGHT);
    }
    // The parish carries a pair of embroidered standards and a small sun cross.
    for side in [-1., 1.] {
        let x = side * 2.49;
        k.block([x, 3.14, -4.56], [0.95, 3.97, 0.12], TEAL);
        for edge in [-1., 1.] {
            k.block([x + edge * 0.42, 3.14, -4.48], [0.054, 4., 0.06], GOLD);
        }
        k.block([x, 3.5, -4.46], [0.105, 1.51, 0.09], GOLD);
        k.block([x, 3.78, -4.45], [0.65, 0.1, 0.1], GOLD);
        for j in 0..6 {
            let z = -2.6 + j as f32 * 0.85;
            low.block([side * 0.65, 0.124, z], [0.12, 0.02, 0.21], GOLD);
        }
    }
    low.block([0., 1.93, -3.8], [0.1, 1.04, 0.1], GOLD);
    low.block([0., 2.11, -3.8], [0.63, 0.093, 0.11], GOLD);
    // Dressed stone jambs and gilded arches frame the west door.
    for s in [-1., 1.] {
        for i in 0..8 {
            k.block(
                [s * 2.79, 0.37 + i as f32 * 0.7, 4.97],
                [0.64, 0.68, 0.56],
                if i % 2 == 0 { STONE } else { 0xaaa5ab },
            );
        }
        for y in [0.46, 3.12, 5.38] {
            k.block([s * 2.79, y, 4.97], [0.94, 0.16, 0.85], PALE);
        }
        beam(
            k,
            Vec3::new(s * 2.79, 5.48, 5.03),
            Vec3::new(0., 8.47, 5.03),
            0.29,
            STONE,
        );
        beam(
            k,
            Vec3::new(s * 1.42, 3., 5.11),
            Vec3::new(s * 2.47, 4.43, 5.11),
            0.13,
            GOLD,
        );
    }
    k.block([0., 6.95, 5.13], [0.15, 1.82, 0.17], GOLD);
    k.block([0., 7.2, 5.13], [1.01, 0.14, 0.17], GOLD);
    // Open belfry above the entrance, with a bronze bell and cross.
    k.block([0., 9.2, 3.6], [2.44, 3., 2.34], STONE);
    for x in [-1., 1.] {
        for z in [2.6, 4.6] {
            k.block([x, 11.72, z], [0.27, 2.22, 0.27], WOOD);
        }
    }
    k.block([0., 12.86, 3.6], [2.67, 0.34, 2.67], WOOD);
    k.add(
        Cone::new(1.9, 4.4).mesh().resolution(4).build(),
        [0., 15.1, 3.6],
        Quat::from_rotation_y(std::f32::consts::FRAC_PI_4),
        0x396580,
    );
    for (y, r, h) in [
        (12.5, 0.08, 0.63),
        (11.91, 0.42, 0.69),
        (11.5, 0.61, 0.19),
        (11.28, 0.14, 0.31),
        (17.7, 0.07, 1.5),
    ] {
        k.add(
            Cylinder::new(r, h).mesh().resolution(10).build(),
            [0., y, 3.6],
            Quat::IDENTITY,
            GOLD,
        );
    }
    k.block([0., 18., 3.6], [1.12, 0.1, 0.12], GOLD);
}
const LIGHT: u32 = 0xffce74;

#[cfg(test)]
mod tests {
    use super::*;

    fn travel(w: &ValleyWorld, mut p: Vec3, dx: f32, dz: f32) -> Vec3 {
        let delta = Vec3::new(dx, 0., dz);
        let n = (delta.length() / 0.14).ceil() as usize;
        for _ in 0..n {
            [p.x, p.z] = walk(w, p, delta / n as f32, &[]);
            p.y = ground(w, p);
        }
        p
    }

    #[test]
    fn enter_climb_explore_descend_and_exit() {
        let w = ValleyWorld::generate(ValleyWorld::DEFAULT_SEED);
        let start = Vec3::new(-11.5, 6.2, 98.);
        let lobby = travel(&w, start, 0., -3.);
        let foot = travel(&w, lobby, -3.6, 0.);
        assert!(foot.x < -15.);
        let landing = travel(&w, foot, 0., -6.);
        assert!((landing.y - 9.8).abs() < 0.01);
        let hall = travel(&w, landing, 2., 0.);
        let front = travel(&w, hall, 0., 6.);
        assert!(front.z > 94.8 && front.y > 9.7);
        let window = travel(&w, front, 1.6, 0.);
        assert!(travel(&w, window, 0., 3.).z < 96.);
        let landing = travel(&w, travel(&w, front, 0., -6.), -2., 0.);
        let foot = travel(&w, landing, 0., 6.);
        let end = travel(&w, travel(&w, foot, 3.6, 0.), 0., 3.);
        assert!(end.distance(start) < 0.03, "{end:?}");
    }

    #[test]
    fn upstairs_and_outside_do_not_hear_the_bar() {
        let w = ValleyWorld::generate(ValleyWorld::DEFAULT_SEED);
        let bar = Vec3::new(-10.4, 6.2, 88.95);
        assert_eq!(room(&w, bar), Some((CottageStyle::Inn, false)));
        assert_ne!(room(&w, bar), room(&w, bar + Vec3::Y * STOREY));
        assert_eq!(room(&w, bar + Vec3::Z * 9.), None);
    }

    #[test]
    fn church_aisle_reaches_altar_and_returns_to_square() {
        let w = ValleyWorld::generate(ValleyWorld::DEFAULT_SEED);
        let start = Vec3::new(8., 6.2, 103.5);
        let altar = travel(&w, start, 14., 0.);
        assert!((17.5..18.).contains(&altar.x), "{altar:?}");
        assert!(travel(&w, altar, -10., 0.).x < 9.);
    }
}

// A small painted figure leaning on the counter. Her position matches
// the conversation anchor in village.rs.
fn innkeeper(k: &mut Kit) {
    let x = 1.1;
    let z = -3.05;
    k.block([x, 0.94, z], [0.72, 1.75, 0.49], TEAL);
    k.block([x, 1.38, z + 0.25], [0.53, 0.76, 0.07], PALE);
    k.block([x, 1.87, z], [0.64, 0.23, 0.49], WINE);
    k.block([x, 2.13, z], [0.56, 0.55, 0.52], 0xda8956);
    k.block([x, 2.41, z], [0.66, 0.22, 0.65], 0x66393b);
    k.block([x, 2.57, z - 0.16], [0.4, 0.27, 0.4], 0x863f2b);
    k.block([x, 2.19, z + 0.277], [0.59, 0.055, 0.05], GOLD);
    for s in [-1., 1.] {
        k.block([x + s * 0.29, 2.15, z - 0.06], [0.13, 0.51, 0.51], 0x66393b);
        k.block([x + s * 0.13, 2.15, z + 0.279], [0.075, 0.095, 0.044], DARK);
        k.block([x + s * 0.29, 1.95, z + 0.09], [0.07, 0.14, 0.08], GOLD);
        beam(
            k,
            Vec3::new(x + s * 0.37, 1.73, z),
            Vec3::new(x + s * 0.46, 1.47, -2.42),
            0.23,
            PALE,
        );
        k.block([x + s * 0.46, 1.48, -2.3], [0.22, 0.17, 0.24], 0xda8956);
    }
    k.block([x, 2.01, z + 0.268], [0.13, 0.035, 0.032], WINE);
}

fn doorstep(k: &mut Kit, w: f32, d: f32, inn: bool) {
    let rows = if inn { 3 } else { 6 };
    for row in 0..rows {
        for j in -1..=1 {
            k.block(
                [j as f32 * 0.74, 0.037, d + 0.24 + row as f32 * 0.49],
                [0.72, 0.104, 0.47],
                [0xa59681, 0x897c76, 0x998c85][((j + row + 1) % 3) as usize],
            );
        }
    }
    for side in [-1., 1.] {
        for i in 0..22 {
            let t = i as f32 / 22.;
            let phase = i as f32 * 2.4;
            let x = side * (1.52 + (w - 1.69) * t);
            let z = d + 0.59 + 0.25 * phase.sin();
            let y = 0.27 + 0.13 * (phase * 0.7).cos();
            let leaf = [0x355441, 0x568046, 0x839345][i % 3];
            k.add(
                Cuboid::new(0.24, 0.56, 0.22).into(),
                [x, y, z],
                Quat::from_rotation_z(0.63 * phase.cos()),
                leaf,
            );
            if i % 3 != 0 {
                k.block(
                    [x, y + 0.26, z],
                    [0.15, 0.16, 0.15],
                    if inn {
                        0xffb454
                    } else {
                        [0xac96e5, 0xeedcad, 0xd16a85, 0xffd388][i % 4]
                    },
                );
            }
        }
    }
}
