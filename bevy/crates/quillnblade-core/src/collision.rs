use serde::{Deserialize, Serialize};

use crate::world::{
    AnchorLandmark, BoulderPlacement, CottagePlacement, LandmarkKind, PinePlacement, TownPropKind,
    TownPropPlacement, ValleyWorld,
};

// The gate extends the valley beyond the forecourt. Coordinates include player clearance.
fn in_playable_area(x: f32, z: f32) -> bool {
    if z >= ValleyWorld::CITADEL_FORECOURT_Z {
        return true;
    }
    let court = z - ValleyWorld::CITADEL_Z;
    if court > 22. {
        return x.abs() <= 3.1;
    }
    if court >= -18. {
        let x = x.abs();
        // Reflecting basins and the two rows of arcade piers.
        return x < 40.8
            && !((12.0..=25.0).contains(&x) && (court - 2.).abs() < 11.)
            && !((x - 31.).abs() < 1.6
                && [-14., -6., 2., 10., 18.]
                    .iter()
                    .any(|b| (court - b).abs() < 1.6));
    }
    if court >= -53. {
        return x.abs() < 10.;
    }
    let z = (z - ValleyWorld::KEEP_Z) / ValleyWorld::KEEP_SCALE;
    let x = x / ValleyWorld::KEEP_SCALE;
    let west = x < 0.;
    let x = x.abs();
    if x >= 11.1 {
        if x <= 26.5 {
            return (z.abs() - 5.).abs() < 1.9;
        }
        if x >= 41.4 || z.abs() >= 11.4 {
            return false;
        }
        if west {
            return !(x > 35.4
                && ([-6., 0., 6.].iter().any(|b| (z - b).abs() < 0.6)
                    || (x < 36.6 && (z.abs() - 3.).abs() > 0.95 && (z.abs() - 9.).abs() > 0.95)));
        }
        return !((x - 34.).abs() < 2.7 && z < -8.1
            || ((x - 34.).abs() > 1.65
                && (x - 34.).abs() < 5.8
                && [-3., 0., 3., 6.].iter().any(|b| (z - b).abs() < 0.8)));
    }
    if z > 21.4 {
        return x <= 3.1;
    }
    x < 11.1
        && z > -21.2
        && !(x < 2.6 && z < -16.8)
        && [-16., -8., 0., 8., 16.]
            .iter()
            .all(|b| (x - 6.).hypot(z - b) > 1.65)
        && !(x > 8.35 && x < 10.95 && (z.abs() - 12.).abs() < 2.1)
}

impl CottagePlacement {
    pub fn is_public(&self) -> bool {
        matches!(
            self.style,
            crate::CottageStyle::Inn | crate::CottageStyle::Church
        )
    }

    pub fn local_xz(&self, x: f32, z: f32) -> [f32; 2] {
        let (s, c) = self.yaw.sin_cos();
        let (dx, dz) = (x - self.x, z - self.z);
        [
            (dx * c - dz * s) / self.scale,
            (dx * s + dz * c) / self.scale,
        ]
    }

    pub fn solid(&self, x: f32, z: f32, hx: f32, hz: f32) -> Collider {
        let (s, c) = self.yaw.sin_cos();
        Collider::Box {
            x: self.x + (x * c + z * s) * self.scale,
            z: self.z + (z * c - x * s) * self.scale,
            hx: hx * self.scale,
            hz: hz * self.scale,
            yaw: self.yaw,
        }
    }
}

/// Horizontal collision radius of the player in world units.
pub const PLAYER_RADIUS: f32 = 0.45;

/// Engine-agnostic 2D horizontal collider primitive in world XZ coordinates.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum Collider {
    Circle {
        x: f32,
        z: f32,
        radius: f32,
    },
    Box {
        x: f32,
        z: f32,
        hx: f32,
        hz: f32,
        yaw: f32,
    },
}

