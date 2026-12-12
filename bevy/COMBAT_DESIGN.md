# Quill & Blade — Combat Design Spec

> **Core Thesis:** Both **Quill View (2D)** and **Blade View (3D)** have steel *and* sorcery. The split is **not** "2D = magic, 3D = weapons"—it is **Dimension & Agency**:
> - **Quill View (2D)** rewards **space, geometry, and topology** (space-shifting, drawing terrain, planar trajectories, ley-lines, shadows, and Paper Mario-style map reveals).
> - **Blade View (3D)** rewards **placement, verticality, and precision** (aiming at height/weak points, Souls-like parrying & spacing, torch-light, and physically interacting with 3D structures).

Players should feel actively engaged and able to solve combat problems in **either** mode, while **combining both** (by intentionally switching solo, or splitting roles in co-op) unlocks the game's deepest tactics.

---

## 1. Core Pillars

| Pillar | Decision |
| :--- | :--- |
| **Pacing** | **Real-time action in both views** — deliberate, Souls-like weight that fits the existing WASD movement, ~0.45s `Tab` dive, and live multiplayer sync. |
| **Scope Identity** | **Space & Topology (2D)** vs. **Placement & Verticality (3D)** — every archetype (sword, bow, spell) has meaningful, distinct agency in both views. |
| **Scope Switching (`Tab`)** | **Intentional, not spammy** — switching has a real commitment (cooldown / cost) so solo players make deliberate tactical flips and co-op players naturally inhabit complementary views. |
| **Spell Rules** | **D&D-style limits** — each drawn/cast spell has its own rules: **Concentration** on ongoing effects (one active at a time; taking a hit breaks it), timed/instant effects for most spells, and rare **persistent-scar** spells that leave lasting 3D structures. |
| **Resources** | **Cross-feeding Stamina + Ink/Charges** — 3D combat uses regenerating Souls-like **Stamina**; 2D spatial/drawn abilities use limited **Ink / Spell Charges**. Landing risky 3D hits/parries and lighting shrines/hearths refills Ink. |
| **Enemy Design** | **Dual-Aspect Enemies + Specialists** — most enemies exist in both views with split vulnerabilities, punctuated by occasional pure-2D ink horrors and pure-3D towering horrors. |

---

## 2. How the Same Tools Transform Across 2D and 3D

Instead of locking weapons to 3D and magic to 2D, every action expresses the strengths of the active dimension:

| Tool / Action | In **Quill View (2D)** — *Space & Geometry* | In **Blade View (3D)** — *Placement & Verticality* |
| :--- | :--- | :--- |
| **Sword / Melee** | Planar crowd-cleaves, slashing invisible-in-3D floor ley-lines, cutting ink horrors, pinning cast shadows. | Deliberate Souls-like dueling: parrying towering swings, striking physical weak points, plunge-attacks off raised cover. |
| **Bow / Ranged** | Planar geometry: banking trick-shots off drawn walls, piercing enemy lines, pinning a distant shadow to the floor. | Vertical precision: aiming at high weak spots (eyes, crowns, spire runes), shooting over cover and across elevation. |
| **Spells & Ink** | **Space-shifting & cartography:** drawing 3D walls/bridges/ramps, folding or tethering space, revealing/erasing *Paper Mario*-style dotted-line map features, casting Concentration wards. | **Aimed & physical magic:** hurling directional bolts at height, channeling torch-fire to burn back fog/darkness, physically igniting or shattering 2D-drawn ink constructs. |
| **Torch / Light** | Appears as a warm flickering cone cast by a 3D teammate, cutting through the creeping corner ink-darkness on the 2D map. | Off-hand survival & combo tool: pushes back dark fog, reveals/staggers shadow horrors, and ignites Quill-drawn sigils. |

---

## 3. Quill View Space-Shifting & Map Editing

Quill View combines two complementary ways of rewriting the 3D world:

