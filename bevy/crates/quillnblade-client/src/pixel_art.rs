use bevy::asset::RenderAssetUsages;
use bevy::image::{ImageAddressMode, ImageSampler, ImageSamplerDescriptor};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

/// Shared nearest-neighbor 16-bit pixel-art textures & materials used seamlessly across
/// BOTH 2D Quill View (flat pixel facades) and 3D Blade View (unfolded 3D architecture),
/// plus the 12-frame side-profile hooded traveler sprite.
#[derive(Resource)]
pub struct PixelArtAssets {
    /// 12-frame side-profile hooded traveler sprites (five idle, seven walking), facing East (+X).
    pub companion_frames: [Handle<StandardMaterial>; 12],
    pub hero_frames: [Handle<StandardMaterial>; 12],
    /// Lit PBR pixel-art architectural materials shared identically by 2D & 3D!
    pub cottage_front_lit: Handle<StandardMaterial>,
    pub cottage_front_dark: Handle<StandardMaterial>,
    pub cottage_side_lit: Handle<StandardMaterial>,
    pub cottage_side_dark: Handle<StandardMaterial>,
    pub gable_plaster: Handle<StandardMaterial>,
    pub tavern_lower: Handle<StandardMaterial>,
    pub tavern_upper: Handle<StandardMaterial>,
    pub roof_clay: Handle<StandardMaterial>,
    pub roof_slate: Handle<StandardMaterial>,
    pub roof_tavern: Handle<StandardMaterial>,
    pub stone_masonry: Handle<StandardMaterial>,
    pub dark_timber: Handle<StandardMaterial>,
    pub fence_wood: Handle<StandardMaterial>,
    pub pine_card_dark: Handle<StandardMaterial>,
    pub pine_card_moss: Handle<StandardMaterial>,
    pub well_water: Handle<StandardMaterial>,
    pub lantern_glow: Handle<StandardMaterial>,
    pub iron_dark: Handle<StandardMaterial>,
    pub boulder_stone: Handle<StandardMaterial>,
    pub terrain_tiles: Handle<StandardMaterial>,
    pub hero_shadow: Handle<StandardMaterial>,
}

struct PixelCanvas {
    w: usize,
    h: usize,
    data: Vec<u8>,
}

impl PixelCanvas {
    fn new(w: usize, h: usize) -> Self {
        Self {
            w,
            h,
            data: vec![0; w * h * 4],
        }
    }

    fn filled(w: usize, h: usize, col: [u8; 4]) -> Self {
        let mut c = Self::new(w, h);
        c.rect(0, 0, w as i32, h as i32, col);
        c
    }

    fn set(&mut self, x: i32, y: i32, col: [u8; 4]) {
        if x < 0 || y < 0 || x >= self.w as i32 || y >= self.h as i32 {
            return;
        }
        let i = ((y as usize) * self.w + (x as usize)) * 4;
        self.data[i..i + 4].copy_from_slice(&col);
    }

    fn rect(&mut self, x0: i32, y0: i32, w: i32, h: i32, col: [u8; 4]) {
        for y in y0..(y0 + h) {
            for x in x0..(x0 + w) {
                self.set(x, y, col);
            }
        }
    }

    fn outline(&mut self, outline_col: [u8; 4]) {
        let w = self.w;
        let h = self.h;
        let copy = self.data.clone();
        let is_solid = |x: i32, y: i32| -> bool {
            if x < 0 || y < 0 || x >= w as i32 || y >= h as i32 {
                return false;
            }
            copy[((y as usize) * w + (x as usize)) * 4 + 3] >= 200
        };

        for y in 0..h as i32 {
            for x in 0..w as i32 {
                if !is_solid(x, y)
                    && (is_solid(x - 1, y)
                        || is_solid(x + 1, y)
                        || is_solid(x, y - 1)
                        || is_solid(x, y + 1))
                {
                    self.set(x, y, outline_col);
                }
            }
        }
    }

