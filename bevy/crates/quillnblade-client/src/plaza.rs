//! Oakhaven's painted ground. One CPU-painted texture at the traveler's
//! 8 pixels per world unit covers the square, so cobbles, wear, damp, moss
//! and lamplight read at the same texel scale as the characters in both scopes.
//!
//! Everything is derived from the world seed and the placed structures, so a
//! path worn to a door moves with the door.
use bevy::asset::RenderAssetUsages;
use bevy::image::{ImageSampler, ImageSamplerDescriptor};
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use quillnblade_core::rng::{fbm_2d, value_noise_2d};
use quillnblade_core::{CottagePlacement, TownPropKind, ValleyWorld};

/// Texels per world unit, matching the traveler sprite.
const PPU: f32 = 8.;
const X0: f32 = -27.;
const X1: f32 = 27.;
const Z0: f32 = 69.;
const Z1: f32 = 131.;

/// Painted lift above the terrain. Stays below the Quill-only ring at 0.08.
const LIFT: f32 = 0.03;

type Rgb = [f32; 3];

fn hex(c: u32) -> Rgb {
    [
        ((c >> 16) & 255) as f32 / 255.,
        ((c >> 8) & 255) as f32 / 255.,
        (c & 255) as f32 / 255.,
    ]
}
fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    let t = t.clamp(0., 1.);
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}
fn scale(a: Rgb, k: f32) -> Rgb {
    [a[0] * k, a[1] * k, a[2] * k]
}
fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0., 1.);
    t * t * (3. - 2. * t)
}
fn hash(ix: i32, iz: i32, salt: u32) -> f32 {
    let mut h = (ix as u32).wrapping_mul(0x8da6_b343)
        ^ (iz as u32).wrapping_mul(0xd816_3841)
        ^ salt.wrapping_mul(0xcb1a_b31f);
    h ^= h >> 13;
    h = h.wrapping_mul(0x5bd1_e995);
    h ^= h >> 15;
    (h & 0xffff) as f32 / 65535.
}
fn bayer(x: i32, y: i32) -> f32 {
    const M: [f32; 16] = [
        0., 8., 2., 10., 12., 4., 14., 6., 3., 11., 1., 9., 15., 7., 13., 5.,
    ];
    (M[((y & 3) * 4 + (x & 3)) as usize] + 0.5) / 16.
}
fn linear_to_srgb(c: f32) -> f32 {
    if c <= 0.003_130_8 {
        c * 12.92
    } else {
        1.055 * c.powf(1. / 2.4) - 0.055
    }
}

/// Linear terrain colour of the valley meadow, shared with `world_render` so
/// the square's edge matches the ground it fades into. `patch` is the seeded
/// two-unit tile noise and `road_d` the distance to the road.
pub fn meadow(patch: f32, road_d: f32) -> [f32; 3] {
    // Strokes grouped in olive, mid green and blue-green.
    let grass = if patch > 0.6 {
        [0.19, 0.30, 0.12]
    } else if patch > 0.42 {
        [0.14, 0.29, 0.16]
    } else {
        [0.09, 0.22, 0.19]
    };
    let forest_t = ((road_d - 20.0) / 36.0).clamp(0.0, 1.0) * 0.72;
    mix(grass, [0.12, 0.24, 0.16], forest_t)
}

/// How far the road at `z` has turned to the pale, sandy track of the crest
/// climb: none by the square, fully pale up the slope, so from the lookout the
/// road reads as a light line winding down to the roofs.
pub fn crest_pale(z: f32) -> f32 {
    smoothstep(
        ValleyWorld::TOWN_CENTER_Z + 26.,
        ValleyWorld::TOWN_CENTER_Z + 50.,
        z,
    )
}