1. **Freehand Drawn Spells (Combat)**
   - Dragging on the 2D map creates physical/magical phenomena in 3D (e.g., raising a jagged obsidian/ink wall, stretching a bridge, inscribing an ignitable rune, or linking two points in space).
   - Governed by **D&D-style spell limits**:
     - **Concentration spells** (e.g., pinning a giant's shadow, holding up an ink-bridge, sustaining a ward) allow only one active per caster and break if the caster takes damage—creating natural co-op tension where a 3D teammate protects a concentrating 2D ally.
     - **Timed/Instant spells** resolve and fade without cluttering the world.
     - **Rare Persistent-Scar spells** leave lasting physical marks or ruins in the 3D valley (strictly capped).
2. **Dotted-Line Map Features (Landmarks & Puzzles)**
   - Inspired by *Paper Mario* dimensional reveals: procedural landmarks and arenas contain sketched/hidden map elements (dotted-line bridges, folded cover pillars, sealed fissures) that Quill View can **ink solid** or **erase** to reshape the 3D arena.
   - *(Full real-time heightfield terrain sculpting is kept on the backburner for later exploration.)*

---

## 4. Solo Rhythm vs. Co-op Synergy

- **Co-op (1 Quill + 1 Blade, or 2–4 players):**
  - Both players stay engaged simultaneously: the 3D player duels, aims at elevated weak points, parries, and lights the map with their torch, while the 2D player shifts space, breaks hidden floor ley-lines, draws cover/ramps, banks planar shots, and manages Concentration wards.
  - Because `Tab` switching is intentional, players commit to their perspective during a phase—or coordinate a swap when Ink runs low or a 3D-only threat closes in on the Scribe.
- **Solo (Intentional Stance-Diving):**
  - Open in 2D to read floor ley-lines, spot dotted-line map features, and draw an initial barrier or sigil.
  - When creeping corner ink warns of a towering 3D threat (or when Ink runs low), commit to a `Tab` dive into 3D to parry, strike high weak points, ignite your drawn sigil with the torch, and refill Ink.
  - Create breathing room, then flip back to 2D to reposition and reshape the arena.

---

## 5. First Playable Prototype — The Valley Mini-Encounter

To prove the feel and 2D ↔ 3D loop before scaling up to a full roguelike roster, build one self-contained encounter in the existing valley:

### Enemy: **The Hollow Sentinel** *(Dual-Aspect)*
- **In 3D Blade View:** A towering dark-fantasy knight with a heavy, telegraphed overhead cleave (dodgeable/parryable) and an elevated weak point (e.g., glowing helm/crown for aimed 3D strikes or plunge attacks).
- **In 2D Quill View:** Projects a clear **cast shadow** on the ground plus a glowing **healing ley-line** tethered to a nearby stone/shrine anchor that must be severed on the 2D plane.

### Starter 2D Quill Kit (3 Drawn/Spatial Abilities + Planar Attack)
1. **Ink Rampart** *(Line drag — timed/breakable)*: Raises a physical 3D ink-stone wall that blocks the Sentinel's charge, creates 3D cover, and can deflect/bank planar shots.
2. **Shadow Pin** *(Click/slash on enemy shadow — Concentration)*: Roots/staggers the Sentinel in 3D until duration expires or the caster takes a hit.
3. **Cinder Sigil** *(Closed loop — Cross-Scope Combo)*: Inscribes a rune on the floor that weakens enemies inside and **detonates** for heavy burst damage when struck by a 3D **torch** or aimed fire attack.
4. **Planar Slash / Ley-Cut** *(Quick 2D attack)*: Severs the Sentinel's floor healing ley-line and damages 2D-plane threats.

### Starter 3D Blade Kit
1. **Blade Swing** *(Stamina)*: Deliberate light/heavy melee strikes; rewards positioning and hitting elevated weak points.
2. **Timed Parry / Block** *(Stamina → Ink)*: Deflects the Sentinel's heavy cleave, creates a riposte window, and **refills Ink**.
3. **Off-Hand Torch Thrust / Flame** *(Utility + Combo)*: Pushes back creeping darkness (clearing the 2D map for teammates) and **ignites** Quill-drawn Cinder Sigils.

### Intentional `Tab` Dive Rule
- Add a visible cooldown (e.g., ~3–4s) on scope switching during combat so players test deliberate commitment rather than spam-swapping.

### Playtest Acceptance Criteria
- [ ] **Solo test:** Draw an Ink Rampart + Cinder Sigil in 2D, dive to 3D, block/parry the Sentinel's cleave, ignite the sigil with the torch, and sever its healing ley-line in 2D.
- [ ] **Co-op test (1 Quill + 1 Blade):** One player stays in 2D (drawing cover, cutting the ley-line, holding Concentration on Shadow Pin) while the other fights in 3D (lighting the map with the torch, parrying, detonating the Cinder Sigil, and protecting the concentrating ally).
- [ ] **Visual readability:** Drawn 2D strokes immediately and unmistakably materialize as dark-fantasy 3D geometry/effects in the low-res painterly buffer.