    fn into_image(self, repeat: bool) -> Image {
        let mut img = Image::new(
            Extent3d {
                width: self.w as u32,
                height: self.h as u32,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            self.data,
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::default(),
        );
        let mut desc = ImageSamplerDescriptor::nearest();
        if repeat {
            desc.address_mode_u = ImageAddressMode::Repeat;
            desc.address_mode_v = ImageAddressMode::Repeat;
        }
        img.sampler = ImageSampler::Descriptor(desc);
        img
    }
}

const INK: [u8; 4] = [22, 18, 30, 255];
pub const TEAL: [u8; 4] = [47, 161, 157, 255];
pub const OCHRE: [u8; 4] = [208, 152, 54, 255];
pub const TUNIC: [u8; 4] = [46, 54, 72, 255];

fn make_lit_pixel_material(
    color_canvas: PixelCanvas,
    emissive_canvas: Option<PixelCanvas>,
    repeat: bool,
    roughness: f32,
    images: &mut Assets<Image>,
    materials: &mut Assets<StandardMaterial>,
) -> Handle<StandardMaterial> {
    let base_tex = images.add(color_canvas.into_image(repeat));
    let (emissive_tex, emissive_col) = if let Some(em) = emissive_canvas {
        (
            Some(images.add(em.into_image(repeat))),
            LinearRgba::new(2.8, 1.85, 0.65, 1.0),
        )
    } else {
        (None, LinearRgba::BLACK)
    };
    materials.add(StandardMaterial {
        base_color: Color::WHITE,
        base_color_texture: Some(base_tex),
        emissive: emissive_col,
        emissive_texture: emissive_tex,
        perceptual_roughness: roughness,
        metallic: 0.0,
        ..default()
    })
}

fn make_cutout_pixel_material(
    canvas: PixelCanvas,
    unlit: bool,
    images: &mut Assets<Image>,
    materials: &mut Assets<StandardMaterial>,
) -> Handle<StandardMaterial> {
    let tex = images.add(canvas.into_image(false));
    materials.add(StandardMaterial {
        base_color: Color::WHITE,
        base_color_texture: Some(tex),
        unlit,
        perceptual_roughness: 0.92,
        alpha_mode: AlphaMode::Mask(0.45),
        cull_mode: None,
        ..default()
    })
}

pub fn build_pixel_art_assets(
    images: &mut Assets<Image>,
    materials: &mut Assets<StandardMaterial>,
) -> PixelArtAssets {
    // 12-frame side-profile hooded traveler (facing East / +X; flips cleanly left when walking West)
    let hero_frames = std::array::from_fn(|i| {
        make_cutout_pixel_material(draw_side_hero(i), true, images, materials)
    });

    let (cf_lit_col, cf_lit_em) = draw_cottage_front_wall(true);
    let (cf_dark_col, _) = draw_cottage_front_wall(false);
    let (cs_lit_col, cs_lit_em) = draw_cottage_side_wall(true);
    let (cs_dark_col, _) = draw_cottage_side_wall(false);
    let (gable_col, gable_em) = draw_gable_wall();
    let (tav_lo_col, tav_lo_em) = draw_tavern_lower_wall();
    let (tav_hi_col, tav_hi_em) = draw_tavern_upper_wall();

    PixelArtAssets {
        hero_frames,
        companion_frames: std::array::from_fn(|i| {
            let mut canvas = draw_side_hero(i);
            canvas.rect(5, 9, 4, 2, TEAL);
            canvas.rect(4, 11, 2, 3, TEAL);
            make_cutout_pixel_material(canvas, true, images, materials)
        }),
        cottage_front_lit: make_lit_pixel_material(
            cf_lit_col,
            Some(cf_lit_em),
            false,
            0.90,
            images,
            materials,
        ),
        cottage_front_dark: make_lit_pixel_material(
            cf_dark_col,
            None,
            false,
            0.92,
            images,
            materials,
        ),
        cottage_side_lit: make_lit_pixel_material(
            cs_lit_col,
            Some(cs_lit_em),
            false,
            0.90,
            images,
            materials,
        ),
        cottage_side_dark: make_lit_pixel_material(
            cs_dark_col,
            None,
            false,
            0.92,
            images,
            materials,
        ),
        gable_plaster: make_lit_pixel_material(
            gable_col,
            Some(gable_em),
            false,
            0.92,
            images,
            materials,
        ),
        tavern_lower: make_lit_pixel_material(
            tav_lo_col,
            Some(tav_lo_em),
            false,
            0.90,
            images,
            materials,
        ),
        tavern_upper: make_lit_pixel_material(
            tav_hi_col,
            Some(tav_hi_em),
            false,
            0.90,
            images,
            materials,
        ),
        roof_clay: make_lit_pixel_material(
            draw_shingle_roof([158, 70, 48, 255], [194, 96, 64, 255], [108, 42, 34, 255]),
            None,
            true,
            0.88,
            images,
            materials,
        ),
        roof_slate: make_lit_pixel_material(
            draw_shingle_roof([70, 82, 102, 255], [100, 114, 140, 255], [44, 52, 68, 255]),
            None,
            true,
            0.90,
            images,
            materials,
        ),
        roof_tavern: make_lit_pixel_material(
            draw_shingle_roof([126, 46, 50, 255], [168, 68, 64, 255], [80, 28, 34, 255]),
            None,
            true,
            0.88,
            images,
            materials,
        ),
        stone_masonry: make_lit_pixel_material(
            draw_stone_masonry(),
            None,
            true,
            0.95,
            images,
            materials,
        ),
        dark_timber: make_lit_pixel_material(
            draw_dark_timber(),
            None,
            true,
            0.93,
            images,
            materials,
        ),
        fence_wood: make_cutout_pixel_material(draw_fence_card(), false, images, materials),
        pine_card_dark: make_cutout_pixel_material(
            draw_pine_card([34, 68, 46, 255], [56, 104, 66, 255], [20, 40, 32, 255]),
            false,
            images,
            materials,
        ),
        pine_card_moss: make_cutout_pixel_material(
            draw_pine_card([44, 84, 48, 255], [76, 124, 68, 255], [24, 48, 32, 255]),
            false,
            images,
            materials,
        ),
        well_water: materials.add(StandardMaterial {
            base_color: Color::srgb(0.18, 0.36, 0.56),
            perceptual_roughness: 0.2,
            ..default()
        }),
        lantern_glow: materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.84, 0.42),
            emissive: LinearRgba::new(3.8, 2.2, 0.55, 1.0),
            unlit: true,
            ..default()
        }),
        iron_dark: materials.add(StandardMaterial {
            base_color: Color::srgb(0.18, 0.20, 0.24),
            metallic: 0.72,
            perceptual_roughness: 0.52,
            ..default()
        }),
        boulder_stone: make_lit_pixel_material(
            draw_mossy_boulder_tex(),
            None,
            true,
            0.96,
            images,
            materials,
        ),
        terrain_tiles: make_lit_pixel_material(
            draw_terrain_pixel_detail(),
            None,
            true,
            0.98,
            images,
            materials,
        ),
        hero_shadow: {
            let tex = images.add(draw_ground_shadow_oval().into_image(false));
            materials.add(StandardMaterial {
                base_color: Color::WHITE,
                base_color_texture: Some(tex),
                unlit: true,
                alpha_mode: AlphaMode::Blend,
                cull_mode: None,
                ..default()
            })
        },
    }
}

