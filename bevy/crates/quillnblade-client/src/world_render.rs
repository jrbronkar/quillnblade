use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use quillnblade_core::{
    AnomalyKind, CottageStyle, LandmarkKind, ScopeVisibility, TownPropKind, ValleyWorld,
};

use crate::camera::{HeroGroundShadow, PlayerAvatar, PlayerRig, ValleyWorldRes, WorldKeyLight};
use crate::pixel_art::build_pixel_art_assets;

/// Tag component controlling which scopes an entity is visible in (2D-only / 3D-only elements).
#[derive(Component)]
pub struct ScopeTagged(pub ScopeVisibility);

/// Faithful 2D-to-3D "Unfold" morph:
/// In 2D Quill View (`dive_t = 0.0`), the pixel-textured building/prop/pine is compressed paper-flat
/// along Z (`flat_z`) and tilted cleanly toward the 3/4 RPG camera.
/// As `dive_t` transitions `0.0 -> 1.0`, it stands upright and extrudes smoothly into full 3D depth —
/// preserving the exact same pixel-art roof shingles, timber walls, glowing windows, and silhouettes
/// with ZERO sprite swap or visual pop!
#[derive(Component)]
pub struct DepthExtrudeMorph {
    pub base_scale: Vec3,
    pub base_yaw: f32,
    pub flat_z: f32,
    pub quill_tilt_x: f32,
}

/// Animated floating shards on 3D-only cursed monoliths.
#[derive(Component)]
pub struct AnomalyOrbitShard {
    pub center: Vec3,
    pub radius: f32,
    pub height_offset: f32,
    pub speed: f32,
    pub phase: f32,
}

/// Animated flickering beacon flame on 3D-only co-op signal fire.
#[derive(Component)]
pub struct SignalFlame {
    pub base_scale: Vec3,
    pub phase: f32,
}

/// Town street lantern point light — stays off in pure flat 2D Quill View and ignites warmly in dark 3D Blade View!
#[derive(Component)]
pub struct TownLanternLight;

pub struct WorldRenderPlugin;

impl Plugin for WorldRenderPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_valley_world).add_systems(
            Update,
            (
                update_scope_visibility,
                update_depth_extrude_unfold,
                animate_anomalies,
            ),
        );
    }
}

/// Subtle backward tilt only for flat sprite cards (pines/hero) in 2D Quill View.
const QUILL_CARD_TILT: f32 = -0.35;

