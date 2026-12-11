/// Deterministic SplitMix64 PRNG so world generation is 100% reproducible across platforms
/// and ready for future co-op seed synchronization.
#[derive(Debug, Clone)]
pub struct SeededRng {
    state: u64,
}

impl SeededRng {
    pub fn new(seed: u64) -> Self {
        Self {
            state: seed ^ 0x9E37_79B9_7F4A_7C15,
        }
    }

    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Uniform f32 in [0.0, 1.0).
    pub fn next_f32(&mut self) -> f32 {
        ((self.next_u64() >> 40) as f32) / ((1u64 << 24) as f32)
    }

    /// Uniform f32 in [min, max].
    pub fn range_f32(&mut self, min: f32, max: f32) -> f32 {
        min + (max - min) * self.next_f32()
    }
}

/// Deterministic 2D hash in [0.0, 1.0].
fn hash2d(ix: i32, iz: i32, seed: u64) -> f32 {
    let mut h = (ix as i64 as u64)
        .wrapping_mul(0x517C_C1B7_2722_0A95)
        ^ (iz as i64 as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ seed;
    h = (h ^ (h >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h = (h ^ (h >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    h ^= h >> 31;
    ((h >> 40) as f32) / ((1u64 << 24) as f32)
}

fn smoothstep(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

/// Smooth 2D value noise in [0.0, 1.0].
pub fn value_noise_2d(x: f32, z: f32, seed: u64) -> f32 {
    let ix = x.floor() as i32;
    let iz = z.floor() as i32;
    let fx = smoothstep(x - ix as f32);
    let fz = smoothstep(z - iz as f32);

    let a = hash2d(ix, iz, seed);
    let b = hash2d(ix + 1, iz, seed);
    let c = hash2d(ix, iz + 1, seed);
    let d = hash2d(ix + 1, iz + 1, seed);

    let ab = a + (b - a) * fx;
    let cd = c + (d - c) * fx;
    ab + (cd - ab) * fz
}

/// Fractal Brownian Motion (FBM) noise in [0.0, 1.0].
pub fn fbm_2d(x: f32, z: f32, seed: u64, octaves: u32) -> f32 {
    let mut sum = 0.0;
    let mut amp = 0.5;
    let mut freq = 1.0;
    let mut norm = 0.0;

    for i in 0..octaves {
        sum += amp * value_noise_2d(x * freq, z * freq, seed.wrapping_add(i as u64 * 1013));
        norm += amp;
        amp *= 0.5;
        freq *= 2.03;
    }

    if norm > 0.0 {
        sum / norm
    } else {
        0.5
    }
}