/// 18x22 crisp 16-bit SIDE-PROFILE dark-fantasy traveler (facing right/+X; flips left when moving West).
/// Hooded cloak trails behind, face shadowed in profile, broadsword angled at hip, natural side stride!
fn draw_side_hero(frame: usize) -> PixelCanvas {
    let mut c = PixelCanvas::new(18, 22);
    // Unity cadence, with a breathing hold and two alternating foot contacts.
    let bob = [0, 0, -1, -1, 0, 0, -1, -1, 0, 0, -1, 0][frame];
    let cloak_trail: i32 = [0, -1, -1, 0, 0, -1, -1, 0, 1, 1, 0, -1][frame];
    let cloak_dark = [148, 98, 34, 255];
    let cloak_mid = OCHRE;
    let cloak_hi = [244, 202, 96, 255];
    let hood_shadow = [46, 38, 44, 255];
    let face_profile = [228, 190, 150, 255];
    let tunic = TUNIC;
    let tunic_hi = [68, 78, 102, 255];
    let leather = [104, 62, 34, 255];
    let boot = [56, 36, 26, 255];
    let steel = [208, 220, 236, 255];
    let gold = [242, 202, 86, 255];

    // Trailing sword scabbard & steel blade extending diagonally behind left hip
    c.set(2, 16 + bob, steel);
    c.set(3, 15 + bob, steel);
    c.set(4, 14 + bob, steel);
    c.set(5, 13 + bob, steel);
    c.rect(5, 12 + bob, 2, 2, leather);

    // Side-profile striding boots (back leg + front leg)
    let (back, front, lift): (i32, i32, i32) = if frame < 5 {
        (7, 9, 0)
    } else {
        [
            (5, 11, 0),
            (6, 10, 1),
            (8, 9, 1),
            (10, 6, 0),
            (11, 5, 0),
            (9, 7, -1),
            (7, 9, -1),
        ][frame - 5]
    };
    c.rect(back, 16 + bob, 2, 4 - bob - lift.max(0), boot);
    c.rect(front, 16 + bob, 3, 4 - bob + lift.min(0), leather);
    // Torso tunic in side profile (chest facing right)
    c.rect(7, 10 + bob, 5, 7, tunic);
    c.rect(10, 10 + bob, 2, 5, tunic_hi);
    // Leather belt + brass buckle on front hip
    c.rect(7, 14 + bob, 5, 1, leather);
    c.set(11, 14 + bob, gold);

    // Flowing dark-fantasy hooded cloak billowing behind back (-X)
    c.rect(4, 9 + bob, 5, 7, cloak_mid);
    c.rect(3, 11 + bob, 2, 6 + cloak_trail.min(0), cloak_dark);
    if cloak_trail < 0 {
        c.rect(2, 13 + bob, 2, 3, cloak_dark);
    }
    c.rect(5, 8 + bob, 5, 2, cloak_hi); // Lit shoulder mantle

    // Forward arm holding a small sword pommel / satchel strap
    c.rect(11, 11 + bob, 2, 3, cloak_mid);
    c.set(13, 13 + bob, face_profile);
    // Forward hilt glint
    c.set(13, 12 + bob, gold);
    c.set(14, 11 + bob, steel);
    c.set(15, 10 + bob, steel);

    // Side-profile pointed hood pulled forward over brow!
    c.rect(6, 3 + bob, 6, 6, cloak_mid);
    c.rect(7, 2 + bob, 5, 2, cloak_hi); // Top hood ridge
    c.rect(4, 4 + bob, 2, 4, cloak_dark); // Pointed hood tail behind head
    c.set(3, 5 + bob, cloak_dark);
    // Deep shadow under hood brim + tiny side-profile nose/chin peeking out right
    c.rect(10, 5 + bob, 2, 4, hood_shadow);
    c.rect(11, 6 + bob, 2, 2, face_profile);
    if frame != 4 {
        c.set(11, 6 + bob, INK);
    } // Subtle profile eye under hood brim

    c.outline(INK);

    c
}