fn spawn_valley_world(
    mut commands: Commands,
    world_res: Res<ValleyWorldRes>,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let world = &world_res.0;

    // 0. Build all shared 16-bit pixel-art textures & side-profile hero frames
    let art = build_pixel_art_assets(&mut images, &mut materials);

    // 1. Directional sky light (starts at 0.0 lux in 2D Quill View for 100% flat Stardew/Pokemon lighting!)
    commands.spawn((
        DirectionalLight {
            color: Color::srgb(0.95, 0.95, 0.95),
            illuminance: 0.0,
            shadows_enabled: false,
            ..default()
        },
        Transform::from_rotation(Quat::from_euler(EulerRot::YXZ, 0.25, -1.15, 0.0)),
        WorldKeyLight,
    ));

    // 2. Procedural pixel-tiled valley + Oakhaven cobblestone square + northern mountain massif
    let terrain_mesh = build_terrain_mesh(world);
    commands.spawn((
        Mesh3d(meshes.add(terrain_mesh)),
        MeshMaterial3d(art.terrain_tiles.clone()),
        ScopeTagged(ScopeVisibility::Shared),
    ));

    // 3. Side-profile 16-bit hooded Pixel Hero + grounded oval jump shadow!
    let card = commands
        .spawn((
            Mesh3d(meshes.add(Rectangle::default())),
            MeshMaterial3d(art.hero_frames[0].clone()),
            Visibility::Hidden,
        ))
        .id();
    commands
        .spawn((
            PlayerAvatar,
            crate::traveler::Traveler::new(card, None),
            Transform::from_translation(Vec3::from_array(world.spawn_pos)),
            Visibility::Inherited,
        ))
        .add_child(card);
    commands.spawn((
        Mesh3d(meshes.add(Rectangle::new(1.85, 0.95))),
        MeshMaterial3d(art.hero_shadow.clone()),
        Transform::from_translation(Vec3::from_array(world.spawn_pos) + Vec3::Y * 0.08)
            .with_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2)),
        Visibility::Visible,
        HeroGroundShadow,
    ));

    // Residents use the same idle timeline and dive as remote travelers.
    use crate::traveler::{Role, Traveler};
    let portrait = meshes.add(Rectangle::default());
    let shadow = meshes.add(Rectangle::new(1.55, 0.85));
    for (role, dx, z, yaw) in [
        (Role::Tern, -9.1, 97.15, -2.38),
        (Role::Sable, 2.52, 99.45, 2.75),
    ] {
        let x = world.town_center[0] + dx;
        let pos = Vec3::new(x, ValleyWorld::terrain_height(x, z, world.seed), z);
        let card = commands
            .spawn((
                Mesh3d(portrait.clone()),
                MeshMaterial3d(art.hero_frames[0].clone()),
                Visibility::Hidden,
            ))
            .id();
        let mut person = Traveler::new(card, None);
        person.role = role;
        person.yaw = yaw;
        person.left = dx > 0.;
        commands
            .spawn((
                person,
                Transform::from_translation(pos),
                Visibility::Inherited,
            ))
            .add_child(card);
        commands.spawn((
            Mesh3d(shadow.clone()),
            MeshMaterial3d(art.hero_shadow.clone()),
            Transform::from_translation(pos + Vec3::Y * 0.075)
                .with_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2)),
        ));
    }

    // 4. Reusable pixel-textured architectural meshes (true gabled silhouettes!)
    // Standard cottage: width=5.0, wall_h=3.1, depth=4.6, roof_h=2.5
    let cot_w = 5.0;
    let cot_h = 3.1;
    let cot_d = 4.6;
    let cot_roof_h = 2.5;
    let cot_front_face = meshes.add(Rectangle::new(cot_w, cot_h));
    let cot_side_face = meshes.add(Rectangle::new(cot_d, cot_h));
    let cot_gable_roof = meshes.add(build_gable_roof_slopes_mesh(
        cot_w + 0.7,
        cot_roof_h,
        cot_d + 0.6,
    ));
    let cot_gable_ends = meshes.add(build_gable_ends_mesh(cot_w, cot_roof_h, cot_d));
    let cot_chimney = meshes.add(Cuboid::new(0.85, 2.4, 0.85));

    // Two-story Tavern: lower(6.6 x 2.7 x 5.2), overhanging upper(7.2 x 2.4 x 5.8), roof_h=2.9
    let tav_lo_front = meshes.add(Rectangle::new(6.6, 2.7));
    let tav_lo_side = meshes.add(Rectangle::new(5.2, 2.7));
    let tav_hi_front = meshes.add(Rectangle::new(7.2, 2.4));
    let tav_hi_side = meshes.add(Rectangle::new(5.8, 2.4));
    let tav_roof = meshes.add(build_gable_roof_slopes_mesh(8.0, 2.9, 6.5));
    let tav_gable_ends = meshes.add(build_gable_ends_mesh(7.2, 2.9, 5.8));

    // 5. Spawn Oakhaven & Valley Cottages + Tavern using DepthExtrudeMorph!
    // Exact same pixel-art facades, shingled gable roofs, and glowing leaded windows in 2D AND 3D!
    let painted = materials.add(StandardMaterial {
        perceptual_roughness: 0.94,
        ..default()
    });
    let inn = meshes.add(crate::oakhaven::facade(true, false));
    let cottage = meshes.add(crate::oakhaven::facade(false, false));
    let apothecary = meshes.add(crate::oakhaven::facade(false, true));
    for c in &world.cottages {
        let pos = Vec3::new(c.x, c.y, c.z);
        let base_scale = Vec3::splat(c.scale);
        let is_tavern = c.style == CottageStyle::Tavern;

        let roof_mat = match c.style {
            CottageStyle::ClayRoof => art.roof_clay.clone(),
            CottageStyle::SlateRoof => art.roof_slate.clone(),
            CottageStyle::Tavern => art.roof_tavern.clone(),
        };
        let front_mat = if c.lit_windows {
            art.cottage_front_lit.clone()
        } else {
            art.cottage_front_dark.clone()
        };
        let side_mat = if c.lit_windows {
            art.cottage_side_lit.clone()
        } else {
            art.cottage_side_dark.clone()
        };

        commands
            .spawn((
                Transform::from_translation(pos).with_scale(Vec3::new(
                    base_scale.x,
                    base_scale.y,
                    base_scale.z * 0.42,
                )),
                Visibility::Visible,
                DepthExtrudeMorph {
                    base_scale,
                    base_yaw: c.yaw,
                    flat_z: 0.42,
                    quill_tilt_x: 0.0,
                },
            ))
            .with_children(|p| {
                let trim = match c.style {
                    CottageStyle::Tavern => &inn,
                    CottageStyle::ClayRoof => &cottage,
                    CottageStyle::SlateRoof => &apothecary,
                };
                p.spawn((Mesh3d(trim.clone()), MeshMaterial3d(painted.clone())));
                if is_tavern {
                    // Lower story (front, back, left, right)
                    spawn_textured_box_walls(
                        p,
                        tav_lo_front.clone(),
                        tav_lo_side.clone(),
                        art.tavern_lower.clone(),
                        side_mat.clone(),
                        6.6,
                        2.7,
                        5.2,
                        1.35,
                    );
                    // Overhanging upper story
                    spawn_textured_box_walls(
                        p,
                        tav_hi_front.clone(),
                        tav_hi_side.clone(),
                        art.tavern_upper.clone(),
                        side_mat.clone(),
                        7.2,
                        2.4,
                        5.8,
                        2.7 + 1.2,
                    );
                    // Shingled gabled tavern roof + triangular gable plaster walls
                    p.spawn((
                        Mesh3d(tav_roof.clone()),
                        MeshMaterial3d(roof_mat),
                        Transform::from_xyz(0.0, 5.1, 0.0),
                    ));
                    p.spawn((
                        Mesh3d(tav_gable_ends.clone()),
                        MeshMaterial3d(art.gable_plaster.clone()),
                        Transform::from_xyz(0.0, 5.1, 0.0),
                    ));
                    // Twin stone masonry chimneys
                    for &cx in &[-2.1, 2.1] {
                        p.spawn((
                            Mesh3d(cot_chimney.clone()),
                            MeshMaterial3d(art.stone_masonry.clone()),
                            Transform::from_xyz(cx, 6.8, -0.6),
                        ));
                    }
                } else {
                    // Standard half-timbered medieval cottage with true gabled shingled roof
                    spawn_textured_box_walls(
                        p,
                        cot_front_face.clone(),
                        cot_side_face.clone(),
                        front_mat,
                        side_mat,
                        cot_w,
                        cot_h,
                        cot_d,
                        cot_h * 0.5,
                    );
                    p.spawn((
                        Mesh3d(cot_gable_roof.clone()),
                        MeshMaterial3d(roof_mat),
                        Transform::from_xyz(0.0, cot_h, 0.0),
                    ));
                    p.spawn((
                        Mesh3d(cot_gable_ends.clone()),
                        MeshMaterial3d(art.gable_plaster.clone()),
                        Transform::from_xyz(0.0, cot_h, 0.0),
                    ));
                    p.spawn((
                        Mesh3d(cot_chimney.clone()),
                        MeshMaterial3d(art.stone_masonry.clone()),
                        Transform::from_xyz(1.45, cot_h + 1.5, -0.4),
                    ));
                }
            });
    }

    // 6. Spawn Oakhaven Town Square Props (pixel-textured + DepthExtrudeMorph unfold!)
    let well_roof = meshes.add(build_gable_roof_slopes_mesh(3.1, 1.25, 2.7));
    let well_gables = meshes.add(build_gable_ends_mesh(2.6, 1.25, 2.2));
    let gate_roof = meshes.add(build_gable_roof_slopes_mesh(10.8, 1.35, 2.7));
    let fence_card_mesh = meshes.add(Rectangle::new(4.2, 1.8));

    let lamp = meshes.add(crate::oakhaven::lamplight(false));
    let garden = meshes.add(crate::oakhaven::lamplight(true));
    for prop in &world.town_props {
        let pos = Vec3::new(prop.x, prop.y, prop.z);
        match prop.kind {
            TownPropKind::StoneWell => {
                commands
                    .spawn((
                        Transform::from_translation(pos),
                        Visibility::Visible,
                        DepthExtrudeMorph {
                            base_scale: Vec3::ONE,
                            base_yaw: prop.yaw,
                            flat_z: 0.45,
                            quill_tilt_x: 0.0,
                        },
                    ))
                    .with_children(|p| {
                        p.spawn((
                            Mesh3d(meshes.add(crate::oakhaven::canopy())),
                            MeshMaterial3d(painted.clone()),
                        ));
                        // Pixel-textured stone brick well basin
                        p.spawn((
                            Mesh3d(meshes.add(Cylinder::new(1.35, 1.25))),
                            MeshMaterial3d(art.stone_masonry.clone()),
                            Transform::from_xyz(0.0, 0.62, 0.0),
                        ));
                        p.spawn((
                            Mesh3d(meshes.add(Cylinder::new(1.06, 0.16))),
                            MeshMaterial3d(art.well_water.clone()),
                            Transform::from_xyz(0.0, 1.2, 0.0),
                        ));
                        // A sunlit ridge above the roof and a hanging pail below it.
                        let accent = |base_color: Color| StandardMaterial {
                            base_color,
                            emissive: base_color.to_linear() * 0.42,
                            ..default()
                        };
                        let gold = materials.add(accent(Color::srgb_u8(244, 202, 96)));
                        let [r, g, b, _] = crate::pixel_art::TEAL;
                        let teal = materials.add(accent(Color::srgb_u8(r, g, b)));
                        for (size, center, mat) in [
                            ((3.32, 0.14, 0.18), (0., 4.20, 0.), gold.clone()),
                            ((2.58, 0.15, 0.15), (0., 2.45, 0.), art.dark_timber.clone()),
                            ((0.045, 0.57, 0.045), (0., 2.16, 0.), gold.clone()),
                        ] {
                            p.spawn((
                                Mesh3d(meshes.add(Cuboid::new(size.0, size.1, size.2))),
                                MeshMaterial3d(mat),
                                Transform::from_xyz(center.0, center.1, center.2),
                            ));
                        }
                        for (radius, height, y, mat) in
                            [(0.24, 0.4, 1.72, teal), (0.26, 0.06, 1.90, gold)]
                        {
                            p.spawn((
                                Mesh3d(meshes.add(Cylinder::new(radius, height))),
                                MeshMaterial3d(mat),
                                Transform::from_xyz(0., y, 0.),
                            ));
                        }
                        // Timber canopy posts
                        for &wx in &[-1.1, 1.1] {
                            p.spawn((
                                Mesh3d(meshes.add(Cuboid::new(0.24, 2.35, 0.24))),
                                MeshMaterial3d(art.dark_timber.clone()),
                                Transform::from_xyz(wx, 1.9, 0.0),
                            ));
                        }
                        // Gabled shingle well roof (matching 2D & 3D silhouettes 1-to-1!)
                        p.spawn((
                            Mesh3d(well_roof.clone()),
                            MeshMaterial3d(art.roof_clay.clone()),
                            Transform::from_xyz(0.0, 2.95, 0.0),
                        ));
                        p.spawn((
                            Mesh3d(well_gables.clone()),
                            MeshMaterial3d(art.dark_timber.clone()),
                            Transform::from_xyz(0.0, 2.95, 0.0),
                        ));
                    });
            }
            TownPropKind::LanternPost => {
                commands
                    .spawn((
                        Transform::from_translation(pos),
                        Visibility::Visible,
                        DepthExtrudeMorph {
                            base_scale: Vec3::ONE,
                            base_yaw: prop.yaw,
                            flat_z: 0.45,
                            quill_tilt_x: 0.0,
                        },
                    ))
                    .with_children(|p| {
                        let bed = if prop.z > world.town_center[1] {
                            &garden
                        } else {
                            &lamp
                        };
                        p.spawn((Mesh3d(bed.clone()), MeshMaterial3d(painted.clone())));
                        p.spawn((
                            Mesh3d(meshes.add(Cuboid::new(0.2, 3.4, 0.2))),
                            MeshMaterial3d(art.iron_dark.clone()),
                            Transform::from_xyz(0.0, 1.7, 0.0),
                        ));
                        p.spawn((
                            Mesh3d(meshes.add(Cuboid::new(0.75, 0.16, 0.16))),
                            MeshMaterial3d(art.iron_dark.clone()),
                            Transform::from_xyz(0.3, 3.35, 0.0),
                        ));
                        p.spawn((
                            Mesh3d(meshes.add(Cuboid::new(0.46, 0.62, 0.46))),
                            MeshMaterial3d(art.lantern_glow.clone()),
                            Transform::from_xyz(0.55, 2.95, 0.0),
                        ));
                        p.spawn((
                            PointLight {
                                color: Color::srgb(1.0, 0.72, 0.32),
                                intensity: 0.0,
                                range: 17.0,
                                shadows_enabled: false,
                                ..default()
                            },
                            Transform::from_xyz(0.55, 2.95, 0.0),
                            TownLanternLight,
                        ));
                    });
            }
            TownPropKind::NorthernGate => {
                commands
                    .spawn((
                        Transform::from_translation(pos),
                        Visibility::Visible,
                        DepthExtrudeMorph {
                            base_scale: Vec3::ONE,
                            base_yaw: prop.yaw,
                            flat_z: 0.45,
                            quill_tilt_x: 0.0,
                        },
                    ))
                    .with_children(|p| {
                        for &gx in &[-3.9, 3.9] {
                            p.spawn((
                                Mesh3d(meshes.add(Cuboid::new(1.8, 5.4, 1.8))),
                                MeshMaterial3d(art.stone_masonry.clone()),
                                Transform::from_xyz(gx, 2.7, 0.0),
                            ));
                        }
                        p.spawn((
                            Mesh3d(meshes.add(Cuboid::new(10.0, 1.15, 1.9))),
                            MeshMaterial3d(art.dark_timber.clone()),
                            Transform::from_xyz(0.0, 5.55, 0.0),
                        ));
                        p.spawn((
                            Mesh3d(gate_roof.clone()),
                            MeshMaterial3d(art.roof_clay.clone()),
                            Transform::from_xyz(0.0, 6.1, 0.0),
                        ));
                        for &lx in &[-2.4, 2.4] {
                            p.spawn((
                                Mesh3d(meshes.add(Cuboid::new(0.48, 0.68, 0.48))),
                                MeshMaterial3d(art.lantern_glow.clone()),
                                Transform::from_xyz(lx, 4.65, 0.0),
                            ));
                        }
                    });
            }
            TownPropKind::WoodenFence => {
                commands
                    .spawn((
                        Transform::from_translation(pos),
                        Visibility::Visible,
                        DepthExtrudeMorph {
                            base_scale: Vec3::ONE,
                            base_yaw: prop.yaw,
                            flat_z: 0.30,
                            quill_tilt_x: 0.0,
                        },
                    ))
                    .with_children(|p| {
                        p.spawn((
                            Mesh3d(fence_card_mesh.clone()),
                            MeshMaterial3d(art.fence_wood.clone()),
                            Transform::from_xyz(0.0, 0.85, 0.0),
                        ));
                    });
            }
            TownPropKind::Signpost => {
                commands
                    .spawn((
                        Transform::from_translation(pos),
                        Visibility::Visible,
                        DepthExtrudeMorph {
                            base_scale: Vec3::ONE,
                            base_yaw: prop.yaw,
                            flat_z: 0.45,
                            quill_tilt_x: 0.0,
                        },
                    ))
                    .with_children(|p| {
                        p.spawn((
                            Mesh3d(meshes.add(Cuboid::new(0.22, 2.35, 0.22))),
                            MeshMaterial3d(art.dark_timber.clone()),
                            Transform::from_xyz(0.0, 1.18, 0.0),
                        ));
                        p.spawn((
                            Mesh3d(meshes.add(Cuboid::new(1.5, 0.38, 0.16))),
                            MeshMaterial3d(art.dark_timber.clone()),
                            Transform::from_xyz(0.25, 1.95, 0.0),
                        ));
                        p.spawn((
                            Mesh3d(meshes.add(Cuboid::new(1.25, 0.34, 0.16))),
                            MeshMaterial3d(art.dark_timber.clone()),
                            Transform::from_xyz(-0.2, 1.48, 0.0),
                        ));
                    });
            }
        }
    }

    // 7. Spawn Crossed Pixel-Art Pine Trees (ZERO 2D->3D art mismatch!)
    // In 2D Quill View (`scale.z = 0.05`), all 3 crossed pixel cards flatten cleanly into ONE crisp 16-bit pixel pine;
    // in 3D Blade View (`scale.z = 1.0`), the angled pixel bough cards fan smoothly out into full 3D volume!
    let pine_card_mesh = meshes.add(Rectangle::new(1.0, 1.0));
    for (i, pine) in world.pines.iter().enumerate() {
        let pos = Vec3::new(pine.x, pine.y, pine.z);
        let card_mat = if i % 2 == 0 {
            art.pine_card_dark.clone()
        } else {
            art.pine_card_moss.clone()
        };
        let card_w = pine.radius * 2.55;
        let card_h = pine.height * 0.94;

        commands
            .spawn((
                Transform::from_translation(pos),
                Visibility::Visible,
                DepthExtrudeMorph {
                    base_scale: Vec3::ONE,
                    base_yaw: 0.0,
                    flat_z: 0.05,
                    quill_tilt_x: QUILL_CARD_TILT,
                },
            ))
            .with_children(|p| {
                // Card 1: Front-facing 16-bit pixel pine
                p.spawn((
                    Mesh3d(pine_card_mesh.clone()),
                    MeshMaterial3d(card_mat.clone()),
                    Transform::from_xyz(0.0, card_h * 0.48, 0.0)
                        .with_scale(Vec3::new(card_w, card_h, 1.0)),
                ));
                // Card 2 & Card 3: Angled crossed pixel-art bough cards that fan open as scale.z -> 1.0!
                p.spawn((
                    Mesh3d(pine_card_mesh.clone()),
                    MeshMaterial3d(card_mat.clone()),
                    Transform::from_xyz(0.0, card_h * 0.48, 0.0)
                        .with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_3))
                        .with_scale(Vec3::new(card_w, card_h, 1.0)),
                ));
                p.spawn((
                    Mesh3d(pine_card_mesh.clone()),
                    MeshMaterial3d(card_mat),
                    Transform::from_xyz(0.0, card_h * 0.48, 0.0)
                        .with_rotation(Quat::from_rotation_y(-std::f32::consts::FRAC_PI_3))
                        .with_scale(Vec3::new(card_w, card_h, 1.0)),
                ));
            });
    }

    // 8. Spawn mossy pixel-textured valley boulders
    let boulder_mesh = meshes.add(Sphere::new(1.0).mesh().ico(1).unwrap());
    for b in &world.boulders {
        let base_scale = Vec3::new(b.scale * 1.25, b.scale * 0.78, b.scale);
        commands.spawn((
            Mesh3d(boulder_mesh.clone()),
            MeshMaterial3d(art.boulder_stone.clone()),
            Transform::from_xyz(b.x, b.y + b.scale * 0.35, b.z)
                .with_rotation(Quat::from_rotation_y(b.yaw))
                .with_scale(base_scale),
            DepthExtrudeMorph {
                base_scale,
                base_yaw: b.yaw,
                flat_z: 0.25,
                quill_tilt_x: 0.0,
            },
        ));
    }

    // 9. Spawn Set Anchor Landmarks (pixel-textured Shrine, Watchpost, and THE COLOSSAL CITADEL!)
    for landmark in &world.landmarks {
        let pos = Vec3::new(landmark.x, landmark.y, landmark.z);
        match landmark.kind {
            LandmarkKind::WaysideShrine => {
                spawn_wayside_shrine(&mut commands, &mut meshes, art.stone_masonry.clone(), pos);
            }
            LandmarkKind::NorthernWatchpost => {
                spawn_watchpost(
                    &mut commands,
                    &mut meshes,
                    art.stone_masonry.clone(),
                    art.roof_slate.clone(),
                    pos,
                );
            }
            LandmarkKind::ColossalCitadel => {
                spawn_colossal_citadel(&mut commands, &mut meshes, &mut materials, pos);
            }
            _ => {}
        }
    }

    // 10. Spawn 2D-ONLY Quill View Ley-Line Sigils (inscribed on ground, invisible in 3D!)
    let sigil_gold_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.95, 0.82, 0.45),
        emissive: LinearRgba::new(1.4, 1.05, 0.38, 1.0),
        unlit: true,
        ..default()
    });
    let sigil_inner_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.65, 0.88, 0.82),
        emissive: LinearRgba::new(0.45, 0.9, 0.8, 1.0),
        unlit: true,
        ..default()
    });

    for sigil in &world.quill_sigils {
        if sigil.label == "Hearthward Seal" {
            commands.spawn((
                Mesh3d(meshes.add(crate::oakhaven::hearthward(sigil.radius))),
                MeshMaterial3d(painted.clone()),
                Transform::from_xyz(sigil.x, sigil.y + 0.08, sigil.z),
                ScopeTagged(sigil.visibility),
            ));
            continue;
        }
        commands
            .spawn((
                Transform::from_xyz(sigil.x, sigil.y + 0.16, sigil.z),
                Visibility::Visible,
                ScopeTagged(ScopeVisibility::QuillOnly),
            ))
            .with_children(|parent| {
                parent.spawn((
                    Mesh3d(meshes.add(Torus::new(sigil.radius - 0.22, sigil.radius))),
                    MeshMaterial3d(sigil_gold_mat.clone()),
                ));
                parent.spawn((
                    Mesh3d(meshes.add(Torus::new(sigil.radius * 0.56, sigil.radius * 0.62))),
                    MeshMaterial3d(sigil_inner_mat.clone()),
                ));
                let tick_mesh = meshes.add(Cuboid::new(0.32, 0.08, sigil.radius * 0.38));
                for k in 0..4 {
                    let angle = (k as f32) * std::f32::consts::FRAC_PI_2;
                    let dir = Vec3::new(angle.sin(), 0.0, angle.cos());
                    parent.spawn((
                        Mesh3d(tick_mesh.clone()),
                        MeshMaterial3d(sigil_gold_mat.clone()),
                        Transform::from_translation(dir * (sigil.radius * 0.85))
                            .with_rotation(Quat::from_rotation_y(angle)),
                    ));
                }
            });
    }

    // 2D-only golden ley-line path from road to Sunken Ley-Shrine
    let shrine_pos = world
        .landmarks
        .iter()
        .find(|l| l.kind == LandmarkKind::WaysideShrine)
        .map(|l| Vec2::new(l.x, l.z));
    if let Some(shrine_xz) = shrine_pos {
        let road_join_x = ValleyWorld::road_center_x(shrine_xz.y + 12.0, world.seed);
        let start_xz = Vec2::new(road_join_x, shrine_xz.y + 12.0);
        let dot_mesh = meshes.add(Cylinder::new(0.45, 0.1));
        for step in 1..8 {
            let t = step as f32 / 8.0;
            let p = start_xz.lerp(shrine_xz, t);
            let py = ValleyWorld::terrain_height(p.x, p.y, world.seed);
            commands.spawn((
                Mesh3d(dot_mesh.clone()),
                MeshMaterial3d(sigil_inner_mat.clone()),
                Transform::from_xyz(p.x, py + 0.22, p.y),
                ScopeTagged(ScopeVisibility::QuillOnly),
            ));
        }
    }

    // 11. Spawn 3D-ONLY Blade View Anomalies (completely hidden in 2D Quill View!)
    spawn_blade_anomalies(&mut commands, world, &mut meshes, &mut materials);

    commands.insert_resource(art);
}

