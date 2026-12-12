use bevy::prelude::*;
use quillnblade_core::{
    Collider, CombatResources, ENCOUNTER_ARENA_RADIUS, NetFireBurst, SENTINEL_SPAWN_XZ, SentinelSim,
};

/// Active player-drawn 3D Ink Rampart wall (local or synced from a co-op peer).
#[derive(Component)]
pub struct InkRampartEntity {
    pub net_id: u64,
    pub remote: bool,
    pub collider: Collider,
    pub start: [f32; 2],
    pub end: [f32; 2],
    pub center: [f32; 2],
    pub length: f32,
    pub yaw: f32,
    pub hp: i32,
    pub remaining: f32,
}

/// Active player-drawn 2D/3D Cinder Sigil (ignitable by 3D/2D Torch, local or remote).
#[derive(Component)]
pub struct CinderSigilEntity {
    pub net_id: u64,
    pub remote: bool,
    pub center: [f32; 2],
    pub radius: f32,
    pub remaining: f32,
}

/// Short-lived expanding/fading visual burst (parry spark, sigil detonation, planar slash).
#[derive(Component)]
pub struct CombatVfx {
    pub age: f32,
    pub lifetime: f32,
    pub start_scale: Vec3,
    pub end_scale: Vec3,
    pub rise_speed: f32,
}

/// Temporary ground dot shown while dragging a 2D Quill stroke.
#[derive(Component)]
pub struct StrokePreviewDot;

/// Central runtime combat resource shared by 2D Quill, 3D Blade, Sentinel AI, Viewmodel & HUD.
#[derive(Resource)]
pub struct CombatState {
    pub resources: CombatResources,
    pub sentinel: SentinelSim,
    pub in_arena: bool,
    pub combat_dread: f32,

    // 2D Quill drawing state
    pub drawing: bool,
    pub stroke_points: Vec<[f32; 2]>,
    pub slash_cooldown: f32,

    pub motion: Motion,
    pub parry_window_timer: f32,
    pub parry_anim_timer: f32,
    pub parry_cooldown: f32,
    pub torch_thrust_timer: f32,
    pub torch_thrust_duration: f32,
    pub torch_cooldown: f32,

    // Dynamic colliders synced each frame from active InkRampartEntity walls
    pub dynamic_colliders: Vec<Collider>,

    // Network sync state for walls, sigils, and fire bursts
    pub net_id_prefix: u64,
    pub net_id_seq: u64,
    pub pending_bursts: Vec<NetFireBurst>,
    pub seen_remote_bursts: Vec<u64>,

    // Short status toast for combat feedback ("PARRIED! +2 INK", "LEY-LINE SEVERED", etc.)
    pub status_banner: String,
    pub status_banner_timer: f32,
}

impl Default for CombatState {
    fn default() -> Self {
        Self {
            resources: CombatResources::default(),
            sentinel: if super::SENTINEL_ENABLED {
                SentinelSim::default()
            } else {
                SentinelSim {
                    hp: 0.,
                    phase: quillnblade_core::SentinelPhase::Defeated,
                    ..Default::default()
                }
            },
            in_arena: false,
            combat_dread: 0.0,
            drawing: false,
            stroke_points: Vec::new(),
            slash_cooldown: 0.0,
            motion: Motion::default(),
            parry_window_timer: 0.0,
            parry_anim_timer: 0.0,
            parry_cooldown: 0.0,
            torch_thrust_timer: 0.0,
            torch_thrust_duration: 0.30,
            torch_cooldown: 0.0,
            dynamic_colliders: Vec::new(),
            net_id_prefix: 1,
            net_id_seq: 0,
            pending_bursts: Vec::new(),
            seen_remote_bursts: Vec::new(),
            status_banner: String::new(),
            status_banner_timer: 0.0,
        }
    }
}

impl CombatState {
    /// Seeds a deterministic non-colliding upper-bit prefix from the player's session token.
    pub fn seed_net_prefix(&mut self, session: &str) {
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        for b in session.bytes() {
            h ^= u64::from(b);
            h = h.wrapping_mul(0x0000_0100_0000_01b3);
        }
        self.net_id_prefix = (h & 0x000f_ffff).max(1);
    }

    pub fn next_net_id(&mut self) -> u64 {
        self.net_id_seq = self.net_id_seq.wrapping_add(1);
        (self.net_id_prefix << 24) | (self.net_id_seq & 0x00ff_ffff)
    }

    pub fn push_fire_burst(&mut self, pos: [f32; 2], radius: f32, detonation: bool) {
        let id = self.next_net_id();
        self.pending_bursts.push(NetFireBurst {
            id,
            pos,
            radius,
            detonation,
        });
        if self.pending_bursts.len() > 8 {
            self.pending_bursts.remove(0);
        }
    }
    pub fn is_combat_active(&self) -> bool {
        self.in_arena && self.sentinel.is_alive() && self.resources.hp > 0.0
    }

    pub fn is_player_dead(&self) -> bool {
        self.resources.hp <= 0.0
    }

    pub fn set_banner(&mut self, msg: impl Into<String>, duration: f32) {
        self.status_banner = msg.into();
        self.status_banner_timer = duration;
    }

    pub fn update_arena_flag(&mut self, player_xz: [f32; 2]) {
        let dist = (player_xz[0] - SENTINEL_SPAWN_XZ[0]).hypot(player_xz[1] - SENTINEL_SPAWN_XZ[1]);
        self.in_arena = super::SENTINEL_ENABLED && dist <= ENCOUNTER_ARENA_RADIUS;
    }

