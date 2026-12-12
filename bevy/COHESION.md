# One village, two scales

See the [village development plan](DEVELOPMENT_PLAN.md) for current status, task dependencies and acceptance criteria.

## MVP plan

1. Preserve geography. Frame a strip of ground about 18 units tall at the focal plane as the lens widens. Keep the boots near center through mid-dive. Turn movement and the camera together on the way into the eyes. Reversing Tab should retrace the same path.
2. Preserve identity. Use the same ochre cloth, dark tunic and gold trim for the pixel traveler, the distant companion and the cuffs in first person. Echo the well’s teal pail in a companion scarf. Animate from motion, independent of the other player's scope. Use the Unity idle and walk cadence with original Bevy poses.
3. Preserve a landmark. Keep one well mesh in the valley. Give it a gold ridge and a suspended teal bucket. The roof identifies it from above and the bucket identifies it from the road. Keep the center of the first-person view clear.
4. Test at spawn facing the well. One player stays in Quill. The other walks across the road, pauses, jumps and dives. Repeat holding W and reverse Tab midway. Check boot contact, direction, the roof and bucket, then swap roles. Turn away and repeat to check control continuity. A landmark behind the final gaze should leave the frame naturally.

## Next art pass

Compare captures at both endpoints before investing in Blender. Replace one mesh at a time, starting with a rigged traveler. Match the hood silhouette, palette, floor pivot, forward axis (-Z) and walking contacts. Use the same source colors for baked sprites and mesh materials. Check at actual game resolution.

Keep Mystic Woods files out of browser builds until the owner confirms permitted packaging with the artist. If approved, map Unity clip IDs to cropped poses at a common boot pivot and compare against the procedural fallback. Protocol v1 carries ground position and yaw. Remote jumps require additional information and are outside this pass.