/// Spawns front (+Z), back (-Z), right (+X), and left (-X) textured pixel-art walls for a building story.
#[allow(clippy::too_many_arguments)]
fn spawn_textured_box_walls(
    parent: &mut ChildSpawnerCommands,
    front_mesh: Handle<Mesh>,
    side_mesh: Handle<Mesh>,
    front_mat: Handle<StandardMaterial>,
    side_mat: Handle<StandardMaterial>,
    width: f32,
    _height: f32,
    depth: f32,
    y_center: f32,
) {
    // Front facade (+Z, facing the 2D RPG camera & town square)
    parent.spawn((
        Mesh3d(front_mesh.clone()),
        MeshMaterial3d(front_mat),
        Transform::from_xyz(0.0, y_center, depth * 0.5),
    ));
    // Back wall (-Z)
    parent.spawn((
        Mesh3d(front_mesh),
        MeshMaterial3d(side_mat.clone()),
        Transform::from_xyz(0.0, y_center, -depth * 0.5)
            .with_rotation(Quat::from_rotation_y(std::f32::consts::PI)),
    ));
    // Right wall (+X)
    parent.spawn((
        Mesh3d(side_mesh.clone()),
        MeshMaterial3d(side_mat.clone()),
        Transform::from_xyz(width * 0.5, y_center, 0.0)
            .with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_2)),
    ));
    // Left wall (-X)
    parent.spawn((
        Mesh3d(side_mesh),
        MeshMaterial3d(side_mat),
        Transform::from_xyz(-width * 0.5, y_center, 0.0)
            .with_rotation(Quat::from_rotation_y(-std::f32::consts::FRAC_PI_2)),
    ));
}