/// Linear colour and blend weight of the packed-earth road, or `None` off it.
/// A lighter worn crown, darker verges, then grass. `pale` (see `crest_pale`)
/// lifts it toward a sandy track.
pub fn earth_road(road_d: f32, patch: f32, pale: f32) -> Option<([f32; 3], f32)> {
    if road_d > 5.4 {
        return None;
    }
    let crown = mix([0.295, 0.207, 0.129], [0.56, 0.47, 0.33], pale);
    let verge = mix([0.178, 0.122, 0.078], [0.25, 0.19, 0.12], pale);
    let mut col = mix(verge, crown, 1. - smoothstep(0.6, 3.2, road_d));
    col = scale(col, 0.95 + 0.1 * patch);
    Some((col, 1. - smoothstep(3.7, 5.3, road_d)))
}

/// Distance from `p` to segment `a`–`b`.
fn segment(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let ab = b - a;
    let t = ((p - a).dot(ab) / ab.length_squared()).clamp(0., 1.);
    p.distance(a + ab * t)
}

/// Signed distance outside a cottage footprint (negative inside), in world units.
fn footprint(p: Vec2, c: &CottagePlacement) -> f32 {
    let [hx, hz] = c.style.footprint_half_extents();
    let d = (Vec2::from_array(c.local_xz(p.x, p.y)).abs() - Vec2::new(hx, hz)) * c.scale;
    d.max(Vec2::ZERO).length() + d.x.max(d.y).min(0.)
}

/// Where people walk. Doors, the well, the road and the gate.
struct Wear {
    lanes: Vec<(Vec2, Vec2, f32)>,
}

impl Wear {
    fn new(world: &ValleyWorld) -> Self {
        let [tx, tz] = world.town_center;
        let well = Vec2::new(tx, tz - 1.);
        let mut lanes = Vec::new();
        for c in &world.cottages {
            if (c.z - tz).abs() > 22. || (c.x - tx).abs() > 22. {
                continue;
            }
            let [_, hz] = c.style.footprint_half_extents();
            let facing = Vec2::new(c.yaw.sin(), c.yaw.cos());
            let door = Vec2::new(c.x, c.z) + facing * (hz * c.scale + 0.55);
            // A short stoop, then a desire line bending toward the well.
            let step = door + facing * 1.6;
            lanes.push((door, step, 0.95));
            let target = well + (step - well).normalize() * 2.6;
            lanes.push((step, target, 0.75));
        }
        // Around the gate the road narrows to the arch.
        lanes.push((Vec2::new(tx, 84.), Vec2::new(tx - 1.2, 92.), 1.6));
        Self { lanes }
    }

    /// 1 on the centerline of a well-used route, falling to 0 at its shoulder.
    fn at(&self, p: Vec2, seed: u64) -> f32 {
        let road = ValleyWorld::road_distance(p.x, p.y, seed);
        let mut w = 1. - smoothstep(0.6, 3.1, road);
        for &(a, b, width) in &self.lanes {
            w = w.max(1. - smoothstep(width * 0.35, width, segment(p, a, b)));
        }
        w
    }
}

struct Painter<'a> {
    world: &'a ValleyWorld,
    seed: u64,
    wear: Wear,
    well: Vec2,
    ring: Vec2,
    lamps: Vec<Vec2>,
    pools: Vec<(Vec2, f32)>,
    shadows: Vec<(Vec2, Vec2)>,
    /// Terrain vertex colours under the painted area, `[row][column]`.
    vertices: Vec<Vec<Rgb>>,
}

/// Row spacing of the terrain mesh's town band, 139 rows from z = -76 to 150 (see `build_terrain_mesh`).
const ROW: f32 = (150. + 76.) / 139.;
fn row_of(z: f32) -> f32 {
    (z + 76.) / ROW
}

