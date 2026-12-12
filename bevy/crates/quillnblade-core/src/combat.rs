use serde::{Deserialize, Serialize};

use crate::collision::Collider;
use crate::world::ValleyWorld;

/// Network-synced player-drawn 3D Ink Rampart wall (optional protocol v1 field).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct NetWall {
    pub id: u64,
    pub start: [f32; 2],
    pub end: [f32; 2],
    pub center: [f32; 2],
    pub length: f32,
    pub yaw: f32,
}

/// Network-synced player-drawn Cinder Sigil (optional protocol v1 field).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct NetSigil {
    pub id: u64,
    pub center: [f32; 2],
    pub radius: f32,
}

/// Network-synced Torch flame or Cinder Sigil detonation burst (optional protocol v1 field).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct NetFireBurst {
    pub id: u64,
    pub pos: [f32; 2],
    pub radius: f32,
    pub detonation: bool,
}

/// Citadel Forecourt encounter coordinates (castle entrance plateau, y ≈ 72).
pub const SENTINEL_SPAWN_XZ: [f32; 2] = [0.0, -184.0];
/// Threshold of the Colossal Citadel gatehouse where the Sentinel's healing ley-line anchors.
pub const LEY_ANCHOR_XZ: [f32; 2] = [0.0, ValleyWorld::CITADEL_FORECOURT_Z];
/// Quick-jump arrival point facing north toward the Hollow Sentinel and Citadel gatehouse.
pub const FORECOURT_APPROACH_XZ: [f32; 2] = [0.0, -173.0];
/// Radius around the forecourt center where the encounter is active.
pub const ENCOUNTER_ARENA_RADIUS: f32 = 24.0;

pub const MAX_PLAYER_HP: f32 = 100.0;
pub const MAX_PLAYER_STAMINA: f32 = 100.0;
pub const MAX_INK_CHARGES: u32 = 4;
pub const COMBAT_SWAP_COOLDOWN_SECS: f32 = 2.5;
pub const INK_RAMPART_HALF_THICKNESS: f32 = 0.38;
pub const INK_RAMPART_MAX_LEN: f32 = 7.5;
pub const SENTINEL_MAX_HP: f32 = 260.0;
pub const SENTINEL_RADIUS: f32 = 1.15;

/// Classification of a 2D Quill stroke drawn on the valley floor.
#[derive(Debug, Clone, PartialEq)]
pub enum InkStrokeKind {
    /// Quick click or very short slash: Planar Slash / Ley-Cut / Shadow Pin.
    ClickSlash { pos: [f32; 2] },
    /// Open line drag: raises a physical 3D Ink Rampart wall.
    InkRampart {
        start: [f32; 2],
        end: [f32; 2],
        center: [f32; 2],
        length: f32,
        yaw: f32,
    },
    /// Closed loop drag: inscribes a Cinder Sigil ignitable by the 3D Torch.
    CinderSigil { center: [f32; 2], radius: f32 },
}

impl InkStrokeKind {
    /// Builds a physical horizontal box collider for an `InkRampart`.
    pub fn rampart_collider(center: [f32; 2], length: f32, yaw: f32) -> Collider {
        Collider::Box {
            x: center[0],
            z: center[1],
            hx: (length * 0.5).max(0.6),
            hz: INK_RAMPART_HALF_THICKNESS,
            yaw,
        }
    }
}