    pub fn tick_timers(&mut self, dt: f32) {
        self.resources.tick(dt);
        self.slash_cooldown = (self.slash_cooldown - dt).max(0.0);
        self.parry_window_timer = (self.parry_window_timer - dt).max(0.0);
        self.parry_anim_timer = (self.parry_anim_timer - dt).max(0.0);
        self.parry_cooldown = (self.parry_cooldown - dt).max(0.0);
        self.torch_thrust_timer = (self.torch_thrust_timer - dt).max(0.0);
        self.torch_cooldown = (self.torch_cooldown - dt).max(0.0);
        if self.status_banner_timer > 0.0 {
            self.status_banner_timer = (self.status_banner_timer - dt).max(0.0);
            if self.status_banner_timer <= 0.0 {
                self.status_banner.clear();
            }
        }
    }

    pub fn reset_encounter(&mut self) {
        self.resources.reset();
        if super::SENTINEL_ENABLED {
            self.sentinel.reset();
        }
        self.combat_dread = 0.0;
        self.drawing = false;
        self.stroke_points.clear();
        self.motion = Motion::default();
        self.parry_window_timer = 0.0;
        self.parry_anim_timer = 0.0;
        self.torch_thrust_timer = 0.0;
        self.dynamic_colliders.clear();
        self.set_banner("CITADEL FORECOURT — ENCOUNTER RESET", 2.0);
    }
}

#[derive(Default, Clone, Copy, Debug)]
pub enum Motion {
    #[default]
    Idle,
    Roll {
        direction: Vec3,
        elapsed: f32,
    },
    Strike {
        planar: bool,
        heavy: bool,
        elapsed: f32,
    },
}

impl Motion {
    pub fn busy(self) -> bool {
        !matches!(self, Self::Idle)
    }

    pub fn evade(self) -> bool {
        matches!(self, Self::Roll { elapsed, .. } if (0.06..0.32).contains(&elapsed))
    }

    pub fn tuck(self) -> f32 {
        match self {
            Self::Roll { elapsed, .. } => (std::f32::consts::PI * (elapsed / 0.46).min(1.))
                .sin()
                .max(0.),
            _ => 0.,
        }
    }

    pub fn impact(heavy: bool) -> f32 {
        if heavy { 0.49 } else { 0.16 }
    }

    // Signed anticipation, fast cut through contact, then settle.
    pub fn swing(self) -> (f32, bool) {
        let Self::Strike { heavy, elapsed, .. } = self else {
            return (0., false);
        };
        let t = elapsed - Self::impact(heavy);
        let ease = |x: f32| {
            let x = x.clamp(0., 1.);
            x * x * (3. - 2. * x)
        };
        let wind = ease(elapsed / (Self::impact(heavy) - 0.08));
        let cut = ease((t + 0.08) / 0.15);
        let recover = ease((t - 0.07) / if heavy { 0.45 } else { 0.25 });
        ((1.55 * cut - 0.55 * wind) * (1. - recover), heavy)
    }

    // Return one contact event even when a frame skips over the impact.
    pub fn advance(&mut self, dt: f32) -> Option<(bool, bool)> {
        match self {
            Self::Idle => (),
            Self::Roll { elapsed, .. } => {
                *elapsed += dt;
                if *elapsed >= 0.58 {
                    *self = Self::Idle;
                }
            }
            Self::Strike {
                planar,
                heavy,
                elapsed,
            } => {
                let hit = Self::impact(*heavy);
                let before = *elapsed;
                *elapsed += dt;
                let contact = (before < hit && *elapsed >= hit).then_some((*planar, *heavy));
                if *elapsed >= if *heavy { 1.08 } else { 0.55 } {
                    *self = Self::Idle;
                }
                return contact;
            }
        }
        None
    }
}

impl CombatState {
    pub fn can_start_action(&self) -> bool {
        !self.is_player_dead()
            && !self.drawing
            && !self.motion.busy()
            && self.parry_anim_timer <= 0.
            && self.torch_thrust_timer <= 0.
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(not(feature = "sentinel-encounter"))]
    #[test]
    fn forecourt_is_quiet_even_after_reset() {
        let mut combat = CombatState::default();
        combat.reset_encounter();
        combat.update_arena_flag(SENTINEL_SPAWN_XZ);
        assert!(!combat.in_arena && !combat.sentinel.is_alive());
        assert!(!combat.sentinel.ley_line_intact());
    }

    #[test]
    fn only_middle_of_roll_evades_and_recovery_locks_actions() {
        let mut state = CombatState::default();
        state.motion = Motion::Roll {
            direction: Vec3::X,
            elapsed: 0.,
        };
        assert!(!state.motion.evade());
        state.motion.advance(0.1);
        assert!(state.motion.evade());
        state.motion.advance(0.25);
        assert!(!state.motion.evade());
        assert!(!state.can_start_action());
        state.motion.advance(0.25);
        assert!(state.can_start_action());
    }

    #[test]
    fn one_contact_per_attack_in_either_scope() {
        for planar in [false, true] {
            for heavy in [false, true] {
                let mut motion = Motion::Strike {
                    planar,
                    heavy,
                    elapsed: 0.,
                };
                let mut hits = vec![];
                for frame in 1..=12 {
                    if let Some(hit) = motion.advance(0.1) {
                        hits.push((frame, hit));
                    }
                }
                assert_eq!(hits, [(if heavy { 5 } else { 2 }, (planar, heavy))]);
                assert!(!motion.busy());
            }
        }
    }
}
