use serde::{Deserialize, Serialize};

/// The two playable perspectives of Quill & Blade.
/// In co-op, each player independently selects their active scope while occupying the same world.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Scope {
    /// 2D top-down low-bit view — charted valley, ley-lines, macro layout, reactive ink corners.
    Quill,
    /// 3D ground-level massive-scale view — oppressive dark fantasy, torchlight, 3D-only horrors.
    Blade,
}

impl Scope {
    pub fn toggled(self) -> Self {
        match self {
            Scope::Quill => Scope::Blade,
            Scope::Blade => Scope::Quill,
        }
    }

    /// Target continuous camera dive parameter `t ∈ [0.0, 1.0]`.
    pub fn target_dive_t(self) -> f32 {
        match self {
            Scope::Quill => 0.0,
            Scope::Blade => 1.0,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Scope::Quill => "QUILL VIEW (2D)",
            Scope::Blade => "BLADE VIEW (3D)",
        }
    }
}

/// Declares which scopes can perceive a world entity.
/// Enables cross-scope puzzles and hidden 3D anomalies within the exact same ECS world.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ScopeVisibility {
    /// Visible in both Quill View and Blade View (terrain, cottages, pines, Citadel).
    Shared,
    /// Visible ONLY in 2D Quill View (inscribed ground ley-lines, safe-path sigils, chart markers).
    QuillOnly,
    /// Visible ONLY in 3D Blade View (cursed monoliths, towering ridge watchers, dark corruption).
    BladeOnly,
}

/// Network-ready player state (designed for Milestone 1 cross-scope co-op).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlayerState {
    pub id: u32,
    pub position: [f32; 3],
    pub yaw: f32,
    pub active_scope: Scope,
}

impl PlayerState {
    pub fn new(id: u32, position: [f32; 3], yaw: f32, active_scope: Scope) -> Self {
        Self {
            id,
            position,
            yaw,
            active_scope,
        }
    }
}