impl Collider {
    /// Builds the flat list of static world colliders from canonical placement data.
    pub fn build_world_colliders(
        cottages: &[CottagePlacement],
        pines: &[PinePlacement],
        boulders: &[BoulderPlacement],
        town_props: &[TownPropPlacement],
        landmarks: &[AnchorLandmark],
    ) -> Vec<Self> {
        let mut colliders = Vec::with_capacity(
            cottages.len() + pines.len() + boulders.len() + town_props.len() * 2 + 10,
        );

        for c in cottages {
            if c.is_public() {
                let [w, d] = c.style.footprint_half_extents();
                let half = (w - 1.16) * 0.5;
                colliders.push(c.solid(0., -d, w, 0.13));
                for s in [-1., 1.] {
                    colliders.push(c.solid(w * s, 0., 0.13, d));
                    colliders.push(c.solid((w - half) * s, d, half, 0.13));
                }
                if c.style == crate::CottageStyle::Inn {
                    colliders.push(c.solid(-2.55, 0., 0.08, 2.1));
                } else {
                    for side in [-1., 1.] {
                        for z in [-1.45, 0.55, 2.55] {
                            colliders.push(c.solid(side * 2.14, z, 1.0, 0.36));
                        }
                    }
                    colliders.push(c.solid(0., -3.72, 1.36, 0.49));
                }
                continue;
            }
            let [hx, hz] = c.style.footprint_half_extents();
            colliders.push(Self::Box {
                x: c.x,
                z: c.z,
                hx: hx * c.scale,
                hz: hz * c.scale,
                yaw: c.yaw,
            });
        }

        for p in pines {
            colliders.push(Self::Circle {
                x: p.x,
                z: p.z,
                radius: p.trunk_collider_radius(),
            });
        }

        for b in boulders {
            colliders.push(Self::Circle {
                x: b.x,
                z: b.z,
                radius: b.collider_radius(),
            });
        }

        for prop in town_props {
            match prop.kind {
                TownPropKind::StoneWell => {
                    colliders.push(Self::Circle {
                        x: prop.x,
                        z: prop.z,
                        radius: TownPropKind::WELL_BASIN_RADIUS,
                    });
                }
                TownPropKind::NorthernGate => {
                    let (sin_y, cos_y) = prop.yaw.sin_cos();
                    let half = TownPropKind::NORTHERN_GATE_PILLAR_SIZE * 0.5;
                    for sign in [-1.0_f32, 1.0_f32] {
                        let gx = sign * TownPropKind::NORTHERN_GATE_PILLAR_OFFSET_X;
                        colliders.push(Self::Box {
                            x: prop.x + gx * cos_y,
                            z: prop.z - gx * sin_y,
                            hx: half,
                            hz: half,
                            yaw: prop.yaw,
                        });
                    }
                }
                TownPropKind::WoodenFence => {
                    colliders.push(Self::Box {
                        x: prop.x,
                        z: prop.z,
                        hx: TownPropKind::FENCE_WIDTH * 0.5,
                        hz: TownPropKind::FENCE_HALF_DEPTH,
                        yaw: prop.yaw,
                    });
                }
                TownPropKind::LaundryLine => {
                    let (sin_y, cos_y) = prop.yaw.sin_cos();
                    for sign in [-1.0_f32, 1.0] {
                        let dx = sign * TownPropKind::LAUNDRY_HALF_SPAN;
                        colliders.push(Self::Circle {
                            x: prop.x + dx * cos_y,
                            z: prop.z - dx * sin_y,
                            radius: TownPropKind::POST_COLLIDER_RADIUS,
                        });
                    }
                }
                TownPropKind::LanternPost | TownPropKind::Signpost => {
                    colliders.push(Self::Circle {
                        x: prop.x,
                        z: prop.z,
                        radius: TownPropKind::POST_COLLIDER_RADIUS,
                    });
                }
                kind => {
                    if let Some([hx, hz]) = kind.dressing_half_extents() {
                        colliders.push(Self::Box {
                            x: prop.x,
                            z: prop.z,
                            hx,
                            hz,
                            yaw: prop.yaw,
                        });
                    }
                }
            }
        }

        for landmark in landmarks {
            match landmark.kind {
                LandmarkKind::NorthernWatchpost => {
                    colliders.push(Self::Circle {
                        x: landmark.x,
                        z: landmark.z,
                        radius: LandmarkKind::WATCHPOST_TOWER_RADIUS,
                    });
                }
                LandmarkKind::WaysideShrine => {
                    let inner_half = LandmarkKind::SHRINE_PILLAR_SIZE * 0.5;
                    for sign in [-1.0_f32, 1.0_f32] {
                        colliders.push(Self::Box {
                            x: landmark.x + sign * LandmarkKind::SHRINE_INNER_PILLAR_OFFSET_X,
                            z: landmark.z,
                            hx: inner_half,
                            hz: inner_half,
                            yaw: 0.0,
                        });
                    }
                    let outer_half = inner_half * LandmarkKind::SHRINE_OUTER_SCALE;
                    for i in 0..LandmarkKind::SHRINE_OUTER_PILLAR_COUNT {
                        let a = (i as f32) * std::f32::consts::TAU
                            / (LandmarkKind::SHRINE_OUTER_PILLAR_COUNT as f32)
                            + LandmarkKind::SHRINE_OUTER_PHASE;
                        colliders.push(Self::Box {
                            x: landmark.x + a.cos() * LandmarkKind::SHRINE_OUTER_RING_RADIUS,
                            z: landmark.z + a.sin() * LandmarkKind::SHRINE_OUTER_RING_RADIUS,
                            hx: outer_half,
                            hz: outer_half,
                            yaw: 0.0,
                        });
                    }
                }
                _ => {}
            }
        }

        colliders
    }