/// Classifies a polyline of XZ ground points drawn in 2D Quill View into a
/// click/slash, an open Ink Rampart line, or a closed Cinder Sigil loop.
pub fn classify_stroke(points: &[[f32; 2]]) -> Option<InkStrokeKind> {
    let first = *points.first()?;
    let last = *points.last()?;

    let mut path_len = 0.0_f32;
    for pair in points.windows(2) {
        path_len += (pair[1][0] - pair[0][0]).hypot(pair[1][1] - pair[0][1]);
    }

    if points.len() < 2 || path_len < 1.25 {
        return Some(InkStrokeKind::ClickSlash { pos: last });
    }

    let end_gap = (last[0] - first[0]).hypot(last[1] - first[1]);
    let mut min_x = f32::INFINITY;
    let mut max_x = f32::NEG_INFINITY;
    let mut min_z = f32::INFINITY;
    let mut max_z = f32::NEG_INFINITY;
    let mut sum_x = 0.0_f32;
    let mut sum_z = 0.0_f32;
    for &[x, z] in points {
        min_x = min_x.min(x);
        max_x = max_x.max(x);
        min_z = min_z.min(z);
        max_z = max_z.max(z);
        sum_x += x;
        sum_z += z;
    }
    let span = (max_x - min_x).hypot(max_z - min_z);
    let is_loop = points.len() >= 6
        && path_len >= 4.2
        && span >= 1.4
        && (end_gap < (path_len * 0.32).max(2.0))
        && (path_len > span * 1.85);

    if is_loop {
        let n = points.len() as f32;
        let center = [sum_x / n, sum_z / n];
        let mut avg_r = 0.0_f32;
        for &[x, z] in points {
            avg_r += (x - center[0]).hypot(z - center[1]);
        }
        let radius = (avg_r / n).clamp(1.6, 3.8);
        return Some(InkStrokeKind::CinderSigil { center, radius });
    }

    // Open line -> Ink Rampart between start and end (clamped to max length).
    let dx = last[0] - first[0];
    let dz = last[1] - first[1];
    let raw_len = dx.hypot(dz);
    if raw_len < 0.9 {
        return Some(InkStrokeKind::ClickSlash { pos: last });
    }
    let clamped_len = raw_len.min(INK_RAMPART_MAX_LEN);
    let scale = clamped_len / raw_len;
    let end = [first[0] + dx * scale, first[1] + dz * scale];
    let center = [(first[0] + end[0]) * 0.5, (first[1] + end[1]) * 0.5];
    // Bevy Y-rotation aligns local +X with (cos yaw, -sin yaw).
    let yaw = (-dz).atan2(dx);
    Some(InkStrokeKind::InkRampart {
        start: first,
        end,
        center,
        length: clamped_len,
        yaw,
    })
}

/// Active D&D-style Concentration spell held by the player.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ConcentrationSpell {
    ShadowPin { remaining: f32 },
}

/// Player combat resource pool (Souls Stamina + D&D Ink Charges + Concentration + Swap Cooldown).
#[derive(Debug, Clone)]
pub struct CombatResources {
    pub hp: f32,
    pub max_hp: f32,
    pub stamina: f32,
    pub max_stamina: f32,
    pub stamina_regen_delay: f32,
    pub ink: u32,
    pub max_ink: u32,
    /// Fractional refill progress from 3D Blade strikes (reaches 1.0 -> +1 Ink).
    pub ink_progress: f32,
    pub concentration: Option<ConcentrationSpell>,
    pub swap_cooldown: f32,
}

impl Default for CombatResources {
    fn default() -> Self {
        Self {
            hp: MAX_PLAYER_HP,
            max_hp: MAX_PLAYER_HP,
            stamina: MAX_PLAYER_STAMINA,
            max_stamina: MAX_PLAYER_STAMINA,
            stamina_regen_delay: 0.0,
            ink: MAX_INK_CHARGES,
            max_ink: MAX_INK_CHARGES,
            ink_progress: 0.0,
            concentration: None,
            swap_cooldown: 0.0,
        }
    }
}

impl CombatResources {
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    pub fn tick(&mut self, dt: f32) {
        self.swap_cooldown = (self.swap_cooldown - dt).max(0.0);
        if self.stamina_regen_delay > 0.0 {
            self.stamina_regen_delay = (self.stamina_regen_delay - dt).max(0.0);
        } else {
            self.stamina = (self.stamina + 28.0 * dt).min(self.max_stamina);
        }
        if let Some(ConcentrationSpell::ShadowPin { remaining }) = &mut self.concentration {
            *remaining -= dt;
            if *remaining <= 0.0 {
                self.concentration = None;
            }
        }
    }

