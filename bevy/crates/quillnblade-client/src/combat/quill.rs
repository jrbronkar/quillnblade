use bevy::prelude::*;
use bevy::window::PrimaryWindow;
use quillnblade_core::{
    ConcentrationSpell, INK_RAMPART_HALF_THICKNESS, InkStrokeKind, LEY_ANCHOR_XZ, SENTINEL_RADIUS,
    ScopeVisibility, SentinelPhase, ValleyWorld, classify_stroke, point_to_segment_dist,
};

use crate::camera::{MainWorldCamera, PlayerRig, ValleyWorldRes};
use crate::combat::state::{
    CinderSigilEntity, CombatState, CombatVfx, InkRampartEntity, StrokePreviewDot,
};
use crate::post_process::{LOW_RES_HEIGHT, LOW_RES_WIDTH};
use crate::world_render::ScopeTagged;

/// Intersects the current window cursor through the offscreen 480x270 world camera
/// onto the valley terrain surface.
fn cursor_ground_xz(
    window: &Window,
    camera: &Camera,
    cam_tf: &GlobalTransform,
    world: &ValleyWorld,
    approx_y: f32,
) -> Option<[f32; 2]> {
    let cursor = window.cursor_position()?;
    let lowres = Vec2::new(
        cursor.x * (LOW_RES_WIDTH as f32) / window.width().max(1.0),
        cursor.y * (LOW_RES_HEIGHT as f32) / window.height().max(1.0),
    );
    let ray = camera.viewport_to_world(cam_tf, lowres).ok()?;
    if ray.direction.y.abs() < 1e-4 {
        return None;
    }

    // Refine height over 3 iterations so sloped terrain picks accurately.
    let mut y = approx_y;
    let mut hit = [0.0_f32; 2];
    for _ in 0..3 {
        let t = (y - ray.origin.y) / ray.direction.y;
        if t <= 0.0 || t > 600.0 {
            return None;
        }
        let p = ray.origin + *ray.direction * t;
        hit = [p.x, p.z];
        y = ValleyWorld::terrain_height(hit[0], hit[1], world.seed);
    }
    Some(hit)
}