/// Builds the two pitched rectangular shingle slopes of a classic 2D RPG gabled roof
/// with the ridge running LEFT-TO-RIGHT (X) so the entire rich shingled front slope faces
/// straight toward the 2D RPG camera (+Z)!
fn build_gable_roof_slopes_mesh(width: f32, height: f32, depth: f32) -> Mesh {
    let hw = width * 0.5;
    let hd = depth * 0.5;
    let eave_drop = -0.25;

    // Outward normals for front (+Z, +Y) and back (-Z, +Y) roof slopes
    let nf = Vec3::new(0.0, hd, height).normalize().to_array();
    let nb = Vec3::new(0.0, hd, -height).normalize().to_array();

    let positions = vec![
        // Front slope (+Z): ridge at (±hw, height, 0), front eave at (±hw, eave_drop, +hd)
        [-hw, height, 0.0],
        [-hw, eave_drop, hd],
        [hw, eave_drop, hd],
        [hw, height, 0.0],
        // Back slope (-Z): ridge at (±hw, height, 0), back eave at (±hw, eave_drop, -hd)
        [hw, height, 0.0],
        [hw, eave_drop, -hd],
        [-hw, eave_drop, -hd],
        [-hw, height, 0.0],
    ];
    let normals = vec![nf, nf, nf, nf, nb, nb, nb, nb];

    let u_rep = (width / 2.2).max(1.0);
    let v_rep = (height / 1.4).max(1.0);
    let uvs = vec![
        [0.0, 0.0],
        [0.0, v_rep],
        [u_rep, v_rep],
        [u_rep, 0.0],
        [0.0, 0.0],
        [0.0, v_rep],
        [u_rep, v_rep],
        [u_rep, 0.0],
    ];
    let indices = vec![
        0, 1, 2, 0, 2, 3, // Front slope (+Z)
        4, 5, 6, 4, 6, 7, // Back slope (-Z)
    ];

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

/// Builds the left (`-X`) and right (`+X`) triangular gable end-walls beneath the left-to-right roof ridge.
fn build_gable_ends_mesh(width: f32, height: f32, depth: f32) -> Mesh {
    let hw = width * 0.5;
    let hd = depth * 0.5;

    let positions = vec![
        // Right gable (+X)
        [hw, 0.0, hd],
        [hw, 0.0, -hd],
        [hw, height, 0.0],
        // Left gable (-X)
        [-hw, 0.0, -hd],
        [-hw, 0.0, hd],
        [-hw, height, 0.0],
    ];
    let normals = vec![
        [1.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [-1.0, 0.0, 0.0],
        [-1.0, 0.0, 0.0],
        [-1.0, 0.0, 0.0],
    ];
    let uvs = vec![
        [0.0, 1.0],
        [1.0, 1.0],
        [0.5, 0.0],
        [0.0, 1.0],
        [1.0, 1.0],
        [0.5, 0.0],
    ];
    let indices = vec![0, 1, 2, 3, 4, 5];

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}

fn spawn_wayside_shrine(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    stone_mat: Handle<StandardMaterial>,
    pos: Vec3,
) {
    let pillar = meshes.add(Cuboid::new(0.95, 4.6, 0.95));
    let dais = meshes.add(Cylinder::new(4.2, 0.7));
    let lintel = meshes.add(Cuboid::new(5.4, 0.8, 1.25));

    commands
        .spawn((
            Transform::from_translation(pos),
            Visibility::Visible,
            DepthExtrudeMorph {
                base_scale: Vec3::ONE,
                base_yaw: 0.0,
                flat_z: 0.40,
                quill_tilt_x: 0.0,
            },
        ))
        .with_children(|p| {
            p.spawn((
                Mesh3d(dais),
                MeshMaterial3d(stone_mat.clone()),
                Transform::from_xyz(0.0, 0.3, 0.0),
            ));
            p.spawn((
                Mesh3d(pillar.clone()),
                MeshMaterial3d(stone_mat.clone()),
                Transform::from_xyz(-2.1, 2.6, 0.0),
            ));
            p.spawn((
                Mesh3d(pillar.clone()),
                MeshMaterial3d(stone_mat.clone()),
                Transform::from_xyz(2.1, 2.6, 0.0),
            ));
            p.spawn((
                Mesh3d(lintel),
                MeshMaterial3d(stone_mat.clone()),
                Transform::from_xyz(0.0, 5.1, 0.0),
            ));
            for i in 0..5 {
                let a = (i as f32) * std::f32::consts::TAU / 5.0 + 0.4;
                p.spawn((
                    Mesh3d(pillar.clone()),
                    MeshMaterial3d(stone_mat.clone()),
                    Transform::from_xyz(a.cos() * 5.8, 1.5, a.sin() * 5.8)
                        .with_scale(Vec3::new(0.75, 0.65, 0.75)),
                ));
            }
        });
}

fn spawn_watchpost(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    stone_mat: Handle<StandardMaterial>,
    roof_mat: Handle<StandardMaterial>,
    pos: Vec3,
) {
    commands
        .spawn((
            Transform::from_translation(pos),
            Visibility::Visible,
            DepthExtrudeMorph {
                base_scale: Vec3::ONE,
                base_yaw: 0.0,
                flat_z: 0.40,
                quill_tilt_x: 0.0,
            },
        ))
        .with_children(|p| {
            p.spawn((
                Mesh3d(meshes.add(Cylinder::new(3.2, 11.0))),
                MeshMaterial3d(stone_mat.clone()),
                Transform::from_xyz(0.0, 5.5, 0.0),
            ));
            p.spawn((
                Mesh3d(meshes.add(Cylinder::new(3.7, 1.4))),
                MeshMaterial3d(stone_mat),
                Transform::from_xyz(0.0, 11.4, 0.0),
            ));
            p.spawn((
                Mesh3d(meshes.add(Cone::new(4.1, 4.5))),
                MeshMaterial3d(roof_mat),
                Transform::from_xyz(0.0, 14.3, 0.0),
            ));
        });
}

fn spawn_colossal_citadel(
    commands: &mut Commands,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
    pos: Vec3,
) {
    // Crisp dark-slate Gothic castle silhouette (fog_enabled: false so it towers dramatically above valley mist!)
    let citadel_stone = materials.add(StandardMaterial {
        base_color: Color::srgb(0.15, 0.16, 0.25),
        emissive: LinearRgba::new(0.03, 0.035, 0.065, 1.0),
        perceptual_roughness: 0.88,
        fog_enabled: false,
        ..default()
    });
    let citadel_spire = materials.add(StandardMaterial {
        base_color: Color::srgb(0.09, 0.10, 0.17),
        emissive: LinearRgba::new(0.015, 0.02, 0.04, 1.0),
        perceptual_roughness: 0.85,
        fog_enabled: false,
        ..default()
    });
    // Fog-piercing warm amber cathedral & tower windows visible across the entire valley!
    let citadel_window = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.86, 0.48),
        emissive: LinearRgba::new(7.5, 4.4, 1.25, 1.0),
        unlit: true,
        fog_enabled: false,
        ..default()
    });
    // Luminous moonlit storm-cloud backdrop behind the Citadel peak (creates unmistakable concept-art contrast!)
    let sky_glow_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.62, 0.63, 0.74),
        emissive: LinearRgba::new(0.45, 0.46, 0.60, 1.0),
        unlit: true,
        fog_enabled: false,
        ..default()
    });
    let corruption_ring_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.68, 0.18, 0.34),
        emissive: LinearRgba::new(3.2, 0.5, 0.95, 1.0),
        unlit: true,
        fog_enabled: false,
        ..default()
    });

    commands
        .spawn((
            Transform::from_translation(pos),
            Visibility::Visible,
            ScopeTagged(ScopeVisibility::Shared),
        ))
        .with_children(|p| {
            // Soft luminous cloud-moon disc high behind the Citadel spires so the silhouette cuts razor-sharp!
            p.spawn((
                Mesh3d(meshes.add(Sphere::new(95.0))),
                MeshMaterial3d(sky_glow_mat),
                Transform::from_xyz(-8.0, 145.0, -95.0).with_scale(Vec3::new(1.4, 1.05, 0.25)),
            ));

            // Massive lower bastion & terraced ramparts clinging to the mountain peak
            p.spawn((
                Mesh3d(meshes.add(Cuboid::new(84.0, 48.0, 56.0))),
                MeshMaterial3d(citadel_stone.clone()),
                Transform::from_xyz(0.0, 14.0, 0.0),
            ));
            p.spawn((
                Mesh3d(meshes.add(Cuboid::new(54.0, 66.0, 44.0))),
                MeshMaterial3d(citadel_stone.clone()),
                Transform::from_xyz(-4.0, 50.0, -2.0),
            ));

            // COLOSSAL CENTRAL CATHEDRAL KEEP + NEEDLE SPIRE
            p.spawn((
                Mesh3d(meshes.add(Cylinder::new(15.5, 108.0))),
                MeshMaterial3d(citadel_stone.clone()),
                Transform::from_xyz(-3.0, 96.0, 0.0),
            ));
            p.spawn((
                Mesh3d(meshes.add(Cone::new(18.0, 68.0))),
                MeshMaterial3d(citadel_spire.clone()),
                Transform::from_xyz(-3.0, 180.0, 0.0),
            ));
            p.spawn((
                Mesh3d(meshes.add(Cone::new(3.8, 32.0))),
                MeshMaterial3d(citadel_spire.clone()),
                Transform::from_xyz(-3.0, 220.0, 0.0),
            ));

            // Asymmetric cluster of Gothic flanking towers & spires
            let towers: &[(f32, f32, f32, f32, f32)] = &[
                (26.0, 12.0, 10.0, 84.0, 48.0),
                (-28.0, 10.0, 10.5, 76.0, 44.0),
                (40.0, -6.0, 8.2, 60.0, 36.0),
                (-42.0, -6.0, 8.8, 64.0, 34.0),
                (14.0, -18.0, 9.2, 96.0, 50.0),
                (-18.0, -18.0, 9.4, 90.0, 48.0),
            ];
            for &(tx, tz, tr, sh, sph) in towers {
                p.spawn((
                    Mesh3d(meshes.add(Cylinder::new(tr, sh))),
                    MeshMaterial3d(citadel_stone.clone()),
                    Transform::from_xyz(tx, 20.0 + sh * 0.5, tz),
                ));
                p.spawn((
                    Mesh3d(meshes.add(Cone::new(tr * 1.18, sph))),
                    MeshMaterial3d(citadel_spire.clone()),
                    Transform::from_xyz(tx, 20.0 + sh + sph * 0.5, tz),
                ));
            }

            // Bold illuminated amber cathedral windows & rose window shining across the valley!
            let win_mesh = meshes.add(Cuboid::new(2.6, 5.8, 0.8));
            let rose_win = meshes.add(Sphere::new(4.2));
            p.spawn((
                Mesh3d(rose_win),
                MeshMaterial3d(citadel_window.clone()),
                Transform::from_xyz(-3.0, 84.0, 15.8).with_scale(Vec3::new(1.0, 1.2, 0.3)),
            ));
            let win_coords: &[(f32, f32, f32)] = &[
                (-3.0, 126.0, 15.8),
                (-3.0, 106.0, 15.8),
                (-3.0, 62.0, 22.5),
                (26.0, 88.0, 22.4),
                (26.0, 64.0, 22.4),
                (-28.0, 76.0, 20.8),
                (-28.0, 54.0, 20.8),
                (-12.0, 54.0, 22.5),
                (10.0, 48.0, 22.5),
                (22.0, 28.0, 28.6),
                (-22.0, 26.0, 28.6),
                (0.0, 26.0, 28.6),
            ];
            for &(wx, wy, wz) in win_coords {
                p.spawn((
                    Mesh3d(win_mesh.clone()),
                    MeshMaterial3d(citadel_window.clone()),
                    Transform::from_xyz(wx, wy, wz),
                ));
            }
        });

    commands
        .spawn((
            Transform::from_translation(pos + Vec3::new(-3.0, 192.0, 0.0)),
            Visibility::Hidden,
            ScopeTagged(ScopeVisibility::BladeOnly),
        ))
        .with_children(|p| {
            p.spawn((
                Mesh3d(meshes.add(Torus::new(28.0, 30.8))),
                MeshMaterial3d(corruption_ring_mat.clone()),
                Transform::from_rotation(Quat::from_euler(EulerRot::XYZ, 0.25, 0.0, 0.18)),
            ));
            p.spawn((
                Mesh3d(meshes.add(Torus::new(42.0, 44.0))),
                MeshMaterial3d(corruption_ring_mat),
                Transform::from_rotation(Quat::from_euler(EulerRot::XYZ, -0.32, 0.2, -0.14)),
            ));
        });
}