    pub fn spend_stamina(&mut self, amount: f32) -> bool {
        if self.stamina < amount {
            return false;
        }
        self.stamina -= amount;
        self.stamina_regen_delay = 0.65;
        true
    }

    pub fn spend_ink(&mut self, charges: u32) -> bool {
        if self.ink < charges {
            return false;
        }
        self.ink -= charges;
        true
    }

    pub fn add_ink(&mut self, charges: u32) {
        self.ink = (self.ink + charges).min(self.max_ink);
    }

    pub fn add_ink_progress(&mut self, delta: f32) {
        if self.ink >= self.max_ink {
            self.ink_progress = 0.0;
            return;
        }
        self.ink_progress += delta;
        while self.ink_progress >= 1.0 && self.ink < self.max_ink {
            self.ink_progress -= 1.0;
            self.ink += 1;
        }
    }

    /// Applies damage to the player and breaks any active Concentration spell.
    /// Returns `true` if Concentration was broken.
    pub fn take_damage(&mut self, amount: f32) -> bool {
        self.hp = (self.hp - amount).max(0.0);
        self.concentration.take().is_some()
    }
}

/// Phase of the Hollow Sentinel dual-aspect encounter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SentinelPhase {
    Dormant,
    Stalking,
    Windup,
    Cleave,
    Recovery,
    Staggered,
    Defeated,
}

/// Pure simulation state of the Hollow Sentinel at the Citadel Forecourt.
#[derive(Debug, Clone)]
pub struct SentinelSim {
    pub pos: [f32; 2],
    pub yaw: f32,
    pub hp: f32,
    pub max_hp: f32,
    pub phase: SentinelPhase,
    pub phase_timer: f32,
    pub cleave_hit_applied: bool,
    /// Seconds until the severed 2D healing ley-line reforms (`0.0` = intact & healing).
    pub ley_sever_timer: f32,
    pub ley_heal_tick: f32,
}

impl Default for SentinelSim {
    fn default() -> Self {
        Self {
            pos: SENTINEL_SPAWN_XZ,
            yaw: std::f32::consts::PI, // Face south toward approaching player
            hp: SENTINEL_MAX_HP,
            max_hp: SENTINEL_MAX_HP,
            phase: SentinelPhase::Dormant,
            phase_timer: 0.0,
            cleave_hit_applied: false,
            ley_sever_timer: 0.0,
            ley_heal_tick: 6.0,
        }
    }
}

impl SentinelSim {
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    pub fn is_alive(&self) -> bool {
        self.phase != SentinelPhase::Defeated && self.hp > 0.0
    }

    pub fn ley_line_intact(&self) -> bool {
        self.is_alive() && self.ley_sever_timer <= 0.0
    }

    /// Ground offset of the Sentinel's clickable 2D cast shadow (projected southeast).
    pub fn shadow_center(&self) -> [f32; 2] {
        [self.pos[0] + 1.35, self.pos[1] + 1.55]
    }

    pub fn sever_ley_line(&mut self) -> bool {
        if !self.ley_line_intact() {
            return false;
        }
        self.ley_sever_timer = 18.0;
        self.ley_heal_tick = 8.0;
        true
    }

    pub fn apply_stagger(&mut self, duration: f32) {
        if !self.is_alive() {
            return;
        }
        self.phase = SentinelPhase::Staggered;
        self.phase_timer = self.phase_timer.max(duration);
        self.cleave_hit_applied = true;
    }

    pub fn take_damage(&mut self, amount: f32) {
        if !self.is_alive() {
            return;
        }
        self.hp = (self.hp - amount).max(0.0);
        if self.hp <= 0.0 {
            self.phase = SentinelPhase::Defeated;
            self.phase_timer = 0.0;
        }
    }

    /// Advances the 2D healing ley-line timer; returns true if a heal pulse fired.
    pub fn tick_ley_line(&mut self, dt: f32) -> bool {
        if !self.is_alive() || self.phase == SentinelPhase::Dormant {
            return false;
        }
        if self.ley_sever_timer > 0.0 {
            self.ley_sever_timer = (self.ley_sever_timer - dt).max(0.0);
            return false;
        }
        self.ley_heal_tick -= dt;
        if self.ley_heal_tick <= 0.0 {
            self.ley_heal_tick = 8.0;
            if self.hp < self.max_hp {
                self.hp = (self.hp + 8.0).min(self.max_hp);
                return true;
            }
        }
        false
    }
}

