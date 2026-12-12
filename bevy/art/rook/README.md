# The broken sun

![Tern, Rook and Sable in Blender](cast.png)

Rook carries a fragment of Oakhaven's story before anyone says a word. Two broken arcs and a spindle follow the folds on the back of the cloak. At the well that shape appears again, this time large enough to walk through. The open wedges frame the crossing. The brass stitching and the three marked stones are visual clues only.

## Choosing a profile

![Original, Bell, Rook and Reed at native size in color and silhouette](studies.png)

Each study occupies an 18 × 22 cell. Read from left to right.

* **Starter.** The ochre cap and teal collar survive Quill. The resting boots coincide and the back falls straight down. In Blade, the local player sees their hands. The original companion mesh has a visor and two eyes, but little detail on the back, where the camera spends most of the dive.
* **Bell pilgrim.** A round crown over a wide ankle-length mantle makes a convincing solitary figure. Only two pixels of boot show under the bell, so a stride is difficult to read.
* **Rook.** The rising point and trailing scarf form a fork of empty space. The cape falls on another diagonal, leaving the forward knee free. This is the clearest direction even with the color removed.
* **Reed keeper.** A broad traveling hat and square pack distinguish a civilian. The brim consumes almost the full width of the cell and hides the gaze during a turn.

![Starter, Rook, Sable and Tern at game sprite size](scale.png)

![Idle then walk, enlarged with nearest sampling](cycles.gif)

The first 3D pass exaggerated the head, boots and cuffs to hit individual pixel centers. It made the humans look like toys. The final figures use articulated thighs, shins and elbows, with a smaller head and tapered boots. A six-row pixel portrait keeps each profile stable over the animated body. Rook blinks on idle pose four. At 10 fps the idle loop is 0.5 seconds and the walk is 0.7 seconds. The planted boot stays on the ground while the passing leg folds. The cloak swings about shoulder height and the two scarf ends trail by different amounts.

## The cast

![Rook in seven views](turnaround.png)

Rook's face is recessed ink under a bound ochre hood. The scarf, sealed leather case and split surcoat separate the torso from the cape. Bright edges belong to metal, eyes and the outside fold of the hood. For a cover pose, use the forward stride at 48 degrees and leave space behind the lifted hem.

![Tern and Sable in four views each](humans.png)

Tern's copper braid, saffron collar and teal riding coat pick up the inn's colors. Sable's silver crest and long claret mantle stand against the stone well. The front of each coat splits at the waist so the cloth follows each leg. Both share the clasp and broken-sun motif with Rook. The turnaround plates use studio lighting. The in-game comparison below shows the actual shading.

## Oakhaven

Before on the left, revised on the right. Each row shows spawn, the inn approach or the well. The native desktop route used the default seed and a fixed camera clock at 24 steps per second for comparison. Images are nearest-sampled back to the 480 × 270 internal grid from the presented window. These are visual samples, not timing benchmarks.

![Quill comparison](quill.png)

The old continuous rings competed with the gold ridge. Three broken courses and a warm lane now lead to the well. The garden beds anchor the lamps. Deep fascias, split shutters and window boxes distinguish the cottages from the projecting inn sign, entrance step and stacked barrels. Repeated facade details share one painted mesh per design.

![Blade comparison](blade.png)

The dive starts turning at 32 percent and takes about 0.83 seconds. Lighting begins to cast shadows before the key reaches appreciable strength. Cool fill preserves the cape folds and the door. The scripted comparison used the revised speed for the new clip. The existing baseline script retains its fast reference timing.

![Dive and return at twelve samples per second](dive.gif)

[Grayscale comparison at spawn and midpoint](values.png)

### Review limits

Native macOS and Blender 5.2.3. The route used local residents. No multiplayer session, browser performance, GPU draw counts or cold-load measurements were verified. The three GLBs together are about 1.3 MiB before transport compression. Bevy logged hierarchy warnings on both versions during scene loading. A distant rectangular silhouette remains visible above the well at spawn. The cloth uses authored transforms and can intersect the legs at extreme poses. The first-person props and distant structures remain prototype art.