fn spawn_blade_anomalies(
    commands: &mut Commands,
    world: &ValleyWorld,
    meshes: &mut ResMut<Assets<Mesh>>,
    materials: &mut ResMut<Assets<StandardMaterial>>,
) {
    let obsidian_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.05, 0.04, 0.09),
        perceptual_roughness: 0.35,
        metallic: 0.3,
        ..default()
    });
    let rift_core_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.95, 0.22, 0.42),
        emissive: LinearRgba::new(4.5, 0.65, 1.35, 1.0),
        unlit: true,
        ..default()
    });
    let watcher_cloak_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.03, 0.03, 0.06),
        perceptual_roughness: 0.95,
        ..default()
    });
    let watcher_eye_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.95, 0.92, 0.78),
        emissive: LinearRgba::new(5.0, 4.2, 2.5, 1.0),
        unlit: true,
        ..default()
    });
    let beacon_fire_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.58, 0.14),
        emissive: LinearRgba::new(6.0, 2.4, 0.4, 1.0),
        unlit: true,
        ..default()
    });

    let shard_mesh = meshes.add(Sphere::new(0.9).mesh().ico(0).unwrap());

    for (idx, a) in world.blade_anomalies.iter().enumerate() {
        let base = Vec3::new(a.x, a.y, a.z);
        match a.kind {
            AnomalyKind::CursedMonolith => {
                commands
                    .spawn((
                        Transform::from_translation(base),
                        Visibility::Hidden,
                        ScopeTagged(ScopeVisibility::BladeOnly),
                    ))
                    .with_children(|p| {
                        p.spawn((
                            Mesh3d(meshes.add(Cone::new(2.1, a.height))),
                            MeshMaterial3d(obsidian_mat.clone()),
                            Transform::from_xyz(0.0, a.height * 0.48, 0.0)
                                .with_rotation(Quat::from_euler(EulerRot::XYZ, 0.05, 0.3, -0.04)),
                        ));
                        p.spawn((
                            Mesh3d(meshes.add(Cone::new(1.15, a.height * 0.58))),
                            MeshMaterial3d(obsidian_mat.clone()),
                            Transform::from_xyz(1.9, a.height * 0.25, -0.8)
                                .with_rotation(Quat::from_euler(EulerRot::XYZ, -0.14, 0.7, 0.18)),
                        ));
                        p.spawn((
                            Mesh3d(shard_mesh.clone()),
                            MeshMaterial3d(rift_core_mat.clone()),
                            Transform::from_xyz(0.0, a.height * 0.52, 0.0)
                                .with_scale(Vec3::new(1.1, 2.6, 1.1)),
                        ));
                        p.spawn((
                            PointLight {
                                color: Color::srgb(0.85, 0.18, 0.42),
                                intensity: 160_000.0,
                                range: 30.0,
                                shadows_enabled: false,
                                ..default()
                            },
                            Transform::from_xyz(0.0, a.height * 0.45, 0.0),
                        ));
                    });

                for k in 0..4 {
                    let phase = (k as f32) * std::f32::consts::FRAC_PI_2 + idx as f32;
                    commands.spawn((
                        Mesh3d(shard_mesh.clone()),
                        MeshMaterial3d(obsidian_mat.clone()),
                        Transform::from_translation(base + Vec3::Y * 5.0)
                            .with_scale(Vec3::new(0.45, 1.25, 0.45)),
                        Visibility::Hidden,
                        ScopeTagged(ScopeVisibility::BladeOnly),
                        AnomalyOrbitShard {
                            center: base,
                            radius: 3.4 + (k as f32) * 0.45,
                            height_offset: 3.5 + (k as f32) * 2.2,
                            speed: 0.7 + (k as f32) * 0.18,
                            phase,
                        },
                    ));
                }
            }
            AnomalyKind::RidgeWatcher => {
                let look_yaw = (-a.x).atan2(-a.z + 20.0);
                commands
                    .spawn((
                        Transform::from_translation(base)
                            .with_rotation(Quat::from_rotation_y(look_yaw)),
                        Visibility::Hidden,
                        ScopeTagged(ScopeVisibility::BladeOnly),
                    ))
                    .with_children(|p| {
                        p.spawn((
                            Mesh3d(meshes.add(Cone::new(5.8, a.height))),
                            MeshMaterial3d(watcher_cloak_mat.clone()),
                            Transform::from_xyz(0.0, a.height * 0.5, 0.0),
                        ));
                        p.spawn((
                            Mesh3d(meshes.add(Sphere::new(2.7))),
                            MeshMaterial3d(watcher_cloak_mat.clone()),
                            Transform::from_xyz(0.0, a.height * 0.88, 0.5),
                        ));
                        let eye = meshes.add(Sphere::new(0.42));
                        p.spawn((
                            Mesh3d(eye.clone()),
                            MeshMaterial3d(watcher_eye_mat.clone()),
                            Transform::from_xyz(-0.9, a.height * 0.89, 2.75),
                        ));
                        p.spawn((
                            Mesh3d(eye),
                            MeshMaterial3d(watcher_eye_mat.clone()),
                            Transform::from_xyz(0.9, a.height * 0.89, 2.75),
                        ));
                    });
            }
            AnomalyKind::SignalBeacon => {
                commands
                    .spawn((
                        Transform::from_translation(base),
                        Visibility::Hidden,
                        ScopeTagged(ScopeVisibility::BladeOnly),
                    ))
                    .with_children(|p| {
                        p.spawn((
                            Mesh3d(meshes.add(Cylinder::new(2.2, 6.5))),
                            MeshMaterial3d(obsidian_mat.clone()),
                            Transform::from_xyz(0.0, 3.25, 0.0),
                        ));
                        p.spawn((
                            Mesh3d(meshes.add(Cone::new(2.6, 8.5))),
                            MeshMaterial3d(beacon_fire_mat.clone()),
                            Transform::from_xyz(0.0, 9.8, 0.0),
                            SignalFlame {
                                base_scale: Vec3::ONE,
                                phase: idx as f32,
                            },
                        ));
                        p.spawn((
                            PointLight {
                                color: Color::srgb(1.0, 0.55, 0.18),
                                intensity: 420_000.0,
                                range: 65.0,
                                shadows_enabled: false,
                                ..default()
                            },
                            Transform::from_xyz(0.0, 10.5, 0.0),
                        ));
                    });
            }
        }
    }
}

