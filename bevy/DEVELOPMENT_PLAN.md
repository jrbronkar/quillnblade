# Quill & Blade village development plan

Make a living illustrated storybook that players can step inside. Quill lets players read the village at a glance. Blade lets them investigate what the illustration leaves out. A player who changes scope should still know where their companion, the road and the well are.

Use the village as the visual benchmark and the well as the gameplay benchmark. Prioritize a complete first minute before expanding the valley. Follow the locked decisions in [DESIGN.md](DESIGN.md), including solo viability and deferred combat.

## Creative review index

Use [ART_DIRECTION.md](ART_DIRECTION.md) alongside the task checklist. Find your task ID below and read the matching sections before implementation. Bring the relevant evidence to review. The twelve topics span five milestones, so one task can contribute to several topics.

| Design topic | Task IDs | Evidence to bring |
| --- | --- | --- |
| [1. Illustrated dark fantasy](ART_DIRECTION.md#1-illustrated-dark-fantasy) | A0, A1 | Grayscale spawn shot and landmark recognition |
| [2. One inhabited village](ART_DIRECTION.md#2-one-inhabited-village) | V1, V2, V4 | Bare and dressed square from three angles |
| [3. The signature dive](ART_DIRECTION.md#3-the-signature-dive) | P3, P4, L3 | Continuous dive, reversal and held movement |
| [4. One source for both scales](ART_DIRECTION.md#4-one-source-for-both-scales) | A1, A2, V2 | One material change visible in both outputs |
| [5. Lighting that leads the eye](ART_DIRECTION.md#5-lighting-that-leads-the-eye) | L1, V2 | Torch on and off at the same exposure |
| [6. Ground that records use](ART_DIRECTION.md#6-ground-that-records-use) | V3 | Seed repeat and moving ground inspection |
| [7. A traveler with weight and personality](ART_DIRECTION.md#7-a-traveler-with-weight-and-personality) | P2, A2 | Boot contact and a remote turn |
| [8. A world that moves at rest](ART_DIRECTION.md#8-a-world-that-moves-at-rest) | L2 | Thirty seconds at rest and frame-time comparison |
| [9. Movement and interaction feel](ART_DIRECTION.md#9-movement-and-interaction-feel) | P1, P4 | Approach, stop and inspect with a crossing peer |
| [10. A soundscape that changes scale](ART_DIRECTION.md#10-a-soundscape-that-changes-scale) | L3 | Blind listening, muted play and rapid reversal |
| [11. Two ways to investigate one place](ART_DIRECTION.md#11-two-ways-to-investigate-one-place) | M1, M2 | Solo, paired, late join and reconnect observations |
| [12. The illustrated journal interface](ART_DIRECTION.md#12-the-illustrated-journal-interface) | M3 | Keyboard-only onboarding and narrow-screen prompts |

## The first minute

| Beat | What the player experiences | What to observe |
| --- | --- | --- |
| Spawn at dusk | An amber tavern doorway, the well roof and a clear path stand out in Quill. | Can a new player point out the well without a waypoint? |
| Cross the square | A scarf moves past a window. Smoke drifts over the roof. Worn stones lead to the water. | Can the player tell which way a companion is walking? |
| Notice the pattern | Broken arcs in the cobbles line up around the well. Ink gathers at the edges. | Does the player suspect there is something to investigate? |
| Dive | The camera follows the traveler down. The gold ridge stays recognizable as the teal pail comes into view. | Can the player continue walking without correcting a surprise turn? |
| Inspect | A faint sound comes from below. Marks under the roof provide a clue to the pattern. | Can the player find the clue with sound muted? |
| Return | The clue makes the pattern legible. Following it reveals a passage. | Can the player explain what each view contributed? |

Treat sixty seconds as a pacing target. Leave players free to explore, reverse the transition and take longer.

## Starting point

- [The camera and traveler MVP](COHESION.md) couples lens width to distance, blends movement heading, animates procedural Quill travelers and shows a simple 3D companion. The well has a gold ridge and teal bucket. Native captures used a simulated peer. A real two-browser test is outstanding.
- [The Blender workflow](art/README.md) produces a GLB and a 12-pose strip from one editable traveler. It uses rigid parts and a single animation timeline. Bevy loads a checked-in runtime bake with the procedural artwork available as a fallback. Generated previews under target/ are local build products.
- The remaining work below is proposed. Start with **A0**. Pick one unchecked task per review. Record the task ID, dependencies, files touched, evidence and remaining gaps in the PR. Update this checklist when the acceptance criteria are demonstrated. Coordinate edits to the binary Blender source and shared rendering systems before concurrent work.

## Art direction

Aim for illustrated dark fantasy. Use crooked rooflines, deep window recesses, clustered foliage, painted surfaces and restrained highlights. Keep the village warm and inviting against a cold, unusually large valley. Leave quiet ground around important silhouettes. An unoccupied patch of road is useful when it makes a moving traveler easier to read.

| Color | sRGB | Purpose |
| --- | --- | --- |
| Deep ink | `#201C29` | Outlines, face recesses and journal marks |
| Midnight | `#26334B` | Distant silhouettes and cool shadows |
| Moonlit stone | `#718399` | Roof edges, stone planes and mist |
| Forest | `#39594A` | Vegetation base |
| Traveler ochre | `#D09836` | Hood, mantle and first-person cuffs |
| Lantern gold | `#F4CA60` | Warm focal points, well ridge and trim |
| River teal | `#2FA19D` | Companion scarf and pail |
| Parchment | `#E8D9B5` | Journal surfaces and text highlights |

Study composition in Tunic and Death’s Door, sprite readability in Octopath Traveler and Eastward, atmospheric lighting in Valheim, environmental motion in Sea of Stars and dimensional storytelling in The Plucky Squire. Create original assets. Keep Mystic Woods artwork out of browser packages until the owner confirms redistribution terms.

## 1. Art foundation

Rough prototype estimate of 3–5 days. Begin in `bevy/`. Client filenames below live in `crates/quillnblade-client/src/`.

- [ ] **A0 — Capture the baseline.** Use the default seed and record the position, yaw, pitch, viewport, internal resolution, hardware and browser. Capture spawn, tavern approach and well from both scopes plus a midpoint frame. Record a continuous dive and reversal. Measure cold load, transfer size, draw calls and median and p95 frame times over the same route on desktop and WebGPU. Attach evidence to the review. Report unavailable measurements explicitly. Agree on a browser performance budget from this baseline.
- [ ] **A1 — Establish the asset contract.** After A0, use `art/traveler.blend`, `tools/traveler.py` and `pixel_art.rs`. Document or generate shared color definitions and test exported colors. Preserve boot pivot, scale, Blender +Y to Bevy −Z, east-facing sprites and nearest sampling. Bake the same source twice and compare hashes. Check the outline, feet and scarf at game resolution. Change one material in a temporary copy and prove it reaches both outputs.
- [ ] **A2 — Connect the traveler to Bevy.** After A1, trace asset loading through `main.rs`, `pixel_art.rs`, `live.rs` and `tools/build-web.sh`. Split five idle and seven walk poses into distinct loops at 10 fps. Use matching walking contacts in both scopes. Distinguish the local traveler from a teammate at a glance. Retain a fallback during loading. Verify a clean desktop build and served browser build with no missing files, including after a reload. Keep Blender optional for playing the game.

**Exit check.** A companion crossing the square is identifiable by silhouette, palette, scale and gait before and after a dive. No foot sliding at idle or visible snap on a loop boundary.

## 2. One inhabited village

Rough prototype estimate of 5–10 days. Start after A0. Use A1 for final material choices.

- [ ] **V1 — Compose the square.** Work in `crates/quillnblade-core/src/world.rs` and `world_render.rs`. Sketch the spawn-to-well sightline before placing assets. Vary setbacks, orientation and proportions around a readable road. Give the tavern an overhang, hanging sign and recessed lit entry. Add shutters, foundations, chimneys and flower boxes to a small modular cottage kit. Retain shared world coordinates and deterministic placement. Check multiple seeds and keep traversal routes clear.
- [ ] **V2 — Finish the well.** After V1, keep one landmark through both scopes. Add a convincing stone rim, dark water, timber joints, rope and pail. Check the roof from above and the underside at eye level. Break up the dominant circles into subtle inlaid stones that later support the puzzle. Verify the ridge and pail remain recognizable in dusk light.
- [ ] **V3 — Paint the ground.** After V1, blend cobble, dirt, grass, gravel, moss, leaves and damp stone. Derive wear from paths, moisture near the well, shade under trees and dirt along foundations. Inspect for repeated tiling, floating props, seams and shimmer while walking. Add deterministic tests for any changed generation rules.
- [ ] **V4 — Tell small stories.** After V2 and V3, place a woodpile by a chimney, a cart and crates by a stall, laundry near a home and a bench beside the well. Use fences, gardens, barrels, troughs and notice boards where they explain a place. Cluster detail away from paths. Compare the square with dressing enabled and disabled at Quill resolution.

**Exit check.** A first-time visitor can identify the tavern, the well and the road out of town from silhouettes and lighting alone. Walk the route in Blade and check both sides of each facade.

## 3. Atmosphere and sound

Rough prototype estimate of 4–7 days. Begin lighting after V1. Audio prototyping can start after A0.

- [ ] **L1 — Build a lighting hierarchy.** In `camera.rs`, `world_render.rs`, `viewmodel.rs` and `assets/shaders/painterly_post.wgsl`, separate cool sky and distant mist, warm pools of window and lantern light, and responsive torchlight. Ground people and props with contact shadows. Preserve near-surface detail and distant silhouettes. Compare grayscale captures with the torch on and off. Check that ink warnings remain distinct from ordinary darkness.
- [ ] **L2 — Animate the environment.** After V3, share wind direction and strength across grass, tree clusters, smoke, signs and cloth. Vary phases. Add restrained water ripples, torch flicker, leaves or fireflies. Watch for 30 seconds while stationary. Look for synchronized loops, distracting movement near clues and frame-time spikes.
- [ ] **L3 — Give each scope an acoustic identity.** Prototype a shared musical theme with quiet acoustic layers and paper sounds overhead. Bring in spatial wind, clothing, fire, water, interior ambience and surface-dependent footsteps at eye level. Blend continuously from the same dive parameter as the camera. Test rapid reversals, browser audio startup after a user gesture, mute and volume controls. Verify sounds never stack indefinitely.

**Exit check.** Players can distinguish the two scopes by sound alone. With audio muted, lighting and visual cues still convey the route and the mystery.

## 4. Character, camera and controls

Rough prototype estimate of 5–10 days. Prototype controls after A0 and integrate character work after A2.

- [ ] **P1 — Tune movement against scale.** Measure walking and sprinting against doors, the roughly two-unit traveler and road width. Compare the current 11.5 units/s walk and 1.75× sprint with slower variants. Test acceleration, braking, turns, buffered jumps, coyote time, landings, stairs, slopes, building collision and interaction targeting. Record crossing times and choose values from playtests.
- [ ] **P2 — Give the traveler weight.** After A2, refine the hood, cape, eyes, boots, belt and satchel. Add run, jump anticipation, airborne, landing, turn, transition and interaction poses in that order. Add scarf and cape follow-through. Defer sitting and emotes. Check silhouette in monochrome, boot contact in profile and local first-person sway. Interpolate companions without inventing remote jump state.
- [ ] **P3 — Choreograph the dive.** Keep the current fast transition as a comparison. Try a first-use sequence with anticipation at 0–100 ms, descent at 100–300 ms, depth and shadows at 300–500 ms, shoulder pass at 500–700 ms and eye-level settling by 900 ms. Let the return redraw the page. Compare against a faster repeat dive. Keep input responsive, blend audio continuously and allow reversal at any point. Reduce bob and effects for motion-sensitive players.
- [ ] **P4 — Stress-test framing.** After P3 and V2, check camera collision near walls, roofs and trees. Test standing, holding W, strafing, jumping, sprinting and reversing at quarter, half and three-quarter progress. Include near-opposite yaw and narrow screens. Automate projection and direction-continuity regressions. Keep feet and a forward landmark visible through the midpoint. Let a landmark behind the final gaze exit naturally.

**Exit check.** Two browser players meet at the well. One observes from Quill while the other crosses, stops, jumps locally, dives and reverses. Swap roles. Each should be able to describe where the other player went and point to the well. Record failures separately for input, framing and network motion.

## 5. A playable mystery and a finished first impression

Rough prototype estimate of 5–10 days. Prototype the clue sequence after V2. Use completed lighting and controls for final validation.

- [ ] **M1 — Prototype the well mystery.** Quill reveals a broken pattern and safe approaches. Blade reveals scratches under the canopy and a glow below the water. Let the player match the marks to the stones to reveal a passage. Show progress, a readable wrong choice, retry and reset. A solo player can retain the clue while switching. A pair can divide observation and investigation.
- [ ] **M2 — Test shared discovery.** Start with clues derived from deterministic world data and observable player positions. Test solo, two players in opposite scopes, a late join and reconnect. Verify what each client actually sees. Protocol v1 has no shared puzzle completion field. If a persistent shared unlock needs new state, document that dependency and propose a compatible design in its own review before implementing it.
- [ ] **M3 — Design the journal interface.** Carry the palette into the browser lobby, settings, prompts and journal. Use readable type, ink icons, parchment and restrained gold. Teach movement, Tab and interaction in context. Keep the HUD sparse. Check keyboard navigation, focus, pointer capture, F2 feedback, contrast and text at small window sizes. Pair sound and color cues with shape or text.

**Exit check.** Observe a new solo player and a pair without coaching. Record time to notice the well, first voluntary dive, wrong turns and clue completion. Ask what each scope revealed. Fix the first point of confusion before adding another encounter.

## Review and handoff

Follow [AGENTS.md](AGENTS.md). Use the pinned toolchain, an isolated checkout and a reviewed topic PR. Keep live processes, credentials and deployment files outside agent work. Keep protocol v1 and snapshot compatibility. Any unavoidable migration needs upgrade, rollback and mixed-client tests.

From `bevy/`, run both checks before submitting.

```sh
cargo test --workspace --locked
python3 -B tools/test_live.py
```

For visual work, attach matching before and after captures in both scopes and a transition clip when motion changes. Compare browser measurements against A0. Prefer shared materials, instancing, limited dynamic lights and inexpensive shaders. Explain any performance tradeoff. Report the tested platforms, simulated versus real peers, open defects and next unblocked task. Estimates are for planning and should be revised after the baseline.