/// 32x20 half-timbered plaster front wall with stone plinth, arched oak door, and leaded windows.
fn draw_cottage_front_wall(lit: bool) -> (PixelCanvas, PixelCanvas) {
    let mut c = PixelCanvas::filled(32, 20, [212, 198, 168, 255]);
    let mut em = PixelCanvas::filled(32, 20, [0, 0, 0, 255]);

    let wall_shade = [176, 160, 134, 255];
    let stone = [106, 110, 120, 255];
    let stone_hi = [138, 142, 150, 255];
    let stone_dark = [72, 76, 86, 255];
    let timber = [72, 48, 32, 255];
    let timber_hi = [98, 66, 44, 255];
    let door = [96, 62, 38, 255];
    let door_dark = [64, 40, 24, 255];
    let win_col = if lit {
        [252, 212, 96, 255]
    } else {
        [48, 54, 72, 255]
    };
    let win_hi = if lit {
        [255, 244, 184, 255]
    } else {
        [74, 82, 104, 255]
    };

    // Subtle plaster variation & under-eave shadow
    c.rect(0, 0, 32, 2, wall_shade);
    for y in 2..15 {
        for x in 0..32 {
            if (x * 7 + y * 13) % 11 == 0 {
                c.set(x, y, [198, 184, 154, 255]);
            }
        }
    }

    // Stone plinth foundation along bottom
    c.rect(0, 15, 32, 5, stone);
    for y in (15..20).step_by(2) {
        c.rect(0, y, 32, 1, stone_dark);
    }
    for x in (0..32).step_by(5) {
        c.set(x, 16, stone_hi);
        c.set(x + 2, 18, stone_hi);
    }

    // Half-timbering frame (corner posts, cross-beam, diagonal braces)
    c.rect(0, 0, 2, 20, timber);
    c.rect(30, 0, 2, 20, timber);
    c.rect(0, 0, 32, 1, timber);
    c.rect(0, 8, 32, 2, timber);
    c.rect(0, 8, 32, 1, timber_hi);
    c.rect(11, 0, 2, 19, timber);
    c.rect(19, 0, 2, 19, timber);

    // Arched oak front door centered between x=13..19
    c.rect(13, 9, 6, 11, door);
    c.rect(14, 8, 4, 1, door);
    c.rect(15, 9, 1, 11, door_dark);
    c.rect(17, 9, 1, 11, door_dark);
    c.set(17, 14, [242, 202, 86, 255]); // Brass handle

    // Left & right leaded cottage windows
    for &wx in &[4, 23] {
        c.rect(wx, 3, 5, 5, timber);
        c.rect(wx + 1, 4, 3, 3, win_col);
        c.set(wx + 1, 4, win_hi);
        c.set(wx + 2, 5, timber); // Leaded cross mullion
        if lit {
            em.rect(wx + 1, 4, 3, 3, [255, 224, 128, 255]);
            em.set(wx + 2, 5, [0, 0, 0, 255]);
        }
    }

    // Crisp 1px Stardew/Pokemon dark ink outline framing the building facade
    c.rect(0, 0, 32, 1, INK);
    c.rect(0, 19, 32, 1, INK);
    c.rect(0, 0, 1, 20, INK);
    c.rect(31, 0, 1, 20, INK);

    (c, em)
}

