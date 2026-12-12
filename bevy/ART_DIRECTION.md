# Quill & Blade creative direction

**A living illustrated storybook you can step inside.** From above, a traveler sees a broken ring of stones around a village well. At eye level, they can hear the rope creak and find the missing pattern carved under the roof. When they return to the map, the stones make sense.

The village is the visual benchmark. The well is the first test of whether changing perspective makes exploration more interesting. Build that first minute before widening the valley.

This guide describes intended player experience. [DESIGN.md](DESIGN.md) owns the locked game decisions. The [development plan](DEVELOPMENT_PLAN.md) tracks implementation, prerequisites and evidence. Timings and encounter examples here are playtest proposals. Preserve the current behavior as a comparison until a change proves useful.

## 1. Illustrated dark fantasy

**A0, A1.** Quill should feel intimate and legible. Blade should make the same landscape feel enormous and slightly unsettling. Keep three things stable through every change of scale: the outline of the landmark, the traveler's colors and the route between them.

- **Shape.** Use a compact hood and flared cape for the traveler, broad pitched roofs for shelter and tall, narrow ridges for distant danger. Make the well the only small roof with an uninterrupted gold ridge in the square.
- **Value.** Compose the road as a quiet middle tone between dark building masses. Reserve the brightest small shapes for an invitation to enter, an ally in motion or a clue. At dusk, cool shadows should still separate the traveler from the wall behind them.
- **Surface.** Paint broad changes in value into wood, stone and fabric. Keep plaster matte. Let worn edges and wet surfaces catch light sparingly. If a pattern flickers at game resolution, enlarge or remove it before adjusting the global shader.
- **Color.** Use the [shared palette](DEVELOPMENT_PLAN.md#art-direction). Carry ochre from hood to cuff and teal from scarf to pail. Shape and motion distinguish the two teal objects even with color removed.

**Study guide.** Examine the paths through a frame in *Tunic*, the use of empty space in *Death’s Door*, sprite contact in *Octopath Traveler*, neighborhood detail in *Eastward*, light on simple meshes in *Valheim*, dimensional staging in *The Plucky Squire* and environmental rhythms in *Sea of Stars*. Record the principle being tested and create original work.

**Review.** Compare the spawn shot at internal resolution, in grayscale and as silhouettes. Ask someone unfamiliar with the scene to point out the exit, well and companion. If they hesitate, simplify the competing shapes first.

## 2. One inhabited village

**V1, V2, V4.** Start at the tavern door and walk a bucket to the well. The path that person would take should explain the composition. Offset neighboring buildings so a gap reveals the road out. Keep the roof ridge clear of chimneys and signposts on the default approach.

Give each facade a purpose. A broad overhang, recessed door, hanging sign and stacked barrels identify the tavern. A stone plinth, half-open shutters, laundry and a flower box identify a home. A partly unloaded cart, stall and crates suggest a market. Repeat timber and tile modules with different pitch, setback, repair patches and lit windows.

Place details in small groups where people would use them. Put split logs beneath the dry eave, a trough beside the cart route and a bench near the well. Use fences and gardens to guide movement. Protect a clear crossing wide enough to read two travelers passing. Leave a visible gap between props and the puzzle markings.

**Review.** Compare dressed and bare versions from spawn, the tavern threshold and behind the well. Remove any group that conceals the route or reads as a false doorway. Inspect the back and underside of everything visible during the dive.

## 3. The signature dive

**P3, P4, L3.** Aim near the feet early. Couple distance to lens width so the square retains its apparent size. Ease into the final gaze and change the movement basis over the same interval. Keep the forward landmark until the player's chosen heading naturally takes it out of view.

| First-use trial | Picture | Sound and control |
| --- | --- | --- |
| 0–100 ms | The traveler gathers their cloak. A light ink accent touches the border. | A paper sound marks the press. Movement continues. |
| 100–300 ms | Descend toward the near shoulder. Keep the boots and roof in view. | Bring up nearby footsteps without restarting the stride. |
| 300–500 ms | Separate foliage layers and deepen the eaves and shadows. | Open up the street ambience. Held W follows a continuous arc. |
| 500–700 ms | Pass beside the hood as the pail takes over from the ridge. | Ease into eye-level aim. Keep the center clear of equipment. |
| 700–900 ms | Settle at eye height. Torch and cuffs enter at the edges. | Finish the spatial mix without a second impact sound. |

Drive the reversible effects from dive progress. On return, shadows flatten into painted shapes and the road pattern resolves. Keep the ink warning for nearby anomalies distinguishable from the transition accent. Compare the longer trial with the current fast dive and repeated short taps. Provide reduced camera motion.

**Review.** Record standing, walking, jumping and reversals beside a wall and under the eaves. Scrub through the midpoint for a missing companion, a one-frame double image, a clipped roof or a sudden direction change. Reject input lockouts.

## 4. One source for both scales

**A1, A2, V2.** Follow the [traveler bake instructions](art/README.md). The editable Blender file owns the traveler mesh, material colors, pose timing and ground contact. Treat generated outputs as replaceable. A change to the scarf should survive a clean bake and appear on the same shoulder in both views.

| Asset | Quill treatment | Blade treatment | Shared reference |
| --- | --- | --- | --- |
| Traveler | Nearest-sampled, outlined sprite strip | Animated low-poly GLB | Foot pivot, facing, pose phase and trim |
| Buildings | Simplified planes, painted eaves and legible roof mass | Recesses, beams, deep windows and foundations | Footprint, door center and roof silhouette |
| Well | Gold ridge, stone ring and teal accent | Timber joints, rope, pail and water | One placed structure and interaction point |
| Trees | Overlapping canopy clusters with clear gaps | Layered branches and dimensional leaf masses | Trunk base, canopy extent and wind |
| Equipment | Distinctive outline and material accents | First-person surfaces and cuffs | Shape, handedness and colors |
| Grass | Painted patches along wear boundaries | Animated groups of blades | Seeded patch locations and wind |
| Water | Sparse animated highlights | Stylized reflection and ripples | Waterline, ripple origin and timing |

Use shared geometry where the eye can follow an edge during the dive. Where a sprite becomes a model, align roots, projected size and animation phase before introducing a blend. Verify at the game's internal resolution. Use the current 18 × 22 cells, right-facing profile, Blender +Y to glTF −Z and Z = 0 ground plane as the starting contract. Keep independently licensed source art out of distributable builds until packaging is confirmed.

**Review.** Recolor one material in a temporary source, rebake, then compare both outputs and their in-game appearances. Verify cold loads from a clean checkout. Record asset sizes and check for missing resources in the browser.

## 5. Lighting that leads the eye

**L1, V2.** The village should read as a pocket of warmth within a much colder valley.

| Layer | Direction | Failure to check |
| --- | --- | --- |
| Sky and distance | Soft cool moonlight, sky fill, a brighter horizon and progressively quieter distant ridges | Uniform purple values erase the gap between roofs and mountains. |
| Village | Amber spill below windows, pools under lanterns and a brighter tavern threshold | Every opening competes equally with the well. |
| Traveler | Warm light on nearby cloth and edges, contact shadows under feet and props | The torch washes out the clue or the traveler appears to float. |

Set exposure with the torch off. Check the well in deep shade, then turn the torch on and face a pale wall. Preserve texture in the lit patch and a readable road behind it. Blend the light response with the dive. Keep fog behind nearby figures. Compare near detail with and without dithering before increasing resolution. Where the cost of additional lights is high, paint stable spill into surfaces and reserve moving light for nearby actions.

**Review.** Present the same pose with torch on and off, plus a grayscale midpoint. Check for brightness jumps, crushed shadows, noisy stone and excessive shadow cost on the browser baseline.

## 6. Ground that records use

**V3.** Begin with grass and dirt. Put cobbles in the square, worn stone down the busiest path and loose gravel at broken edges. Let grass intrude from the sides. Darken damp earth near the pail, gather moss along shaded foundations and collect leaves where fences or tree roots arrest them. Keep the center of the path quiet enough to see the traveler's boots.

Drive wear and scatter from the world seed and distances to roads, trees, buildings and water. Reuse these masks for close detail and footstep material. Confine puzzle stones to deliberate shapes so ordinary cracks and weeds never imitate the answer.

**Review.** Repeat the same seed, then try another. Compare patch locations across scopes and inspect seams at eye height while strafing. Watch for a repeated tile grid, shimmering highlights and grass growing through steps.

## 7. A traveler with weight and personality

**P2, A2.** Give the hero a pointed hood, readable eyes in a dark recess, rounded boots, short cape and a belt or satchel that breaks the profile. The hood leads a turn. The shoulders follow and the scarf settles last. A companion's scarf must remain readable against the mantle from behind.

| Priority | Poses | What sells the motion |
| --- | --- | --- |
| First | Idle and walk | Five breathing poses and seven walk poses at 10 fps. Keep a planted boot still through each contact. |
| Next | Run, jump anticipation, airborne and landing | A longer stride, compressed takeoff, tucked feet and a brief landing recovery. Let steering remain responsive. |
| Next | Turn, enter Blade, return to Quill | Lead with the gaze. Match the shoulder and scarf position at the representation change. |
| Interaction | Inspect, reach, look around | Face the object, pause to read it and return cleanly to locomotion. |
| Later | Sit and emote | Keep gestures distinguishable from clues and ordinary idle motion. |

Use secondary motion on cape, scarf and satchel sparingly. At low resolution, one trailing contour often reads better than three independently bouncing pieces. Derive remote gait from observed motion. Protocol v1 supplies ground position, yaw and scope, so remote jump and gesture playback needs a separate design.

**Review.** Compare black silhouettes at idle and full stride, then play the loop slowly over a fixed paving seam. Watch the remote traveler start, stop, turn and cross behind the well.

## 8. A world that moves at rest

**L2.** Share a prevailing wind direction and gust strength. Let grass respond first, tree crowns follow more slowly and signs swing back under their own weight. Carry chimney smoke sideways as it rises. Use different local phases so a row of cottages never moves in unison.

Layer frequent small changes such as water glints, cloth and flame over occasional ripples, loose leaves, shifting curtains, birds and fireflies. Leave still pockets around the carvings. In Quill, simplify to changes large enough to read without sparkling. Preserve the source and direction of each motion when descending.

**Review.** Watch thirty seconds without input. Identify repeated synchronized loops and motion that competes with a clue. Compare frame times with ambient motion on and off.

## 9. Movement and interaction feel

**P1, P4.** Start by timing the trip from tavern to well at the current 11.5 units per second and 1.75× sprint. Compare slower variants at the same camera framing. Judge distance in door widths and traveler heights. Choose the pace that lets a player notice a side path and stop at the pail without backing up.

Test immediate starts, controlled braking and diagonal reversals. Buffer a jump just before landing and allow a small grace period after stepping off a ledge. Compare stair and slope traversal at walk and sprint speeds. Keep head bob and landing response small enough to track the clue. Against a wall, shorten the camera path before geometry can cross the lens.

When two targets overlap, favor a reachable object near the aim point. Keep focus stable against small camera movements. Clear prompts when the player moves away. Smooth remote motion while preserving stops, turns and the direction of travel.

**Review.** Record a complete approach, interaction and retreat using keyboard alone and mouse look. Repeat with a peer crossing the path. Note overshoots, accidental target changes and corrections after a scope switch.

## 10. A soundscape that changes scale

**L3.** Retain the same melodic phrase and beat across both perspectives. Let the mix convey the change in distance.

| Source | Quill | Blade |
| --- | --- | --- |
| Music | Light acoustic melody | Same phrase with lower, more spacious accompaniment |
| Village | Broad murmur, distant birds, soft paper accents | Local voices through a doorway, timber creaks and muffled interiors |
| Movement | Light taps at foot contact | Distinct gravel, stone, mud and grass steps with cloth movement |
| Weather and fire | Gentle wind bed and distant hearths | Directional gusts, close crackle and shelter beneath the eaves |
| Well | Restrained cue as the pattern draws attention | Rope strain, pail knock, a drop and a short echo below |

Crossfade persistent layers using dive progress. Trigger a footstep once per contact and keep its timing through reversal. Reduce ambience briefly around an important sound. Pair the well echo with a ripple and visible mark. Start audio after a browser gesture and expose independent music and effects levels plus mute.

**Review.** Identify the scope with eyes closed. Solve the clue muted. Reverse repeatedly and check for doubled loops, clicks or lost music phase.

## 11. Two ways to investigate one place

**M1, M2.** Each view should answer a useful question that leads back to the other.

| Activity | Quill reveals | Blade reveals |
| --- | --- | --- |
| Navigation | Route shape and safe crossings | A low arch, obscured opening or blocked threshold |
| Scouting | The group’s spacing and a disturbance ahead | A local sound source or looming silhouette |
| Investigation | How separated symbols relate | The texture, marking or physical cause of one symbol |
| Cooperation | Who is aligned with which feature | What a nearby object does when someone moves |
| Discovery | How the route changes after a clue | Where the newly understood passage begins |

**Well trial.** Three broken arcs surround the well. Under the canopy a carving shows a sequence of three distinct shapes. The pail ripples as the first matching stone is approached. Back in Quill, the player follows the sequence. A correct step completes part of the line. A wrong turn leaves the last valid segment visible and allows a retry. The completed line points to the passage. Keep the journal sketch available to a solo traveler.

In a pair, one player reads the carving while the other follows the arcs. Swap roles and verify that either player can explain the discovery. Prototype observations from deterministic geometry and peer positions. For the first test, a local reveal can indicate an existing entrance. A synchronized persistent door needs separate state, reconnect semantics and compatibility work.

**Review.** Test solo, paired, late join and reconnect. Record which facts are shared, which remain local and whether a player can recover after an error without another person or a restart.

## 12. The illustrated journal interface

**M3.** Carry a small set of ink marks and parchment surfaces from the browser lobby into the game. Let the road and traveler occupy the center of the screen.

- **Type.** Use a distinctive serif for headings and a highly legible text face for instructions, names and controls. Reserve decorative lettering for short titles. Test long names and wrapped prompts at small sizes.
- **Icons.** Draw a consistent ink outline and one dominant shape per action. Pair unfamiliar marks with short verbs. Show focus through shape and value as well as gold.
- **Lobby and menus.** Put name entry and Play first. Give keyboard focus an obvious starting place. Keep settings, audio and reduced motion reachable. Restore focus when a panel closes.
- **In play.** Introduce movement at spawn, Tab when the pattern appears and Inspect at the pail. Hide stale hints. Preserve the F2 feedback flow and release pointer capture for text entry.
- **Journal and future inventory.** Show a sketch, a short observation and the clue shape on the same page. Use illustrated item silhouettes, readable quantities and a consistent selected border. Prototype one entry before building a full inventory.
- **Motion.** Let ink reveal a new clue once. Allow immediate dismissal and skip the flourish under reduced motion.

**Review.** Navigate from name entry through the first discovery and back to settings using the keyboard. Check narrow screens, muted audio, focus restoration, prompt contrast and whether the well remains visible with a hint open.
