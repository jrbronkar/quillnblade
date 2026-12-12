//! Fog and clouds for Blade View. Lavender ground fog pools in the hollow at the
//! foot of the Citadel crag: a level, ragged top, with its base lost behind the
//! forest, so the crag and castle rise out of it. Higher up, a few dark, slow
//! cloud shapes break up the flat sky behind the towers.
use bevy::asset::RenderAssetUsages;
use bevy::image::{ImageSampler, ImageSamplerDescriptor};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use quillnblade_core::rng::{SeededRng, fbm_2d};
use quillnblade_core::{ScopeVisibility, ValleyWorld};

use crate::camera::{MainWorldCamera, PlayerRig, ValleyWorldRes};
use crate::world_render::ScopeTagged;

pub struct MistPlugin;

impl Plugin for MistPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_mist)
            .add_systems(Update, drift_mist);
    }
}

/// Distance from the Citadel's centre to the fog, and the level of its top.
/// The hollow's floor in front of the crag lies 2–45 units up; the valley walls
/// either side rise far above `FOG_TOP` and hide the sheets' ends.
const RADIUS: f32 = 116.;
const FOG_TOP: f32 = 50.;
/// Sheets reach this far below their top, so the base is always underground
/// or behind the trees.
const FOG_DEPTH: f32 = 56.;
/// The fog is lighter where it crosses the switchbacks.
const SWITCHBACK_HALF_WIDTH: f32 = 70.;
const DENSE_ALPHA: f32 = 0.8;
const THIN_ALPHA: f32 = 0.55;
const SKY_ALPHA: f32 = 0.85;

/// Seen from closer than `NEAR_FADE.0` a sheet is gone; by `NEAR_FADE.1` it is whole.
/// Up close the fog would wash over the road, so the traveler walks out of it.
const NEAR_FADE: (f32, f32) = (70., 150.);

/// Ground fog is one soft lavender, a little lighter along its top.
const FOG_TOP_TINT: [u8; 3] = [190, 178, 222];
const FOG_BODY_TINT: [u8; 3] = [160, 150, 200];
/// Sky clouds: lit tops and shaded undersides, as sRGB.
const SKY_LIGHT: [u8; 3] = [150, 140, 188];
const SKY_SHADE: [u8; 3] = [74, 70, 106];

enum Drift {
    /// Around the crag, on a ring about the Citadel.
    Arc {
        angle: f32,
        radius: f32,
        height: f32,
    },
    /// Across the sky.
    Line { base: Vec3 },
}

#[derive(Component)]
struct CloudSheet {
    drift: Drift,
    phase: f32,
    alpha: f32,
    material: Handle<StandardMaterial>,
}

impl CloudSheet {
    fn position(&self, t: f32) -> Vec3 {
        let sway = (t * 0.035 + self.phase).sin();
        match self.drift {
            Drift::Arc {
                angle,
                radius,
                height,
            } => {
                let angle = angle + sway * 0.04;
                Vec3::new(
                    ValleyWorld::CITADEL_X + radius * angle.sin(),
                    height,
                    ValleyWorld::CITADEL_Z + radius * angle.cos(),
                )
            }
            Drift::Line { base } => base + Vec3::X * sway * 24.,
        }
    }
}

