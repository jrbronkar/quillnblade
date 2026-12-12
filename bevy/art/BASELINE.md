# Traveler baseline

Run the scripted route on the same hardware and viewport for the procedural and
authored modes. The route uses seed `0x5155494c4c300001` and a 480 × 270 internal
render target. The desktop window defaults to 1280 × 720 logical pixels.
Use a browser viewport of 1280 × 720 and record device pixel ratio. Each shot
logs the ground position, yaw, pitch, dive fraction and physical viewport.

From `bevy/`, enter the Nix development shell and point `CARGO_TARGET_DIR`
at the shared Bevy cache. Use the same Cargo profile for all runs.

```sh
QNB_PROCEDURAL_TRAVELER=1 QNB_BASELINE_DIR=target/baseline/procedural cargo run --locked
QNB_BASELINE_DIR=target/baseline/authored cargo run --locked
```

The harness saves seven PNGs and records median and p95 real frame intervals
over seconds 6–22. Close the window after the report. Use a separate
`QNB_BASELINE_TIMING_ONLY=1` run per variant to exclude screenshot readback
from timing. Report sample counts and the median and p95 deltas. Capture the
continuous dive and reversal with screen recording from 19–22 seconds.

Build with `sh tools/build-web.sh` and serve its output with the local relay.
Open `/?baseline=procedural` or `/?baseline` in a WebGPU browser and use a
fresh tab and disabled HTTP cache for cold load measurements. The console
reports browser startup from JS import to Bevy's first update, measured
resource transfer bytes, and route timing. The cold startup metric captures
client initialization. For time to the first presented frame and GPU draw
counts, use a browser or platform GPU trace. Record browser version, GPU,
native backend, display refresh rate and operating system with the metrics.

At review, compare the same landmarks in Quill, Blade, and the midway view.
Use a live peer for a start, stop, turn and scope reversal check. The teal
ground ring identifies the companion in both views. Protocol v1 already
supplies the ground position and yaw used for interpolation.
