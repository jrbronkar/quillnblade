pub mod blade;
pub mod hud;
pub mod quill;
pub mod sentinel;
pub mod state;

use bevy::prelude::*;
use quillnblade_core::{FORECOURT_APPROACH_XZ, ValleyWorld};

use crate::camera::{PlayerRig, ValleyWorldRes};
use crate::combat::state::{CinderSigilEntity, CombatState, InkRampartEntity};

// Exploration builds leave the gate unguarded. Opt in for combat playtests.
const SENTINEL_ENABLED: bool = cfg!(feature = "sentinel-encounter");

pub struct CombatPlugin;

impl Plugin for CombatPlugin {
    fn build(&self, app: &mut App) {
        if SENTINEL_ENABLED {
            app.add_systems(Startup, sentinel::spawn_hollow_sentinel);
        }
        app.init_resource::<CombatState>()
            .add_systems(Startup, hud::setup_combat_hud)
            .add_systems(
                Update,
                (
                    handle_encounter_shortcuts.run_if(combat_input_enabled),
                    blade::start_melee
                        .after(crate::camera::update_player_movement)
                        .run_if(combat_input_enabled),
                    quill::handle_quill_drawing_input.run_if(combat_input_enabled),
                    blade::handle_blade_combat_input.run_if(combat_input_enabled),
                    quill::update_ink_constructs_and_vfx,
                    blade::advance_motion,
                    sentinel::update_hollow_sentinel,
                    blade::planar_trail,
                    hud::update_combat_hud,
                )
                    .chain(),
            );
    }
}

fn combat_input_enabled(
    feedback: Res<crate::live::Feedback>,
    baseline: Option<Res<crate::baseline::Baseline>>,
) -> bool {
    !feedback.open && baseline.is_none()
}

/// Number hotkey `5`: jump straight to the Citadel Forecourt entrance (facing the gate).
/// Hotkey `R`: reset the Hollow Sentinel encounter cleanly.
#[allow(clippy::too_many_arguments)]
fn handle_encounter_shortcuts(
    mut commands: Commands,
    keys: Res<ButtonInput<KeyCode>>,
    world_res: Res<ValleyWorldRes>,
    mut rig: ResMut<PlayerRig>,
    mut combat: ResMut<CombatState>,
    ramparts: Query<Entity, With<InkRampartEntity>>,
    sigils: Query<Entity, With<CinderSigilEntity>>,
) {
    if keys.just_pressed(KeyCode::Digit5) {
        let [ax, az] = FORECOURT_APPROACH_XZ;
        let ay = ValleyWorld::terrain_height(ax, az, world_res.0.seed);
        rig.pos = Vec3::new(ax, ay, az);
        rig.yaw = 0.0; // Facing north (-Z) toward the Citadel gate
        rig.pitch = 0.08;
        rig.jump_offset = 0.0;
        rig.jump_vel = 0.0;
        combat.set_banner("ARRIVED AT CITADEL FORECOURT — [TAB] TO DIVE", 2.4);
    }

    if keys.just_pressed(KeyCode::KeyR) && (combat.in_arena || combat.is_player_dead()) {
        for e in &ramparts {
            commands.entity(e).despawn();
        }
        for e in &sigils {
            commands.entity(e).despawn();
        }
        combat.reset_encounter();
    }
}