impl<'a> Painter<'a> {
    fn new(world: &'a ValleyWorld) -> Self {
        let [tx, tz] = world.town_center;
        let mut lamps = Vec::new();
        let mut shadows = Vec::new();
        for p in &world.town_props {
            let at = Vec2::new(p.x, p.z);
            match p.kind {
                TownPropKind::LanternPost => {
                    lamps.push(at + Vec2::new(0.55, 0.));
                    shadows.push((at, Vec2::new(0.45, 0.3)));
                }
                TownPropKind::StoneWell => {
                    shadows.push((at, Vec2::splat(TownPropKind::WELL_BASIN_RADIUS + 0.45)))
                }
                kind => {
                    if let Some(h) = kind.dressing_half_extents() {
                        shadows.push((at, Vec2::from_array(h) + 0.12));
                    }
                }
            }
        }
        // Lit doorways spill warmth onto the stones in front of them.
        let mut pools = Vec::new();
        for c in &world.cottages {
            if !c.lit_windows || (c.z - tz).abs() > 24. {
                continue;
            }
            let [_, hz] = c.style.footprint_half_extents();
            let front =
                Vec2::new(c.x, c.z) + Vec2::new(c.yaw.sin(), c.yaw.cos()) * (hz * c.scale + 1.1);
            let strength = if c.is_public() { 1. } else { 0.5 };
            pools.push((front, strength));
        }
        let mut painter = Self {
            world,
            seed: world.seed,
            wear: Wear::new(world),
            well: Vec2::new(tx, tz - 1.),
            ring: Vec2::new(tx, tz - 1.),
            lamps,
            pools,
            shadows,
            vertices: Vec::new(),
        };
        let rows = row_of(Z0).floor() as i32..=row_of(Z1).floor() as i32 + 1;
        painter.vertices = rows
            .map(|k| {
                let z = -76. + k as f32 * ROW;
                (X0 as i32 - 1..=X1 as i32 + 1)
                    .map(|x| painter.terrain_vertex(x as f32, z))
                    .collect()
            })
            .collect();
        painter
    }

    /// Linear terrain colour at one vertex of the terrain grid.
    fn terrain_vertex(&self, x: f32, z: f32) -> Rgb {
        let tile = (Vec2::new(x, z) * 0.5).round() * 2.;
        let patch = fbm_2d(tile.x * 0.055, tile.y * 0.055, self.seed ^ 0x55AA_1234, 3);
        let road_d = ValleyWorld::road_distance(x, z, self.seed);
        let mut lin = meadow(patch, road_d);
        if let Some((road, w)) = earth_road(road_d, patch, crest_pale(z)) {
            lin = mix(lin, road, w);
        }
        lin
    }

    /// The terrain's own colour here, interpolated across the terrain mesh's
    /// vertex grid as the GPU does, so the dithered edge of the square vanishes.
    fn terrain(&self, p: Vec2) -> Rgb {
        let (fx, row) = (p.x.floor(), row_of(p.y));
        let (k, fz) = (row.floor(), row - row.floor());
        let r = (k - row_of(Z0).floor()) as usize;
        let c = (fx - (X0 - 1.)) as usize;
        let v = |r: usize, c: usize| self.vertices[r][c];
        let t = p.x - fx;
        let lin = mix(
            mix(v(r, c), v(r, c + 1), t),
            mix(v(r + 1, c), v(r + 1, c + 1), t),
            fz,
        );
        // The terrain detail texture averages ~0.86 in linear light.
        lin.map(|c| linear_to_srgb(c * 0.86))
    }

    /// How much of the square is paved here: 1 inside, 0 in the meadow.
    fn paved(&self, p: Vec2) -> f32 {
        let [tx, tz] = self.world.town_center;
        let edge_noise = (fbm_2d(p.x * 0.21, p.y * 0.21, self.seed ^ 0x0C0B_B1E5, 3) - 0.5) * 3.4;
        let disc = 13.2 + edge_noise - (p - Vec2::new(tx, tz)).length();
        // The road is cobbled through the town and its gate, then turns to earth.
        let in_town = 1. - smoothstep(16., 23., (p - Vec2::new(tx, tz)).length());
        let road = 3.3 + edge_noise * 0.4
            - ValleyWorld::road_distance(p.x, p.y, self.seed)
            - (1. - in_town) * 7.;
        let paved = disc.max(road);
        smoothstep(-2.0, 1.0, paved)
    }