    #[inline]
    fn resolve(&self, px: f32, pz: f32, radius: f32) -> (f32, f32) {
        match *self {
            Self::Circle { x, z, radius: cr } => {
                let reach = cr + radius;
                if (px - x).abs() >= reach || (pz - z).abs() >= reach {
                    return (px, pz);
                }
                resolve_circle_vs_circle(px, pz, radius, x, z, cr)
            }
            Self::Box { x, z, hx, hz, yaw } => {
                let reach = hx + hz + radius;
                if (px - x).abs() >= reach || (pz - z).abs() >= reach {
                    return (px, pz);
                }
                resolve_circle_vs_obb(px, pz, radius, x, z, hx, hz, yaw)
            }
        }
    }
}

/// Push a 2D circle `(px, pz, r)` out of a static circle `(cx, cz, cr)`.
#[inline]
fn resolve_circle_vs_circle(px: f32, pz: f32, r: f32, cx: f32, cz: f32, cr: f32) -> (f32, f32) {
    let min_dist = r + cr;
    let dx = px - cx;
    let dz = pz - cz;
    let dist_sq = dx * dx + dz * dz;
    if dist_sq >= min_dist * min_dist {
        return (px, pz);
    }
    if dist_sq > 1e-8 {
        let dist = dist_sq.sqrt();
        let scale = min_dist / dist;
        (cx + dx * scale, cz + dz * scale)
    } else {
        (cx, cz + min_dist)
    }
}

/// Push a 2D circle `(px, pz, r)` out of a Y-rotated box centered at `(cx, cz)`
/// with half-extents `(hx, hz)` and Bevy Y-rotation `yaw`.
#[inline]
#[allow(clippy::too_many_arguments)]
fn resolve_circle_vs_obb(
    px: f32,
    pz: f32,
    r: f32,
    cx: f32,
    cz: f32,
    hx: f32,
    hz: f32,
    yaw: f32,
) -> (f32, f32) {
    let (sin_y, cos_y) = yaw.sin_cos();
    let dx = px - cx;
    let dz = pz - cz;
    // Transform world offset into the box's local XZ frame (inverse of Y-rotation).
    let lx = dx * cos_y - dz * sin_y;
    let lz = dx * sin_y + dz * cos_y;

    let qx = lx.clamp(-hx, hx);
    let qz = lz.clamp(-hz, hz);
    let ox = lx - qx;
    let oz = lz - qz;
    let dist_sq = ox * ox + oz * oz;

    let (nlx, nlz) = if dist_sq > 1e-8 {
        if dist_sq >= r * r {
            return (px, pz);
        }
        let dist = dist_sq.sqrt();
        let push = r - dist;
        (lx + (ox / dist) * push, lz + (oz / dist) * push)
    } else {
        // Circle center is inside the box: eject along the shallowest axis.
        let pen_x = hx - lx.abs();
        let pen_z = hz - lz.abs();
        if pen_x < pen_z {
            (if lx >= 0.0 { hx + r } else { -(hx + r) }, lz)
        } else {
            (lx, if lz >= 0.0 { hz + r } else { -(hz + r) })
        }
    };

    // Transform back to world XZ.
    (
        cx + nlx * cos_y + nlz * sin_y,
        cz - nlx * sin_y + nlz * cos_y,
    )
}