/// 32x20 half-timbered side wall matching the cottage front facade 1-to-1!
fn draw_cottage_side_wall(lit: bool) -> (PixelCanvas, PixelCanvas) {
    let mut c = PixelCanvas::filled(32, 20, [204, 190, 160, 255]);
    let mut em = PixelCanvas::filled(32, 20, [0, 0, 0, 255]);

    let stone = [102, 106, 116, 255];
    let stone_dark = [68, 72, 82, 255];
    let timber = [72, 48, 32, 255];
    let win_col = if lit {
        [252, 212, 96, 255]
    } else {
        [48, 54, 72, 255]
    };

    c.rect(0, 0, 32, 2, [172, 156, 130, 255]);
    c.rect(0, 15, 32, 5, stone);
    c.rect(0, 15, 32, 1, stone_dark);
    c.rect(0, 18, 32, 1, stone_dark);

    // Corner & center timber posts + horizontal beam
    c.rect(0, 0, 2, 20, timber);
    c.rect(30, 0, 2, 20, timber);
    c.rect(15, 0, 2, 16, timber);
    c.rect(0, 8, 32, 2, timber);

    // Side window
    c.rect(6, 3, 5, 5, timber);
    c.rect(7, 4, 3, 3, win_col);
    c.rect(21, 3, 5, 5, timber);
    c.rect(22, 4, 3, 3, win_col);
    if lit {
        em.rect(7, 4, 3, 3, [255, 224, 128, 255]);
        em.rect(22, 4, 3, 3, [255, 224, 128, 255]);
    }

    (c, em)
}

