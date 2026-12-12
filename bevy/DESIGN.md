# Quill & Blade — Design & Architecture Spec

Use the [creative direction guide](ART_DIRECTION.md) for visual, audio and interaction decisions. The [village development plan](DEVELOPMENT_PLAN.md#creative-review-index) maps each topic to implementation tasks and playtest criteria.

---

## 1. Core Identity (Locked Decisions)

| Pillar | Decision |
| :--- | :--- |
| **Genre** | Dark-Fantasy Cooperative Roguelike (1–4 players, solo-viable) |
| **Engine** | **Bevy (Pure Rust)** — ECS-native, `wgpu` rendering, code-first procedural workflow |
| **Signature Hook** | **Shifting Perspective (*Quill View* ↔ *Blade View*)** — seamless smooth camera dive between a 2D low-bit top-down world and a much darker, massive-scale 3D ground-level world |
| **World Structure** | **Set Anchor Landmarks** (starting valley village, shrines, watchtowers, passes, the colossal Citadel) with **procedural terrain, roads, and encounters generated between them**, sharing exact coordinates across 2D and 3D |
| **Movement** | Seamless WASD / mouse movement in both 2D Quill View and 3D Blade View |
| **Co-op Hook** | **Cross-Scope Co-op** — players share the exact same physical world while independently choosing 2D or 3D view, enabling cross-perspective puzzles, scouting, and combat coordination |
| **Visual Pipeline** | **Unified Low-Res Painterly Pixel Buffer** (e.g., 480×270) with shared dark-fantasy palette/posterization shader, architected to allow future art-representation blending (pixel 2D → painterly 3D) |
| **Combat System** | Real-time cross-scope combat (**Space & Topology in 2D** vs. **Placement & Verticality in 3D**) with D&D-style drawn spell limits, Souls-like 3D dueling, and intentional scope-diving — see [COMBAT_DESIGN.md](COMBAT_DESIGN.md) |

---

## 2. The Two Scopes: Quill View vs. Blade View

### Quill View (2D Top-Down Low-Bit)
- **Atmosphere**: Deceptively clean, charted, low-bit overhead view of winding valley roads, miniature villages, pine forests, and inscribed floor/ley-line patterns.
- **Reactive Creeping Darkness**: An ink-like vignette creeps inward from the corners of the 2D screen whenever you approach something hidden in the third dimension — acting as an eerie, diegetic warning to look up from the map.
- **Unique 2D Visibility**: Macro valley layout, ally locations across the region, inscribed ground sigils/ley-lines, and safe paths invisible from eye level.

### Blade View (3D Ground-Level Massive Scale)
- **Transition**: Press the flip key and the orthographic 2D camera **smoothly pitches and dives** down to eye-level perspective while exponential dark fog rolls in, the color palette shifts darker, and your off-hand torch ignites alongside your blade.
- **Atmosphere**: Oppressive dark-fantasy scale — towering mountain ridges, tiny cottages along the valley road, and a colossal gothic citadel looming high in the misty sky.
- **Unique 3D Visibility**: Things that *cannot be seen* in two dimensions — towering silhouettes on distant ridges, cursed monoliths, high spire runes, distant co-op signal fires, and the true corrupted forms of seemingly normal landmarks.

### Cross-Scope Co-op in Action
- All players exist at the exact same `(x, y, z)` coordinates, but each player controls their own scope independently:
  - **Cross-Scope Puzzles**: One player stays in 2D Quill View reading ancient ground glyphs or tracking shifting valley paths while another stands in 3D Blade View inspecting towering runes, lighting beacons, or navigating 3D-only monoliths.
  - **Diegetic Ally Tells**: In 3D, a teammate currently in 2D Quill View appears bowed over an open glowing chronicle; in 2D, a teammate in 3D Blade View casts a warm flickering torch cone cutting through the creeping ink-darkness.

---

## 3. Technical Architecture (Bevy + Pure Rust)

```mermaid
flowchart TD
    subgraph Workspace["Cargo Workspace (/Users/jrbronkar/sources/quillnblade)"]
        Core["quillnblade-core\n(Pure Rust, no rendering deps)"]
        Client["quillnblade-client\n(Bevy Engine)"]
    end

    subgraph CoreModules["Core Simulation"]
        Anchors["Set Anchor Landmarks\n(Village, Shrines, Citadel)"]
        ProcGen["Procedural Valley & Road Gen\n(Between Anchors)"]
        ScopeData["Dual-Scope Entity Data\n(2D-only, 3D-only, Shared)"]
        Players["Co-op Player States\n(Pos, Facing, Active Scope)"]
    end

    subgraph BevyPipeline["Bevy Rendering & Camera"]
        Rig["Unified Camera Dive Rig\n(Ortho 2D <-> Perspective 3D)"]
        VisFilter["Scope Visibility System\n(RenderLayers / Fade by Dive t)"]
        LowRes["Low-Res Render Target\n(480x270 + Palette/Fog/Ink Vignette Shader)"]
        Viewmodel["First-Person Torch & Blade\n(Fades in at 3D Dive)"]
    end

    Core --> CoreModules
    Client --> BevyPipeline
    CoreModules --> BevyPipeline
```

### Key Implementation Techniques for Bevy
1. **Continuous Camera Dive Parameter (`t ∈ [0.0, 1.0]`)**:
   - `t = 0.0` → Pure **Quill View** (high top-down camera, narrow FOV / orthographic-like framing, brighter charted palette, reactive corner ink-darkness vignette).
   - `t = 1.0` → Pure **Blade View** (eye-level first-person camera, wide perspective FOV, heavy dark atmospheric height fog, warm flickering point light from the off-hand torch, first-person torch & sword viewmodel).
   - Interpolating `t` smoothly over ~0.45s drives camera pitch, height, FOV, fog density, ambient darkness, and the fade-in of 3D-only entities & first-person hands — guaranteeing zero seam between worlds.
2. **Scope-Tagged Entities**:
   - Components `OnlyInQuillView` (e.g., ground ley-lines, overhead icons), `OnlyInBladeView` (e.g., cursed monoliths, towering anomalies, spire runes), and `SharedWorldEntity` (terrain, roads, cottages, trees, Citadel) let the exact same ECS world support cross-scope puzzles cleanly.
3. **Massive-Scale Horizon Trick**:
   - Render the distant mountain range and colossal Citadel at monumental scale with layered exponential height fog so it looms over the valley from every point on the road.

---

## 4. Development Roadmap

- **Milestone 0 — The Shifting-Perspective Valley Sandbox** *(Next Step)*
  - Initialize Cargo workspace (`quillnblade-core` + `quillnblade-client` with Bevy).
  - Generate a playable valley anchored by a starting village and a colossal distant mountain Citadel, with procedural pines, cottages, and winding road between them.
  - Implement smooth **WASD/mouse movement** in both views and the **one-button camera dive (`Tab`)** between 2D Quill View and 3D Blade View.
  - Add the **reactive creeping corner darkness** in 2D and a **3D-only cursed monolith** so you can immediately feel the core magic.
  - Render through the **low-res painterly pixel buffer + dark-fantasy palette/fog pipeline** + first-person torch & sword viewmodel.
- **Milestone 1 — Cross-Scope Co-op & Puzzle Prototype**
  - Add host-authoritative 2–4 player multiplayer sync + one playable cross-scope puzzle requiring 2D Quill View + 3D Blade View cooperation.
- **Milestone 2 — Combat System Design & Integration**
  - Implement the Valley Mini-Encounter prototype specified in [COMBAT_DESIGN.md](COMBAT_DESIGN.md) (Hollow Sentinel dual-aspect enemy, 3 drawn 2D spells, 3D blade/parry/torch basics, and intentional `Tab` swap cooldown).
- **Milestone 3 — Full Roguelike Run Loop**
  - Multi-region procedural generation between anchor landmarks, escalating darkness toward the Citadel, and meta-progression.
