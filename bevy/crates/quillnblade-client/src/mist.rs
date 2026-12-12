//! A thin lavender cloud bank drifting across the base of the Citadel crag.
//! It separates the dark castle and crag from the forest below in Blade View,
//! and thins over the switchbacks so the road stays legible.
use bevy::asset::RenderAssetUsages;
use bevy::image::{ImageSampler, ImageSamplerDescriptor};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use quillnblade_core::rng::fbm_2d;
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

/// Distance from the Citadel's centre to the bank, and its height.
const RADIUS: f32 = 116.;
const HEIGHT: f32 = 28.;
/// The bank thins where it crosses the switchbacks.
const SWITCHBACK_HALF_WIDTH: f32 = 70.;
const DENSE_ALPHA: f32 = 0.62;
const THIN_ALPHA: f32 = 0.3;

/// Seen from closer than `NEAR_FADE.0` a sheet is gone; by `NEAR_FADE.1` it is whole.
/// Up close the bank would wash over the road, so the traveler walks out of it.
const NEAR_FADE: (f32, f32) = (70., 150.);

#[derive(Component)]
struct MistSheet {
    angle: f32,
    radius: f32,
    height: f32,
    phase: f32,
    alpha: f32,
    material: Handle<StandardMaterial>,
}

fn sheet_position(angle: f32, radius: f32, height: f32) -> Vec3 {
    Vec3::new(
        ValleyWorld::CITADEL_X + radius * angle.sin(),
        height,
        ValleyWorld::CITADEL_Z + radius * angle.cos(),
    )
}

fn spawn_mist(
    mut commands: Commands,
    world: Res<ValleyWorldRes>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    let seed = world.0.seed;
    let texture = images.add(cloud_texture(seed));
    let sheet = meshes.add(Rectangle::new(76., 22.));
    // Three overlapping layers give the bank some body.
    let count = 24;
    for i in 0..count {
        let t = i as f32 / (count - 1) as f32;
        let angle = (-1.95 + 3.9 * t) + fbm_2d(t * 9., 0.5, seed ^ 0x4D15_7000, 2) * 0.15 - 0.075;
        let layer = (i % 3) as f32;
        let radius = RADIUS + layer * 8. - 8.;
        let height = HEIGHT + layer * 7. + angle.abs() * 5.;
        let pos = sheet_position(angle, radius, height);
        let alpha = if pos.x.abs() < SWITCHBACK_HALF_WIDTH {
            THIN_ALPHA
        } else {
            DENSE_ALPHA
        };
        // Each sheet fades on its own as the camera nears it.
        let material = materials.add(StandardMaterial {
            base_color: Color::srgba(0.72, 0.68, 0.86, 0.),
            base_color_texture: Some(texture.clone()),
            alpha_mode: AlphaMode::Blend,
            unlit: true,
            // Like the castle, the bank holds its own value against the haze.
            fog_enabled: false,
            double_sided: true,
            cull_mode: None,
            ..default()
        });
        commands.spawn((
            Mesh3d(sheet.clone()),
            MeshMaterial3d(material.clone()),
            Transform::from_translation(pos),
            MistSheet {
                angle,
                radius,
                height,
                phase: i as f32 * 1.7,
                alpha,
                material,
            },
            ScopeTagged(ScopeVisibility::BladeOnly),
        ));
    }
}

/// Each sheet drifts a little along the bank and turns to face the camera.
/// The bank fades in with the dive rather than popping on, and thins near the camera.
fn drift_mist(
    time: Res<Time>,
    rig: Res<PlayerRig>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    camera: Query<&GlobalTransform, With<MainWorldCamera>>,
    mut sheets: Query<(&MistSheet, &mut Transform)>,
) {
    let t = time.elapsed_secs();
    let eye = camera
        .single()
        .map(|c| c.translation())
        .unwrap_or(Vec3::ZERO);
    let dive = ((rig.dive_t - 0.25) / 0.6).clamp(0., 1.);
    for (sheet, mut tf) in &mut sheets {
        let drift = (t * 0.035 + sheet.phase).sin() * 0.04;
        let pos = sheet_position(sheet.angle + drift, sheet.radius, sheet.height);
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

/// A soft, billowing strip: a ragged top edge, a flatter base and faded ends,
/// stepped into a few alpha values to sit with the pixel art.
fn cloud_texture(seed: u64) -> Image {
    let (w, h) = (96usize, 24usize);
    let mut data = vec![0u8; w * h * 4];
    for y in 0..h {
        for x in 0..w {
            let u = x as f32 / (w - 1) as f32;
            // 0 at the bottom row, 1 at the top.
            let v = 1. - y as f32 / (h - 1) as f32;
            let top = 0.55 + 0.4 * fbm_2d(u * 6., 0.3, seed ^ 0xC10D, 3);
            let ends = (u * (1. - u) * 4.).clamp(0., 1.).powf(0.6);
            let body = ((top - v) / 0.25).clamp(0., 1.) * (v / 0.3).clamp(0., 1.);
            let grain = 0.8 + 0.4 * fbm_2d(u * 14., v * 4., seed ^ 0xF0F0, 2);
            let a = (body * ends * grain).clamp(0., 1.);
            let stepped = (a * 4.).round() / 4.;
            let i = (y * w + x) * 4;
            let shade = (215. + 40. * v) as u8;
            data[i..i + 4].copy_from_slice(&[shade, shade, 255, (stepped * 255.) as u8]);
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
        RenderAssetUsages::default(),
    );
    image.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor::nearest());
    image
}
