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

- `target/art/traveler.glb` contains one synchronized animation of rigid parts. In Blender, frames 1–5 are idle and 6–12 are walking at 10 fps. The GLB starts at zero, with walking beginning at 0.5 seconds. Split the poses into loops before runtime use.
- `target/art/traveler.png` is a transparent horizontal strip of twelve 18 × 22 poses in the same order. Sample with nearest filtering. The side view faces right. The bottom row is reserved for the outline.
- Keep boots at Z = 0 and face +Y in Blender. The glTF export maps this to Y up and −Z forward. For the sprite bake, use mesh surfaces with a solid Principled BSDF Base Color and keep the node's default name. The baker samples the geometry directly and ignores textures, lights and shader graphs.

These are preview exports. The Bevy client still uses its built-in artwork. No Blender dependency is required for playing, testing or building the web client.
