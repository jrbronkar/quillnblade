use crate::world::{CottageStyle, LandmarkKind, TownPropKind, ValleyWorld};

/// Horizontal collision radius of the player in world units.
pub const PLAYER_RADIUS: f32 = 0.45;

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
            z.clamp(self.z_min, self.z_max),
        ]
    }

    /// Resolves horizontal `(x, z)` collisions against houses, trees, rocks, town props,
    /// and solid landmarks, then clamps to playable valley bounds.
    pub fn resolve_collision(&self, pos: [f32; 2], radius: f32) -> [f32; 2] {
        let [mut px, mut pz] = self.clamp_to_bounds(pos[0], pos[1]);

        // Run a few relaxation passes so corners between adjacent obstacles resolve cleanly.
        for _ in 0..3 {
            // 1. Houses (cottages & tavern)
            for c in &self.cottages {
                let (hx, hz) = match c.style {
                    CottageStyle::Tavern => (3.3 * c.scale, 2.6 * c.scale),
                    CottageStyle::ClayRoof | CottageStyle::SlateRoof => {
                        (2.5 * c.scale, 2.3 * c.scale)
                    }
                };
                // Quick broad-phase check before trig.
                let bound = hx + hz + radius;
                if (px - c.x).abs() < bound && (pz - c.z).abs() < bound {
                    (px, pz) = resolve_circle_vs_obb(px, pz, radius, c.x, c.z, hx, hz, c.yaw);
                }
            }

            // 2. Pine trees (trunk + lower bough core)
            for p in &self.pines {
                let cr = p.radius * 0.55;
                let reach = cr + radius;
                if (px - p.x).abs() < reach && (pz - p.z).abs() < reach {
                    (px, pz) = resolve_circle_vs_circle(px, pz, radius, p.x, p.z, cr);
                }
            }

            // 3. Valley boulders / rocks
            for b in &self.boulders {
                let cr = b.scale * 1.08;
                let reach = cr + radius;
                if (px - b.x).abs() < reach && (pz - b.z).abs() < reach {
                    (px, pz) = resolve_circle_vs_circle(px, pz, radius, b.x, b.z, cr);
                }
            }

            // 4. Town props (stone well, northern gate pillars, fences, lanterns, signposts)
            for prop in &self.town_props {
                match prop.kind {
                    TownPropKind::StoneWell => {
                        (px, pz) = resolve_circle_vs_circle(px, pz, radius, prop.x, prop.z, 1.35);
                    }
                    TownPropKind::NorthernGate => {
                        let (sin_y, cos_y) = prop.yaw.sin_cos();
                        for gx in [-3.9_f32, 3.9_f32] {
                            let cx = prop.x + gx * cos_y;
                            let cz = prop.z - gx * sin_y;
                            (px, pz) =
                                resolve_circle_vs_obb(px, pz, radius, cx, cz, 0.9, 0.9, prop.yaw);
                        }
                    }
                    TownPropKind::WoodenFence => {
                        (px, pz) = resolve_circle_vs_obb(
                            px, pz, radius, prop.x, prop.z, 2.1, 0.25, prop.yaw,
                        );
                    }
                    TownPropKind::LanternPost | TownPropKind::Signpost => {
                        (px, pz) = resolve_circle_vs_circle(px, pz, radius, prop.x, prop.z, 0.25);
                    }
                }
            }

            // 5. Solid landmark structures (watchpost tower, shrine pillars)
            for landmark in &self.landmarks {
                match landmark.kind {
                    LandmarkKind::NorthernWatchpost => {
                        (px, pz) = resolve_circle_vs_circle(
                            px, pz, radius, landmark.x, landmark.z, 3.2,
                        );
                    }
                    LandmarkKind::WaysideShrine => {
                        for gx in [-2.1_f32, 2.1_f32] {
                            (px, pz) = resolve_circle_vs_obb(
                                px,
                                pz,
                                radius,
                                landmark.x + gx,
                                landmark.z,
                                0.48,
                                0.48,
                                0.0,
                            );
                        }
                        for i in 0..5 {
                            let a = (i as f32) * std::f32::consts::TAU / 5.0 + 0.4;
                            let ox = landmark.x + a.cos() * 5.8;
                            let oz = landmark.z + a.sin() * 5.8;
                            (px, pz) = resolve_circle_vs_obb(
                                px, pz, radius, ox, oz, 0.36, 0.36, 0.0,
                            );
                        }
                    }
                    _ => {}
                }
            }

            [px, pz] = self.clamp_to_bounds(px, pz);
        }

        [px, pz]
    }

    /// Moves horizontally from `from` toward `to` with sub-stepping to prevent tunneling
    /// through thin props or corners, returning the final collision-resolved `(x, z)`.
    pub fn move_with_collision(&self, from: [f32; 2], to: [f32; 2], radius: f32) -> [f32; 2] {
        let dx = to[0] - from[0];
        let dz = to[1] - from[1];
        let dist = dx.hypot(dz);
        let max_step = (radius * 0.5).max(0.15);
        let steps = (dist / max_step).ceil().max(1.0) as usize;

        let mut cur = from;
        let step_dx = dx / steps as f32;
        let step_dz = dz / steps as f32;
        for _ in 0..steps {
            cur = self.resolve_collision([cur[0] + step_dx, cur[1] + step_dz], radius);
        }
        cur
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
        let house = &world.cottages[0];

        // Pushing into the center of a house must eject the player outside its wall.
        let resolved = world.resolve_collision([house.x, house.z], PLAYER_RADIUS);
        let dist = (resolved[0] - house.x).hypot(resolved[1] - house.z);
        assert!(
            dist >= 2.3 * house.scale + PLAYER_RADIUS - 0.01,
            "player remained inside house at {resolved:?} (dist={dist})"
        );

        // Moving diagonally into a house wall should slide along the wall instead of tunneling.
        let start = [house.x, house.z + 6.0 * house.scale];
        let target = [house.x + 1.5, house.z];
        let moved = world.move_with_collision(start, target, PLAYER_RADIUS);
        assert!(moved[0] > start[0] + 0.5, "expected lateral slide along wall");
        assert!(
            moved[1] >= house.z + 2.3 * house.scale,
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
            pine_dist >= pine.radius * 0.55 + PLAYER_RADIUS - 1e-3,
            "player penetrated pine tree (dist={pine_dist})"
        );

        let boulder = &world.boulders[0];
        let resolved_rock = world.resolve_collision([boulder.x, boulder.z + 0.1], PLAYER_RADIUS);
        let rock_dist = (resolved_rock[0] - boulder.x).hypot(resolved_rock[1] - boulder.z);
        assert!(
            rock_dist >= boulder.scale * 1.08 + PLAYER_RADIUS - 1e-3,
            "player penetrated boulder (dist={rock_dist})"
        );
    }
}