/// Continuously unfolds flat 2D pixel-art facades (`scale.z = flat_z`, tilted toward 3/4 camera)
/// into full upright 3D architecture (`scale.z = 1.0`, `tilt_x = 0.0`) during the `Tab` dive!
fn update_depth_extrude_unfold(
    rig: Res<PlayerRig>,
    mut query: Query<(&DepthExtrudeMorph, &mut Transform)>,
    mut lantern_lights: Query<&mut PointLight, With<TownLanternLight>>,
) {
    let s = rig.eased_dive();
    // Smooth depth unfold curve: stays flat at t=0, unfolds crisply into full 3D by t=0.85
    let unfold = ((s - 0.05) / 0.82).clamp(0.0, 1.0);
    let unfold_ease = unfold * unfold * (3.0 - 2.0 * unfold);

    for mut light in &mut lantern_lights {
        light.intensity = 48_000.0 * unfold_ease;
    }

    for (morph, mut tf) in &mut query {
        let z_factor = morph.flat_z + (1.0 - morph.flat_z) * unfold_ease;
        tf.scale = Vec3::new(
            morph.base_scale.x,
            morph.base_scale.y,
            morph.base_scale.z * z_factor,
        );
        let tilt_x = morph.quill_tilt_x * (1.0 - unfold_ease);
        // Perfectly square/parallel in 2D Quill View (yaw = 0.0), settling into natural angles in 3D Blade View!
        let yaw = morph.base_yaw * unfold_ease;
        tf.rotation = Quat::from_euler(EulerRot::YXZ, yaw, tilt_x, 0.0);
    }
}