/// 32x16 triangular gable end-wall texture with dark timber frame & glowing attic window.
fn draw_gable_wall() -> (PixelCanvas, PixelCanvas) {
    let mut c = PixelCanvas::filled(32, 16, [212, 198, 168, 255]);
    let mut em = PixelCanvas::filled(32, 16, [0, 0, 0, 255]);
    let timber = [72, 48, 32, 255];

    c.rect(0, 14, 32, 2, timber);
    c.rect(15, 0, 2, 16, timber);
    // Warm glowing attic window
    c.rect(13, 7, 6, 5, timber);
    c.rect(14, 8, 4, 3, [252, 212, 96, 255]);
    c.set(15, 8, [255, 244, 184, 255]);
    em.rect(14, 8, 4, 3, [255, 224, 128, 255]);

    (c, em)
}

/// 40x20 lower stone-and-timber tavern story with double oak doors & warm leaded windows.
fn draw_tavern_lower_wall() -> (PixelCanvas, PixelCanvas) {
    let mut c = PixelCanvas::filled(40, 20, [186, 170, 144, 255]);
    let mut em = PixelCanvas::filled(40, 20, [0, 0, 0, 255]);
    let stone = [102, 106, 118, 255];
    let stone_dark = [68, 72, 82, 255];
    let timber = [68, 44, 30, 255];
    let door = [92, 56, 34, 255];
    let glow = [255, 212, 90, 255];

    c.rect(0, 12, 40, 8, stone);
    c.rect(0, 12, 40, 1, stone_dark);
    c.rect(0, 16, 40, 1, stone_dark);
    c.rect(0, 0, 40, 2, timber);
    c.rect(0, 0, 2, 20, timber);
    c.rect(38, 0, 2, 20, timber);

    // Double arched tavern door
    c.rect(15, 6, 10, 14, door);
    c.rect(19, 6, 2, 14, timber);
    c.set(18, 12, glow);
    c.set(21, 12, glow);

    // Twin warm glowing lower tavern windows
    for &wx in &[5, 29] {
        c.rect(wx, 4, 6, 6, timber);
        c.rect(wx + 1, 5, 4, 4, glow);
        c.rect(wx + 3, 5, 1, 4, timber);
        em.rect(wx + 1, 5, 4, 4, [255, 224, 128, 255]);
        em.rect(wx + 3, 5, 1, 4, [0, 0, 0, 255]);
    }

    (c, em)
}

/// 40x16 overhanging half-timbered upper tavern story with 3 glowing leaded windows.
fn draw_tavern_upper_wall() -> (PixelCanvas, PixelCanvas) {
    let mut c = PixelCanvas::filled(40, 16, [218, 202, 170, 255]);
    let mut em = PixelCanvas::filled(40, 16, [0, 0, 0, 255]);
    let timber = [68, 44, 30, 255];
    let glow = [255, 212, 90, 255];

    c.rect(0, 0, 40, 2, [176, 160, 132, 255]);
    c.rect(0, 14, 40, 2, timber);
    c.rect(0, 0, 2, 16, timber);
    c.rect(38, 0, 2, 16, timber);
    c.rect(13, 0, 2, 16, timber);
    c.rect(25, 0, 2, 16, timber);

    for &wx in &[4, 17, 30] {
        c.rect(wx, 4, 6, 6, timber);
        c.rect(wx + 1, 5, 4, 4, glow);
        c.set(wx + 1, 5, [255, 246, 192, 255]);
        em.rect(wx + 1, 5, 4, 4, [255, 224, 128, 255]);
    }

    (c, em)
}

