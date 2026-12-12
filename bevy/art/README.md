# Traveler art workflow

Run these commands from the Bevy workspace with Nix flakes enabled.

```sh
nix run .#blender -- art/traveler.blend
```

Edit the saved scene, then save and run the following command.

```sh
nix run .#blender -- --background --factory-startup --python-exit-code 1 --python tools/traveler.py
```

The exporter opens the saved file without writing to it. If the source is missing, it creates a starter scene. Keep the source under version control. Blender backups and generated assets stay local.

- `target/art/traveler.glb` contains one synchronized animation of rigid parts. In Blender, frames 1–5 are idle and 6–12 are walking at 10 fps. The GLB starts at zero, with walking beginning at 0.5 seconds. The runtime samples each section as a separate loop.
- `target/art/traveler.png` is a transparent horizontal strip of twelve 18 × 22 poses in the same order. Sample with nearest filtering. The side view faces right. The bottom row is reserved for the outline.
- Keep boots at Z = 0 and face +Y in Blender. The glTF export maps this to Y up and −Z forward. For the sprite bake, use mesh surfaces with a solid Principled BSDF Base Color and keep the node's default name. The baker samples the geometry directly and ignores textures, lights and shader graphs.

The default output directory is for preview and verification. Release assets live in the asset tree described below.

## Runtime fixture

Bevy and the browser bundle ship the generated files in `assets/characters/`. Regenerate
both from the same Blender invocation and commit them together. The game loads the GLB
and PNG asynchronously and uses procedural art while either representation is unavailable.
The browser resolves assets relative to its own build, which also keeps an already-open
tab on matching assets across a deployment. Blender is optional for build and play.

```sh
nix run .#blender -- --background --factory-startup --python-exit-code 1 --python tools/traveler.py
cmp target/art/traveler.glb assets/characters/traveler.glb
cmp target/art/traveler.png assets/characters/traveler.png
python3 -B tools/test_traveler.py
```

`QNB_TRAVELER_OUT` selects a scratch output directory. `QNB_TRAVELER_SOURCE` selects
a scratch Blender copy for experiments. The saved Blender Principled Base Colors feed
both the GLB material factors and the shaded PNG. The prototype ochre and river teal are
`#D09836` and `#2FA19D`, respectively. The fixture test checks those sRGB colors after
linearization against the exported material factors.

Both renderers use the actor's ground position as the pivot. A cell covers 18 × 22
pixels at 8 pixels per world unit. The boot plane is one pixel above the bottom
edge so the outline has room below it. The GLB uses world units at scale 1.
The sprite faces east and mirrors in Quill. The GLB faces −Z at yaw zero.
A shared clock advances either idle poses 0–4 (0.5 s) or walk poses 5–11 (0.7 s).
The sprite selects the current cell and the GLB interpolates within that loop,
holding its last key until the loop wraps. Changing scope leaves the clock running.

## Rook and the residents of Oakhaven

See [the visual review](rook/README.md) for scale studies, the cast, the two scopes and motion. Rook uses the original traveler filenames. [Tern, Sable, Bram and Mira](village/README.md) follow short routes and stop for conversations. Each has an idle and walk cycle. These are local scene characters and do not add network players.

Open the corresponding Blender file and edit its named parts and transform keys. Keep the scene's `portrait` custom property. It selects a six-row pixel drawing in `portrait()` in the exporter. The remaining rows use the mesh rays. Preserve the named palette materials or update the drawing lookup when renaming them. The GLB bakes modifiers, including the lining of the cloak.

To check all five from the Bevy directory, run the following in a shell with Nix flakes enabled.

```sh
set -e
for actor in traveler sable tern bram mira; do
    QNB_TRAVELER_SOURCE="$PWD/art/$actor.blend" QNB_TRAVELER_OUT="$PWD/target/$actor" \
        nix run .#blender -- --background --factory-startup --python-exit-code 1 --python tools/traveler.py
    for ext in png glb; do
        cmp "target/$actor/traveler.$ext" "assets/characters/$actor.$ext"
    done
done
python3 -B tools/test_traveler.py
```

After an intentional art edit, copy the corresponding generated pair into the two actor paths before running the comparison.
