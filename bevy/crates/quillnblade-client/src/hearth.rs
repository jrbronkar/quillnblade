//! Small local effects share a single texture and don't add shadow lights.
use crate::camera::MainWorldCamera;
use bevy::{light::NotShadowCaster, prelude::*};

#[derive(Component)]
pub enum Drift {
    Smoke(Vec3, f32),
    Halo,
    Moth(f32),
}

pub struct Hearth {
    quad: Handle<Mesh>,
    mote: Handle<Mesh>,
    ash: Handle<StandardMaterial>,
    amber: Handle<StandardMaterial>,
    wing: Handle<StandardMaterial>,
}

impl Hearth {
    pub fn new(
        meshes: &mut Assets<Mesh>,
        images: &mut Assets<Image>,
        materials: &mut Assets<StandardMaterial>,
    ) -> Self {
        let mask = images.add(crate::pixel_art::glow_mask());
        let soft = |base_color, alpha_mode| StandardMaterial {
            base_color,
            alpha_mode,
            base_color_texture: Some(mask.clone()),
            unlit: true,
            cull_mode: None,
            ..default()
        };
        Self {
            quad: meshes.add(Rectangle::default()),
            mote: meshes.add(Sphere::new(0.035).mesh().ico(0).unwrap()),
            ash: materials.add(soft(Color::srgba(0.78, 0.73, 0.74, 0.45), AlphaMode::Blend)),
            amber: materials.add(soft(Color::srgba(1., 0.64, 0.19, 0.7), AlphaMode::Add)),
            wing: materials.add(StandardMaterial {
                base_color: Color::srgb_u8(255, 213, 114),
                unlit: true,
                ..default()
            }),
        }
    }
    pub fn chimney(&self, p: &mut ChildSpawnerCommands, at: Vec3) {
        for i in 0..6 {
            p.spawn((
                Mesh3d(self.quad.clone()),
                MeshMaterial3d(self.ash.clone()),
                NotShadowCaster,
                Drift::Smoke(at, (i as f32 / 6. + at.x.abs() * 0.32).fract()),
            ));
        }
    }
    pub fn lamp(&self, p: &mut ChildSpawnerCommands, seed: f32) {
        p.spawn((
            Mesh3d(self.quad.clone()),
            MeshMaterial3d(self.amber.clone()),
            NotShadowCaster,
            Drift::Halo,
        ));
        for i in 0..4 {
            p.spawn((
                Mesh3d(self.mote.clone()),
                MeshMaterial3d(self.wing.clone()),
                NotShadowCaster,
                Drift::Moth(seed + i as f32 * 1.59),
            ));
        }
    }
}

pub fn drift(
    time: Res<Time>,
    camera: Single<&Transform, With<MainWorldCamera>>,
    mut q: Query<(&Drift, &mut Transform), Without<MainWorldCamera>>,
) {
    let t = time.elapsed_secs();
    let lamp = Vec3::new(0.55, 2.95, 0.);
    for (kind, mut tf) in &mut q {
        match *kind {
            Drift::Smoke(origin, phase) => {
                let age = (t * 0.19 + phase).fract();
                tf.translation = origin
                    + Vec3::new(
                        age * (1.6 + 0.38 * (t * 1.4 + phase * 6.).sin()),
                        age * 3.6,
                        age * 0.35,
                    );
                tf.rotation = camera.rotation;
                tf.scale = Vec3::splat((age * std::f32::consts::PI).sin() * (1.5 + age * 2.5));
            }
            Drift::Halo => {
                tf.translation = lamp + camera.rotation * Vec3::Z * 0.39;
                tf.rotation = camera.rotation;
                tf.scale = Vec3::splat(3.8 + 0.18 * (t * 3.).sin());
            }
            Drift::Moth(phase) => {
                let a = t * 1.59 + phase;
                tf.translation = lamp
                    + Vec3::new(
                        a.sin() * (0.65 + 0.31 * (a * 1.4).sin()),
                        (a * 1.8).cos() * 0.43 - 0.35,
                        (a * 0.9).cos() * 0.72,
                    );
                tf.scale = Vec3::splat(0.78 + 0.38 * (a * 4.2).cos());
            }
        }
    }
}
