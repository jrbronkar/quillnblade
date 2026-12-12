use bevy::prelude::*;

use crate::camera::{MainWorldCamera, PlayerRig};
use crate::combat::state::CombatState;

/// Root entity for the first-person torch & broadsword viewmodel (child of MainWorldCamera).
#[derive(Component)]
pub struct FirstPersonViewmodel;

/// Dynamic flickering warm PointLight mounted on the player's off-hand torch.
#[derive(Component)]
pub struct TorchLight;

/// The first-person rig is hidden in Quill. Keep its light in world space there.
#[derive(Component)]
struct QuillTorch;

fn spawn_quill_torch(mut commands: Commands) {
    commands.spawn((
        QuillTorch,
        PointLight {
            color: Color::srgb(1., 0.68, 0.32),
            intensity: 0.,
            range: 8.,
            shadows_enabled: false,
            ..default()
        },
    ));
}

/// Animated outer & inner flame meshes on the player's off-hand torch.
#[derive(Component)]
pub struct TorchFlameMesh {
    pub is_inner: bool,
}

/// Marker for the right-hand sword pivot for subtle breathing sway.
#[derive(Component)]
pub struct BladeHoldPivot;

/// Marker for the left-hand torch pivot for subtle sway.
#[derive(Component)]
pub struct TorchHoldPivot;

fn position_quill_torch(rig: Res<PlayerRig>, mut torch: Single<&mut Transform, With<QuillTorch>>) {
    torch.translation = rig.pos
        + Vec3::Y * (2.7 + rig.jump_offset)
        + Quat::from_rotation_y(rig.yaw) * Vec3::new(-0.55, 0., -0.85);
}

pub struct ViewmodelPlugin;

impl Plugin for ViewmodelPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PostStartup, (attach_viewmodel_to_camera, spawn_quill_torch))
            .add_systems(
                PostUpdate,
                (animate_viewmodel_and_torch, position_quill_torch)
                    .before(TransformSystems::Propagate),
            );
    }
}

