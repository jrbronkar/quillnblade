use bevy::prelude::*;
use quillnblade_core::{SENTINEL_RADIUS, SentinelPhase, ValleyWorld};

use crate::camera::{PlayerRig, ValleyWorldRes};
use crate::combat::quill::spawn_vfx;
use crate::combat::state::{CinderSigilEntity, CombatState};

/// 3D Blade View combat input:
/// - LMB: Blade Swing (Stamina; elevated Crown Weak Point crit when aiming up or jumping)
/// - RMB: Timed Parry / Guard (Stamina; parrying a Cleave staggers Sentinel & refills +2 Ink)
/// - F / MMB: Off-Hand Torch Thrust (ignites nearby Cinder Sigil for massive detonation!)
#[allow(clippy::too_many_arguments)]
pub fn handle_blade_combat_input(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    rig: Res<PlayerRig>,
    world_res: Res<ValleyWorldRes>,
    mut combat: ResMut<CombatState>,
    sigil_q: Query<(Entity, &CinderSigilEntity)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    if rig.dive_t <= 0.65 || combat.is_player_dead() {
        return;
    }

    let world = &world_res.0;
    let forward = Quat::from_rotation_y(rig.yaw) * Vec3::NEG_Z;
    let player_xz = [rig.pos.x, rig.pos.z];

    // 1. Right-Click: Timed Parry / Guard
    if mouse.just_pressed(MouseButton::Right)
        && combat.parry_cooldown <= 0.0
        && combat.resources.spend_stamina(12.0)
    {
        combat.parry_window_timer = 0.34;
        combat.parry_anim_timer = 0.42;
        combat.parry_cooldown = 0.65;
    }

    // 2. Left-Click (when mouse captured): Deliberate Blade Swing
    if rig.mouse_captured
        && mouse.just_pressed(MouseButton::Left)
        && combat.blade_swing_cooldown <= 0.0
        && combat.resources.spend_stamina(18.0)
    {
        combat.blade_swing_timer = combat.blade_swing_duration;
        combat.blade_swing_cooldown = 0.55;

        if combat.sentinel.is_alive() {
            let to_sentinel = Vec2::new(
                combat.sentinel.pos[0] - player_xz[0],
                combat.sentinel.pos[1] - player_xz[1],
            );
            let dist = to_sentinel.length();
            let forward_2d = Vec2::new(forward.x, forward.z).normalize_or_zero();
            let facing_dot = if dist > 0.01 {
                forward_2d.dot(to_sentinel / dist)
            } else {
                1.0
            };

            if dist <= 4.3 + SENTINEL_RADIUS && facing_dot > 0.45 {
                // Reward 3D verticality: aiming up at the towering Crown Weak Point or leaping!
                let crown_crit = rig.pitch > 0.14 || rig.jump_offset > 0.45;
                let inside_sigil = sigil_q.iter().any(|(_, s)| {
                    (combat.sentinel.pos[0] - s.center[0]).hypot(combat.sentinel.pos[1] - s.center[1])
                        <= s.radius + SENTINEL_RADIUS
                });
                let base_dmg: f32 = if crown_crit { 32.0 } else { 18.0 };
                let bonus_mult: f32 = if inside_sigil { 1.25 } else { 1.0 }
                    * if combat.sentinel.phase == SentinelPhase::Staggered {
                        1.3
                    } else {
                        1.0
                    };
                let dmg = (base_dmg * bonus_mult).round();
                combat.sentinel.take_damage(dmg);
                combat.resources.add_ink_progress(if crown_crit { 0.75 } else { 0.5 });

                let sy = ValleyWorld::terrain_height(
                    combat.sentinel.pos[0],
                    combat.sentinel.pos[1],
                    world.seed,
                );
                let hit_y = if crown_crit { sy + 3.4 } else { sy + 1.8 };
                spawn_vfx(
                    &mut commands,
                    &mut meshes,
                    &mut materials,
                    Vec3::new(combat.sentinel.pos[0], hit_y, combat.sentinel.pos[1]),
                    if crown_crit {
                        Color::srgb(1.0, 0.85, 0.25)
                    } else {
                        Color::srgb(0.92, 0.94, 1.0)
                    },
                    Vec3::splat(0.35),
                    Vec3::splat(if crown_crit { 1.9 } else { 1.1 }),
                    0.24,
                    0.5,
                );
                if crown_crit {
                    combat.set_banner(format!("CROWN WEAK-POINT CRIT! ({dmg:.0})"), 1.5);
                } else {
                    combat.set_banner(format!("BLADE STRIKE ({dmg:.0})"), 1.0);
                }
            }
        }
    }

    // 3. 1 or Middle-Click: Off-Hand Torch Thrust (ignites Cinder Sigils + burns darkness!)
    if (keys.just_pressed(KeyCode::Digit1) || mouse.just_pressed(MouseButton::Middle))
        && combat.torch_cooldown <= 0.0
        && combat.resources.spend_stamina(14.0)
    {
        combat.torch_thrust_timer = combat.torch_thrust_duration;
        combat.torch_cooldown = 0.75;

        let thrust_pt = [player_xz[0] + forward.x * 2.4, player_xz[1] + forward.z * 2.4];
        let ty = ValleyWorld::terrain_height(thrust_pt[0], thrust_pt[1], world.seed);
        spawn_vfx(
            &mut commands,
            &mut meshes,
            &mut materials,
            Vec3::new(thrust_pt[0], ty + 1.2, thrust_pt[1]),
            Color::srgb(1.0, 0.52, 0.12),
            Vec3::splat(0.45),
            Vec3::splat(1.6),
            0.26,
            1.4,
        );

        // Check if Torch Thrust ignites any Quill-drawn Cinder Sigil (local or teammate's)!
        let mut ignited = false;
        for (entity, sigil) in &sigil_q {
            let d = (thrust_pt[0] - sigil.center[0]).hypot(thrust_pt[1] - sigil.center[1]);
            if d <= sigil.radius + 2.4 {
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

        // Light direct torch burn if no sigil was detonated
        if !ignited {
            combat.push_fire_burst(thrust_pt, 1.8, false);
            if combat.sentinel.is_alive() {
                let d = (combat.sentinel.pos[0] - thrust_pt[0])
                    .hypot(combat.sentinel.pos[1] - thrust_pt[1]);
                if d <= 2.3 + SENTINEL_RADIUS {
                    combat.sentinel.take_damage(10.0);
                    combat.set_banner("TORCH SEAR (10)", 1.0);
                }
            }
        }
    }
}
