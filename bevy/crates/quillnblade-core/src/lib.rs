pub mod collision;
pub mod combat;
pub mod rng;
pub mod scope;
pub mod world;

pub use collision::{Collider, PLAYER_RADIUS};
pub use combat::{
    COMBAT_SWAP_COOLDOWN_SECS, CombatResources, ConcentrationSpell, ENCOUNTER_ARENA_RADIUS,
    FORECOURT_APPROACH_XZ, INK_RAMPART_HALF_THICKNESS, InkStrokeKind, LEY_ANCHOR_XZ,
    MAX_INK_CHARGES, MAX_PLAYER_HP, MAX_PLAYER_STAMINA, NetFireBurst, NetSigil, NetWall,
    SENTINEL_MAX_HP, SENTINEL_RADIUS, SENTINEL_SPAWN_XZ, SentinelPhase, SentinelSim,
    classify_stroke, point_to_segment_dist, segments_intersect,
};
pub use scope::{PlayerState, Scope, ScopeVisibility};
pub use world::{
    AnchorLandmark, AnomalyKind, BladeAnomaly, BoulderPlacement, CottagePlacement, CottageStyle,
    DarknessReading, LandmarkKind, PinePlacement, QuillSigil, TownPropKind, TownPropPlacement,
    ValleyWorld,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn world_generation_is_deterministic() {
        let a = ValleyWorld::generate(ValleyWorld::DEFAULT_SEED);
        let b = ValleyWorld::generate(ValleyWorld::DEFAULT_SEED);

        assert_eq!(a.landmarks.len(), b.landmarks.len());
        assert_eq!(a.pines.len(), b.pines.len());
        assert_eq!(a.cottages.len(), b.cottages.len());
        assert_eq!(a.blade_anomalies.len(), b.blade_anomalies.len());
        assert!(!a.pines.is_empty());
        assert!(!a.quill_sigils.is_empty());
    }

    #[test]
    fn darkness_increases_near_hidden_3d_anomaly() {
        let world = ValleyWorld::generate(ValleyWorld::DEFAULT_SEED);
        let at_spawn = world.darkness_pressure_at(world.spawn_pos[0], world.spawn_pos[2]);
        let monolith = &world.blade_anomalies[0];
        let near_monolith = world.darkness_pressure_at(monolith.x + 2.0, monolith.z + 2.0);

        assert!(
            near_monolith.intensity > at_spawn.intensity + 0.4,
            "Expected darkness near monolith ({}) to exceed spawn ({})",
            near_monolith.intensity,
            at_spawn.intensity
        );
        assert_eq!(
            near_monolith.nearest_anomaly_name.as_deref(),
            Some(monolith.name.as_str())
        );
    }

    #[test]
    fn scope_toggle_targets_dive_extrema() {
        assert_eq!(Scope::Quill.target_dive_t(), 0.0);
        assert_eq!(Scope::Blade.target_dive_t(), 1.0);
        assert_eq!(Scope::Quill.toggled(), Scope::Blade);
        assert_eq!(Scope::Blade.toggled(), Scope::Quill);
    }
}