/// Attaches the left-hand iron-bound torch and right-hand steel broadsword directly
/// to the main camera so they smoothly rise into view when diving into 3D Blade View.
fn attach_viewmodel_to_camera(
    mut commands: Commands,
    cam_q: Query<Entity, With<MainWorldCamera>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let Ok(cam_entity) = cam_q.single() else {
        return;
    };

    let wood_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.20, 0.13, 0.08),
        perceptual_roughness: 0.92,
        ..default()
    });
    let iron_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.16, 0.17, 0.20),
        metallic: 0.75,
        perceptual_roughness: 0.55,
        ..default()
    });
    let brass_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.72, 0.55, 0.24),
        metallic: 0.82,
        perceptual_roughness: 0.38,
        ..default()
    });
    let steel_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.74, 0.78, 0.84),
        metallic: 0.48,
        perceptual_roughness: 0.28,
        ..default()
    });
    let leather_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.26, 0.14, 0.10),
        perceptual_roughness: 0.90,
        ..default()
    });
    let gauntlet_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.42, 0.31, 0.22),
        perceptual_roughness: 0.85,
        ..default()
    });
    let outer_flame_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.45, 0.08),
        emissive: LinearRgba::new(5.5, 1.85, 0.22, 1.0),
        unlit: true,
        ..default()
    });
    let inner_flame_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.92, 0.52),
        emissive: LinearRgba::new(8.0, 6.2, 2.2, 1.0),
        unlit: true,
        ..default()
    });

    commands.entity(cam_entity).with_children(|cam| {
        cam.spawn((
            Transform::from_xyz(0.0, -1.2, 0.0),
            Visibility::Hidden,
            FirstPersonViewmodel,
        ))
        .with_children(|root| {
            // === LEFT HAND: OFF-HAND TORCH (matching concept art framing) ===
            root.spawn((
                Transform::from_xyz(-0.705, -0.29, -0.78).with_rotation(Quat::from_euler(
                    EulerRot::YXZ,
                    0.08,
                    0.08,
                    -0.06,
                )),
                Visibility::Inherited,
                TorchHoldPivot,
            ))
            .with_children(|torch| {
                // Charred timber shaft
                torch.spawn((
                    Mesh3d(meshes.add(Cylinder::new(0.028, 0.58))),
                    MeshMaterial3d(wood_mat.clone()),
                    Transform::from_xyz(0.0, -0.04, 0.0),
                ));
                // Hand / cuff silhouette gripping the shaft
                torch.spawn((
                    Mesh3d(meshes.add(Cuboid::new(0.09, 0.10, 0.09))),
                    MeshMaterial3d(gauntlet_mat.clone()),
                    Transform::from_xyz(0.0, -0.18, 0.01),
                ));
                let [r, g, b, _] = crate::pixel_art::OCHRE;
                let cloth = materials.add(Color::srgb_u8(r, g, b));
                torch.spawn((
                    Mesh3d(meshes.add(Cylinder::new(0.065, 0.08))),
                    MeshMaterial3d(cloth),
                    Transform::from_xyz(0., -0.22, 0.015),
                ));
                for side in [-1., 1.] {
                    torch.spawn((
                        Mesh3d(meshes.add(Cuboid::new(0.018, 0.18, 0.06))),
                        MeshMaterial3d(brass_mat.clone()),
                        Transform::from_xyz(side * 0.06, 0.27, 0.)
                            .with_rotation(Quat::from_rotation_z(-side * 0.26)),
                    ));
                }
                // Iron torch collar & brazier head
                torch.spawn((
                    Mesh3d(meshes.add(Cylinder::new(0.052, 0.14))),
                    MeshMaterial3d(iron_mat.clone()),
                    Transform::from_xyz(0.0, 0.24, 0.0),
                ));
                torch.spawn((
                    Mesh3d(meshes.add(Torus::new(0.045, 0.058))),
                    MeshMaterial3d(iron_mat.clone()),
                    Transform::from_xyz(0.0, 0.30, 0.0),
                ));
                // Outer licking orange flame
                torch.spawn((
                    Mesh3d(meshes.add(Cone::new(0.068, 0.26))),
                    MeshMaterial3d(outer_flame_mat),
                    Transform::from_xyz(0.0, 0.43, 0.0),
                    TorchFlameMesh { is_inner: false },
                ));
                // Inner bright golden flame core
                torch.spawn((
                    Mesh3d(meshes.add(Cone::new(0.038, 0.17))),
                    MeshMaterial3d(inner_flame_mat),
                    Transform::from_xyz(0.0, 0.39, 0.054),
                    TorchFlameMesh { is_inner: true },
                ));
                // Dynamic warm flickering torchlight illuminating the dark 3D valley!
                torch.spawn((
                    PointLight {
                        color: Color::srgb(1.0, 0.62, 0.24),
                        intensity: 0.0,
                        range: 28.0,
                        shadows_enabled: false,
                        ..default()
                    },
                    Transform::from_xyz(0.06, 0.45, -0.08),
                    TorchLight,
                ));
            });

            // === RIGHT HAND: DARK-FANTASY STEEL BROADSWORD ===
            root.spawn((
                Transform::from_xyz(0.61, -0.28, -0.76).with_rotation(Quat::from_euler(
                    EulerRot::YXZ,
                    -0.14,
                    0.04,
                    0.09,
                )),
                Visibility::Inherited,
                BladeHoldPivot,
            ))
            .with_children(|blade| {
                // Pommel
                blade.spawn((
                    Mesh3d(meshes.add(Sphere::new(0.038))),
                    MeshMaterial3d(brass_mat.clone()),
                    Transform::from_xyz(0.0, -0.22, 0.0),
                ));
                // Leather-wrapped grip
                blade.spawn((
                    Mesh3d(meshes.add(Cylinder::new(0.024, 0.20))),
                    MeshMaterial3d(leather_mat),
                    Transform::from_xyz(0.0, -0.10, 0.0),
                ));
                let wrap = meshes.add(Torus::new(0.021, 0.028));
                for i in 0..7 {
                    blade.spawn((
                        Mesh3d(wrap.clone()),
                        MeshMaterial3d(iron_mat.clone()),
                        Transform::from_xyz(0., -0.18 + i as f32 * 0.027, 0.)
                            .with_rotation(Quat::from_rotation_z(0.22)),
                    ));
                }
                // Gripping hand
                blade.spawn((
                    Mesh3d(meshes.add(Cuboid::new(0.095, 0.11, 0.095))),
                    MeshMaterial3d(gauntlet_mat),
                    Transform::from_xyz(0.0, -0.10, 0.02),
                ));
                // Tarnished brass crossguard
                blade.spawn((
                    Mesh3d(meshes.add(Cuboid::new(0.24, 0.032, 0.042))),
                    MeshMaterial3d(brass_mat),
                    Transform::from_xyz(0.0, 0.02, 0.0),
                ));
                blade.spawn((
                    Mesh3d(meshes.add(faceted_blade())),
                    MeshMaterial3d(steel_mat),
                    Transform::from_xyz(0., 0.035, 0.),
                ));
            });
        });
    });
}