impl ValleyWorld {
    /// Clamps `(x, z)` to the playable valley bounds.
    #[inline]
    pub fn clamp_to_bounds(&self, x: f32, z: f32) -> [f32; 2] {
        [
            x.clamp(-self.half_width + 12.0, self.half_width - 12.0),
            if in_playable_area(x, z) {
                z.min(self.z_max)
            } else {
                self.z_min
            },
        ]
    }

    /// Resolves horizontal `(x, z)` collisions against all static world `colliders`
    /// plus any dynamic `extra` colliders (such as player-drawn Ink Ramparts),
    /// then clamps to playable valley bounds.
    pub fn resolve_collision_with_extra(
        &self,
        pos: [f32; 2],
        radius: f32,
        extra: &[Collider],
    ) -> [f32; 2] {
        let [mut px, mut pz] = self.clamp_to_bounds(pos[0], pos[1]);

        // Run a few relaxation passes so corners between adjacent obstacles resolve cleanly.
        for _ in 0..3 {
            for collider in &self.colliders {
                (px, pz) = collider.resolve(px, pz, radius);
            }
            for collider in extra {
                (px, pz) = collider.resolve(px, pz, radius);
            }
            // A rampart can push against a room wall. Keep the valid starting
            // point instead of clamping the player all the way to the gate.
            if pos[1] < self.z_min && in_playable_area(pos[0], pos[1]) && !in_playable_area(px, pz)
            {
                return pos;
            }
            [px, pz] = self.clamp_to_bounds(px, pz);
        }

        [px, pz]
    }

    /// Resolves horizontal `(x, z)` collisions against all world `colliders`,
    /// then clamps to playable valley bounds.
    pub fn resolve_collision(&self, pos: [f32; 2], radius: f32) -> [f32; 2] {
        self.resolve_collision_with_extra(pos, radius, &[])
    }

    /// Moves horizontally from `from` toward `to` with sub-stepping against static and
    /// dynamic `extra` colliders, returning the final collision-resolved `(x, z)`.
    pub fn move_with_collision_with_extra(
        &self,
        from: [f32; 2],
        to: [f32; 2],
        radius: f32,
        extra: &[Collider],
    ) -> [f32; 2] {
        let dx = to[0] - from[0];
        let dz = to[1] - from[1];
        let dist = dx.hypot(dz);
        let max_step = (radius * 0.5).max(0.15);
        let steps = (dist / max_step).ceil().max(1.0) as usize;

        let mut cur = from;
        let step_dx = dx / steps as f32;
        let step_dz = dz / steps as f32;
        for _ in 0..steps {
            let mut next = [cur[0] + step_dx, cur[1] + step_dz];
            if !in_playable_area(next[0], cur[1]) {
                next[0] = cur[0];
            }
            if !in_playable_area(next[0], next[1]) {
                next[1] = cur[1].min(self.z_min);
            }
            cur = self.resolve_collision_with_extra(next, radius, extra);
        }
        cur
    }

