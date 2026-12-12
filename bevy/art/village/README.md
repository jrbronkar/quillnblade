# The thirteenth loaf

Oakhaven's first conversation starts within earshot of spawn. Bram has a problem with his bread count. Tern has a letter she can't explain. Finish her story and bring the news back to Bram. He changes tomorrow's baking, even if you met Tern first.

![Oakhaven at lamplight](square.gif)

## Play the scene

Walk up to a resident in Quill or face them in Blade. Press **F** to talk, then **F** to advance or finish. **Esc**, walking away, turning out of sight or opening feedback ends a conversation. Feedback takes priority. The camera and movement stay live. Quill and Blade share the same conversation state.

![Bram in Quill](welcome.png)

![The baker at street level](bram.png)

![A delivery in the dark](tern.png)

![Returning to Bram](return.png)

Sable patrols the well and Mira tends the beds. The four residents walk short routes at different intervals. They pause and turn toward an approaching visitor. One bubble at a time keeps the path visible. Distant remarks are brief. The basin blocks a conversation across the well. This check is specific to the well and does not simulate general building occlusion.

The gold points around the lamps are moths. The softer smoke columns drift from lit homes and the inn. The light halos and smoke share a feathered mask. They add no shadow lights. Art sources and export instructions are in [the character workflow](../README.md).

## Validation

The native desktop captures use a scratch camera route with scripted F presses. The GIF samples the opening scene and the stills show the UI at a 1280 × 720 logical window size. The route visits Bram, turns to Tern and returns to Bram. The test suite checks both story orders and sight lines across the well. The two new characters add about 0.85 MiB of GLBs. Browser performance and live peers remain unverified. The routines and dialogue are local to each client and reset on launch. There is no inventory reward or synchronized quest state.