fn animate_viewmodel_and_torch(
    time: Res<Time>,
    rig: Res<PlayerRig>,
    combat: Res<CombatState>,
    mut root_q: Query<(&mut Transform, &mut Visibility), With<FirstPersonViewmodel>>,
    mut lights: Query<(&mut PointLight, Has<QuillTorch>), Or<(With<TorchLight>, With<QuillTorch>)>>,
    mut flame_q: Query<
        (&TorchFlameMesh, &mut Transform),
        (
            Without<FirstPersonViewmodel>,
            Without<BladeHoldPivot>,
            Without<TorchHoldPivot>,
        ),
    >,
    mut blade_q: Query<
        &mut Transform,
        (
            With<BladeHoldPivot>,
            Without<FirstPersonViewmodel>,
            Without<TorchHoldPivot>,
        ),
    >,
    mut torch_q: Query<
        &mut Transform,
        (
            With<TorchHoldPivot>,
            Without<FirstPersonViewmodel>,
            Without<BladeHoldPivot>,
        ),
    >,
) {
    let t = time.elapsed_secs();

    // Smoothly raise the torch & blade from below frame during the second half of the 3D dive
    let raise_t = rig.handoff();
    let raise_smooth = raise_t * raise_t * (3.0 - 2.0 * raise_t);

    if let Ok((mut root_tf, mut vis)) = root_q.single_mut() {
        *vis = if raise_t > 0.01 {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
        let walk_bob_x = if rig.is_moving {
            rig.bob_phase.cos() * 0.024
        } else {
            (t * 1.4).sin() * 0.005
        };
        let walk_bob_y = if rig.is_moving {
            (rig.bob_phase * 2.0).sin().abs() * 0.022
        } else {
            (t * 2.1).cos() * 0.004
        };
        root_tf.translation = Vec3::new(
            walk_bob_x * raise_smooth,
            -0.65 * (1.0 - raise_smooth) - walk_bob_y,
            0.0,
        );
    }

    // Organic flickering warm torchlight (ignites smoothly as you dive into 3D Blade View!)
    let flicker = 1.0 + (t * 13.7).sin() * 0.09 + (t * 23.1).cos() * 0.06 + (t * 7.3).sin() * 0.05;

    let torch_thrust = if combat.torch_thrust_timer > 0.0 {
        let p = 1.0 - (combat.torch_thrust_timer / combat.torch_thrust_duration).clamp(0.0, 1.0);
        (p * std::f32::consts::PI).sin()
    } else {
        0.0
    };

    let indoors = rig.pos.z < quillnblade_core::ValleyWorld::CITADEL_FORECOURT_Z;
    for (mut light, quill) in &mut lights {
        if quill {
            light.intensity = 520_000. * (1. - rig.handoff()) * flicker * (1. + 1.6 * torch_thrust);
            light.range = 8. + 3. * torch_thrust;
        } else {
            light.range = if indoors { 9. } else { 28. };
            light.intensity = if indoors { 490_000. } else { 95_000. }
                * raise_smooth
                * flicker
                * (1.0 + torch_thrust * 1.4);
        }
    }

    for (flame, mut tf) in &mut flame_q {
        let sway_x = (t * 11.0 + if flame.is_inner { 1.3 } else { 0.0 }).sin() * 0.012;
        let stretch_y = 0.88 + flicker * 0.16 + torch_thrust * 0.55;
        tf.scale = Vec3::new(
            0.95 + (flicker - 1.0) * 0.4 + torch_thrust * 0.35,
            stretch_y,
            0.95 + torch_thrust * 0.35,
        );
        tf.translation.x = sway_x;
    }

    if let Ok(mut blade_tf) = blade_q.single_mut() {
        let breathe = (t * 1.65).sin() * 0.018;
        let (swing_t, heavy) = combat.motion.swing();
        let tuck = combat.motion.tuck();
        let parry_t = if combat.parry_anim_timer > 0.0 {
            (combat.parry_anim_timer / 0.42).clamp(0.0, 1.0)
        } else {
            0.0
        };
        blade_tf.translation = Vec3::new(
            0.61 - swing_t * if swing_t < 0. { 0.16 } else { 0.62 } - parry_t * 0.36,
            -0.28 - tuck * 0.42 - swing_t * if heavy { 0.32 } else { 0.10 } + parry_t * 0.16,
            -0.76 - swing_t * 0.22 - parry_t * 0.08,
        );
        blade_tf.rotation = Quat::from_euler(
            EulerRot::YXZ,
            -0.14 + swing_t * 0.95 + parry_t * 0.35,
            0.04 + breathe - swing_t * if heavy { 1.52 } else { 0.85 } + parry_t * 0.25,
            0.09 + tuck * 0.8 + swing_t * if heavy { 0.18 } else { 0.92 } + parry_t * 1.15,
        );
    }

    if let Ok(mut torch_tf) = torch_q.single_mut() {
        let sway = (t * 2.1).cos() * 0.016;
        torch_tf.translation = Vec3::new(
            -0.705 + torch_thrust * 0.26,
            -0.29 - combat.motion.tuck() * 0.32 + torch_thrust * 0.12,
            -0.78 - torch_thrust * 0.36,
        );
        torch_tf.rotation = Quat::from_euler(
            EulerRot::YXZ,
            0.08 - torch_thrust * 0.25,
            0.08 + sway - torch_thrust * 0.42,
            -0.06,
        );
    }
}

// A raised central ridge catches the torchlight on one face at a time.
fn faceted_blade() -> Mesh {
    use bevy::{asset::RenderAssetUsages, mesh::PrimitiveTopology};
    let section = |y: f32, w: f32, d: f32| [[-w, y, 0.], [0., y, d], [w, y, 0.], [0., y, -d]];
    let base = section(0., 0.042_f32, 0.012);
    let shoulder = section(0.49, 0.027, 0.009);
    let mut vertices = Vec::new();
    for i in 0..4 {
        let j = (i + 1) % 4;
        vertices.extend([
            base[i],
            base[j],
            shoulder[j],
            base[i],
            shoulder[j],
            shoulder[i],
            shoulder[i],
            shoulder[j],
            [0., 0.63, 0.],
        ]);
    }
    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, vertices);
    mesh.compute_flat_normals();
    mesh
}