/// 32x32 repeating 16-bit staggered shingle roof texture with crisp dark Stardew-style course lines.
fn draw_shingle_roof(mid: [u8; 4], hi: [u8; 4], dark: [u8; 4]) -> PixelCanvas {
    let mut c = PixelCanvas::filled(32, 32, mid);
    for row in 0..8 {
        let y0 = row * 4;
        let offset = (row % 2) * 4;
        // Bold crisp shadow seam under each shingle course
        c.rect(0, y0 + 3, 32, 1, dark);
        for col in 0..4 {
            let x0 = (col * 8 + offset) % 32;
            c.set(x0, y0, dark);
            c.set(x0, y0 + 1, dark);
            c.set(x0, y0 + 2, dark);
            // Warm pixel highlight along top edge of shingle
            c.set((x0 + 2) % 32, y0, hi);
            c.set((x0 + 3) % 32, y0, hi);
            c.set((x0 + 4) % 32, y0 + 1, hi);
        }
    }
    c
}

/// 32x32 repeating 16-bit weathered ashlar stone masonry texture.
fn draw_stone_masonry() -> PixelCanvas {
    let base = [112, 116, 126, 255];
    let hi = [148, 154, 164, 255];
    let dark = [66, 70, 82, 255];
    let mut c = PixelCanvas::filled(32, 32, base);

    for row in 0..8 {
        let y0 = row * 4;
        let shift = (row % 2) * 4;
        c.rect(0, y0 + 3, 32, 1, dark);
        for col in 0..4 {
            let x0 = (col * 8 + shift) % 32;
            c.rect(x0, y0, 1, 4, dark);
            c.rect((x0 + 1) % 32, y0, 3, 1, hi);
            if (row + col) % 3 == 0 {
                c.rect((x0 + 2) % 32, y0 + 1, 4, 2, [96, 100, 112, 255]);
            }
        }
    }
    c
}

/// 16x16 dark medieval oak wood planks with grain.
fn draw_dark_timber() -> PixelCanvas {
    let mut c = PixelCanvas::filled(16, 16, [84, 56, 36, 255]);
    for y in 0..16 {
        if y % 4 == 0 {
            c.rect(0, y, 16, 1, [54, 34, 22, 255]);
        } else if y % 4 == 1 {
            c.rect(0, y, 16, 1, [106, 72, 46, 255]);
        }
    }
    c
}

/// 24x12 transparent-cutout pixel fence card (used for both 2D and 3D!).
fn draw_fence_card() -> PixelCanvas {
    let mut c = PixelCanvas::new(24, 12);
    let wood = [118, 82, 52, 255];
    let hi = [152, 112, 72, 255];
    let dark = [76, 50, 32, 255];

    c.rect(1, 4, 22, 2, wood);
    c.rect(1, 8, 22, 2, dark);
    for &px in &[2, 8, 14, 20] {
        c.rect(px, 2, 2, 9, wood);
        c.set(px, 2, hi);
    }
    c.outline(INK);
    c
}

