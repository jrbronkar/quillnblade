use bevy::prelude::*;
use quillnblade_core::{
    LEY_ANCHOR_XZ, SENTINEL_RADIUS, SENTINEL_SPAWN_XZ, ScopeVisibility, SentinelPhase, ValleyWorld,
    segments_intersect,
};

use crate::camera::{PlayerRig, ValleyWorldRes};
use crate::combat::quill::spawn_vfx;
use crate::combat::state::{CombatState, InkRampartEntity};
use crate::world_render::ScopeTagged;

#[derive(Component)]
pub struct HollowSentinelRoot;

#[derive(Component)]
pub struct SentinelWeaponPivot;

#[derive(Component)]
pub struct SentinelCrown;

#[derive(Component)]
pub struct SentinelShadow2D;

#[derive(Component)]
pub struct SentinelLeyLine2D;

pub fn spawn_hollow_sentinel(
    mut commands: Commands,
    world_res: Res<ValleyWorldRes>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let world = &world_res.0;
    let [sx, sz] = SENTINEL_SPAWN_XZ;
    let sy = ValleyWorld::terrain_height(sx, sz, world.seed);

    let armor_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.14, 0.14, 0.19),
        metallic: 0.65,
        perceptual_roughness: 0.48,
        ..default()
    });
    let cloak_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.24, 0.08, 0.11),
        perceptual_roughness: 0.9,
        ..default()
    });
    let steel_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.62, 0.66, 0.74),
        metallic: 0.72,
        perceptual_roughness: 0.32,
        ..default()
    });
    let crown_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(1.0, 0.76, 0.22),
        emissive: LinearRgba::new(4.2, 2.2, 0.35, 1.0),
        unlit: true,
        ..default()
    });

    // 1. Towering 3D/Shared Hollow Sentinel guarding the Citadel gatehouse
    commands
        .spawn((
            Transform::from_xyz(sx, sy, sz)
                .with_rotation(Quat::from_rotation_y(std::f32::consts::PI)),
            Visibility::Inherited,
            ScopeTagged(ScopeVisibility::Shared),
            HollowSentinelRoot,
        ))
        .with_children(|root| {
            // Lower armored skirt / greaves
            root.spawn((
                Mesh3d(meshes.add(Cylinder::new(0.88, 1.5))),
                MeshMaterial3d(cloak_mat.clone()),
                Transform::from_xyz(0.0, 0.75, 0.0),
            ));
            // Broad iron torso
            root.spawn((
                Mesh3d(meshes.add(Cuboid::new(1.55, 1.45, 0.95))),
                MeshMaterial3d(armor_mat.clone()),
                Transform::from_xyz(0.0, 2.1, 0.0),
            ));
            // Pauldrons
            for side in [-1.0_f32, 1.0] {
                root.spawn((
                    Mesh3d(meshes.add(Sphere::new(0.52))),
                    MeshMaterial3d(armor_mat.clone()),
                    Transform::from_xyz(side * 1.05, 2.65, 0.0),
                ));
            }
            // Helm
            root.spawn((
                Mesh3d(meshes.add(Cylinder::new(0.42, 0.72))),
                MeshMaterial3d(armor_mat),
                Transform::from_xyz(0.0, 3.15, 0.0),
            ));
            // Glowing elevated Crown Weak Point (reward for 3D vertical aim / plunge!)
            root.spawn((
                Mesh3d(meshes.add(Torus::new(0.32, 0.48))),
                MeshMaterial3d(crown_mat),
                Transform::from_xyz(0.0, 3.62, 0.0),
                SentinelCrown,
            ));

            // Articulated Greatsword arm pivot
            root.spawn((
                Transform::from_xyz(1.18, 2.5, 0.0),
                Visibility::Inherited,
                SentinelWeaponPivot,
            ))
            .with_children(|arm| {
                // Hilt
                arm.spawn((
                    Mesh3d(meshes.add(Cuboid::new(0.65, 0.14, 0.14))),
                    MeshMaterial3d(cloak_mat),
                    Transform::from_xyz(0.0, -0.45, -0.55),
                ));
                // Massive dark greatsword blade
                arm.spawn((
                    Mesh3d(meshes.add(Cuboid::new(0.24, 0.10, 3.1))),
                    MeshMaterial3d(steel_mat),
                    Transform::from_xyz(0.0, -0.45, -2.15),
                ));
            });
        });

    // 2. 2D-only clickable Cast Shadow (for Concentration Shadow Pin!)
    let shadow_mat = materials.add(StandardMaterial {
        base_color: Color::srgba(0.04, 0.05, 0.10, 0.88),
        alpha_mode: AlphaMode::Blend,
        unlit: true,
        ..default()
    });
    let shadow_ring_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.35, 0.88, 0.90),
        emissive: LinearRgba::new(0.7, 2.1, 2.2, 1.0),
        unlit: true,
        ..default()
    });
    commands
        .spawn((
            Transform::from_xyz(sx + 1.35, sy + 0.11, sz + 1.55),
            Visibility::Inherited,
            ScopeTagged(ScopeVisibility::QuillOnly),
            SentinelShadow2D,
        ))
        .with_children(|sh| {
            sh.spawn((
                Mesh3d(meshes.add(Cylinder::new(1.55, 0.05))),
                MeshMaterial3d(shadow_mat),
            ));
            sh.spawn((
                Mesh3d(meshes.add(Torus::new(1.48, 1.66))),
                MeshMaterial3d(shadow_ring_mat),
                Transform::from_xyz(0.0, 0.04, 0.0),
            ));
        });

    // 3. 2D-only glowing Healing Ley-Line tethered to the Citadel gatehouse threshold
    let ley_mat = materials.add(StandardMaterial {
        base_color: Color::srgb(0.32, 0.95, 0.78),
        emissive: LinearRgba::new(0.8, 2.8, 2.1, 1.0),
        unlit: true,
        ..default()
    });
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(1.0, 0.10, 0.34))),
        MeshMaterial3d(ley_mat),
        Transform::from_xyz(sx, sy + 0.16, sz),
        Visibility::Inherited,
        ScopeTagged(ScopeVisibility::QuillOnly),
        SentinelLeyLine2D,
    ));
}