    /// Moves horizontally from `from` toward `to` with sub-stepping to prevent tunneling
    /// through thin props or corners, returning the final collision-resolved `(x, z)`.
    pub fn move_with_collision(&self, from: [f32; 2], to: [f32; 2], radius: f32) -> [f32; 2] {
        self.move_with_collision_with_extra(from, to, radius, &[])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rampart_against_hall_wall_does_not_eject_player() {
        let world = ValleyWorld::generate(ValleyWorld::DEFAULT_SEED);
        let p = [10.9 * ValleyWorld::KEEP_SCALE, ValleyWorld::KEEP_Z];
        let rampart = Collider::Circle {
            x: 10. * ValleyWorld::KEEP_SCALE,
            z: p[1],
            radius: ValleyWorld::KEEP_SCALE,
        };
        assert_eq!(
            world.resolve_collision_with_extra(p, PLAYER_RADIUS, &[rampart]),
            p
        );
    }

    #[test]
    fn spawn_and_road_are_collision_free() {
        let world = ValleyWorld::generate(ValleyWorld::DEFAULT_SEED);
        let spawn_xz = [world.spawn_pos[0], world.spawn_pos[2]];
        let resolved = world.resolve_collision(spawn_xz, PLAYER_RADIUS);
        assert!(
            (resolved[0] - spawn_xz[0]).abs() < 1e-5 && (resolved[1] - spawn_xz[1]).abs() < 1e-5,
            "spawn {spawn_xz:?} collided and moved to {resolved:?}"
        );

        for pt in &world.road_points {
            if pt[2] < world.z_min || pt[2] > world.z_max {
                continue;
            }
            let p = [pt[0], pt[2]];
            let r = world.resolve_collision(p, PLAYER_RADIUS);
            let disp = (r[0] - p[0]).hypot(r[1] - p[1]);
            assert!(
                disp < 1e-4,
                "road point {p:?} collided with obstacle (displaced by {disp})"
            );
        }
    }

    #[test]
    fn houses_block_and_slide_player() {
        let world = ValleyWorld::generate(ValleyWorld::DEFAULT_SEED);
        let house = world.cottages.iter().find(|c| !c.is_public()).unwrap();
        let [_, hz] = house.style.footprint_half_extents();

        // Pushing into the center of a house must eject the player outside its wall.
        let resolved = world.resolve_collision([house.x, house.z], PLAYER_RADIUS);
        let dist = (resolved[0] - house.x).hypot(resolved[1] - house.z);
        assert!(
            dist >= hz * house.scale + PLAYER_RADIUS - 0.01,
            "player remained inside house at {resolved:?} (dist={dist})"
        );

        // Moving diagonally into a house wall should slide along the wall instead of tunneling.
        let (s, c) = house.yaw.sin_cos();
        let start = [
            house.x + s * (hz * house.scale + 1.),
            house.z + c * (hz * house.scale + 1.),
        ];
        let target = [house.x + c * 1.5, house.z - s * 1.5];
        let moved = world.move_with_collision(start, target, PLAYER_RADIUS);
        assert!(
            house.local_xz(moved[0], moved[1])[0] > 0.5,
            "expected lateral slide along wall"
        );
        assert!(
            house.local_xz(moved[0], moved[1])[1] >= hz,
            "player tunneled past south wall: {moved:?}"
        );
    }

    #[test]
    fn trees_and_boulders_block_player() {
        let world = ValleyWorld::generate(ValleyWorld::DEFAULT_SEED);

        let pine = &world.pines[0];
        let resolved_pine = world.resolve_collision([pine.x + 0.1, pine.z], PLAYER_RADIUS);
        let pine_dist = (resolved_pine[0] - pine.x).hypot(resolved_pine[1] - pine.z);
        assert!(
            pine_dist >= pine.trunk_collider_radius() + PLAYER_RADIUS - 1e-3,
            "player penetrated pine tree (dist={pine_dist})"
        );

        let boulder = &world.boulders[0];
        let resolved_rock = world.resolve_collision([boulder.x, boulder.z + 0.1], PLAYER_RADIUS);
        let rock_dist = (resolved_rock[0] - boulder.x).hypot(resolved_rock[1] - boulder.z);
        assert!(
            rock_dist >= boulder.collider_radius() + PLAYER_RADIUS - 1e-3,
            "player penetrated boulder (dist={rock_dist})"
        );
    }

    #[test]
    fn extra_colliders_block_movement() {
        let world = ValleyWorld::generate(ValleyWorld::DEFAULT_SEED);
        let wall = Collider::Box {
            x: 0.0,
            z: -180.0,
            hx: 3.0,
            hz: 0.35,
            yaw: 0.0,
        };
        let moved = world.move_with_collision_with_extra(
            [0.0, -178.0],
            [0.0, -183.0],
            PLAYER_RADIUS,
            &[wall],
        );
        assert!(
            moved[1] >= -180.0 + 0.35 + PLAYER_RADIUS - 0.02,
            "player tunneled through dynamic ink wall: {moved:?}"
        );
    }
}