#[allow(clippy::too_many_arguments)]
pub fn handle_quill_drawing_input(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    rig: Res<PlayerRig>,
    world_res: Res<ValleyWorldRes>,
    mut combat: ResMut<CombatState>,
    window_q: Query<&Window, With<PrimaryWindow>>,
    cam_q: Query<(&Camera, &GlobalTransform), With<MainWorldCamera>>,
    preview_q: Query<Entity, With<StrokePreviewDot>>,
    rampart_q: Query<(Entity, &InkRampartEntity)>,
    sigil_q: Query<(Entity, &CinderSigilEntity)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // Only allow 2D Quill input when actually in Quill View and alive.
    if rig.dive_t >= 0.35 || combat.is_player_dead() {
        if combat.drawing {
            combat.drawing = false;
            combat.stroke_points.clear();
            for e in &preview_q {
                commands.entity(e).despawn();
            }
        }
        return;
    }

    let (Ok(window), Ok((camera, cam_tf))) = (window_q.single(), cam_q.single()) else {
        return;
    };
    let world = &world_res.0;
    let player_xz = [rig.pos.x, rig.pos.z];

    // Right-click cancels an in-progress stroke, OR performs a 2D Planar Sword Cleave!
    if mouse.just_pressed(MouseButton::Right) {
        if combat.drawing {
            combat.drawing = false;
            combat.stroke_points.clear();
            for e in &preview_q {
                commands.entity(e).despawn();
            }
            return;
        }
        if combat.blade_swing_cooldown <= 0.0 && combat.resources.spend_stamina(16.0) {
            combat.blade_swing_cooldown = 0.50;
            let py = ValleyWorld::terrain_height(player_xz[0], player_xz[1], world.seed);
            spawn_vfx(
                &mut commands,
                &mut meshes,
                &mut materials,
                Vec3::new(player_xz[0], py + 0.55, player_xz[1]),
                Color::srgb(0.84, 0.92, 1.0),
                Vec3::new(1.4, 0.14, 1.4),
                Vec3::new(5.8, 0.14, 5.8),
                0.24,
                0.2,
            );

            // Cleave can sever the 2D Healing Ley-Line if standing near it!
            if combat.sentinel.ley_line_intact() {
                let d_ley = point_to_segment_dist(player_xz, combat.sentinel.pos, LEY_ANCHOR_XZ);
                if d_ley <= 3.8 && combat.sentinel.sever_ley_line() {
                    combat.set_banner("PLANAR CLEAVE SEVERED LEY-LINE! (18s)", 2.2);
                }
            }

            if combat.sentinel.is_alive() {
                let dist = (combat.sentinel.pos[0] - player_xz[0])
                    .hypot(combat.sentinel.pos[1] - player_xz[1]);
                if dist <= 4.4 + SENTINEL_RADIUS {
                    let inside_sigil = sigil_q.iter().any(|(_, s)| {
                        (combat.sentinel.pos[0] - s.center[0])
                            .hypot(combat.sentinel.pos[1] - s.center[1])
                            <= s.radius + SENTINEL_RADIUS
                    });
                    let mult: f32 = if inside_sigil { 1.25 } else { 1.0 }
                        * if combat.sentinel.phase == SentinelPhase::Staggered {
                            1.3
                        } else {
                            1.0
                        };
                    let dmg = (16.0_f32 * mult).round();
                    combat.sentinel.take_damage(dmg);
                    combat.resources.add_ink_progress(0.35);
                    combat.set_banner(format!("2D PLANAR CLEAVE ({dmg:.0})"), 1.2);
                }
            }
        }
    }

    // 1 or Middle-Click: 2D Radial Torch Flare (ignites nearby Cinder Sigils & sears enemies!)
    if (keys.just_pressed(KeyCode::Digit1) || mouse.just_pressed(MouseButton::Middle))
        && combat.torch_cooldown <= 0.0
        && combat.resources.spend_stamina(14.0)
    {
        combat.torch_cooldown = 0.75;
        combat.combat_dread = 0.0;
        let py = ValleyWorld::terrain_height(player_xz[0], player_xz[1], world.seed);
        spawn_vfx(
            &mut commands,
            &mut meshes,
            &mut materials,
            Vec3::new(player_xz[0], py + 0.45, player_xz[1]),
            Color::srgb(1.0, 0.52, 0.12),
            Vec3::new(1.2, 0.22, 1.2),
            Vec3::new(5.4, 0.85, 5.4),
            0.30,
            0.8,
        );

        let mut ignited = false;
        for (entity, sigil) in &sigil_q {
            let d = (player_xz[0] - sigil.center[0]).hypot(player_xz[1] - sigil.center[1]);
            if d <= sigil.radius + 3.2 {
                ignited = true;
                commands.entity(entity).despawn();
                combat.push_fire_burst(sigil.center, sigil.radius, true);
                let sy = ValleyWorld::terrain_height(sigil.center[0], sigil.center[1], world.seed);
                spawn_vfx(
                    &mut commands,
                    &mut meshes,
                    &mut materials,
                    Vec3::new(sigil.center[0], sy + 0.5, sigil.center[1]),
                    Color::srgb(1.0, 0.42, 0.08),
                    Vec3::new(sigil.radius * 0.9, 0.8, sigil.radius * 0.9),
                    Vec3::new(sigil.radius * 2.4, 5.5, sigil.radius * 2.4),
                    0.55,
                    3.2,
                );
                if combat.sentinel.is_alive() {
                    let sd = (combat.sentinel.pos[0] - sigil.center[0])
                        .hypot(combat.sentinel.pos[1] - sigil.center[1]);
                    if sd <= sigil.radius + SENTINEL_RADIUS + 1.4 {
                        combat.sentinel.take_damage(58.0);
                        combat.sentinel.apply_stagger(2.2);
                        combat.set_banner("CINDER SIGIL DETONATED! (58 + STAGGER)", 2.2);
                    } else {
                        combat.set_banner("CINDER SIGIL IGNITED!", 1.5);
                    }
                }
            }
        }

        if !ignited {
            combat.push_fire_burst(player_xz, 2.2, false);
            if combat.sentinel.is_alive() {
                let d = (combat.sentinel.pos[0] - player_xz[0])
                    .hypot(combat.sentinel.pos[1] - player_xz[1]);
                if d <= 3.6 + SENTINEL_RADIUS {
                    combat.sentinel.take_damage(10.0);
                    combat.set_banner("2D TORCH FLARE (10)", 1.0);
                }
            }
        }
    }

    if mouse.just_pressed(MouseButton::Left)
        && let Some(pt) = cursor_ground_xz(window, camera, cam_tf, world, rig.pos.y)
    {
        combat.drawing = true;
        combat.stroke_points.clear();
        combat.stroke_points.push(pt);
        spawn_preview_dot(&mut commands, &mut meshes, &mut materials, world, pt);
    }

    if combat.drawing
        && mouse.pressed(MouseButton::Left)
        && let Some(pt) = cursor_ground_xz(window, camera, cam_tf, world, rig.pos.y)
    {
        let should_add = combat
            .stroke_points
            .last()
            .is_none_or(|prev| (pt[0] - prev[0]).hypot(pt[1] - prev[1]) >= 0.45);
        if should_add && combat.stroke_points.len() < 48 {
            combat.stroke_points.push(pt);
            spawn_preview_dot(&mut commands, &mut meshes, &mut materials, world, pt);
        }
    }

    if combat.drawing && mouse.just_released(MouseButton::Left) {
        combat.drawing = false;
        for e in &preview_q {
            commands.entity(e).despawn();
        }
        let points = std::mem::take(&mut combat.stroke_points);
        let Some(stroke) = classify_stroke(&points) else {
            return;
        };

        match stroke {
            InkStrokeKind::ClickSlash { pos } => {
                resolve_click_slash(
                    &mut commands,
                    &mut combat,
                    world,
                    pos,
                    &mut meshes,
                    &mut materials,
                );
            }
            InkStrokeKind::InkRampart {
                start,
                end,
                center,
                length,
                yaw,
            } => {
                if !combat.resources.spend_ink(1) {
                    combat.set_banner("OUT OF INK — PARRY OR STRIKE IN 3D!", 1.8);
                    return;
                }
                // Cap active local Ink Ramparts to 2 (oldest crumbles back to ink).
                let existing: Vec<(Entity, f32)> = rampart_q
                    .iter()
                    .filter(|(_, r)| !r.remote)
                    .map(|(e, r)| (e, r.remaining))
                    .collect();
                if existing.len() >= 2
                    && let Some((oldest, _)) = existing
                        .iter()
                        .min_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal))
                {
                    commands.entity(*oldest).despawn();
                }

                let net_id = combat.next_net_id();
                spawn_ink_rampart(
                    &mut commands,
                    &mut meshes,
                    &mut materials,
                    world,
                    net_id,
                    false,
                    start,
                    end,
                    center,
                    length,
                    yaw,
                );
                combat.set_banner("INK RAMPART RAISED!", 1.5);
            }
            InkStrokeKind::CinderSigil { center, radius } => {
                if !combat.resources.spend_ink(1) {
                    combat.set_banner("OUT OF INK — PARRY OR STRIKE IN 3D!", 1.8);
                    return;
                }
                // Cap active local Cinder Sigils to 2.
                let existing: Vec<(Entity, f32)> = sigil_q
                    .iter()
                    .filter(|(_, s)| !s.remote)
                    .map(|(e, s)| (e, s.remaining))
                    .collect();
                if existing.len() >= 2
                    && let Some((oldest, _)) = existing
                        .iter()
                        .min_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal))
                {
                    commands.entity(*oldest).despawn();
                }

                let net_id = combat.next_net_id();
                spawn_cinder_sigil(
                    &mut commands,
                    &mut meshes,
                    &mut materials,
                    world,
                    net_id,
                    false,
                    center,
                    radius,
                );
                combat.set_banner("CINDER SIGIL INSCRIBED — IGNITE WITH [1] TORCH!", 2.2);
            }
        }
    }
}