fn update_scope_visibility(rig: Res<PlayerRig>, mut query: Query<(&ScopeTagged, &mut Visibility)>) {
    let t = rig.dive_t;
    for (tag, mut vis) in &mut query {
        let target = match tag.0 {
            ScopeVisibility::Shared => Visibility::Inherited,
            ScopeVisibility::QuillOnly => {
                if t < 0.42 {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                }
            }
            ScopeVisibility::BladeOnly => {
                if t > 0.25 {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                }
            }
        };
        if *vis != target {
            *vis = target;
        }
    }
}

fn animate_anomalies(
    time: Res<Time>,
    mut shard_q: Query<(&AnomalyOrbitShard, &mut Transform)>,
    mut flame_q: Query<(&SignalFlame, &mut Transform), Without<AnomalyOrbitShard>>,
) {
    let t = time.elapsed_secs();

    for (shard, mut tf) in &mut shard_q {
        let a = t * shard.speed + shard.phase;
        let bob = (t * 1.9 + shard.phase).sin() * 0.55;
        tf.translation = shard.center
            + Vec3::new(
                a.cos() * shard.radius,
                shard.height_offset + bob,
                a.sin() * shard.radius,
            );
        tf.rotation = Quat::from_euler(EulerRot::YXZ, a * 1.4, a * 0.7, 0.25);
    }

    for (flame, mut tf) in &mut flame_q {
        let flicker = 1.0 + (t * 9.3 + flame.phase).sin() * 0.12 + (t * 17.1).cos() * 0.08;
        tf.scale = Vec3::new(
            flame.base_scale.x * (0.94 + flicker * 0.08),
            flame.base_scale.y * flicker,
            flame.base_scale.z * (0.94 + flicker * 0.08),
        );
    }
}