    fn texel(&self, px: i32, py: i32) -> ([u8; 4], bool) {
        let p = Vec2::new(X0 + (px as f32 + 0.5) / PPU, Z0 + (py as f32 + 0.5) / PPU);
        let seed = self.seed;
        let wear = self.wear.at(p, seed);
        let paved = self.paved(p);
        let grass = self.terrain(p);

        // --- Base layers: meadow, packed earth, cobbles. ---
        let dirt_n = fbm_2d(p.x * 0.9, p.y * 0.9, seed ^ 0xD127, 2);
        let mut dirt = mix(hex(0x6a5848), hex(0x786451), dirt_n);
        if hash(px, py, 7) > 0.94 {
            dirt = hex(0x8a7865);
        } else if hash(px, py, 8) > 0.96 {
            dirt = hex(0x54463b);
        }

        // Beyond the town the road is the valley's packed earth, not the square's dirt band.
        let [tx, tz] = self.world.town_center;
        let outside = smoothstep(15., 21., (p - Vec2::new(tx, tz)).length());
        let on_road = 1. - smoothstep(3.2, 5., ValleyWorld::road_distance(p.x, p.y, seed));
        dirt = mix(dirt, self.terrain(p), outside * on_road);

        let cobble = self.cobble(px, py, p, wear, paved);
        let lost = cobble.is_none();
        let (stone, is_mortar) = cobble.unwrap_or((dirt, false));
        let mut col = stone;

        // Grass reclaims the outside, with tufts pushing into the dirt band.
        let meadow_w = 1. - smoothstep(0.0, 0.42, paved + 0.25 * wear);
        let tuft = hash(px / 2, py / 2, 11);
        let into_grass = meadow_w > 0.55 || (meadow_w > 0.2 && tuft > 0.72 - meadow_w * 0.4);
        if into_grass {
            col = grass;
            // Short tufts in a lighter green, never on the worn line.
            if hash(px, py, 12) > 0.9 && wear < 0.3 {
                col = mix(grass, hex(0x6f9a63), 0.55);
            }
        } else if is_mortar && !lost && paved < 0.8 && hash(px, py, 13) > 0.55 {
            // Weeds in the cracks near the edge.
            col = hex(0x3e5f3c);
        }

        // --- Damp around the well: dark, cool, one glint of teal. ---
        let well_d = p.distance(self.well);
        let damp = 1.
            - smoothstep(
                1.4,
                3.3 + 0.6 * value_noise_2d(p.x * 3., p.y * 3., seed),
                well_d,
            );
        if damp > 0. && !into_grass {
            col = mix(col, scale(mix(col, hex(0x2f3c4a), 0.5), 0.86), damp * 0.6);
            // A few wet glints on the stones nearest the basin.
            if well_d < 2.2 && hash(px, py, 21) > 0.985 {
                col = hex(0x7fa6a1);
            }
        }

        // --- Moss and soot along foundations; painted contact shade under walls. ---
        let mut shade: f32 = 0.;
        for c in &self.world.cottages {
            if (c.z - p.y).abs() > 12. || (c.x - p.x).abs() > 12. {
                continue;
            }
            let d = footprint(p, c);
            if d < 1.2 {
                let moss =
                    (1. - smoothstep(0.1, 1.1, d)) * fbm_2d(p.x * 2.3, p.y * 2.3, seed ^ 0x305, 2);
                if moss > 0.38 && !into_grass {
                    col = mix(col, hex(0x3b4d36), 0.65);
                }
                // Light comes from the north-west: deeper shade east and south of walls.
                let [hx, hz] = c.style.footprint_half_extents();
                let local = p - Vec2::new(c.x, c.z);
                let east = smoothstep(0., 0.5, local.x / (hx * c.scale) - 0.6);
                let south = smoothstep(0., 0.5, local.y / (hz * c.scale) - 0.6);
                let reach = 0.55 + 0.6 * east.max(south);
                shade = shade.max(1. - smoothstep(0., reach, d));
            }
        }
        for &(at, half) in &self.shadows {
            let q = (p - at - Vec2::new(0.18, 0.22)) / half;
            let d = q.length();
            shade = shade.max((1. - smoothstep(0.7, 1.0, d)) * 0.5);
        }
        if shade > 0. {
            // Two painted steps, not a gradient.
            let step = if shade > 0.62 {
                0.58
            } else if shade > 0.25 {
                0.78
            } else {
                1.
            };
            col = mix(scale(col, step), hex(0x2b2838), (1. - step) * 0.35);
        }

        // --- Lamplight: banded warm pools under lanterns and before lit doors. ---
        let mut warm: f32 = 0.;
        for &l in &self.lamps {
            warm = warm.max(1. - smoothstep(0.8, 3.6, p.distance(l)));
        }
        for &(at, k) in &self.pools {
            let d = ((p - at) * Vec2::new(0.62, 1.0)).length();
            warm = warm.max((1. - smoothstep(0.4, 2.6, d)) * k);
        }
        if warm > 0.05 {
            let band = if warm > 0.66 {
                0.2
            } else if warm > 0.33 {
                0.12
            } else if warm + bayer(px, py) * 0.25 > 0.3 {
                0.06
            } else {
                0.
            };
            col = mix(col, mix(col, hex(0xf4ca60), 0.55), band * 2.);
            col = [
                col[0] * (1. + band * 0.45),
                col[1] * (1. + band * 0.25),
                col[2],
            ];
        }

        // --- Fallen leaves under the border pines and along fences. ---
        let leafy = fbm_2d(p.x * 0.5, p.y * 0.5, seed ^ 0x1EAF, 2);
        if leafy > 0.62 && wear < 0.4 && hash(px, py, 31) > 0.965 {
            col = if hash(px, py, 32) > 0.5 {
                hex(0x9a6a35)
            } else {
                hex(0x7b4a2c)
            };
        }

        // Dithered fade into the terrain beyond the painted square.
        let far = (p - Vec2::new(tx, tz)) / Vec2::new(X1 - 2.5, (Z1 - Z0) * 0.5 - 2.5);
        let fade = 1. - smoothstep(0.78, 1.0, far.length().max(far.x.abs().max(far.y.abs())));
        // Converge on the terrain's colour before the dither, so the seam disappears.
        let col = mix(self.terrain(p), col, smoothstep(0.0, 0.6, fade));
        let visible = fade > bayer(px, py) * 0.5;
        let c = col.map(|v| (v.clamp(0., 1.) * 255.).round() as u8);
        ([c[0], c[1], c[2], 255], visible)
    }