fn resolve_click_slash(
    commands: &mut Commands,
    combat: &mut CombatState,
    world: &ValleyWorld,
    pos: [f32; 2],
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    // 1. Clicking the Hollow Sentinel's 2D Cast Shadow casts Shadow Pin (Concentration, 1 Ink).
    if combat.sentinel.is_alive() {
        let shadow = combat.sentinel.shadow_center();
        let dist_shadow = (pos[0] - shadow[0]).hypot(pos[1] - shadow[1]);
        if dist_shadow <= 2.35 {
            if !combat.resources.spend_ink(1) {
                combat.set_banner("OUT OF INK — PARRY OR STRIKE IN 3D!", 1.8);
                return;
            }
            combat.resources.concentration = Some(ConcentrationSpell::ShadowPin { remaining: 5.0 });
            combat.sentinel.apply_stagger(5.0);
            let y = ValleyWorld::terrain_height(shadow[0], shadow[1], world.seed);
            spawn_vfx(
                commands,
                meshes,
                materials,
                Vec3::new(shadow[0], y + 0.15, shadow[1]),
                Color::srgb(0.35, 0.92, 0.88),
                Vec3::new(0.6, 0.15, 0.6),
                Vec3::new(3.2, 2.8, 3.2),
                0.45,
                0.8,
            );
            combat.set_banner("SHADOW PINNED! (CONCENTRATION — 5s)", 2.2);
            return;
        }
    }

    // 2. Otherwise perform a quick Planar Slash / Ley-Cut (free, short cooldown).
    if combat.slash_cooldown > 0.0 {
        return;
    }
    combat.slash_cooldown = 0.42;

    let y = ValleyWorld::terrain_height(pos[0], pos[1], world.seed);
    spawn_vfx(
        commands,
        meshes,
        materials,
        Vec3::new(pos[0], y + 0.2, pos[1]),
        Color::srgb(0.55, 0.92, 0.98),
        Vec3::new(2.2, 0.1, 0.25),
        Vec3::new(3.0, 0.12, 0.05),
        0.24,
        0.2,
    );

    // Check if slash crosses the Sentinel's 2D healing ley-line!
    if combat.sentinel.ley_line_intact() {
        let d_ley = point_to_segment_dist(pos, combat.sentinel.pos, LEY_ANCHOR_XZ);
        if d_ley <= 1.85 && combat.sentinel.sever_ley_line() {
            combat.set_banner("LEY-LINE SEVERED! HEALING STOPPED (18s)", 2.2);
            return;
        }
    }

    // Also deals light planar damage if clicked directly on the Sentinel.
    if combat.sentinel.is_alive() {
        let d_body = (pos[0] - combat.sentinel.pos[0]).hypot(pos[1] - combat.sentinel.pos[1]);
        if d_body <= 2.1 {
            combat.sentinel.take_damage(10.0);
            combat.set_banner("PLANAR SLASH (10)", 1.0);
        }
    }
}

