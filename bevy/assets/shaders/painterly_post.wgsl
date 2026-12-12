#import bevy_sprite::mesh2d_vertex_output::VertexOutput

struct PainterlyParams {
    /// Continuous dive parameter: 0.0 = Clean 2D Quill View, 1.0 = Dark Painterly 3D Blade View
    dive_t: f32,
    /// Reactive ink-darkness intensity in [0.0, 1.0] driven by nearby 3D-only anomalies
    darkness: f32,
    /// Elapsed time in seconds for organic ink tendrils
    time: f32,
    _pad: f32,
    resolution: vec2<f32>,
    _pad2: vec2<f32>,
};

@group(#{MATERIAL_BIND_GROUP}) @binding(0) var<uniform> params: PainterlyParams;
@group(#{MATERIAL_BIND_GROUP}) @binding(1) var scene_texture: texture_2d<f32>;
@group(#{MATERIAL_BIND_GROUP}) @binding(2) var scene_sampler: sampler;

// 4x4 Bayer ordered dithering matrix (used ONLY in 3D Blade View painterly mode — kept clean in 2D!)
fn bayer4(p: vec2<i32>) -> f32 {
    let x = p.x & 3;
    let y = p.y & 3;
    let idx = y * 4 + x;
    var m = array<f32, 16>(
         0.0,  8.0,  2.0, 10.0,
        12.0,  4.0, 14.0,  6.0,
         3.0, 11.0,  1.0,  9.0,
        15.0,  7.0, 13.0,  5.0
    );
    return (m[idx] / 16.0) - 0.5;
}

fn hash21(p: vec2<f32>) -> f32 {
    var p3 = fract(vec3<f32>(p.x, p.y, p.x) * 0.1031);
    p3 += dot(p3, p3.yzx + 33.33);
    return fract((p3.x + p3.y) * p3.z);
}

fn noise2(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let a = hash21(i);
    let b = hash21(i + vec2<f32>(1.0, 0.0));
    let c = hash21(i + vec2<f32>(0.0, 1.0));
    let d = hash21(i + vec2<f32>(1.0, 1.0));
    return mix(mix(a, b, u.x), mix(c, d, u.x), u.y);
}

fn fbm_ink(p: vec2<f32>) -> f32 {
    var val = 0.0;
    var amp = 0.52;
    var freq = 1.0;
    for (var i = 0; i < 3; i = i + 1) {
        val += amp * noise2(p * freq);
        freq *= 2.15;
        amp *= 0.48;
    }
    return val;
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let res = max(params.resolution, vec2<f32>(480.0, 270.0));
    let dive = clamp(params.dive_t, 0.0, 1.0);

    // Subtle mid-dive veil ripple right as you cross between 2D Quill and 3D Blade
    let veil_pulse = sin(dive * 3.14159265);
    let centered = in.uv - vec2<f32>(0.5, 0.5);
    let dist_center = length(centered);
    let sample_uv = in.uv + centered * (veil_pulse * 0.015 * sin(dist_center * 18.0 - params.time * 9.0));

    // Snap UVs cleanly onto the 480x270 pixel grid
    let px = floor(sample_uv * res);
    let snapped_uv = (px + vec2<f32>(0.5, 0.5)) / res;

    // 2D Quill View (dive = 0): 100% pure, razor-clean pixel sampling with ZERO dot-dither noise!
    let base_col = textureSample(scene_texture, scene_sampler, snapped_uv).rgb;

    // 3D Blade View (dive = 1): painterly brushstroke smoothing + rich dark-fantasy contrast + subtle Bayer bands
    let texel = vec2<f32>(1.0, 1.0) / res;
    let brush_jitter = (noise2(px * vec2<f32>(0.14, 0.42)) - 0.5) * 1.4;
    let brush_l = textureSample(scene_texture, scene_sampler, snapped_uv + vec2<f32>(-texel.x, brush_jitter * texel.y * 0.35)).rgb;
    let brush_r = textureSample(scene_texture, scene_sampler, snapped_uv + vec2<f32>( texel.x, -brush_jitter * texel.y * 0.35)).rgb;
    let painterly_col = base_col * 0.58 + (brush_l + brush_r) * 0.21;

    let luma = dot(painterly_col, vec3<f32>(0.299, 0.587, 0.114));
    let shadow_tint = vec3<f32>(0.08, 0.09, 0.16);
    let blade_contrast = pow(max(painterly_col, vec3<f32>(0.0)), vec3<f32>(1.08));
    let shadow_mask = clamp(1.0 - luma * 1.85, 0.0, 1.0);
    var blade_graded = mix(blade_contrast, shadow_tint, shadow_mask * 0.26);

    let levels = 18.0;
    let dither = bayer4(vec2<i32>(px)) / levels;
    blade_graded = floor(clamp(blade_graded + vec3<f32>(dither * 0.65), vec3<f32>(0.0), vec3<f32>(1.0)) * levels + 0.5) / levels;

    // Blend cleanly from pure crisp 2D pixel art (dive = 0) into painterly dark-fantasy 3D (dive = 1)
    var col = mix(base_col, blade_graded, dive);

    // === REACTIVE CREEPING CORNER INK-DARKNESS (Signature 2D Quill View Mechanic) ===
    let corner_vec = abs(centered) * 2.0;
    let corner_dist = length(corner_vec * vec2<f32>(1.08, 1.08));

    let ink_warp = fbm_ink(in.uv * 6.5 + vec2<f32>(params.time * 0.14, -params.time * 0.11));
    let tendril = fbm_ink(in.uv * 15.0 + vec2<f32>(-params.time * 0.22, params.time * 0.18));
    let organic_reach = (ink_warp * 0.65 + tendril * 0.35);

    let quill_weight = 1.0 - dive * 0.72;
    let dread = clamp(params.darkness, 0.0, 1.0);
    let pulse = 1.0 + sin(params.time * (2.2 + dread * 3.0)) * 0.035 * dread;

    let ink_threshold = mix(1.38, 0.68, dread * quill_weight) * pulse;
    let ink_edge = corner_dist + (organic_reach - 0.45) * (0.26 + dread * 0.42);
    let ink_mask = smoothstep(ink_threshold, ink_threshold + 0.28, ink_edge);

    let rim_band = smoothstep(ink_threshold - 0.06, ink_threshold + 0.05, ink_edge) * (1.0 - ink_mask);
    let eerie_rim_col = vec3<f32>(0.24, 0.04, 0.14) * dread * quill_weight * 0.85;

    let ink_col = vec3<f32>(0.018, 0.014, 0.028);
    col = mix(col + eerie_rim_col * rim_band, ink_col, ink_mask * mix(0.95, 0.55, dive));
    col = mix(col, ink_col, veil_pulse * 0.20);

    return vec4<f32>(col, 1.0);
}