    /// Running-bond cobbles: three-texel courses of stones 3–6 texels long.
    /// Values stay close so a traveler's boots read against them; wear warms
    /// and flattens the stones and fills the joints with sand. Returns `None`
    /// where the paving has been lost to the earth at its ragged edge.
    fn cobble(&self, px: i32, py: i32, p: Vec2, wear: f32, paved: f32) -> Option<(Rgb, bool)> {
        let row = py.div_euclid(4);
        let in_row = py.rem_euclid(4);
        let offset = (hash(row, 0, 41) * 6.) as i32;
        let mut x = -offset - 64;
        let mut index = 0;
        let mut start = x;
        while x <= px {
            start = x;
            let len = 3 + (hash(row, index, 42) * 3.99) as i32;
            x += len + 1;
            index += 1;
        }
        let end = x - 1;
        let id = index;
        // Whole stones go missing toward the edge, leaving loose cobbles in the dirt.
        let keep = paved * 1.35 - 0.2 + (hash(row, id, 45) - 0.5) * 0.55;
        if keep < 0.5 {
            return None;
        }
        let mortar = in_row == 3 || px == end;
        let ring_calm = 1. - smoothstep(0.3, 1.1, (p.distance(self.ring) - 5.3).abs());
        let v = hash(row, id, 43);
        let mut stone = if v < 0.35 {
            hex(0x766a67)
        } else if v < 0.7 {
            hex(0x7e716c)
        } else if v < 0.94 {
            hex(0x867872)
        } else {
            hex(0x8c7a69)
        };
        if hash(row, id, 44) > 0.95 && wear < 0.3 {
            stone = hex(0x6f7365);
        }
        stone = mix(stone, hex(0x9c876b), wear * 0.62);
        stone = mix(stone, hex(0x7b6f6b), ring_calm * 0.5);
        if mortar {
            let m = mix(scale(stone, 0.8), hex(0x8b7557), wear * 0.7);
            return Some((m, true));
        }
        let lift = 0.06 * (1. - wear * 0.6) * (1. - ring_calm * 0.6);
        if in_row == 0 && px > start && px < end - 1 {
            stone = scale(stone, 1. + lift);
        }
        Some((stone, false))
    }
}