fn spawn_preview_dot(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    world: &ValleyWorld,
    pt: [f32; 2],
) {
    let y = ValleyWorld::terrain_height(pt[0], pt[1], world.seed);
    commands.spawn((
        Mesh3d(meshes.add(Cylinder::new(0.24, 0.08))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.45, 0.92, 0.95),
            emissive: LinearRgba::new(0.9, 2.2, 2.4, 1.0),
            unlit: true,
            ..default()
        })),
        Transform::from_xyz(pt[0], y + 0.14, pt[1]),
        ScopeTagged(ScopeVisibility::QuillOnly),
        StrokePreviewDot,
    ));
}

#[allow(clippy::too_many_arguments)]
pub fn spawn_ink_rampart(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    world: &ValleyWorld,
    net_id: u64,
    remote: bool,
    start: [f32; 2],
    end: [f32; 2],
    center: [f32; 2],
    length: f32,
    yaw: f32,
) {
    let y = ValleyWorld::terrain_height(center[0], center[1], world.seed);
    let collider = InkStrokeKind::rampart_collider(center, length, yaw);
    let wall_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.09, 0.10, 0.15),
        emissive: LinearRgba::new(0.08, 0.22, 0.30, 1.0),
        perceptual_roughness: 0.72,
        ..default()
    });
    let trim_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.36, 0.85, 0.90),
        emissive: LinearRgba::new(0.7, 2.0, 2.2, 1.0),
        unlit: true,
        ..default()
    });

    commands
        .spawn((
            Transform::from_xyz(center[0], y, center[1]).with_rotation(Quat::from_rotation_y(yaw)),
            Visibility::Inherited,
            ScopeTagged(ScopeVisibility::Shared),
            InkRampartEntity {
                net_id,
                remote,
                collider,
                start,
                end,
                center,
                length,
                yaw,
                hp: 2,
                remaining: 14.0,
            },
        ))
        .with_children(|wall| {
            // Main obsidian ink-stone wall (2.8 units tall — dramatic in 3D, crisp bar in 2D)
            wall.spawn((
                Mesh3d(meshes.add(Cuboid::new(
                    length,
                    2.8,
                    INK_RAMPART_HALF_THICKNESS * 2.0,
                ))),
                MeshMaterial3d(wall_mat),
                Transform::from_xyz(0.0, 1.4, 0.0),
            ));
            // Glowing rune ridge along the top edge
            wall.spawn((
                Mesh3d(meshes.add(Cuboid::new(length + 0.08, 0.14, 0.24))),
                MeshMaterial3d(trim_mat),
                Transform::from_xyz(0.0, 2.84, 0.0),
            ));
        });
}