/// Minimum Euclidean distance from point `p` to line segment `a`–`b` in XZ.
pub fn point_to_segment_dist(p: [f32; 2], a: [f32; 2], b: [f32; 2]) -> f32 {
    let abx = b[0] - a[0];
    let abz = b[1] - a[1];
    let len_sq = abx * abx + abz * abz;
    if len_sq < 1e-6 {
        return (p[0] - a[0]).hypot(p[1] - a[1]);
    }
    let t = (((p[0] - a[0]) * abx + (p[1] - a[1]) * abz) / len_sq).clamp(0.0, 1.0);
    let qx = a[0] + abx * t;
    let qz = a[1] + abz * t;
    (p[0] - qx).hypot(p[1] - qz)
}

/// Returns `true` if 2D line segments `a`–`b` and `c`–`d` intersect in XZ.
pub fn segments_intersect(a: [f32; 2], b: [f32; 2], c: [f32; 2], d: [f32; 2]) -> bool {
    let orient = |p: [f32; 2], q: [f32; 2], r: [f32; 2]| {
        (q[0] - p[0]) * (r[1] - p[1]) - (q[1] - p[1]) * (r[0] - p[0])
    };
    let o1 = orient(a, b, c);
    let o2 = orient(a, b, d);
    let o3 = orient(c, d, a);
    let o4 = orient(c, d, b);
    (o1 * o2 < 0.0) && (o3 * o4 < 0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classify_stroke_distinguishes_click_line_and_loop() {
        let click = classify_stroke(&[[1.0, 2.0], [1.2, 2.1]]).unwrap();
        assert!(matches!(click, InkStrokeKind::ClickSlash { .. }));

        let line = classify_stroke(&[[0.0, 0.0], [2.0, 0.0], [4.0, 0.0]]).unwrap();
        assert!(matches!(line, InkStrokeKind::InkRampart { length, .. } if (length - 4.0).abs() < 0.01));

        let mut circle = Vec::new();
        for i in 0..=16 {
            let a = (i as f32) * std::f32::consts::TAU / 16.0;
            circle.push([a.cos() * 2.2, a.sin() * 2.2]);
        }
        let sigil = classify_stroke(&circle).unwrap();
        assert!(matches!(sigil, InkStrokeKind::CinderSigil { radius, .. } if radius > 1.8));
    }

    #[test]
    fn parry_refills_ink_and_hit_breaks_concentration() {
        let mut res = CombatResources::default();
        assert!(res.spend_ink(2));
        assert_eq!(res.ink, 2);
        res.concentration = Some(ConcentrationSpell::ShadowPin { remaining: 5.0 });

        res.add_ink(2);
        assert_eq!(res.ink, MAX_INK_CHARGES);

        let broke = res.take_damage(20.0);
        assert!(broke);
        assert!(res.concentration.is_none());
        assert_eq!(res.hp, 80.0);
    }

    #[test]
    fn ley_line_sever_pauses_sentinel_heal() {
        let mut s = SentinelSim::default();
        s.phase = SentinelPhase::Stalking;
        s.take_damage(40.0);
        assert!(s.ley_line_intact());
        assert!(s.sever_ley_line());
        assert!(!s.ley_line_intact());

        // While severed, ticking should not heal.
        let hp_before = s.hp;
        for _ in 0..10 {
            assert!(!s.tick_ley_line(1.0));
        }
        assert_eq!(s.hp, hp_before);

        // Once 18s elapses, ley-line reforms and eventually heals.
        for _ in 0..10 {
            s.tick_ley_line(1.0);
        }
        assert!(s.ley_line_intact());
        let mut healed = false;
        for _ in 0..10 {
            if s.tick_ley_line(1.0) {
                healed = true;
            }
        }
        assert!(healed && s.hp > hp_before);
    }
}