/// Builds the procedural vertex-colored terrain mesh featuring Oakhaven's warm cobblestone town square,
/// meadow tiles, winding valley road, pine slopes, and colossal northern mountain massif.
fn build_terrain_mesh(world: &ValleyWorld) -> Mesh {
    let nx: usize = 180;
    let nz: usize = 230;
    let x_min = -195.0_f32;
    let x_max = 195.0_f32;
    let z_min = -405.0_f32;
    let z_max = 150.0_f32;

    let mut positions = Vec::with_capacity(nx * nz);
    let mut normals = Vec::with_capacity(nx * nz);
    let mut uvs = Vec::with_capacity(nx * nz);
    let mut colors = Vec::with_capacity(nx * nz);

    let dx = (x_max - x_min) / (nx - 1) as f32;
    let dz = (z_max - z_min) / (nz - 1) as f32;

    for iz in 0..nz {
        let z = z_min + iz as f32 * dz;
        for ix in 0..nx {
            let x = x_min + ix as f32 * dx;
            let y = ValleyWorld::terrain_height(x, z, world.seed);
            positions.push([x, y, z]);

            let eps = 1.15;
            let hl = ValleyWorld::terrain_height(x - eps, z, world.seed);
            let hr = ValleyWorld::terrain_height(x + eps, z, world.seed);
            let hd = ValleyWorld::terrain_height(x, z - eps, world.seed);
            let hu = ValleyWorld::terrain_height(x, z + eps, world.seed);
            let n = Vec3::new(hl - hr, 2.0 * eps, hd - hu).normalize();
            normals.push(n.to_array());

            // Repeating world-space pixel tile UVs (each tile = ~2.5 world units -> crisp 16-bit tiles!)
            uvs.push([x * 0.36, z * 0.36]);

            // Snap biome transitions cleanly onto a 2.0-unit 2D RPG tile grid (crisp Pokemon/Stardew edges!)
            let tile_x = (x * 0.5).round() * 2.0;
            let tile_z = (z * 0.5).round() * 2.0;
            let road_d = ValleyWorld::road_distance(tile_x, tile_z, world.seed);
            let town_d = ValleyWorld::town_plaza_distance(tile_x, tile_z, world.seed);
            let patch = quillnblade_core::rng::fbm_2d(
                tile_x * 0.055,
                tile_z * 0.055,
                world.seed ^ 0x55AA_1234,
                3,
            );
            let slope = 1.0 - n.y.clamp(0.0, 1.0);

            // Clean Stardew/Pokemon emerald meadow palette (two crisp grass tones instead of blurry noise)
            let grass_bright = Vec3::new(0.15, 0.32, 0.18);
            let grass_deep = Vec3::new(0.10, 0.21, 0.16);
            let mut col = if patch > 0.52 {
                grass_bright
            } else {
                grass_deep
            };

            let forest_t = ((road_d - 20.0) / 36.0).clamp(0.0, 1.0);
            let forest_col = Vec3::new(0.13, 0.25, 0.15);
            col = col.lerp(forest_col, forest_t * 0.72);

            let rock_t =
                (((y - 34.0) / 38.0).clamp(0.0, 1.0)).max((slope * 2.8 - 0.35).clamp(0.0, 1.0));
            let rock_dark = Vec3::new(0.19, 0.21, 0.29);
            let rock_light = Vec3::new(0.30, 0.34, 0.44);
            let rock_col = rock_dark.lerp(rock_light, patch);
            col = col.lerp(rock_col, rock_t);

            if y > 105.0 {
                let frost = ((y - 105.0) / 75.0).clamp(0.0, 0.65) * (0.4 + 0.6 * patch);
                col = col.lerp(Vec3::new(0.46, 0.50, 0.60), frost);
            }

            // Crisp tile-snapped dirt/cobble valley road with clean darker curb edge
            if road_d < 4.5 && z > -158.0 && z < 134.0 {
                let curb = if road_d > 3.2 { 0.84 } else { 1.0 };
                let checker = (((tile_x * 0.5) as i32 + (tile_z * 0.5) as i32) & 1) as f32;
                let road_col =
                    Vec3::new(0.62, 0.53, 0.38).lerp(Vec3::new(0.68, 0.59, 0.43), checker) * curb;
                col = road_col;
            }

            // Crisp tile-snapped Oakhaven cobblestone square with clean stone border!
            if town_d < 13.8 {
                let border = if town_d > 12.2 { 0.78 } else { 1.0 };
                let checker = (((tile_x * 0.5) as i32 + (tile_z * 0.5) as i32) & 1) as f32;
                let cobble_col =
                    Vec3::new(0.43, 0.37, 0.37).lerp(Vec3::new(0.49, 0.44, 0.4), checker) * border;
                let lane = (1. - road_d / 4.5).clamp(0., 1.);
                col = cobble_col.lerp(Vec3::new(0.63, 0.49, 0.34), lane * 0.75);
                // Contact wash under walls, visible even in flat map lighting.
                for house in &world.cottages {
                    let local = Vec2::new(x - house.x, z - house.z).abs() / house.scale;
                    let footprint = if house.style == CottageStyle::Tavern {
                        Vec2::new(3.4, 2.8)
                    } else {
                        Vec2::new(2.5, 2.3)
                    };
                    let edge = (local - footprint).max(Vec2::ZERO).length();
                    col *= 0.49 + 0.51 * (edge / 2.3).min(1.);
                }
            }

            colors.push([col.x, col.y, col.z, 1.0]);
        }
    }

    let mut indices = Vec::with_capacity((nx - 1) * (nz - 1) * 6);
    for iz in 0..(nz - 1) {
        for ix in 0..(nx - 1) {
            let i0 = (iz * nx + ix) as u32;
            let i1 = i0 + 1;
            let i2 = i0 + nx as u32;
            let i3 = i2 + 1;

            indices.push(i0);
            indices.push(i2);
            indices.push(i1);

            indices.push(i1);
            indices.push(i2);
            indices.push(i3);
        }
    }

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, colors);
    mesh.insert_indices(Indices::U32(indices));
    mesh
}