#[allow(clippy::too_many_arguments)]
pub fn spawn_cinder_sigil(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    world: &ValleyWorld,
    net_id: u64,
    remote: bool,
    center: [f32; 2],
    radius: f32,
) {
    let y = ValleyWorld::terrain_height(center[0], center[1], world.seed);
    let outer_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.98, 0.52, 0.14),
        emissive: LinearRgba::new(3.0, 1.1, 0.15, 1.0),
        unlit: true,
        ..default()
    });
    let core_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(0.95, 0.32, 0.08, 0.45),
        emissive: LinearRgba::new(1.2, 0.35, 0.06, 1.0),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        ..default()
    });

    commands
        .spawn((
            Transform::from_xyz(center[0], y + 0.10, center[1]),
            Visibility::Inherited,
            ScopeTagged(ScopeVisibility::Shared),
            CinderSigilEntity {
                net_id,
                remote,
                center,
                radius,
                remaining: 15.0,
            },
        ))
        .with_children(|sigil| {
            // Outer glowing ember ring (lies flat on XZ plane)
            sigil.spawn((
                Mesh3d(meshes.add(Torus::new(radius - 0.16, radius))),
                MeshMaterial3d(outer_mat),
                Transform::from_xyz(0.0, 0.04, 0.0),
            ));
            // Inner glowing disc
            sigil.spawn((
                Mesh3d(meshes.add(Cylinder::new(radius * 0.85, 0.04))),
                MeshMaterial3d(core_mat),
                Transform::from_xyz(0.0, 0.01, 0.0),
            ));
        });
}

#[allow(clippy::too_many_arguments)]
pub fn spawn_vfx(
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    pos: Vec3,
    color: Color,
    start_scale: Vec3,
    end_scale: Vec3,
    lifetime: f32,
    rise_speed: f32,
) {
    let lin = color.to_linear();
    commands.spawn((
        Mesh3d(meshes.add(Sphere::new(0.5))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: color,
            emissive: LinearRgba::new(lin.red * 3.5, lin.green * 3.5, lin.blue * 3.5, 1.0),
            unlit: true,
            ..default()
        })),
        Transform::from_translation(pos).with_scale(start_scale),
        ScopeTagged(ScopeVisibility::Shared),
        CombatVfx {
            age: 0.0,
            lifetime,
            start_scale,
            end_scale,
            rise_speed,
        },
    ));
}

pub fn update_ink_constructs_and_vfx(
    mut commands: Commands,
    time: Res<Time>,
    mut combat: ResMut<CombatState>,
    mut ramparts: Query<(Entity, &mut InkRampartEntity)>,
    mut sigils: Query<(Entity, &mut CinderSigilEntity)>,
    mut vfx_q: Query<(Entity, &mut CombatVfx, &mut Transform)>,
) {
    let dt = time.delta_secs().min(0.1);
    combat.dynamic_colliders.clear();

    for (entity, mut rampart) in &mut ramparts {
        if !rampart.remote {
            rampart.remaining -= dt;
        }
        if (!rampart.remote && rampart.remaining <= 0.0) || rampart.hp <= 0 {
            commands.entity(entity).despawn();
        } else {
            combat.dynamic_colliders.push(rampart.collider);
        }
    }

    for (entity, mut sigil) in &mut sigils {
        if !sigil.remote {
            sigil.remaining -= dt;
            if sigil.remaining <= 0.0 {
                commands.entity(entity).despawn();
            }
        }
    }

    for (entity, mut vfx, mut tf) in &mut vfx_q {
        vfx.age += dt;
        if vfx.age >= vfx.lifetime {
            commands.entity(entity).despawn();
            continue;
        }
        let t = (vfx.age / vfx.lifetime).clamp(0.0, 1.0);
        tf.scale = vfx.start_scale.lerp(vfx.end_scale, t);
        tf.translation.y += vfx.rise_speed * dt;
    }
}