pub fn spawn(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    images: &mut Assets<Image>,
    materials: &mut Assets<StandardMaterial>,
    world: &ValleyWorld,
) {
    let w = ((X1 - X0) * PPU) as usize;
    let h = ((Z1 - Z0) * PPU) as usize;
    let painter = Painter::new(world);
    let mut data = vec![0u8; w * h * 4];
    for py in 0..h {
        for px in 0..w {
            let (c, visible) = painter.texel(px as i32, py as i32);
            let i = (py * w + px) * 4;
            data[i..i + 3].copy_from_slice(&c[..3]);
            data[i + 3] = if visible { 255 } else { 0 };
        }
    }
    let mut image = Image::new(
        Extent3d {
            width: w as u32,
            height: h as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor::nearest());

    // A one-unit grid that rides the terrain, so the paint follows the terrace's edge.
    let (nx, nz) = ((X1 - X0) as usize + 1, (Z1 - Z0) as usize + 1);
    let mut positions = Vec::with_capacity(nx * nz);
    let mut normals = Vec::with_capacity(nx * nz);
    let mut uvs = Vec::with_capacity(nx * nz);
    for iz in 0..nz {
        for ix in 0..nx {
            let (x, z) = (X0 + ix as f32, Z0 + iz as f32);
            let y = ValleyWorld::terrain_height(x, z, world.seed);
            let e = 0.6;
            let n = Vec3::new(
                ValleyWorld::terrain_height(x - e, z, world.seed)
                    - ValleyWorld::terrain_height(x + e, z, world.seed),
                2. * e,
                ValleyWorld::terrain_height(x, z - e, world.seed)
                    - ValleyWorld::terrain_height(x, z + e, world.seed),
            )
            .normalize();
            positions.push([x, y + LIFT, z]);
            normals.push(n.to_array());
            uvs.push([(x - X0) / (X1 - X0), (z - Z0) / (Z1 - Z0)]);
        }
    }
    let mut indices = Vec::with_capacity((nx - 1) * (nz - 1) * 6);
    for iz in 0..nz - 1 {
        for ix in 0..nx - 1 {
            let i0 = (iz * nx + ix) as u32;
            let (i1, i2) = (i0 + 1, i0 + nx as u32);
            indices.extend([i0, i2, i1, i1, i2, i2 + 1]);
        }
    }
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));

    commands.spawn((
        Mesh3d(meshes.add(mesh)),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color_texture: Some(images.add(image)),
            perceptual_roughness: 0.97,
            alpha_mode: AlphaMode::Mask(0.5),
            depth_bias: 2.,
            ..default()
        })),
        bevy::light::NotShadowCaster,
    ));
}