fn spawn_mist(
    mut commands: Commands,
    world: Res<ValleyWorldRes>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    let seed = world.0.seed;
    let mut rng = SeededRng::new(seed ^ 0xC10D_BA4C);
    let fog_textures: Vec<_> = (0..3).map(|k| images.add(fog_texture(seed ^ k))).collect();
    let sky_textures: Vec<_> = (0..3)
        .map(|k| images.add(cloud_texture(seed ^ (k + 7), SKY_LIGHT, SKY_SHADE)))
        .collect();
    let mut spawn =
        |mesh: &Handle<Mesh>, texture: &Handle<Image>, drift: Drift, alpha: f32, phase: f32| {
            // Each sheet has its own material, so it can fade on its own.
            let material = materials.add(StandardMaterial {
                base_color: Color::srgba(1., 1., 1., 0.),
                base_color_texture: Some(texture.clone()),
                alpha_mode: AlphaMode::Blend,
                unlit: true,
                // Like the castle, clouds hold their own value against the haze.
                fog_enabled: false,
                double_sided: true,
                cull_mode: None,
                ..default()
            });
            let sheet = CloudSheet {
                drift,
                phase,
                alpha,
                material: material.clone(),
            };
            commands.spawn((
                Mesh3d(mesh.clone()),
                MeshMaterial3d(material),
                Transform::from_translation(sheet.position(0.)),
                sheet,
                ScopeTagged(ScopeVisibility::BladeOnly),
            ));
        };

    // The fog: three overlapping layers across the hollow in front of the crag,
    // their tops within a few units of one level.
    let fog = meshes.add(Rectangle::new(110., FOG_DEPTH));
    let count = 21;
    for i in 0..count {
        let t = i as f32 / (count - 1) as f32;
        let angle = (-1.3 + 2.6 * t) + fbm_2d(t * 9., 0.5, seed ^ 0x4D15_7000, 2) * 0.15 - 0.075;
        let layer = (i % 3) as f32;
        let radius = RADIUS + layer * 14. - 14.;
        let height = FOG_TOP - FOG_DEPTH * 0.5 - layer * 3.;
        let x = ValleyWorld::CITADEL_X + radius * angle.sin();
        let alpha = if x.abs() < SWITCHBACK_HALF_WIDTH {
            THIN_ALPHA
        } else {
            DENSE_ALPHA
        };
        let drift = Drift::Arc {
            angle,
            radius,
            height,
        };
        spawn(&fog, &fog_textures[i % 3], drift, alpha, i as f32 * 1.7);
    }

    // The sky: large dark shapes far behind the towers and the massif.
    let sky = meshes.add(Rectangle::new(380., 120.));
    for i in 0..11 {
        let base = Vec3::new(
            -720. + 1440. * (i as f32 + rng.range_f32(-0.3, 0.3)) / 10.,
            rng.range_f32(240., 430.),
            rng.range_f32(-900., -640.),
        );
        let drift = Drift::Line { base };
        spawn(&sky, &sky_textures[i % 3], drift, SKY_ALPHA, i as f32 * 2.3);
    }
}

/// Each sheet drifts a little and turns to face the camera. Clouds fade in
/// with the dive rather than popping on, and the fog thins near the camera.
fn drift_mist(
    time: Res<Time>,
    rig: Res<PlayerRig>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    camera: Query<&GlobalTransform, With<MainWorldCamera>>,
    mut sheets: Query<(&CloudSheet, &mut Transform)>,
) {
    let t = time.elapsed_secs();
    let eye = camera
        .single()
        .map(|c| c.translation())
        .unwrap_or(Vec3::ZERO);
    let dive = ((rig.dive_t - 0.25) / 0.6).clamp(0., 1.);
    for (sheet, mut tf) in &mut sheets {
        let pos = sheet.position(t);
        let to_eye = eye - pos;
        tf.translation = pos;
        tf.rotation = Quat::from_rotation_y(to_eye.x.atan2(to_eye.z));
        let near = ((to_eye.length() - NEAR_FADE.0) / (NEAR_FADE.1 - NEAR_FADE.0)).clamp(0., 1.);
        let target = sheet.alpha * dive * near;
        // Only touch the material while it changes, so it is not re-uploaded every frame.
        if materials
            .get(&sheet.material)
            .is_some_and(|m| (m.base_color.alpha() - target).abs() > 2e-3)
            && let Some(material) = materials.get_mut(&sheet.material)
        {
            material.base_color.set_alpha(target);
        }
    }
}

fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// A fog sheet: a ragged, wispy top over an even body, with tapered ends.
/// There is no lower edge to see; the sheet runs on below the ground.
fn fog_texture(seed: u64) -> Image {
    let (w, h) = (128usize, 48usize);
    let mut data = vec![0u8; w * h * 4];
    for y in 0..h {
        for x in 0..w {
            let u = (x as f32 + 0.5) / w as f32;
            // Rows below the top edge, in pixels.
            let edge = 5. + 6. * fbm_2d(u * 7., 0.2, seed ^ 0xF06, 3);
            let depth = y as f32 + 0.5 - edge;
            let ends = (u * (1. - u) * 4.).clamp(0., 1.).powf(0.7);
            let wisp = 0.75 + 0.5 * fbm_2d(u * 18., y as f32 * 0.2, seed ^ 0x3A1, 2);
            let a = (smoothstep(-1., 6., depth) * ends * wisp).clamp(0., 1.);
            let a = (a * 4.).round() / 4.;
            // Lighter along the top few rows.
            let k = 1. - smoothstep(0., 8., depth);
            let i = (y * w + x) * 4;
            for c in 0..3 {
                let (top, body) = (FOG_TOP_TINT[c] as f32, FOG_BODY_TINT[c] as f32);
                data[i + c] = (body + (top - body) * k) as u8;
            }
            data[i + 3] = (a * 255.) as u8;
        }
    }
    pixel_image(w, h, data)
}

/// A cumulus strip: overlapping round lobes along a flat base. Each lobe is
/// lit on top and shaded beneath, the outline is a hard pixel edge with one
/// ring of half-alpha, and the ends taper.
fn cloud_texture(seed: u64, light: [u8; 3], shade: [u8; 3]) -> Image {
    let (w, h) = (128usize, 46usize);
    let mut rng = SeededRng::new(seed ^ 0x0C0D_1E55);
    // Lobe centres and radii, in pixels. Bigger lobes sit mid-strip.
    let lobes: Vec<(f32, f32, f32)> = (0..9)
        .map(|i| {
            let x = 10. + (w as f32 - 20.) * (i as f32 + rng.range_f32(-0.3, 0.3)) / 8.;
            let mid = 1. - ((x / w as f32) - 0.5).abs() * 2.;
            let r = rng.range_f32(7., 11.) + 9. * mid;
            (x, h as f32 - 8. - r * 0.55, r)
        })
        .collect();
    let base = h as f32 - 6.;
    let mut data = vec![0u8; w * h * 4];
    for y in 0..h {
        for x in 0..w {
            let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
            // Signed distance outside the union of lobes; the base is cut flat.
            let mut d = f32::INFINITY;
            let mut lit = 0.;
            for &(cx, cy, r) in &lobes {
                let dl = (px - cx).hypot(py - cy) - r;
                if dl < d {
                    d = dl;
                    // 1 at the lobe's top, 0 at its middle and below.
                    lit = ((cy - py) / r).clamp(0., 1.);
                }
            }
            d = d.max(py - base);
            let a = if d < -1. {
                1.
            } else if d < 0.5 {
                0.5
            } else {
                0.
            };
            // Undersides darken toward the flat base.
            let under = smoothstep(base - 14., base, py);
            let grain = fbm_2d(px * 0.09, py * 0.09, seed ^ 0xF0F0, 2);
            let k = (0.45 + 0.55 * lit - 0.5 * under + 0.15 * (grain - 0.5)).clamp(0., 1.);
            let k = (k * 4.).round() / 4.;
            let i = (y * w + x) * 4;
            for c in 0..3 {
                data[i + c] = (shade[c] as f32 + (light[c] as f32 - shade[c] as f32) * k) as u8;
            }
            data[i + 3] = (a * 255.) as u8;
        }
    }
    pixel_image(w, h, data)
}

fn pixel_image(w: usize, h: usize, data: Vec<u8>) -> Image {
    let mut image = Image::new(
        Extent3d {
            width: w as u32,
            height: h as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor::nearest());
    image
}