/// 24x32 layered 16-bit pine tree card texture — used on BOTH the flat 2D pine
/// AND the unfolded 3D crossed-card pine trees so the 2D->3D pine transition is 100% faithful!
fn draw_pine_card(mid: [u8; 4], hi: [u8; 4], dark: [u8; 4]) -> PixelCanvas {
    let mut c = PixelCanvas::new(24, 32);
    let trunk = [82, 54, 36, 255];
    let trunk_dark = [54, 34, 24, 255];

    c.rect(10, 24, 4, 7, trunk);
    c.rect(12, 24, 2, 7, trunk_dark);

    let tiers: &[(i32, i32, i32)] = &[(2, 6, 3), (7, 7, 6), (13, 7, 8), (19, 7, 10)];

    for &(start_y, height, max_half) in tiers {
        for r in 0..height {
            let y = start_y + r;
            let half = 1 + (max_half * (r + 1)) / height;
            for x in (12 - half)..=(12 + half) {
                let col = if r == height - 1 {
                    dark
                } else if x < 12 && (x + r) % 2 == 0 {
                    hi
                } else if x > 13 {
                    dark
                } else {
                    mid
                };
                c.set(x, y, col);
            }
        }
    }

    c.outline(INK);
    c
}

/// 16x16 mossy dark-fantasy rock texture for valley boulders.
fn draw_mossy_boulder_tex() -> PixelCanvas {
    let mut c = PixelCanvas::filled(16, 16, [106, 110, 120, 255]);
    c.rect(0, 0, 16, 4, [72, 114, 60, 255]);
    c.rect(2, 1, 6, 2, [96, 144, 74, 255]);
    for y in 4..16 {
        for x in 0..16 {
            if (x * 5 + y * 9) % 7 == 0 {
                c.set(x, y, [138, 142, 152, 255]);
            } else if (x * 3 + y * 11) % 6 == 0 {
                c.set(x, y, [72, 76, 86, 255]);
            }
        }
    }
    c
}

/// 32x32 repeating nearest-neighbor 16-bit Stardew/Pokemon ground tile texture (multiplies with biome colors)
/// with clean 16x16 paver/turf rhythm and subtle grass tufts & pebbles.
fn draw_terrain_pixel_detail() -> PixelCanvas {
    let mut c = PixelCanvas::filled(32, 32, [238, 238, 236, 255]);
    for y in 0..32 {
        for x in 0..32 {
            // Staggered half-course joints
            if (x + (y / 8 % 2) * 8) % 16 == 0 || y % 8 == 0 {
                c.set(x, y, [223, 224, 230, 255]);
                continue;
            }
            // Occasional staggered inner stone/grass pixel accents (clean, never noisy!)
            let tx = x % 16;
            let ty = y % 16;
            if (tx == 3 && ty == 4) || (tx == 11 && ty == 10) || (tx == 6 && ty == 13) {
                c.set(x, y, [252, 252, 246, 255]);
            } else if (tx == 4 && ty == 5) || (tx == 12 && ty == 11) || (tx == 7 && ty == 13) {
                c.set(x, y, [200, 204, 208, 255]);
            }
        }
    }
    c
}

/// Crisp soft pixel oval ground shadow pinned under the hero's boots during jumps.
fn draw_ground_shadow_oval() -> PixelCanvas {
    let mut c = PixelCanvas::new(16, 8);
    for y in 0..8 {
        for x in 0..16 {
            let dx = (x as f32 - 7.5) / 6.5;
            let dy = (y as f32 - 3.5) / 2.8;
            let d = dx * dx + dy * dy;
            if d <= 0.65 {
                c.set(x, y, [16, 14, 24, 155]);
            } else if d <= 1.0 {
                c.set(x, y, [16, 14, 24, 80]);
            }
        }
    }
    c
}

/// Feathered sprite shared by chimney wisps and lantern halos.
pub fn glow_mask() -> Image {
    let mut c = PixelCanvas::new(32, 32);
    for y in 0..32 {
        for x in 0..32 {
            let d = (x as f32 - 15.5).hypot(y as f32 - 15.5) / 16.;
            let alpha = (1. - d).max(0.).powi(2);
            c.set(x, y, [255, 255, 255, (alpha * 255.) as u8]);
        }
    }
    c.into_image(false)
}