#[allow(clippy::too_many_arguments)]
pub fn update_hollow_sentinel(
    mut commands: Commands,
    time: Res<Time>,
    rig: Res<PlayerRig>,
    world_res: Res<ValleyWorldRes>,
    mut combat: ResMut<CombatState>,
    mut ramparts: Query<&mut InkRampartEntity>,
    mut root_q: Query<(&mut Transform, &mut Visibility), With<HollowSentinelRoot>>,
    mut weapon_q: Query<
        &mut Transform,
        (
            With<SentinelWeaponPivot>,
            Without<HollowSentinelRoot>,
            Without<SentinelShadow2D>,
            Without<SentinelLeyLine2D>,
        ),
    >,
    mut shadow_q: Query<
        (&mut Transform, &mut Visibility),
        (
            With<SentinelShadow2D>,
            Without<HollowSentinelRoot>,
            Without<SentinelLeyLine2D>,
        ),
    >,
    mut ley_q: Query<
        (&mut Transform, &mut Visibility),
        (
            With<SentinelLeyLine2D>,
            Without<HollowSentinelRoot>,
            Without<SentinelShadow2D>,
        ),
    >,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let dt = time.delta_secs().min(0.1);
    let world = &world_res.0;
    let player_xz = [rig.pos.x, rig.pos.z];

    combat.update_arena_flag(player_xz);
    combat.tick_timers(dt);
    if !super::SENTINEL_ENABLED {
        return;
    }

    // Sync Shadow Pin Concentration ending cleanly
    let shadow_pinned = combat.resources.concentration.is_some();

    let mut dread = 0.0_f32;
    if combat.sentinel.is_alive() && !combat.is_player_dead() {
        // Tick 2D healing ley-line
        if combat.sentinel.tick_ley_line(dt) {
            combat.set_banner("LEY-LINE HEALED SENTINEL! CUT IT IN 2D QUILL VIEW", 2.0);
        }

        let dx = player_xz[0] - combat.sentinel.pos[0];
        let dz = player_xz[1] - combat.sentinel.pos[1];
        let dist = dx.hypot(dz);
        let desired_yaw = (-dx).atan2(-dz);

        match combat.sentinel.phase {
            SentinelPhase::Dormant => {
                if combat.in_arena {
                    combat.sentinel.phase = SentinelPhase::Stalking;
                    combat.set_banner("HOLLOW SENTINEL AWAKENS AT THE CITADEL GATE!", 2.4);
                }
            }
            SentinelPhase::Stalking => {
                combat.sentinel.yaw = desired_yaw;
                if dist > 3.6 {
                    let speed = 3.4;
                    let step_x = (dx / dist.max(0.01)) * speed * dt;
                    let step_z = (dz / dist.max(0.01)) * speed * dt;
                    let next = world.move_with_collision_with_extra(
                        combat.sentinel.pos,
                        [
                            combat.sentinel.pos[0] + step_x,
                            combat.sentinel.pos[1] + step_z,
                        ],
                        SENTINEL_RADIUS,
                        &combat.dynamic_colliders,
                    );
                    combat.sentinel.pos = next;
                } else {
                    combat.sentinel.phase = SentinelPhase::Windup;
                    combat.sentinel.phase_timer = 1.10;
                    combat.sentinel.cleave_hit_applied = false;
                }
            }
            SentinelPhase::Windup => {
                combat.sentinel.yaw = desired_yaw;
                combat.sentinel.phase_timer -= dt;
                if dist < 11.5 {
                    dread = 0.80;
                }
                if combat.sentinel.phase_timer <= 0.0 {
                    combat.sentinel.phase = SentinelPhase::Cleave;
                    combat.sentinel.phase_timer = 0.28;
                }
            }
            SentinelPhase::Cleave => {
                combat.sentinel.phase_timer -= dt;
                if dist < 11.5 {
                    dread = 0.90;
                }
                if !combat.sentinel.cleave_hit_applied {
                    combat.sentinel.cleave_hit_applied = true;

                    // 1. Check if a player-drawn Ink Rampart intercepts the cleave!
                    let mut blocked_by_wall = false;
                    for mut rampart in &mut ramparts {
                        if segments_intersect(
                            combat.sentinel.pos,
                            player_xz,
                            rampart.start,
                            rampart.end,
                        ) {
                            rampart.hp -= 1;
                            blocked_by_wall = true;
                            let my = ValleyWorld::terrain_height(
                                (rampart.start[0] + rampart.end[0]) * 0.5,
                                (rampart.start[1] + rampart.end[1]) * 0.5,
                                world.seed,
                            );
                            spawn_vfx(
                                &mut commands,
                                &mut meshes,
                                &mut materials,
                                Vec3::new(
                                    (rampart.start[0] + rampart.end[0]) * 0.5,
                                    my + 1.5,
                                    (rampart.start[1] + rampart.end[1]) * 0.5,
                                ),
                                Color::srgb(0.38, 0.88, 0.95),
                                Vec3::splat(0.6),
                                Vec3::splat(2.4),
                                0.35,
                                0.6,
                            );
                            combat.set_banner("INK RAMPART BLOCKED THE CLEAVE!", 1.8);
                            break;
                        }
                    }

                    // 2. Otherwise check melee range against the player
                    if !blocked_by_wall && dist <= 4.9 {
                        if combat.motion.evade() {
                            combat.set_banner("DODGED!", 0.6);
                        } else if combat.parry_window_timer > 0.0 {
                            // Successful 3D Timed Parry!
                            combat.parry_window_timer = 0.0;
                            combat.resources.add_ink(2);
                            combat.sentinel.apply_stagger(2.6);
                            let py =
                                ValleyWorld::terrain_height(player_xz[0], player_xz[1], world.seed);
                            spawn_vfx(
                                &mut commands,
                                &mut meshes,
                                &mut materials,
                                Vec3::new(
                                    (player_xz[0] + combat.sentinel.pos[0]) * 0.5,
                                    py + 1.5,
                                    (player_xz[1] + combat.sentinel.pos[1]) * 0.5,
                                ),
                                Color::srgb(1.0, 0.90, 0.42),
                                Vec3::splat(0.45),
                                Vec3::splat(2.6),
                                0.32,
                                0.8,
                            );
                            combat.set_banner("PARRIED! +2 INK & SENTINEL STAGGERED!", 2.2);
                        } else {
                            let broke_conc = combat.resources.take_damage(22.0);
                            if combat.is_player_dead() {
                                combat
                                    .set_banner("FALLEN AT THE CITADEL — PRESS [R] TO RETRY", 8.0);
                            } else if broke_conc {
                                combat.set_banner("HIT! CONCENTRATION BROKEN!", 2.0);
                            } else {
                                combat.set_banner("CLEAVE HIT (-22 HP)", 1.3);
                            }
                        }
                    }
                }
                if combat.sentinel.phase == SentinelPhase::Cleave
                    && combat.sentinel.phase_timer <= 0.0
                {
                    combat.sentinel.phase = SentinelPhase::Recovery;
                    combat.sentinel.phase_timer = 1.25;
                }
            }
            SentinelPhase::Recovery => {
                combat.sentinel.phase_timer -= dt;
                if combat.sentinel.phase_timer <= 0.0 {
                    combat.sentinel.phase = SentinelPhase::Stalking;
                }
            }
            SentinelPhase::Staggered => {
                combat.sentinel.phase_timer -= dt;
                if !shadow_pinned && combat.sentinel.phase_timer <= 0.0 {
                    combat.sentinel.phase = SentinelPhase::Stalking;
                }
            }
            SentinelPhase::Defeated => {}
        }
    }
    combat.combat_dread = dread;

    // Sync 3D Sentinel root transform & visibility
    let [sx, sz] = combat.sentinel.pos;
    let sy = ValleyWorld::terrain_height(sx, sz, world.seed);
    if let Ok((mut tf, mut vis)) = root_q.single_mut() {
        if combat.sentinel.is_alive() {
            *vis = Visibility::Inherited;
            tf.translation = Vec3::new(sx, sy, sz);
            let tilt = if combat.sentinel.phase == SentinelPhase::Staggered {
                0.28
            } else {
                0.0
            };
            tf.rotation = Quat::from_rotation_y(combat.sentinel.yaw) * Quat::from_rotation_x(tilt);
        } else {
            *vis = Visibility::Hidden;
        }
    }

    // Animate Greatsword pitch for clear Windup -> Cleave -> Recovery telegraphs
    if let Ok(mut w_tf) = weapon_q.single_mut() {
        let pitch = match combat.sentinel.phase {
            SentinelPhase::Windup => {
                let p = 1.0 - (combat.sentinel.phase_timer / 1.10).clamp(0.0, 1.0);
                0.35 + p * 1.15 // Raise blade high overhead
            }
            SentinelPhase::Cleave => -0.95, // Heavy slam forward
            SentinelPhase::Recovery => -0.55,
            SentinelPhase::Staggered => -0.85,
            _ => 0.12 + (time.elapsed_secs() * 1.8).sin() * 0.06,
        };
        w_tf.rotation = Quat::from_rotation_x(pitch);
    }

    // Sync 2D Cast Shadow
    if let Ok((mut sh_tf, mut sh_vis)) = shadow_q.single_mut() {
        if combat.sentinel.is_alive() && rig.dive_t < 0.45 {
            let [shx, shz] = combat.sentinel.shadow_center();
            let shy = ValleyWorld::terrain_height(shx, shz, world.seed);
            sh_tf.translation = Vec3::new(shx, shy + 0.11, shz);
            *sh_vis = Visibility::Inherited;
        } else {
            *sh_vis = Visibility::Hidden;
        }
    }

    // Sync 2D Healing Ley-Line stretching from Sentinel to Citadel Gatehouse threshold
    if let Ok((mut ley_tf, mut ley_vis)) = ley_q.single_mut() {
        if combat.sentinel.ley_line_intact() && rig.dive_t < 0.45 {
            let [ax, az] = LEY_ANCHOR_XZ;
            let mid_x = (sx + ax) * 0.5;
            let mid_z = (sz + az) * 0.5;
            let mid_y = ValleyWorld::terrain_height(mid_x, mid_z, world.seed);
            let dx = ax - sx;
            let dz = az - sz;
            let len = dx.hypot(dz).max(0.5);
            let yaw = (-dz).atan2(dx);
            ley_tf.translation = Vec3::new(mid_x, mid_y + 0.16, mid_z);
            ley_tf.rotation = Quat::from_rotation_y(yaw);
            let pulse = 1.0 + (time.elapsed_secs() * 5.0).sin() * 0.18;
            ley_tf.scale = Vec3::new(len, 1.0, pulse);
            *ley_vis = Visibility::Inherited;
        } else {
            *ley_vis = Visibility::Hidden;
        }
    }
}
